use quality_gate::RuleSet;

#[test]
fn test_base_rules_load() {
    let rules = RuleSet::base().expect("Base rules should load");
    assert!(rules.strip_thinking);
    assert!(!rules.leak_patterns.is_empty(), "Base should have leak patterns");
    // Base has no banned phrases — those come from project rules
    assert!(rules.banned_phrases.is_empty());
}

#[test]
fn test_project_rules_load() {
    let toml_content = r#"
[banned_phrases]
items = ["Tuyệt vời", "Rất tốt"]

[internal_leaks]
patterns = ["Phase\\s*\\d+"]
"#;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.toml");
    std::fs::write(&path, toml_content).unwrap();

    let rules = RuleSet::from_toml(&path).expect("Project rules should load");
    assert_eq!(rules.banned_phrases.len(), 2);
    assert_eq!(rules.leak_patterns.len(), 1);
    assert!(rules.strip_thinking, "Default should be true when not specified");
}

#[test]
fn test_merge_rules() {
    let toml_content = r#"
[banned_phrases]
items = ["Tuyệt vời"]

[internal_leaks]
patterns = ["Sprint\\s*\\d+"]
"#;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.toml");
    std::fs::write(&path, toml_content).unwrap();

    let merged = RuleSet::merged(Some(&path)).expect("Merge should work");

    // Base patterns + 1 project pattern
    assert!(
        merged.leak_patterns.len() > 1,
        "Should have base + project patterns, got {}",
        merged.leak_patterns.len()
    );
    assert!(merged.banned_phrases.contains(&"Tuyệt vời".to_string()));
    assert!(merged.strip_thinking);
}

#[test]
fn test_merge_deduplicates() {
    // Project has a pattern that already exists in base
    let toml_content = r#"
[internal_leaks]
patterns = ["OpenRouter"]
"#;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.toml");
    std::fs::write(&path, toml_content).unwrap();

    let base = RuleSet::base().unwrap();
    let base_count = base.leak_patterns.len();

    let merged = RuleSet::merged(Some(&path)).unwrap();
    assert_eq!(
        merged.leak_patterns.len(),
        base_count,
        "Duplicate pattern should not be added again"
    );
}

#[test]
fn test_invalid_regex_fails_fast() {
    let toml_content = r#"
[internal_leaks]
patterns = ["[invalid regex"]
"#;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.toml");
    std::fs::write(&path, toml_content).unwrap();

    let result = RuleSet::from_toml(&path);
    assert!(result.is_err(), "Invalid regex should fail");
}

#[test]
fn test_empty_project_rules() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.toml");
    std::fs::write(&path, "").unwrap();

    let rules = RuleSet::from_toml(&path).expect("Empty TOML should work");
    assert!(rules.banned_phrases.is_empty());
    assert!(rules.leak_patterns.is_empty());
    assert!(rules.strip_thinking, "Default should be true");
}

#[test]
fn test_base_only_when_no_project() {
    let merged = RuleSet::merged(None).expect("Base-only merge should work");
    assert!(merged.strip_thinking);
    assert!(!merged.leak_patterns.is_empty());
}

#[test]
fn test_project_overrides_strip_thinking() {
    let toml_content = r#"
[thinking]
strip = false
"#;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.toml");
    std::fs::write(&path, toml_content).unwrap();

    let merged = RuleSet::merged(Some(&path)).unwrap();
    assert!(!merged.strip_thinking, "Project should override base strip_thinking");
}

#[test]
fn test_file_not_found() {
    let result = RuleSet::from_toml(std::path::Path::new("/nonexistent/path.toml"));
    assert!(result.is_err(), "Missing file should fail");
}
