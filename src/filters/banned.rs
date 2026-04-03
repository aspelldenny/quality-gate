use super::{Violation, ViolationType};

/// Strip all banned phrases from text (case-insensitive).
///
/// Uses Unicode-aware lowercase comparison. Strips from the original text
/// preserving surrounding case. Re-scans after each removal because positions shift.
pub fn strip_banned(text: &str, phrases: &[String]) -> (String, Vec<Violation>) {
    let mut violations = Vec::new();
    let mut result = text.to_string();

    for phrase in phrases {
        let lower_phrase = phrase.to_lowercase();
        loop {
            let lower_result = result.to_lowercase();
            let Some(pos) = lower_result.find(&lower_phrase) else {
                break;
            };
            let line = result[..pos].matches('\n').count() + 1;
            let matched = &result[pos..pos + phrase.len()];
            violations.push(Violation {
                violation_type: ViolationType::BannedPhrase,
                found: matched.to_string(),
                line,
            });
            result.replace_range(pos..pos + phrase.len(), "");
        }
    }

    (result, violations)
}
