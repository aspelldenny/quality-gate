use regex::Regex;
use std::sync::LazyLock;

use super::{Violation, ViolationType};

static THINKING_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?si)<thinking>.*?</thinking>").unwrap());

static REFLECTION_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?si)<reflection>.*?</reflection>").unwrap());

/// Strip `<thinking>` and `<reflection>` blocks from text.
///
/// Returns the cleaned text and a list of violations found.
pub fn strip_thinking(text: &str) -> (String, Vec<Violation>) {
    let mut violations = Vec::new();
    let mut result = text.to_string();

    for re in [&*THINKING_RE, &*REFLECTION_RE] {
        // Collect matches before mutating — re-find on current result each iteration
        loop {
            let Some(m) = re.find(&result) else {
                break;
            };
            let line = result[..m.start()].matches('\n').count() + 1;
            let found = m.as_str();
            let truncated = if found.len() > 50 {
                format!("{}...", &found[..50])
            } else {
                found.to_string()
            };
            violations.push(Violation {
                violation_type: ViolationType::ThinkingArtifact,
                found: truncated,
                line,
            });
            result.replace_range(m.range(), "");
        }
    }

    (result, violations)
}
