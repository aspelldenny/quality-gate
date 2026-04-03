# PROJECT.md — Quality Gate

> Filter AI output trước khi gửi user.
> Strip banned phrases, internal leaks, thinking artifacts.
> Configurable rules per project.

---

## 1. Vision

**Một câu:** Rust CLI + MCP server lọc output AI trước khi gửi user — strip clichés, internal leaks, thinking artifacts — configurable per project qua TOML.

**Tại sao cần:**
- AI hay output filler ("Tuyệt vời!", "Dựa trên thông tin...")
- AI leak internal info (model names, pipeline names, module names)
- AI để lại thinking artifacts (`<thinking>...</thinking>`)
- Mỗi project có rules riêng — cần config per project
- Đang dùng thủ công (Jarvis: Python `quality_gate.py`, 26 banned + 15 patterns) — cần chuẩn hóa thành tool chung

**Tại sao Rust:**
- Dự án thứ 2 học Rust (sau docs-gate)
- Học thêm: regex engine, streaming I/O, TOML config, string processing
- Performance không phải lý do chính — learning mới là mục tiêu

---

## 2. Use Cases

### Dùng ở đâu

| Dự án | Hiện trạng | Khi có quality-gate |
|-------|-----------|---------------------|
| **Jarvis** | `quality_gate.py` (26 banned + 15 patterns) | Giai đoạn 1: giữ Python. Giai đoạn 2: migrate sang MCP call |
| **Tarot** | Chưa có filter. Client strip `[READY_FOR_SPREAD]` bằng regex | Server-side filter trước khi lưu DB |
| **Media Rating** | Chưa có AI features | Sẵn sàng khi thêm AI |

### 3 modes hoạt động

**CLI pipe filter — cho scripts, CI:**
```bash
echo "Tuyệt vời! Dựa trên pipeline COMPLEX..." | quality-gate filter
# → Output đã strip clean

echo "..." | quality-gate filter --rules ./quality-gate.toml
# → Filter với project-specific rules
```

**CLI check — cho CI lint, pre-commit:**
```bash
quality-gate check --input response.txt
# Exit 0 = clean
# Exit 1 = violations found → list ra stderr

quality-gate check --input response.txt --rules ./quality-gate.toml
```

**MCP server — cho Claude Code, bot integration:**
```bash
quality-gate serve
# stdio MCP server — 2 tools: filter_text, check_text
```

---

## 3. Tech Stack

| Layer | Công nghệ | Lý do |
|-------|-----------|-------|
| Language | Rust (stable) | Learning + performance |
| CLI | clap (derive) | Giống docs-gate, pattern quen |
| Config | toml crate | Standard cho Rust tools |
| Regex | regex crate | Unicode support (tiếng Việt) |
| MCP | stdio JSON-RPC | Giống docs-gate, Claude Code native |
| Serialization | serde + serde_json | Standard Rust |
| Error | thiserror | Ergonomic error types |

---

## 4. Rules System

### 2 tầng rules

**Base rules (compile-time, luôn apply):**
- Strip thinking artifacts (`<thinking>`, `<reflection>`)
- Strip model names (Claude, Gemini, GPT, OpenRouter, Anthropic, OpenAI)
- Ship cùng binary — user không cần config gì vẫn có protection cơ bản

**Project rules (`.quality-gate.toml` ở root repo mỗi project):**
- Banned phrases riêng (Jarvis: "Chúc Sếp", Tarot: thuật ngữ chiêm tinh)
- Internal leak patterns riêng (Jarvis: "pipeline", Tarot: "READY_FOR_SPREAD")
- MERGE với base — không thay thế

### Merge logic

Base rules LUÔN apply. Project rules THÊM vào (union).
- `banned_phrases`: base.items ∪ project.items
- `internal_leaks.patterns`: base.patterns ∪ project.patterns
- `thinking.strip`: base mặc định true, project có thể override false (edge case, V1 chưa cần)

---

## 5. Integration Plan

### Giai đoạn 1 — Build + Test (Sprint 1)
- Rust binary hoạt động 3 modes
- Base rules + TOML loading + merge
- Test với sample output từ Jarvis + Tarot
- Cross-compile macOS + Linux

### Giai đoạn 2 — Tarot Integration
- Thêm `.quality-gate.toml` vào Tarot repo
- Phiếu integrate vào `openrouter.ts` (filter response trước khi lưu DB)
- MCP server config trong Tarot `.mcp.json`

### Giai đoạn 3 — Jarvis Migration
- Phiếu migrate `brain/engine.py` → gọi MCP thay `quality_gate.py`
- Verify output khớp với Python version
- Xóa `quality_gate.py`

---

## 6. Trạng thái

| Phase | Status | Ghi chú |
|-------|--------|---------|
| Phase 1 — Build | 📋 Planned | CLI + MCP + rules + tests |
| Phase 2 — Tarot Integration | 📋 Planned | `.quality-gate.toml` + phiếu integrate |
| Phase 3 — Jarvis Migration | 📋 Planned | Sau 2-4 tuần stable |

---

## 7. Docs

| File | Nội dung | Khi nào đọc |
|------|---------|-------------|
| `CLAUDE.md` | Instructions cho thợ (root) | Luôn đọc đầu tiên |
| `docs/PROJECT.md` | File này — PRD | Hiểu context dự án |
| `docs/ARCHITECTURE.md` | 9 sections — module map, API, flow, constraints | **Trước khi sửa code** |
| `docs/CHANGELOG.md` | Lịch sử thay đổi | Đầu session |
| `docs/RULES_GUIDE.md` | Cách viết rules TOML | Khi sửa rules logic |
| `docs/ticket/` | Phiếu đang active | Khi nhận việc |
| `docs/archive/` | Phiếu đã xong | Khi tra cứu |
