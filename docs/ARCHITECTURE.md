# ARCHITECTURE.md — Quality Gate

> Module map, public API, data flow, implementation details, runtime behavior, known constraints.
> Cập nhật mỗi khi thêm/sửa module hoặc public function.
> **Mục tiêu:** Đọc file này → hiểu code hoạt động thế nào mà KHÔNG cần mở source.

---

## 1. Module Map

```
src: quality-gate/
├── main.rs                    — Entry point: parse CLI args, dispatch to filter/check/serve
├── lib.rs                     — Core public API: filter(), check(), FilterResult, Violation
│
├── rules/
│   ├── mod.rs                 — RuleSet struct, RuleSet::merged() logic
│   ├── loader.rs              — load_rules_from_toml(path) → RuleSet, parse + validate
│   └── defaults.rs            — BASE_RULES constant (embedded base.toml at compile time)
│
├── filters/
│   ├── mod.rs                 — FilterPipeline struct, FilterPipeline::run() chain
│   ├── banned.rs              — BannedPhraseFilter — exact match, case-insensitive
│   ├── patterns.rs            — PatternFilter — regex match, strip matches
│   └── thinking.rs            — ThinkingFilter — strip <thinking>/<reflection> blocks
│
├── mcp/
│   └── server.rs              — MCP stdio server: read JSON-RPC stdin, dispatch, write stdout
│
└── cli.rs                     — CLI subcommand handlers: run_filter(), run_check(), run_serve()
```

**Ngoài src:**
```
rules/
└── base.toml                  — Base rules source file (embedded vào binary bằng include_str!)

tests/
├── filter_test.rs             — Integration tests: input text → expected filtered output
└── rules_test.rs              — TOML loading + merge logic tests
```

---

## 2. Public API

### `lib.rs` — Core

| Item | Signature | Description |
|------|-----------|-------------|
| `filter()` | `fn(text: &str, rules: &RuleSet) -> FilterResult` | Apply all filters, return cleaned text + violations |
| `check()` | `fn(text: &str, rules: &RuleSet) -> Vec<Violation>` | Check only, don't modify. Return list of violations |
| `FilterResult` | `struct { filtered: String, violations: Vec<Violation> }` | Filter output |
| `Violation` | `struct { violation_type: ViolationType, found: String, line: usize }` | Single violation |
| `ViolationType` | `enum { BannedPhrase, InternalLeak, ThinkingArtifact }` | Violation category |

### `rules/mod.rs` — Rules

| Item | Signature | Description |
|------|-----------|-------------|
| `RuleSet` | `struct { banned_phrases: Vec<String>, leak_patterns: Vec<String>, strip_thinking: bool }` | Merged rule set |
| `RuleSet::base()` | `fn() -> RuleSet` | Load base rules (embedded) |
| `RuleSet::from_toml()` | `fn(path: &Path) -> Result<RuleSet>` | Load project rules from TOML file |
| `RuleSet::merged()` | `fn(project: Option<&Path>) -> Result<RuleSet>` | Base + project merged. Project=None → base only |

### `filters/mod.rs` — Pipeline

| Item | Signature | Description |
|------|-----------|-------------|
| `FilterPipeline` | `struct { strip_thinking: bool, leak_patterns: Vec<String>, banned_phrases: Vec<String> }` | Ordered pipeline config |
| `FilterPipeline::from_rules()` | `fn(rules: &RuleSet) -> FilterPipeline` | Build pipeline from rules |
| `FilterPipeline::run()` | `fn(&self, text: &str) -> FilterResult` | Execute all filters in order |
| `thinking::strip_thinking()` | `fn(text: &str) -> (String, Vec<Violation>)` | Strip thinking/reflection blocks |
| `patterns::strip_patterns()` | `fn(text: &str, patterns: &[String]) -> (String, Vec<Violation>)` | Strip regex pattern matches |
| `banned::strip_banned()` | `fn(text: &str, phrases: &[String]) -> (String, Vec<Violation>)` | Strip banned phrases |

### `mcp/server.rs` — MCP

