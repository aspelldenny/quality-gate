# RULES_GUIDE.md — Quality Gate

> Hướng dẫn viết file `.quality-gate.toml` cho từng project.
> Đặt file này ở root repo của project cần filter.

---

## 1. Cấu trúc file

```toml
# .quality-gate.toml

[banned_phrases]
items = [
  "Tuyệt vời",
  "Rất tốt",
]

[internal_leaks]
patterns = [
  "Phase\\s*\\d+",
  "Sprint\\s*\\d+",
]

[thinking]
strip = true   # optional — default true từ base rules
```

**3 sections, tất cả optional.** Không có section nào → chỉ base rules apply.

---

## 2. Base Rules (luôn apply, không cần config)

Mọi project đều tự động được filter:

**Thinking artifacts:**
- `<thinking>...</thinking>` — stripped
- `<reflection>...</reflection>` — stripped

**Model/vendor names:**
- Claude Opus, Claude Sonnet, Claude Haiku
- Gemini Flash, Gemini Pro
- GPT-3, GPT-4
- OpenRouter, OpenAI, Anthropic
- text-embedding-3-small

**Không cần ghi lại trong `.quality-gate.toml`** — base rules tự động merge.

---

## 3. Banned Phrases

### Cú pháp
```toml
[banned_phrases]
items = [
  "Tuyệt vời",
  "Rất tốt",
  "Chúc Sếp",
]
```

### Cách match
- **Case-insensitive:** "tuyệt vời" match "TUYỆT VỜI", "Tuyệt Vời"
- **Substring:** Match ở bất kỳ đâu trong text — giữa câu, đầu câu, cuối câu
- **Action:** Strip (xóa) phrase khỏi text

### Viết phrase đúng
- Viết đúng dấu tiếng Việt: `"Tuyệt vời"` không phải `"Tuyet voi"`
- Phrase ngắn, cụ thể: `"Tuyệt vời"` tốt hơn `"Tuyệt"`
- Không dùng regex — chỉ exact text

### Ví dụ theo project

**Jarvis:**
```toml
[banned_phrases]
items = [
  "Tuyệt vời",
  "Rất tốt",
  "Chúc Sếp",
  "tốt lành",
  "Đó là một câu hỏi hay",
  "Tôi hiểu cảm giác",
  "Dựa trên thông tin",
  "Theo dữ liệu",
  "Tôi đề xuất",
  "tuỳ Sếp quyết định",
  "Hãy cố gắng",
  "Tôi rất vui",
  "Cảm ơn Sếp đã chia sẻ",
  "Đừng lo lắng",
  "Mọi thứ sẽ ổn",
  "Tôi ở đây để giúp",
  "Không có gì phải lo",
  "Sếp giỏi lắm",
  "Tôi tin Sếp",
  "Cố lên",
  "Chúc Sếp ngủ ngon",
  "Chúc Sếp ngày mới",
  "Hãy nhớ rằng",
  "Điều quan trọng là",
  "Tôi nghĩ rằng",
  "Theo tôi",
]
```

**Tarot:**
```toml
[banned_phrases]
items = [
  "Tuyệt vời",
  "Dựa trên thông tin",
  "Theo dữ liệu",
  "Hãy cố gắng",
  "Đừng lo lắng",
  "Mọi thứ sẽ ổn",
]
```

---

## 4. Internal Leak Patterns

### Cú pháp
```toml
[internal_leaks]
patterns = [
  "Phase\\s*\\d+",
  "Sprint\\s*\\d+",
]
```

### Cách match
- **Regex:** Mỗi pattern là 1 regex
- **Case-insensitive:** Tự động thêm `(?i)`
- **Action:** Strip match khỏi text

### ⚠️ TOML escaping — ĐỌC KỸ

TOML basic string (`"..."`) xử lý escape sequences. Regex cần backslash. Vì vậy:

| Regex muốn | TOML phải viết | Giải thích |
|-----------|---------------|------------|
| `\s` | `\\s` | TOML unescape `\\` → `\`, regex nhận `\s` |
| `\d+` | `\\d+` | TOML unescape `\\` → `\`, regex nhận `\d+` |
| `Phase\s*\d+` | `"Phase\\s*\\d+"` | 2 backslash trong TOML |

**Mẹo:** Nếu regex không có backslash → viết bình thường:
```toml
patterns = [
  "pipeline",           # Không cần escape
  "QUICK_ACTION",       # Không cần escape
  "Phase\\s*\\d+",      # Có \s và \d → escape
]
```

### Ví dụ theo project

**Jarvis:**
```toml
[internal_leaks]
patterns = [
  "Phase\\s*\\d+",
  "Sprint\\s*\\d+",
  "tier\\s*\\d+",
  "pipeline",
  "function\\s*calling",
  "tool_executor",
  "QUICK_ACTION|QUERY|CONVERSATION|COMPLEX|DANGEROUS",
  "classifier",
  "brain/",
  "process_message",
  "quality_gate",
]
```

**Tarot:**
```toml
[internal_leaks]
patterns = [
  "READY_FOR_SPREAD",
  "PROBE_CARD",
  "SYNASTRY_DATA",
  "buildReadingPrompt",
  "buildDeepReadingPrompt",
  "buildConversationPrompt",
  "spreads\\.json",
  "prompts\\.ts",
  "openrouter",
]
```

---

## 5. Thinking Section

### Cú pháp
```toml
[thinking]
strip = true   # default — strip <thinking> và <reflection> blocks
```

Thường không cần ghi — base rules đã mặc định `strip = true`.

Chỉ ghi khi muốn tắt (edge case, VD: debug mode):
```toml
[thinking]
strip = false
```

---

## 6. File location

File `.quality-gate.toml` đặt ở **root repo** của project:

```
jarvis/
├── .quality-gate.toml    ← đây
├── CLAUDE.md
├── main.py
└── ...

tarot/
├── .quality-gate.toml    ← đây
├── CLAUDE.md
├── src/
└── ...
```

CLI tự tìm file nếu không truyền `--rules`:
1. Tìm `.quality-gate.toml` ở current directory
2. Nếu không có → chỉ dùng base rules

MCP mode: client truyền `rules_path` trong params. Nếu không truyền → chỉ base rules.

---

## 7. Testing rules

Sau khi viết xong `.quality-gate.toml`, test nhanh:

```bash
# Test filter
echo "Tuyệt vời! Dựa trên pipeline COMPLEX, Claude Opus phân tích..." | quality-gate filter --rules .quality-gate.toml
# Expected: "! Dựa trên , phân tích..." (stripped phrases + model names)

# Test check
echo "Response có chứa Sprint 2A info" > /tmp/test.txt
quality-gate check --input /tmp/test.txt --rules .quality-gate.toml
# Expected: exit 1, violations listed
```
