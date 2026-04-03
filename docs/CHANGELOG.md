# CHANGELOG.md — Quality Gate

> Lịch sử thay đổi. Cập nhật sau mỗi phiếu.

---

## [Phase 1] — 2026-04-03

### QG-04: MCP Server

- Tạo `src/mcp/`: mod.rs + server.rs — JSON-RPC 2.0 stdio server (synchronous, no async)
- 2 tools: `filter_text`, `check_text` — gọi `filter()` / `check()` từ lib.rs
- Initialize handshake, tools/list, tools/call dispatch, error responses
- Sửa `src/main.rs`: dispatch `serve` → `mcp::server::run_mcp_server()`
- Protocol: line-delimited JSON-RPC, stdout = protocol only, log to stderr

### QG-03: CLI Implementation

- Tạo `src/cli.rs`: `run_filter()`, `run_check()`, `resolve_rules_path()`
- Sửa `src/main.rs`: dispatch to cli.rs, `mod cli`
- Filter mode: stdin → filter → stdout, violations summary to stderr
- Check mode: file → violations list to stderr, exit 0/1
- Auto-discover `.quality-gate.toml` in cwd when `--rules` not specified
- `cli.rs` imports from `quality_gate` library crate (not `crate::`)

### QG-02: Filter Pipeline (2026-04-03)

- Tạo `src/filters/`: mod.rs (FilterPipeline, FilterResult, Violation, ViolationType), thinking.rs, patterns.rs, banned.rs
- Pipeline order: Thinking → Patterns → Banned → Whitespace collapse
- Sửa `src/lib.rs`: thêm `pub mod filters`, `filter()`, `check()`, re-export filter types
- Tạo `tests/filter_test.rs`: 12 tests — thinking strip, multiline, reflection, internal leak, banned phrase, case-insensitive, combined, clean text, whitespace collapse, Vietnamese diacritics, empty input, check API
- Dùng `LazyLock` cho static regex (thinking, reflection, whitespace collapse)

### QG-01: Scaffold + Rules Engine (2026-04-03)

- Tạo Cargo project: clap 4, toml 0.8, regex 1.10, serde 1, serde_json 1, thiserror 2
- Scaffold `src/main.rs`: CLI với 3 subcommands (filter, check, serve) — chưa implement logic
- Scaffold `src/lib.rs`: QualityGateError enum, Result type alias, re-export RuleSet
- Implement `src/rules/`: RuleSet struct, TOML loader với regex validation, base.toml embed
- Tạo `rules/base.toml`: thinking strip + 7 internal leak patterns (model/vendor names)
- Tạo `tests/rules_test.rs`: 9 tests — base load, project load, merge, dedup, invalid regex, empty TOML, base-only, override strip_thinking, file not found
- ARCHITECTURE.md: thiserror version updated 1.x → 2.x
