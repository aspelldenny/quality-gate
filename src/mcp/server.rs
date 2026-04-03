use std::io::{self, BufRead, Write};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use quality_gate::{check, filter, RuleSet, ViolationType};

// ---------------------------------------------------------------------------
// JSON-RPC types
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct JsonRpcRequest {
    jsonrpc: Option<String>,
    id: Option<Value>,
    method: String,
    params: Option<Value>,
}

#[derive(Serialize)]
struct JsonRpcResponse {
    jsonrpc: &'static str,
    id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<Value>,
}

impl JsonRpcResponse {
    fn success(id: Value, result: Value) -> Self {
        Self {
            jsonrpc: "2.0",
            id,
            result: Some(result),
            error: None,
        }
    }

    fn error(id: Value, code: i64, message: &str) -> Self {
        Self {
            jsonrpc: "2.0",
            id,
            result: None,
            error: Some(json!({ "code": code, "message": message })),
        }
    }
}

// ---------------------------------------------------------------------------
// Tool definitions
// ---------------------------------------------------------------------------

fn tools_list() -> Value {
    json!({
        "tools": [
            {
                "name": "filter_text",
                "description": "Filter AI response text — strip banned phrases, internal leaks, thinking artifacts. Returns cleaned text.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "text": {
                            "type": "string",
                            "description": "AI response text to filter"
                        },
                        "rules_path": {
                            "type": "string",
                            "description": "Optional path to .quality-gate.toml rules file"
                        }
                    },
                    "required": ["text"]
                }
            },
            {
                "name": "check_text",
                "description": "Check AI response text for violations without modifying. Returns violation list.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "text": {
                            "type": "string",
                            "description": "AI response text to check"
                        },
                        "rules_path": {
                            "type": "string",
                            "description": "Optional path to .quality-gate.toml rules file"
                        }
                    },
                    "required": ["text"]
                }
            }
        ]
    })
}

// ---------------------------------------------------------------------------
// Tool execution
// ---------------------------------------------------------------------------

fn load_rules(params: &Value) -> Result<RuleSet, String> {
    let rules_path = params
        .get("rules_path")
        .and_then(|v| v.as_str())
        .map(std::path::PathBuf::from);
    RuleSet::merged(rules_path.as_deref()).map_err(|e| e.to_string())
}

fn exec_filter_text(params: &Value) -> Result<Value, String> {
    let text = params
        .get("text")
        .and_then(|v| v.as_str())
        .ok_or("Missing required parameter: text")?;
    let rules = load_rules(params)?;
    let result = filter(text, &rules);

    let mut output = result.filtered;
    if !result.violations.is_empty() {
        output.push_str(&format!(
            "\n\n[quality-gate: stripped {} violation(s)]",
            result.violations.len()
        ));
    }

    Ok(json!({
        "content": [{ "type": "text", "text": output }]
    }))
}

fn exec_check_text(params: &Value) -> Result<Value, String> {
    let text = params
        .get("text")
        .and_then(|v| v.as_str())
        .ok_or("Missing required parameter: text")?;
    let rules = load_rules(params)?;
    let violations = check(text, &rules);

    let output = if violations.is_empty() {
        "Clean — no violations found".to_string()
    } else {
        let mut lines = vec![format!("Found {} violation(s):", violations.len())];
        for v in &violations {
            let tag = match v.violation_type {
                ViolationType::BannedPhrase => "banned_phrase",
                ViolationType::InternalLeak => "internal_leak",
                ViolationType::ThinkingArtifact => "thinking_artifact",
            };
            lines.push(format!("- Line {}: [{}] \"{}\"", v.line, tag, v.found));
        }
        lines.join("\n")
    };

    Ok(json!({
        "content": [{ "type": "text", "text": output }]
    }))
}

// ---------------------------------------------------------------------------
// Request dispatch
// ---------------------------------------------------------------------------

fn handle_request(req: JsonRpcRequest) -> Option<JsonRpcResponse> {
    let id = req.id.clone().unwrap_or(Value::Null);

    match req.method.as_str() {
        "initialize" => Some(JsonRpcResponse::success(
            id,
            json!({
                "protocolVersion": "2024-11-05",
                "serverInfo": {
                    "name": "quality-gate",
                    "version": env!("CARGO_PKG_VERSION")
                },
                "capabilities": {
                    "tools": {}
                }
            }),
        )),

        // Notification — no response required
        "notifications/initialized" => None,

        "tools/list" => Some(JsonRpcResponse::success(id, tools_list())),

        "tools/call" => {
            let params = req.params.unwrap_or(Value::Null);
            let tool_name = params
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let arguments = params.get("arguments").cloned().unwrap_or(json!({}));

            let result = match tool_name {
                "filter_text" => exec_filter_text(&arguments),
                "check_text" => exec_check_text(&arguments),
                _ => Err(format!("Unknown tool: {tool_name}")),
            };

            match result {
                Ok(val) => Some(JsonRpcResponse::success(id, val)),
                Err(msg) => Some(JsonRpcResponse::error(id, -32602, &msg)),
            }
        }

        _ => {
            // Ignore unknown notifications (no id)
            if req.id.is_none() || matches!(&req.jsonrpc, Some(v) if v == "2.0") && req.id.is_none()
            {
                None
            } else {
                Some(JsonRpcResponse::error(
                    id,
                    -32601,
                    &format!("Method not found: {}", req.method),
                ))
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Main loop
// ---------------------------------------------------------------------------

/// Start the MCP stdio server. Reads JSON-RPC messages from stdin (one per
/// line), dispatches them, and writes responses to stdout. Runs until EOF.
pub fn run_mcp_server() -> quality_gate::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();

    eprintln!("quality-gate MCP server starting...");

    for line in stdin.lock().lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let req: JsonRpcRequest = match serde_json::from_str(line) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("Failed to parse JSON-RPC request: {e}");
                let resp = JsonRpcResponse::error(Value::Null, -32700, "Parse error");
                let json = serde_json::to_string(&resp).unwrap();
                writeln!(stdout, "{json}")?;
                stdout.flush()?;
                continue;
            }
        };

        eprintln!("← {}", req.method);

        if let Some(resp) = handle_request(req) {
            let json = serde_json::to_string(&resp).unwrap();
            writeln!(stdout, "{json}")?;
            stdout.flush()?;
        }
    }

    eprintln!("quality-gate MCP server shutting down (EOF)");
    Ok(())
}
