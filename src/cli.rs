use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use quality_gate::{check, filter, QualityGateError, RuleSet, ViolationType};

/// Resolve which rules file to use.
///
/// If an explicit path is given, use it. Otherwise look for
/// `.quality-gate.toml` in the current working directory. Returns `None`
/// when no project rules file is found (base rules only).
fn resolve_rules_path(explicit: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = explicit {
        return Some(p.to_path_buf());
    }
    let default = PathBuf::from(".quality-gate.toml");
    if default.exists() {
        Some(default)
    } else {
        None
    }
}

/// Filter mode: read stdin, apply filters, write cleaned text to stdout.
///
/// Always exits 0 unless an IO/rules error occurs. Violation summary goes
/// to stderr so stdout contains only the filtered text.
pub fn run_filter(rules_path: Option<&Path>) -> quality_gate::Result<()> {
    let resolved = resolve_rules_path(rules_path);
    let rules = RuleSet::merged(resolved.as_deref())?;

    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)?;

    let result = filter(&input, &rules);

    io::stdout()
        .write_all(result.filtered.as_bytes())?;

    if !result.violations.is_empty() {
        eprintln!(
            "quality-gate: stripped {} violation(s)",
            result.violations.len()
        );
    }

    Ok(())
}

/// Check mode: read file, report violations.
///
/// Returns `Ok(true)` if clean, `Ok(false)` if violations found.
pub fn run_check(input: &Path, rules_path: Option<&Path>) -> quality_gate::Result<bool> {
    let resolved = resolve_rules_path(rules_path);
    let rules = RuleSet::merged(resolved.as_deref())?;

    let text = std::fs::read_to_string(input)
        .map_err(|_| QualityGateError::FileNotFound(input.to_path_buf()))?;

    let violations = check(&text, &rules);

    if violations.is_empty() {
        eprintln!("Clean — no violations found");
        return Ok(true);
    }

    for v in &violations {
        let tag = match v.violation_type {
            ViolationType::BannedPhrase => "banned_phrase",
            ViolationType::InternalLeak => "internal_leak",
            ViolationType::ThinkingArtifact => "thinking_artifact",
        };
        eprintln!("Line {}: [{}] \"{}\"", v.line, tag, v.found);
    }
    eprintln!(
        "quality-gate: {} violation(s) found",
        violations.len()
    );

    Ok(false)
}
