# PHIẾU QG-04: MCP Server

> **Loại:** Feature
> **Ưu tiên:** P0
> **Ảnh hưởng:** `src/mcp/server.rs` (mới), `src/main.rs` (sửa)
> **Dependency:** QG-01 + QG-02 + QG-03 phải xong trước

---

## Context

### Vấn đề hiện tại
CLI hoạt động rồi. Cần MCP server để Claude Code và bot có thể gọi quality-gate qua MCP protocol.

### Giải pháp
stdio MCP server (JSON-RPC over stdin/stdout) — giống pattern docs-gate mà Sếp đã build.

### Scope
- TẠO: `src/mcp/mod.rs`, `src/mcp/server.rs`
- SỬA: `src/main.rs` (dispatch `serve` command)
- KHÔNG sửa: `src/rules/`, `src/filters/`, `src/lib.rs`, `src/cli.rs`

---

## Verification Anchors

| # | Assumption | Verify bằng cách nào | Kết quả |
|---|-----------|---------------------|---------|
| 1 | docs-gate đã implement MCP stdio server | Sếp confirm đã build docs-gate | ✅ |
| 2 | MCP protocol dùng JSON-RPC 2.0 | MCP spec | ✅ |
| 3 | `filter()` và `check()` functions có sẵn từ lib.rs | QG-02 đã implement | ✅ |

**⚠️ QUAN TRỌNG:** Thợ PHẢI đọc code docs-gate (`/Users/nguyenhuuanh/docs-gate/src/`) để hiểu cách implement MCP server. Đặc biệt: cách handle `initialize`, `tools/list`, tool calls, JSON-RPC format. Nếu không có access tới docs-gate source → dùng context7 MCP tra MCP spec + tham khảo Rust MCP examples.

---

## Nhiệm vụ

### Task 1: MCP server core

**Tạo:** `src/mcp/mod.rs` + `src/mcp/server.rs`

**`run_mcp_server() -> Result<()>`:**

1. **Initialize handshake:**
   - Đọc JSON-RPC request từ stdin
   - Nếu method = `initialize` → respond với server info + capabilities (tools)
   - Nếu method = `notifications/initialized` → acknowledge

2. **Tool listing:**
   - method = `tools/list` → respond với 2 tools (filter_text, check_text) + JSON Schema params

3. **Tool dispatch:**
   - method = `tools/call` → match tool name → execute → respond

4. **Main loop:**
   - Read line from stdin → parse JSON → dispatch → write response to stdout → loop
   - EOF → exit cleanly

**⚠️ stdout = protocol channel. KHÔNG println!, KHÔNG dbg!. Log dùng eprintln! only.**

### Task 2: Tool — filter_text

**Tool definition (cho tools/list):**
```json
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
}
```

**Execution:**
1. Parse `text` + optional `rules_path` từ params
2. `RuleSet::merged(rules_path)` — nếu rules_path không truyền → base only
3. `filter(text, rules)`
4. Respond:
```json
{
  "content": [{
    "type": "text",
    "text": "{filtered text here}"
  }]
}
```

Thêm violation count trong text nếu có violations: cuối filtered text thêm `\n\n[quality-gate: stripped N violations]`

### Task 3: Tool — check_text

**Tool definition:**
```json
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
```

**Execution:**
1. Parse params
2. `check(text, rules)`
3. Respond:
```json
{
  "content": [{
    "type": "text",
    "text": "Clean — no violations found"
  }]
}
```

Hoặc nếu có violations:
```json
{
  "content": [{
    "type": "text",
    "text": "Found 3 violations:\n- Line 1: [banned_phrase] \"Tuyệt vời\"\n- Line 3: [internal_leak] \"Claude Opus\"\n- Line 5: [thinking_artifact] \"<thinking>...\""
  }]
}
```

### Task 4: Sửa main.rs

**Sửa:** `src/main.rs`

```rust
Commands::Serve => {
    if let Err(e) = mcp::server::run_mcp_server() {
        eprintln!("MCP server error: {}", e);
        std::process::exit(1);
    }
}
```

Thêm `mod mcp;` vào main.rs hoặc lib.rs (thợ quyết structure).

---

## Files cần tạo/sửa

| File | Thay đổi |
|------|---------|
| `src/mcp/mod.rs` | TẠO: module declaration |
| `src/mcp/server.rs` | TẠO: run_mcp_server(), JSON-RPC handling, tool dispatch |
| `src/main.rs` | SỬA: dispatch serve → mcp server |

---

## Luật chơi (Constraints)

1. **stdout = MCP protocol ONLY.** Mọi log, debug, warning → stderr
2. **Tham khảo docs-gate source** trước khi implement — đặc biệt JSON-RPC message format, initialize handshake, tool response format
3. **Synchronous I/O** — đọc 1 line stdin, xử lý, viết 1 response. Không cần async
4. **JSON-RPC error responses** cho: unknown method, malformed params, missing required field
5. **Content-Length header:** Kiểm tra MCP spec xem stdio transport cần Content-Length header hay line-delimited. docs-gate dùng cách nào → dùng cách đó

---

## Nghiệm thu

### Automated
- [ ] `cargo test` — existing tests vẫn pass
- [ ] `cargo clippy` — no warnings

### Manual Testing
- [ ] Test MCP handshake manually:
```bash
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}' | cargo run -- serve 2>/dev/null
# Expected: JSON response with server capabilities
```
- [ ] Test filter_text tool:
```bash
echo '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"filter_text","arguments":{"text":"Tuyệt vời! Claude Opus says hi"}}}' | cargo run -- serve 2>/dev/null
# Expected: filtered text without "Tuyệt vời" and "Claude Opus"
```
- [ ] Test check_text tool:
```bash
echo '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"check_text","arguments":{"text":"Clean text"}}}' | cargo run -- serve 2>/dev/null
# Expected: "Clean — no violations found"
```

**Lưu ý:** Manual MCP testing phức tạp vì cần multiple messages. Thợ có thể viết script test hoặc test từng message riêng. Tham khảo cách docs-gate test.

### Docs Gate
- [ ] `docs/CHANGELOG.md` — entry
- [ ] `docs/ARCHITECTURE.md` — Section 2 (MCP tools), Section 7 (MCP implementation), Section 8 (serve mode behavior) cập nhật
