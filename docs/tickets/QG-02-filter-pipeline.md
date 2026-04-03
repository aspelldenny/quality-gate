# PHIẾU QG-02: Filter Pipeline

> **Loại:** Feature
> **Ưu tiên:** P0
> **Ảnh hưởng:** `src/lib.rs`, `src/filters/` (4 files mới)
> **Dependency:** QG-01 phải xong trước

---

## Context

### Vấn đề hiện tại
Rules engine đã có (QG-01). Cần implement filter pipeline — nhận text + rules, trả filtered text + violations.

### Giải pháp
3 filters theo thứ tự: Thinking → Patterns → Banned phrases. Cuối cùng collapse whitespace.

### Scope
- TẠO: `src/filters/` (mod.rs, thinking.rs, patterns.rs, banned.rs)
- SỬA: `src/lib.rs` (thêm `pub mod filters`, thêm `filter()` + `check()` functions, thêm `FilterResult` + `Violation` structs)
- KHÔNG sửa: `src/rules/`, `src/main.rs`

---

## Verification Anchors

| # | Assumption | Verify bằng cách nào | Kết quả |
|---|-----------|---------------------|---------|
| 1 | `RuleSet` struct có `banned_phrases`, `leak_patterns`, `strip_thinking` | QG-01 đã define | ✅ Theo ARCHITECTURE.md Section 2 |
| 2 | regex crate support `(?i)` inline flag | regex crate docs | ✅ Standard feature |
| 3 | regex crate support `(?s)` dot-matches-newline | regex crate docs | ✅ Standard feature |

---

## Nhiệm vụ

### Task 1: Filter trait + pipeline struct

**Tạo:** `src/filters/mod.rs`

Định nghĩa:
- `Violation` struct: `{ violation_type: ViolationType, found: String, line: usize }`
- `ViolationType` enum: `BannedPhrase`, `InternalLeak`, `ThinkingArtifact`
- `FilterResult` struct: `{ filtered: String, violations: Vec<Violation> }`
- `FilterPipeline` struct: chứa ordered list of filter functions
- `FilterPipeline::from_rules(rules: &RuleSet) -> Self` — build pipeline
- `FilterPipeline::run(&self, text: &str) -> FilterResult` — execute chain

**Approach:** Không cần trait object phức tạp. Mỗi filter là 1 function `fn(text: &str, rules: &RuleSet) -> (String, Vec<Violation>)`. Pipeline gọi tuần tự, pass output của filter trước làm input filter sau. Aggregate violations.

**Cuối pipeline:** Collapse whitespace — regex `\n{3,}` → `\n\n`.

### Task 2: Thinking filter

**Tạo:** `src/filters/thinking.rs`

Function: `pub fn strip_thinking(text: &str) -> (String, Vec<Violation>)`

- Regex: `(?s)<thinking>.*?</thinking>` — dot matches newline, non-greedy
- Regex: `(?s)<reflection>.*?</reflection>` — same pattern
- Mỗi match tạo 1 Violation (type ThinkingArtifact, found = first 50 chars of match, line = line number of match start)
- Return: text sau khi strip + violations

**Lưu ý:** Line number tính bằng `text[..match_start].matches('\n').count() + 1`

### Task 3: Pattern filter (internal leaks)

**Tạo:** `src/filters/patterns.rs`

Function: `pub fn strip_patterns(text: &str, patterns: &[String]) -> (String, Vec<Violation>)`

- Pre-compile patterns: mỗi pattern string → `Regex::new(&format!("(?i){}", pattern))`
- Patterns đã được validate ở rules loader (QG-01). Nhưng vẫn handle error gracefully — skip invalid pattern, log warning to stderr
- Mỗi match tạo 1 Violation (type InternalLeak, found = matched text, line = line number)
- Apply tất cả patterns, strip matches

**Lưu ý:** Nếu pattern match giữa câu → strip match, có thể để lại khoảng trắng thừa. Whitespace collapse ở cuối pipeline sẽ dọn.

### Task 4: Banned phrase filter

**Tạo:** `src/filters/banned.rs`

