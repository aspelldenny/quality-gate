# PHIẾU QG-01: Scaffold + Rules Engine

> **Loại:** Feature
> **Ưu tiên:** P0
> **Ảnh hưởng:** Tạo mới toàn bộ project
> **Dependency:** Không

---

## Context

### Vấn đề hiện tại
Quality-gate chưa có code. Cần scaffold Rust project + implement rules engine (load TOML, merge base + project rules).

### Giải pháp
Tạo Cargo project, implement rules module trước — đây là nền tảng cho mọi thứ khác.

### Scope
- TẠO: `Cargo.toml`, `src/main.rs`, `src/lib.rs`, `src/rules/` (3 files), `rules/base.toml`
- KHÔNG làm: filters, CLI subcommands, MCP server (phiếu sau)

---

## Verification Anchors — Kiến trúc sư đã verify lúc viết phiếu

| # | Assumption | Verify bằng cách nào | Kết quả |
|---|-----------|---------------------|---------|
| 1 | Project chưa có code | Kiểm tra repo | ✅ Đúng — chỉ có docs |
| 2 | Dùng clap 4.x derive API | Đọc docs-gate pattern | ✅ Sếp đã dùng pattern này |
| 3 | `include_str!` để embed file | Rust stdlib docs | ✅ Compile-time file embed |

---

## Nhiệm vụ

### Task 1: Tạo Cargo project

**Tạo:** `Cargo.toml`

```toml
[package]
name = "quality-gate"
version = "0.1.0"
edition = "2021"
description = "Filter AI output — strip banned phrases, internal leaks, thinking artifacts"

[dependencies]
clap = { version = "4", features = ["derive"] }
toml = "0.8"
regex = "1.10"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "1"
```

**Lưu ý:** Tra context7 MCP để verify version mới nhất của mỗi crate trước khi dùng. Versions ở trên là ước lượng — thợ verify bằng context7.

### Task 2: Tạo main.rs scaffold

**Tạo:** `src/main.rs`

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "quality-gate", about = "Filter AI output")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Filter stdin, write cleaned output to stdout
    Filter {
        /// Path to project rules TOML file
        #[arg(short, long)]
        rules: Option<std::path::PathBuf>,
    },
    /// Check input file for violations (exit 0=clean, 1=violations)
    Check {
        /// Input file to check
        #[arg(short, long)]
        input: std::path::PathBuf,
        /// Path to project rules TOML file
        #[arg(short, long)]
        rules: Option<std::path::PathBuf>,
    },
    /// Start MCP stdio server
    Serve,
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Filter { rules } => {
            eprintln!("Filter mode — not yet implemented");
        }
        Commands::Check { input, rules } => {
            eprintln!("Check mode — not yet implemented");
        }
        Commands::Serve => {
            eprintln!("Serve mode — not yet implemented");
        }
    }
}
```

**Lưu ý:** Đây là scaffold. Subcommand handlers sẽ được implement ở phiếu QG-03 (CLI) và QG-04 (MCP).

### Task 3: Tạo lib.rs scaffold

**Tạo:** `src/lib.rs`

Định nghĩa public API stubs:

```rust
pub mod rules;

// Re-export key types
pub use rules::RuleSet;

/// Error types for quality-gate operations
#[derive(thiserror::Error, Debug)]
pub enum QualityGateError {
    #[error("Rules file not found: {0}")]
    FileNotFound(std::path::PathBuf),
    #[error("TOML parse error: {0}")]
    ParseError(String),
    #[error("Invalid regex pattern '{pattern}': {source}")]
    InvalidPattern {
        pattern: String,
        source: regex::Error,
    },
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, QualityGateError>;
```

**Lưu ý:** `pub mod filters;` và filter functions (`filter()`, `check()`) thêm ở phiếu QG-02.

### Task 4: Tạo rules module

**Tạo:** `src/rules/mod.rs`

```rust
pub mod defaults;
pub mod loader;

use serde::Deserialize;

/// Merged rule set — base + project rules combined
#[derive(Debug, Clone, Default)]
pub struct RuleSet {
    pub banned_phrases: Vec<String>,
    pub leak_patterns: Vec<String>,
    pub strip_thinking: bool,
}

impl RuleSet {
    /// Load base rules only (embedded at compile time)
    pub fn base() -> crate::Result<Self> {
        let toml_str = defaults::BASE_TOML;
        loader::parse_toml(toml_str)
    }

