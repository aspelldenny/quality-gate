# CHANGELOG.md — Quality Gate

> Lịch sử thay đổi. Cập nhật sau mỗi phiếu.

---

## [Phase 1]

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
