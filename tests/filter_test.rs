use quality_gate::{filter, check, RuleSet, ViolationType};

/// Helper: build a RuleSet with custom banned phrases and patterns.
fn rules_with(banned: &[&str], patterns: &[&str]) -> RuleSet {
    RuleSet {
        banned_phrases: banned.iter().map(|s| s.to_string()).collect(),
        leak_patterns: patterns.iter().map(|s| s.to_string()).collect(),
        strip_thinking: true,
    }
}

#[test]
fn test_thinking_strip() {
    let rules = rules_with(&[], &[]);
    let input = "Hello <thinking>internal reasoning</thinking> world";
    let result = filter(input, &rules);
    assert_eq!(result.filtered, "Hello  world");
    assert_eq!(result.violations.len(), 1);
    assert_eq!(result.violations[0].violation_type, ViolationType::ThinkingArtifact);
}

#[test]
fn test_multiline_thinking() {
    let rules = rules_with(&[], &[]);
    let input = "Before\n<thinking>\nline 1\nline 2\nline 3\n</thinking>\nAfter";
    let result = filter(input, &rules);
    assert!(!result.filtered.contains("<thinking>"));
    assert!(result.filtered.contains("Before"));
    assert!(result.filtered.contains("After"));
}

#[test]
fn test_internal_leak() {
    let rules = rules_with(&[], &["Claude\\s*(Opus|Sonnet|Haiku)\\s*[\\d.]*"]);
    let input = "Claude Opus 4.6 phân tích dữ liệu";
    let result = filter(input, &rules);
    assert_eq!(result.filtered.trim(), "phân tích dữ liệu");
    assert_eq!(result.violations.len(), 1);
    assert_eq!(result.violations[0].violation_type, ViolationType::InternalLeak);
}

#[test]
fn test_banned_phrase() {
    let rules = rules_with(&["Tuyệt vời"], &[]);
    let input = "Tuyệt vời! Kết quả tốt";
    let result = filter(input, &rules);
    assert_eq!(result.filtered, "! Kết quả tốt");
    assert_eq!(result.violations.len(), 1);
    assert_eq!(result.violations[0].violation_type, ViolationType::BannedPhrase);
}

#[test]
fn test_banned_case_insensitive() {
    let rules = rules_with(&["Tuyệt vời"], &[]);
    let input = "tuyệt vời là tốt";
    let result = filter(input, &rules);
    assert!(!result.filtered.to_lowercase().contains("tuyệt vời"));
    assert_eq!(result.violations.len(), 1);
}

#[test]
fn test_all_combined() {
    let rules = rules_with(
        &["Tuyệt vời"],
        &["Claude\\s*Opus\\s*[\\d.]*", "pipeline"],
    );
    let input = "<thinking>secret</thinking>\nClaude Opus 4.6 nói: Tuyệt vời! pipeline hoạt động.";
    let result = filter(input, &rules);
    assert!(!result.filtered.contains("<thinking>"));
    assert!(!result.filtered.contains("Claude Opus"));
    assert!(!result.filtered.contains("Tuyệt vời"));
    assert!(!result.filtered.contains("pipeline"));
    assert!(result.violations.len() >= 4);
}

#[test]
fn test_clean_text() {
    let rules = rules_with(&["banned phrase"], &["leak_pattern"]);
    let input = "This is perfectly clean text with no issues.";
    let result = filter(input, &rules);
    assert_eq!(result.filtered, input);
    assert!(result.violations.is_empty());
}

#[test]
fn test_whitespace_collapse() {
    let rules = rules_with(&[], &[]);
    let input = "Line 1\n<thinking>removed</thinking>\n\n\n\nLine 2";
    let result = filter(input, &rules);
    // After stripping thinking block, there would be excess newlines → collapsed
    assert!(!result.filtered.contains("\n\n\n"));
}

#[test]
fn test_vietnamese_diacritics() {
    let rules = rules_with(&["Dựa trên thông tin"], &[]);
    let input = "Dựa trên thông tin từ báo cáo, kết quả cho thấy...";
    let result = filter(input, &rules);
    assert!(!result.filtered.contains("Dựa trên thông tin"));
    assert!(result.filtered.contains("từ báo cáo"));
}

#[test]
fn test_empty_input() {
    let rules = rules_with(&["anything"], &["anything"]);
    let result = filter("", &rules);
    assert_eq!(result.filtered, "");
    assert!(result.violations.is_empty());
}

#[test]
fn test_check_returns_violations_only() {
    let rules = rules_with(&["bad phrase"], &[]);
    let input = "This has a bad phrase in it";
    let violations = check(input, &rules);
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].violation_type, ViolationType::BannedPhrase);
}

#[test]
fn test_reflection_strip() {
    let rules = rules_with(&[], &[]);
    let input = "Before <reflection>thinking about it</reflection> after";
    let result = filter(input, &rules);
    assert!(!result.filtered.contains("<reflection>"));
    assert!(result.filtered.contains("Before"));
    assert!(result.filtered.contains("after"));
}