Function: `pub fn strip_banned(text: &str, phrases: &[String]) -> (String, Vec<Violation>)`

- Case-insensitive: convert cả text lẫn phrase sang lowercase để tìm vị trí, nhưng strip từ text gốc (giữ case xung quanh)
- Tìm ALL occurrences, không chỉ first
- Mỗi occurrence tạo 1 Violation

**Algorithm:**
```
for each phrase:
  lowercase_phrase = phrase.to_lowercase()
  text_lower = current_text.to_lowercase()
  while text_lower contains lowercase_phrase:
    find position → record violation → remove from text
    recalculate text_lower
```

**Lưu ý:** Phải recalculate positions sau mỗi lần strip vì text thay đổi.

### Task 5: Thêm public API vào lib.rs

**Sửa:** `src/lib.rs`

Thêm:
```rust
pub mod filters;

pub use filters::{FilterResult, Violation, ViolationType};

/// Filter text: strip violations, return cleaned text + violation list
pub fn filter(text: &str, rules: &RuleSet) -> FilterResult {
    let pipeline = filters::FilterPipeline::from_rules(rules);
    pipeline.run(text)
}

/// Check text for violations without modifying. Return violation list.
pub fn check(text: &str, rules: &RuleSet) -> Vec<Violation> {
    filter(text, rules).violations
}
```

### Task 6: Integration tests

**Tạo:** `tests/filter_test.rs`

Test cases — mỗi case test 1 scenario:

1. **Thinking strip:** Input có `<thinking>internal reasoning</thinking>` → output không có
2. **Multi-line thinking:** Input có thinking block span 5 dòng → stripped
3. **Internal leak:** Input có "Claude Opus 4.6 phân tích" → "phân tích"
4. **Banned phrase:** Input có "Tuyệt vời! Kết quả tốt" → "! Kết quả tốt"
5. **Case insensitive:** Input có "tuyệt vời" (lowercase) → stripped
6. **All combined:** Input có thinking + leak + banned → all stripped
7. **Clean text:** Input không có violations → output = input, violations empty
8. **Whitespace collapse:** Input sau strip có 4 newlines liên tiếp → collapsed to 2
9. **Vietnamese diacritics:** Input có "Dựa trên thông tin" → stripped (dấu tiếng Việt)
10. **Empty input:** Empty string → empty string, no violations

---

## Files cần tạo/sửa

| File | Thay đổi |
|------|---------|
| `src/filters/mod.rs` | TẠO: FilterPipeline, FilterResult, Violation, ViolationType |
| `src/filters/thinking.rs` | TẠO: strip_thinking() |
| `src/filters/patterns.rs` | TẠO: strip_patterns() |
| `src/filters/banned.rs` | TẠO: strip_banned() |
| `src/lib.rs` | SỬA: thêm pub mod filters, filter(), check() |
| `tests/filter_test.rs` | TẠO: 10 test cases |

## Files KHÔNG sửa (verify only)

| File | Verify gì |
|------|----------|
| `src/rules/mod.rs` | RuleSet struct fields đúng như phiếu assume |

---

## Luật chơi (Constraints)

1. Filter functions là **synchronous** — không cần async
2. Regex compile trong mỗi filter call (không cache) — OK vì N < 30, call frequency thấp. Cache nếu muốn nhưng KHÔNG bắt buộc
3. Line number trong Violation bắt đầu từ 1 (không phải 0)
4. `filter()` LUÔN trả kết quả (không fail) — invalid patterns skip with warning
5. Code trong phiếu là hướng dẫn approach — thợ tự viết, tra context7 nếu cần

---

## Nghiệm thu

### Automated
- [ ] `cargo test` — all pass (cả rules_test + filter_test)
- [ ] `cargo clippy` — no warnings

### Manual Testing
- [ ] Viết 1 file text có thinking + leak + banned → `cargo test` pass cho combined case
- [ ] Verify Vietnamese diacritics handled correctly

### Docs Gate
- [ ] `docs/CHANGELOG.md` — entry cho phiếu này
- [ ] `docs/ARCHITECTURE.md` — Section 2 (filter API), Section 7 (filter implementation details) cập nhật
