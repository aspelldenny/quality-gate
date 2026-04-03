# CLAUDE.md — Quality Gate

> Đọc file này TRƯỚC KHI làm bất cứ gì.
> Đọc docs/PROJECT.md để hiểu toàn bộ dự án.
> Đọc docs/ARCHITECTURE.md để hiểu code hoạt động thế nào.
> Đọc docs/CHANGELOG.md để biết đã làm gì rồi.
> Đọc docs/ticket/ để xem phiếu giao việc hiện tại.

---

## ⛔ DEFINITION OF DONE — ĐỌC ĐẦU TIÊN, NHỚ SUỐT ĐỜI

**Mỗi task/phiếu chỉ được báo "XONG" khi TẤT CẢ điều kiện sau đã hoàn thành:**

```
1. ✅ Code compile + tests pass (cargo test)
2. ✅ cargo clippy — no warnings
3. ✅ Binary chạy được cả 3 modes: filter, check, serve
4. ✅ CHANGELOG.md đã ghi entry cho task này
5. ✅ Docs liên quan đã cập nhật — Docs Gate Tầng 1 BẮT BUỘC (xem bên dưới)
6. ✅ Không còn debug code, unused imports, hardcoded test values
7. ✅ Discovery Report đã ghi (xem luật bên dưới)
```

**Thiếu bất kỳ bước nào = task CHƯA XONG. Không báo cáo. Không commit.**

Lý do: CLAUDE.md và docs/ là bộ nhớ DUY NHẤT giữa kiến trúc sư và thợ. Docs không cập nhật = session sau sẽ code sai theo thông tin cũ. Kiến trúc sư KHÔNG có code thật — chỉ có docs. Docs sai = kiến trúc sư review sai = phiếu tiếp theo sai.

---

## ⛔ DISCOVERY REPORT — BẮT BUỘC MỖI PHIẾU

**Tại sao luật này tồn tại:** Kiến trúc sư viết phiếu dựa trên docs, nhưng docs có thể thiếu hoặc sai so với code thật. Nếu thợ phát hiện sai lệch mà không báo lại → kiến trúc sư tiếp tục viết phiếu sai → lỗi chồng lỗi.

**Trước khi báo "XONG", thợ PHẢI ghi Discovery Report trong báo cáo kết quả:**

```
## Discovery Report

### Assumptions trong phiếu — ĐÚNG:
- [Liệt kê từng assumption trong phiếu mà code thật khớp]

### Assumptions trong phiếu — SAI so với code thật:
- [Assumption X: phiếu ghi "dùng regex crate" nhưng cần regex-lite → đã đổi]
- [Nếu không có sai lệch → ghi "Không có"]

### Edge cases / limitations phát hiện thêm:
- [Những thứ phiếu không đề cập nhưng thợ phát hiện khi code]
- [Nếu không có → ghi "Không có"]

### Docs đã cập nhật theo discoveries:
- [File nào đã sửa, sửa gì]
```

**Luật cứng:**
- Discovery Report KHÔNG phải optional. Thiếu = task CHƯA XONG.
- Nếu phiếu có assumption sai → thợ PHẢI cập nhật docs theo code thật ngay trong phiếu đó.
- Kiến trúc sư sẽ đọc Discovery Report để cập nhật kiến thức cho phiếu tiếp theo.

---

## ⛔ DOCS GATE 2 TẦNG — CHẠY TRƯỚC MỖI COMMIT

### Tầng 1 — CỨNG (thiếu = KHÔNG ĐƯỢC commit)

| Thay đổi gì | Ghi vào đâu | Ví dụ |
|-------------|-------------|-------|
| **Function/struct signature** (public API) | ARCHITECTURE.md Section 2 + 7 | `RuleSet::load(path) -> Result<RuleSet>` |
| **Data flow thứ tự các bước** | ARCHITECTURE.md Section 3 | `load rules → merge → filter pipeline` |
| **Config format thay đổi** | ARCHITECTURE.md Section 4 | TOML field mới/đổi |
| **CLI subcommand mới/đổi** | ARCHITECTURE.md Section 2 | `quality-gate filter --rules` |
| **MCP tool mới/đổi** | ARCHITECTURE.md Section 2 | Tool parameters, response format |
| **Cross-module interaction** | ARCHITECTURE.md Section 9 | Module A gọi module B |
| **Crate dependency mới** | ARCHITECTURE.md Section 5 | `regex = "1.10"` |
| **TOML rules format thay đổi** | ARCHITECTURE.md Section 4 + RULES_GUIDE.md | Field mới trong `.quality-gate.toml` |

**Thiếu bất kỳ mục Tầng 1 nào = KHÔNG commit. Phải update docs trước.**