| Item | Signature | Description |
|------|-----------|-------------|
| `run_mcp_server()` | `fn() -> Result<()>` | Start stdio MCP server, block until EOF |

**MCP Tools:**

| Tool | Input | Output |
|------|-------|--------|
| `filter_text` | `{ "text": string, "rules_path": string? }` | `{ "filtered": string, "violations_count": number }` |
| `check_text` | `{ "text": string, "rules_path": string? }` | `{ "clean": bool, "violations": [{ "type": string, "found": string, "line": number }] }` |

### `cli.rs` — CLI

| Item | Signature | Description |
|------|-----------|-------------|
| `run_filter()` | `fn(rules_path: Option<&Path>) -> Result<()>` | Read stdin, filter, write stdout |
| `run_check()` | `fn(input: &Path, rules_path: Option<&Path>) -> Result<bool>` | Check file, return true=clean false=violations |
| `resolve_rules_path()` | `fn(explicit: Option<&Path>) -> Option<PathBuf>` | Auto-discover `.quality-gate.toml` or use explicit path |

---

## 3. Data Flow

### Filter Mode (CLI pipe)

```
stdin (text)
  → Read all to String
  → RuleSet::merged(rules_path)
  → FilterPipeline::from_rules(&rules)
  → FilterPipeline::run(text)
    → 1. ThinkingFilter::apply()     — strip <thinking>/<reflection> blocks
    → 2. PatternFilter::apply()      — strip regex pattern matches
    → 3. BannedPhraseFilter::apply() — strip banned phrases
    → 4. Collapse whitespace         — multiple newlines → max 2
  → Write filtered text to stdout
  → Write violation count to stderr (if any)
```

### Check Mode (CLI lint)

```
input file (path)
  → Read file to String
  → RuleSet::merged(rules_path)
  → check(text, rules) → Vec<Violation>
  → If empty → exit 0
  → If violations → print to stderr, exit 1
```

### MCP Mode

```
stdin (JSON-RPC request)
  → Parse method + params
  → Match tool name:
    → "filter_text" → filter(text, rules) → JSON response
    → "check_text"  → check(text, rules)  → JSON response
  → Write JSON-RPC response to stdout
  → Loop until EOF
```

### Rules Merge Flow

```
RuleSet::merged(project_path)
  → Load base rules (include_str!("../../rules/base.toml"))
  → If project_path provided:
    → Load project TOML
    → Merge: base.banned ∪ project.banned
    → Merge: base.patterns ∪ project.patterns
    → strip_thinking: project override if specified, else base default (true)
  → Return merged RuleSet
```

---

## 4. Config

### Base rules (`rules/base.toml` — embedded at compile time)

```toml
[thinking]
strip = true

[internal_leaks]
patterns = [
  "Claude\\s*(Opus|Sonnet|Haiku)",
  "Gemini\\s*(Flash|Pro)",
  "GPT-[34]",
  "OpenRouter",
  "OpenAI",
  "Anthropic",
  "text-embedding-3-small",
]
```

### Project rules (`.quality-gate.toml` — per project repo root)

```toml
[banned_phrases]
items = [
  "Tuyệt vời",
  "Rất tốt",
  # ... project-specific
]

[internal_leaks]
patterns = [
  "Phase\\s*\\d+",
  "Sprint\\s*\\d+",
  # ... project-specific
]

# Optional — override base
[thinking]
strip = true
```

### CLI Arguments

```
quality-gate filter [--rules <path>]     # stdin → stdout
quality-gate check --input <path> [--rules <path>]  # lint file
quality-gate serve                        # MCP stdio server
```

---

## 5. Dependencies

| Crate | Version | Used for |
|-------|---------|----------|
| clap | 4.x | CLI argument parsing (derive API) |
| toml | 0.8.x | TOML config parsing |
| regex | 1.10.x | Pattern matching (Unicode support for Vietnamese) |
| serde | 1.x | Serialization framework |
| serde_json | 1.x | JSON for MCP protocol |
| thiserror | 2.x | Error type derivation |