    /// Load project rules from TOML file
    pub fn from_toml(path: &std::path::Path) -> crate::Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|_| crate::QualityGateError::FileNotFound(path.to_path_buf()))?;
        loader::parse_toml(&content)
    }

    /// Merge base rules + optional project rules
    pub fn merged(project_path: Option<&std::path::Path>) -> crate::Result<Self> {
        let base = Self::base()?;
        match project_path {
            None => Ok(base),
            Some(path) => {
                let project = Self::from_toml(path)?;
                Ok(Self::merge(base, project))
            }
        }
    }

    /// Merge two rule sets — union of items, project overrides thinking
    fn merge(base: Self, project: Self) -> Self {
        let mut banned = base.banned_phrases;
        for phrase in project.banned_phrases {
            if !banned.contains(&phrase) {
                banned.push(phrase);
            }
        }

        let mut patterns = base.leak_patterns;
        for pattern in project.leak_patterns {
            if !patterns.contains(&pattern) {
                patterns.push(pattern);
            }
        }

        Self {
            banned_phrases: banned,
            leak_patterns: patterns,
            strip_thinking: project.strip_thinking, // project overrides
        }
    }
}
```

**Lưu ý:** Merge logic dùng `Vec::contains` cho dedup — O(N²) nhưng N < 50, không cần optimize.

**Tạo:** `src/rules/loader.rs`

```rust
use serde::Deserialize;
use crate::{QualityGateError, Result};
use super::RuleSet;

/// TOML file structure
#[derive(Deserialize, Default)]
struct TomlConfig {
    banned_phrases: Option<BannedPhrasesConfig>,
    internal_leaks: Option<InternalLeaksConfig>,
    thinking: Option<ThinkingConfig>,
}

#[derive(Deserialize, Default)]
struct BannedPhrasesConfig {
    items: Vec<String>,
}

#[derive(Deserialize, Default)]
struct InternalLeaksConfig {
    patterns: Vec<String>,
}

#[derive(Deserialize, Default)]
struct ThinkingConfig {
    strip: bool,
}

/// Parse TOML string into RuleSet
pub fn parse_toml(toml_str: &str) -> Result<RuleSet> {
    let config: TomlConfig = toml::from_str(toml_str)
        .map_err(|e| QualityGateError::ParseError(e.to_string()))?;

    // Validate regex patterns — fail fast
    for pattern in config.internal_leaks.as_ref().map_or(&[][..], |c| &c.patterns) {
        regex::Regex::new(&format!("(?i){}", pattern))
            .map_err(|e| QualityGateError::InvalidPattern {
                pattern: pattern.clone(),
                source: e,
            })?;
    }

    Ok(RuleSet {
        banned_phrases: config.banned_phrases.map_or_else(Vec::new, |c| c.items),
        leak_patterns: config.internal_leaks.map_or_else(Vec::new, |c| c.patterns),
        strip_thinking: config.thinking.map_or(true, |c| c.strip),
    })
}
```

**Tạo:** `src/rules/defaults.rs`

```rust
/// Base rules TOML — embedded at compile time
pub const BASE_TOML: &str = include_str!("../../rules/base.toml");
```

### Task 5: Tạo base.toml

**Tạo:** `rules/base.toml`

```toml
# Base rules — always applied, shipped with binary
# Project rules (.quality-gate.toml) merge ON TOP of these

[thinking]
strip = true

[internal_leaks]
patterns = [
  "Claude\\s*(Opus|Sonnet|Haiku)\\s*[\\d.]*",
  "Gemini\\s*(Flash|Pro)\\s*[\\d.]*",
  "GPT-[34][\\w.-]*",
  "OpenRouter",
  "OpenAI",
  "Anthropic",
  "text-embedding-3-small",
]
```

### Task 6: Tạo tests

**Tạo:** `tests/rules_test.rs`

```rust
use quality_gate::RuleSet;
use std::io::Write;

#[test]
fn test_base_rules_load() {
    let rules = RuleSet::base().expect("Base rules should load");
    assert!(rules.strip_thinking);
    assert!(!rules.leak_patterns.is_empty(), "Base should have leak patterns");
}