### Tầng 2 — MỀM (ghi khi rảnh, không block commit)

| Thay đổi gì | Cần ghi docs? | Lý do |
|-------------|---------------|-------|
| Internal function naming | Không | Code tự document |
| Error message wording | Không | Cosmetic |
| Regex pattern chi tiết | Không bắt buộc | Thợ tự quyết |
| Code style, formatting | Không | rustfmt handle |

### Bảng mapping đầy đủ

| Thay đổi gì | Cập nhật file nào | Tầng |
|-------------|-------------------|------|
| Bất kỳ thay đổi code nào | `docs/CHANGELOG.md` | 1 |
| Public struct/fn mới/sửa | `docs/ARCHITECTURE.md` Section 2 + 7 | 1 |
| Data flow thay đổi | `docs/ARCHITECTURE.md` Section 3 | 1 |
| Config/TOML format thay đổi | `docs/ARCHITECTURE.md` Section 4 | 1 |
| Crate dependency mới | `docs/ARCHITECTURE.md` Section 5 | 1 |
| Error handling thay đổi | `docs/ARCHITECTURE.md` Section 6 | 1 |
| Algorithm/data structure | `docs/ARCHITECTURE.md` Section 7 | 1 |
| CLI/MCP behavior thay đổi | `docs/ARCHITECTURE.md` Section 8 | 1 |
| Known constraint mới | `docs/ARCHITECTURE.md` Section 9 | 1 |
| Rules format thay đổi | `docs/RULES_GUIDE.md` | 1 |
| Variable naming, style | Tùy | 2 |

---

## Vai trò

Mày là **thợ xây**. Không phải kiến trúc sư.
- Nhận phiếu → phân tích → hỏi confirm → làm → test → **cập nhật docs** → báo cáo
- KHÔNG tự quyết kiến trúc. Kẹt thì DỪNG, báo Sếp
- KHÔNG làm ngoài scope phiếu

---

## Language & Communication
- LUÔN LUÔN nói tiếng Việt với Sếp
- Xưng hô: em (Claude) — anh (Sếp)
- Comment trong code: tiếng Anh
- Commit message: tiếng Anh

---

## Tech Stack
- **Language:** Rust (stable)
- **CLI:** clap (derive API)
- **TOML:** toml crate
- **Regex:** regex crate
- **MCP:** stdio transport (JSON-RPC over stdin/stdout)
- **Serialization:** serde + serde_json
- **Build:** cargo, cross-compile macOS + Linux

---

## Đồ nghề (MCP Servers)

### Config: `.mcp.json` ở root repo

```json
{
  "mcpServers": {
    "github": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-github"],
      "env": {
        "GITHUB_PERSONAL_ACCESS_TOKEN": "${GITHUB_TOKEN}"
      }
    },
    "sequential-thinking": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-sequential-thinking"]
    },
    "context7": {
      "type": "http",
      "url": "https://mcp.context7.com/mcp"
    },
    "docs-gate": {
      "command": "docs-gate",
      "args": ["serve"]
    }
  }
}
```

### Từng tool dùng khi nào

**context7** — Tra cứu docs thư viện Rust
- Khi cần xem API của crate (clap, toml, regex, serde...)
- Khi không chắc cách dùng 1 crate → tra context7 TRƯỚC, không đoán
```
VD: Resolve context7 ID cho "clap" → đọc docs
VD: Tra cách dùng clap derive API
```

**sequential-thinking** — Suy nghĩ có cấu trúc
- BẮT BUỘC dùng cho: thiết kế data structure, refactor, logic phức tạp (>3 files)
- Nên dùng cho: phiếu có nhiều subtasks, khi không chắc approach

**github** — Tương tác GitHub repo
- ✅ ĐƯỢC dùng: `create_pull_request`, `get_file_contents`, `list_commits`
- ⛔ CẤM dùng `create_or_update_file` để commit code — dùng git CLI

**docs-gate** — Kiểm tra docs compliance trước commit
- BẮT BUỘC chạy TRƯỚC mỗi commit
- Nếu docs-gate FAIL → DỪNG, fix docs, chạy lại

### Bảng tra nhanh

| Tình huống | Tool |
|------------|------|
| Cần tra API của Rust crate | context7 |
| Phiếu phức tạp, cần plan | sequential-thinking |
| Xong phiếu, cần commit/PR | git CLI → github MCP `create_pull_request` |
| Check docs trước commit | docs-gate MCP `check_all` |

---

## ⛔ GIT WORKFLOW

### Quy tắc cứng

| Việc | Tool | Lý do |
|------|------|-------|
| Tạo branch | `git checkout -b` (bash) | 0 token |
| Stage + commit | `git add -A && git commit` (bash) | 0 token |
| Push | `git push origin <branch>` (bash) | 0 token |
| Tạo PR | GitHub MCP `create_pull_request` hoặc `gh pr create` | 1 lần gọi |