**Không dùng:**
- `regex-lite` — thiếu Unicode support, cần cho tiếng Việt
- `tokio` / `async` — không cần, tool là synchronous I/O
- `anyhow` — dùng `thiserror` cho typed errors, rõ ràng hơn

---

## 6. Error Handling

| Error Type | Handling | Module |
|-----------|----------|--------|
| TOML parse error | Return `RulesError::ParseError` with line info | `rules/loader.rs` |
| Invalid regex in rules | Return `RulesError::InvalidPattern` with pattern string | `rules/loader.rs` |
| File not found (rules) | Return `RulesError::FileNotFound` with path | `rules/loader.rs` |
| File not found (check input) | Print error to stderr, exit 1 | `cli.rs` |
| stdin read error | Print error to stderr, exit 1 | `cli.rs` |
| MCP malformed request | Return JSON-RPC error response | `mcp/server.rs` |
| MCP unknown tool | Return JSON-RPC method_not_found error | `mcp/server.rs` |

**Error type:**
```rust
#[derive(thiserror::Error, Debug)]
pub enum QualityGateError {
    #[error("Rules file not found: {0}")]
    FileNotFound(PathBuf),
    #[error("TOML parse error: {0}")]
    ParseError(String),
    #[error("Invalid regex pattern: {0}")]
    InvalidPattern(String),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
```

---

## 7. Implementation Notes

> Ghi rõ: data structure, algorithm, internal function signatures, cross-module calls.

### rules/defaults.rs

- **BASE_TOML:** `include_str!("../../rules/base.toml")` — embedded at compile time
- **RuleSet::base():** Parse BASE_TOML → RuleSet. Called once, result can be cached

### rules/loader.rs

- **TOML schema:** 3 optional sections: `[banned_phrases]`, `[internal_leaks]`, `[thinking]`
- **Validation:** Compile each regex pattern on load → fail fast if invalid
- **Merge:** Vec dedup by value (banned phrases) / by pattern string (leak patterns)

### filters/thinking.rs

