# PHIẾU QG-03: CLI Implementation

> **Loại:** Feature
> **Ưu tiên:** P0
> **Ảnh hưởng:** `src/cli.rs` (mới), `src/main.rs` (sửa)
> **Dependency:** QG-01 + QG-02 phải xong trước

---

## Context

### Vấn đề hiện tại
Rules engine + filter pipeline xong rồi (QG-01, QG-02). CLI subcommands chưa implement — chỉ print placeholder.

### Giải pháp
Implement `filter` và `check` subcommands. `serve` để phiếu QG-04.

### Scope
- TẠO: `src/cli.rs`
- SỬA: `src/main.rs` (dispatch tới cli.rs functions)
- KHÔNG sửa: `src/rules/`, `src/filters/`, `src/lib.rs`

---

## Verification Anchors

| # | Assumption | Verify bằng cách nào | Kết quả |
|---|-----------|---------------------|---------|
| 1 | `filter()` trả `FilterResult { filtered, violations }` | QG-02 đã implement | ✅ Theo ARCHITECTURE.md |
| 2 | `RuleSet::merged(Option<&Path>)` hoạt động | QG-01 đã implement | ✅ Theo ARCHITECTURE.md |

---

## Nhiệm vụ

### Task 1: Tạo cli.rs

**Tạo:** `src/cli.rs`

**`run_filter(rules_path: Option<&Path>) -> Result<()>`:**
1. Đọc toàn bộ stdin vào String (`std::io::read_to_string`)
2. `RuleSet::merged(rules_path)`
3. `filter(&text, &rules)`
4. Write `result.filtered` ra stdout
5. Nếu có violations: write summary ra stderr (VD: `"quality-gate: stripped 3 violations"`)

**`run_check(input: &Path, rules_path: Option<&Path>) -> Result<()>`:**
1. Đọc file input vào String
2. `RuleSet::merged(rules_path)`
3. `check(&text, &rules)`
4. Nếu violations empty: print "Clean — no violations found" ra stderr, return Ok (exit 0)
5. Nếu có violations: print từng violation ra stderr, return Err (main.rs sẽ exit 1)

**Format violation output:**
```
Line 3: [banned_phrase] "Tuyệt vời"
Line 7: [internal_leak] "Claude Opus"
Line 1: [thinking_artifact] "<thinking>internal rea..."
```

### Task 2: Sửa main.rs

**Sửa:** `src/main.rs`

Thay placeholder bằng real dispatch:
```rust
Commands::Filter { rules } => {
    if let Err(e) = cli::run_filter(rules.as_deref()) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
Commands::Check { input, rules } => {
    match cli::run_check(&input, rules.as_deref()) {
        Ok(clean) => {
            if !clean {
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}
Commands::Serve => {
    eprintln!("MCP serve mode — not yet implemented");
}
```

**Lưu ý:** `run_check` return type: thợ quyết cách signal clean/violations — có thể `Result<bool>`, hoặc custom type. Approach trên là gợi ý, thợ tự quyết cho ergonomic.

### Task 3: Auto-discover rules file

Khi `--rules` không truyền, CLI tự tìm `.quality-gate.toml` ở current working directory:

```rust
fn resolve_rules_path(explicit: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = explicit {
        return Some(p.to_path_buf());
    }
    let default = PathBuf::from(".quality-gate.toml");
    if default.exists() {
        Some(default)
    } else {
        None // chỉ base rules
    }
}
```

Thêm logic này vào `run_filter` và `run_check`.

---

## Files cần tạo/sửa

| File | Thay đổi |
|------|---------|
| `src/cli.rs` | TẠO: run_filter(), run_check(), resolve_rules_path() |
| `src/main.rs` | SỬA: dispatch tới cli.rs, thêm `mod cli;` |

---

## Luật chơi (Constraints)

1. stdout CHỈ chứa filtered text (filter mode) — KHÔNG log, KHÔNG extra output
2. stderr dùng cho logging, warnings, violation reports
3. Exit code: filter mode luôn exit 0 (trừ IO error). Check mode exit 0 clean, exit 1 violations
4. stdin đọc hết 1 lần (không line-by-line) — AI response là multi-line text

---

## Nghiệm thu

### Automated
- [ ] `cargo test` — existing tests vẫn pass
- [ ] `cargo clippy` — no warnings

### Manual Testing
- [ ] `echo "Tuyệt vời! Dựa trên Claude Opus" | cargo run -- filter` → output không có "Tuyệt vời" và "Claude Opus"
- [ ] `echo "Clean text" | cargo run -- filter` → output = "Clean text"
- [ ] Tạo file test.txt có violations → `cargo run -- check --input test.txt` → exit 1, violations listed
- [ ] Tạo file clean.txt không có violations → `cargo run -- check --input clean.txt` → exit 0
- [ ] `echo "test" | cargo run -- filter --rules nonexistent.toml` → error message, exit 1
- [ ] Tạo `.quality-gate.toml` ở current dir → `echo "Tuyệt vời" | cargo run -- filter` (không truyền --rules) → auto-discover, strip

### Docs Gate
- [ ] `docs/CHANGELOG.md` — entry
- [ ] `docs/ARCHITECTURE.md` — Section 8 (CLI behavior) cập nhật