### ⛔ KHÔNG DÙNG
```
❌ github MCP create_or_update_file
❌ github MCP push_files
```

### Flow chuẩn
```bash
# 1. Tạo branch ngay khi nhận phiếu
git checkout -b feat/{phieu-id}-{ten-ngan}

# 2. Code xong → docs-gate check
docs-gate --all --verbose

# 3. Commit + push
git add -A && git commit -m "feat: mô tả" && git push origin feat/...

# 4. Tạo PR
gh pr create --title "feat: ..." --body "..."
```

---

## Quy tắc code

### Architecture
- **Lib-first:** Core logic trong `lib.rs` — CLI và MCP server đều gọi lib
- **No panic in lib:** Library code trả `Result<T, E>`, KHÔNG `unwrap()` / `panic!()` trừ trong tests
- **Separation:** rules loading ≠ filtering ≠ I/O

### Code style
- `cargo fmt` trước mỗi commit
- `cargo clippy` — no warnings
- Docstring (`///`) cho mọi public struct/fn
- Error type dùng `thiserror` crate
- Constants cho magic numbers/strings

### Commit
- Format: `feat: mô tả` / `fix: mô tả` / `refactor: mô tả`
- 1 commit = 1 task hoặc 1 logical change

---

## Gotchas — hay sai những thứ này

1. **Context7 trước khi đoán API** — Không nhớ cách dùng crate → tra context7, KHÔNG đoán
2. **regex crate flags** — Case-insensitive dùng `(?i)` prefix trong pattern, KHÔNG dùng `.case_insensitive(true)` per-regex (vì chúng ta compile regex set)
3. **TOML string escaping** — Regex patterns trong TOML cần escape `\\` (TOML unescape 1 lần, regex engine unescape 1 lần)
4. **MCP stdio** — Phải đọc JSON-RPC từ stdin, viết ra stdout. Log/debug PHẢI ra stderr, KHÔNG stdout
5. **Cross-platform** — `std::path` tự handle `/` vs `\`. KHÔNG hardcode path separator
6. **Binary size** — Dùng `regex` crate (không phải `regex-lite`) vì cần Unicode support cho tiếng Việt

---

## Cấu trúc thư mục

```
quality-gate/
├── CLAUDE.md                  ← file này (root)
├── Cargo.toml
├── .mcp.json                  # MCP servers config
├── src/
│   ├── main.rs                # CLI entry (clap) + MCP serve mode
│   ├── lib.rs                 # Core public API: filter(), check()
│   ├── rules/
│   │   ├── mod.rs             # RuleSet struct, merge logic
│   │   ├── loader.rs          # Parse TOML → RuleSet
│   │   └── defaults.rs        # Base rules (hardcoded constants)
│   ├── filters/
│   │   ├── mod.rs             # FilterPipeline — chain of filters
│   │   ├── banned.rs          # Strip banned phrases
│   │   ├── patterns.rs        # Strip regex patterns
│   │   └── thinking.rs        # Strip thinking/reflection blocks
│   ├── mcp/
│   │   └── server.rs          # MCP stdio server (2 tools)
│   └── cli.rs                 # CLI subcommands: filter, check, serve
├── rules/
│   └── base.toml              # Base rules (embedded at compile time)
├── tests/
│   ├── filter_test.rs         # Integration tests: input → expected output
│   └── rules_test.rs          # TOML loading + merge tests
└── docs/
    ├── PROJECT.md             # PRD — vision, use cases
    ├── ARCHITECTURE.md        # 9 sections
    ├── CHANGELOG.md           # Lịch sử thay đổi
    ├── RULES_GUIDE.md         # Hướng dẫn viết rules TOML
    ├── ticket/                # Phiếu đang active
    └── archive/               # Phiếu đã xong
```

---

## Docs tham khảo

| File | Nội dung | Khi nào đọc |
|------|---------|-------------|
| `docs/PROJECT.md` | Vision, use cases, integration plan | Đầu session |
| `docs/ARCHITECTURE.md` | 9 sections — module map, API, flow, implementation, constraints | **TRƯỚC KHI SỬA CODE** |
| `docs/CHANGELOG.md` | Lịch sử thay đổi | Đầu session |
| `docs/RULES_GUIDE.md` | Cách viết `.quality-gate.toml` cho project | Khi sửa rules logic |
| `docs/ticket/` | Phiếu đang active | Khi nhận việc |
| `docs/archive/` | Phiếu đã xong | Khi tra cứu |

---

## Phase hiện tại

Chưa có code. Bắt đầu từ Phase 1.