- **Static regex:** `LazyLock<Regex>` cho `(?si)<thinking>.*?</thinking>` và `(?si)<reflection>.*?</reflection>` — compile 1 lần
- **Flags:** `(?s)` dot matches newline, `(?i)` case-insensitive
- **Algorithm:** Loop `find` → record violation → `replace_range` → repeat. Re-find trên result mỗi lần vì positions shift
- **Violation found:** Truncate matched text > 50 chars + "..."
- **Edge case:** Nested tags — non-greedy (`.*?`), handles correctly for non-nested case. Nested `<thinking>` inside `<thinking>` is undefined (AI doesn't produce this)

### filters/patterns.rs

- **Algorithm:** Compile mỗi pattern tại call time với `(?i)` flag. Loop find → record → replace_range cho mỗi pattern
- **Error handling:** Invalid pattern skip with warning to stderr (đã validate ở loader, nhưng graceful fallback)
- **Order:** Patterns applied in order from rules. Longer/specific patterns first is caller's responsibility

### filters/banned.rs

- **Algorithm:** Case-insensitive substring match. `phrase.to_lowercase()` + `text.to_lowercase()` → `find()` position → strip từ text gốc bằng `replace_range`
- **Loop:** Recalculate lowercase sau mỗi removal vì positions shift
- **Vietnamese:** Unicode lowercase works correctly for Vietnamese diacritics
- **Edge case:** Partial word match — "Tuyệt vời" also matches in "thật Tuyệt vời quá". This is intentional — the phrase should not appear in any context

### filters/mod.rs — FilterPipeline

- **Struct fields:** `strip_thinking: bool`, `leak_patterns: Vec<String>`, `banned_phrases: Vec<String>` — không dùng trait object
- **Order:** Thinking → Patterns → Banned → Whitespace collapse
- **Whitespace collapse:** Static `LazyLock<Regex>` cho `\n{3,}` → `\n\n` (max 2 consecutive newlines)
- **Violations:** Each filter returns `(String, Vec<Violation>)`. Pipeline aggregates all violations

### mcp/server.rs

- **Protocol:** JSON-RPC 2.0 over stdin/stdout, line-delimited (one JSON object per line)
- **Logging:** All debug/error output to stderr via `eprintln!` (KHÔNG stdout — stdout is protocol channel)
- **Synchronous:** No async/tokio. Read line → parse → dispatch → write response → loop
- **Tool discovery:** `tools/list` returns 2 tools (`filter_text`, `check_text`) with JSON Schema `inputSchema`
- **Lifecycle:** `initialize` → `notifications/initialized` (no response) → `tools/list` → tool calls → EOF
- **Error handling:** Parse errors → JSON-RPC error code -32700, unknown method → -32601, invalid params → -32602
- **No external MCP crate:** Implemented manually (no `rmcp`, no async dependency)

---

## 8. Runtime Behavior

### CLI filter mode
- Read ALL stdin to string (not line-by-line) — AI responses can be multi-line
- Single-pass filter pipeline
- Write filtered result to stdout
- Write violation summary to stderr
- Exit 0 always (filter mode always succeeds)

### CLI check mode
- Read input file to string
- Single-pass check
- Exit 0 if clean, exit 1 if violations found
- Violations printed to stderr as structured list

### MCP serve mode
- Read JSON-RPC messages from stdin (line-delimited)
- Process synchronously (no async needed — each request is fast)
- Write JSON-RPC responses to stdout
- Run until stdin EOF (parent process closes pipe)
- All logging to stderr

### Binary distribution
- Single static binary per platform
- macOS: `quality-gate` (arm64 or x86_64)
- Linux: `quality-gate` (x86_64, musl static link for Docker compatibility)
- No runtime dependencies — regex, TOML parser, base rules all embedded

---

## 9. Known Constraints

### Regex compilation cost
- **Modules:** `filters/patterns.rs`
- **Vấn đề:** Pre-compiling N regex patterns has O(N) startup cost
- **Xử lý:** N is small (< 30 patterns typical). Compilation < 1ms. Not an issue
- **Impact:** Không đáng kể

### Base rules update requires rebuild
- **Modules:** `rules/defaults.rs`
- **Vấn đề:** `include_str!` embeds at compile time. Changing base.toml requires `cargo build`
- **Xử lý:** Intentional — base rules change rarely. Project rules (TOML file) change without rebuild
- **Impact:** Thấp — base rules stable

### No streaming filter support (V1)
- **Modules:** `lib.rs`
- **Vấn đề:** `filter()` nhận full text, không hỗ trợ streaming chunks
- **Xử lý:** V1 design choice. Tarot streams to user nhưng filter trước khi lưu DB (full response). Streaming filter nếu cần → phiếu riêng
- **Impact:** Tarot user thấy raw stream, DB clean. Acceptable

### Banned phrase partial word match
- **Modules:** `filters/banned.rs`
- **Vấn đề:** "Tuyệt vời" match anywhere including mid-sentence. Could strip legitimate use
- **Xử lý:** Intentional — these phrases should NEVER appear in AI output for our projects
- **Impact:** Thấp — false positive rate rất thấp với Vietnamese text

### TOML regex double-escaping
- **Modules:** `rules/loader.rs`
- **Vấn đề:** TOML basic strings escape `\\` → `\`. Regex `\s` needs `\\s` in TOML. User error-prone
- **Xử lý:** Document rõ trong RULES_GUIDE.md. Validate regex on load → fail fast with clear error
- **Impact:** Trung bình — thợ phải nhớ, nhưng error message rõ ràng

### MCP stdio — no concurrent requests
- **Modules:** `mcp/server.rs`
- **Vấn đề:** stdio server xử lý tuần tự, 1 request tại 1 thời điểm
- **Xử lý:** Intentional — filter/check is fast (< 1ms), concurrency không cần
- **Impact:** Không đáng kể

---

*File này là nguồn sự thật duy nhất cho architecture. Cập nhật mỗi khi sửa code.*