#[test]
fn test_project_rules_load() {
    let toml = r#"
[banned_phrases]
items = ["Tuyệt vời", "Rất tốt"]

[internal_leaks]
patterns = ["Phase\\s*\\d+"]
"#;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.toml");
    std::fs::write(&path, toml).unwrap();

    let rules = RuleSet::from_toml(&path).expect("Project rules should load");
    assert_eq!(rules.banned_phrases.len(), 2);
    assert_eq!(rules.leak_patterns.len(), 1);
}

#[test]
fn test_merge_rules() {
    let toml = r#"
[banned_phrases]
items = ["Tuyệt vời"]

[internal_leaks]
patterns = ["Sprint\\s*\\d+"]
"#;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.toml");
    std::fs::write(&path, toml).unwrap();

    let merged = RuleSet::merged(Some(&path)).expect("Merge should work");

    // Base patterns + project patterns
    assert!(merged.leak_patterns.len() > 1, "Should have base + project patterns");
    assert!(merged.banned_phrases.contains(&"Tuyệt vời".to_string()));
    assert!(merged.strip_thinking);
}

#[test]
fn test_invalid_regex_fails_fast() {
    let toml = r#"
[internal_leaks]
patterns = ["[invalid regex"]
"#;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.toml");
    std::fs::write(&path, toml).unwrap();

    let result = RuleSet::from_toml(&path);
    assert!(result.is_err(), "Invalid regex should fail");
}

#[test]
fn test_empty_project_rules() {
    let toml = "";
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.toml");
    std::fs::write(&path, toml).unwrap();

    let rules = RuleSet::from_toml(&path).expect("Empty TOML should work");
    assert!(rules.banned_phrases.is_empty());
    assert!(rules.leak_patterns.is_empty());
}

#[test]
fn test_base_only_when_no_project() {
    let merged = RuleSet::merged(None).expect("Base-only merge should work");
    assert!(merged.strip_thinking);
    assert!(!merged.leak_patterns.is_empty());
}
```

**Lưu ý:** Tests dùng `tempfile` crate để tạo temp files. Thêm vào `[dev-dependencies]`:
```toml
[dev-dependencies]
tempfile = "3"
```

Thợ tra context7 verify version mới nhất.

---

## Files cần tạo

| File | Thay đổi |
|------|---------|
| `Cargo.toml` | Task 1: project config + dependencies |
| `src/main.rs` | Task 2: CLI scaffold |
| `src/lib.rs` | Task 3: public API + error types |
| `src/rules/mod.rs` | Task 4: RuleSet struct + merge |
| `src/rules/loader.rs` | Task 4: TOML parsing |
| `src/rules/defaults.rs` | Task 4: base.toml embed |
| `rules/base.toml` | Task 5: base rules |
| `tests/rules_test.rs` | Task 6: tests |

---

## Luật chơi (Constraints)

1. Tra context7 MCP để verify crate versions TRƯỚC khi viết Cargo.toml — versions trong phiếu là ước lượng
2. `include_str!` path là relative tới file chứa macro call (`src/rules/defaults.rs` → `../../rules/base.toml`)
3. Library code (`lib.rs`, `rules/`) trả `Result<T>`, KHÔNG `unwrap()` / `panic!()`
4. Test phải compile + pass: `cargo test`
5. Clippy clean: `cargo clippy`
6. Code trong phiếu là **hướng dẫn approach**, KHÔNG phải copy-paste. Thợ PHẢI đọc hiểu, tự viết code theo Rust conventions + crate API thật (tra context7). Nếu API khác phiếu → theo API thật, ghi Discovery Report

---

## Nghiệm thu

### Automated
- [ ] `cargo build` — compiles clean
- [ ] `cargo test` — all tests pass
- [ ] `cargo clippy` — no warnings

### Manual Testing
- [ ] `cargo run -- filter` → in "Filter mode — not yet implemented"
- [ ] `cargo run -- check --input foo.txt` → in "Check mode — not yet implemented"
- [ ] `cargo run -- serve` → in "Serve mode — not yet implemented"
- [ ] `cargo run -- --help` → shows 3 subcommands

### Docs Gate
- [ ] `docs/CHANGELOG.md` — entry cho phiếu này
- [ ] `docs/ARCHITECTURE.md` — verify Section 1 (Module Map) + Section 5 (Dependencies) khớp code thật
