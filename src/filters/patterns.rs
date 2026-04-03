use regex::Regex;

use super::{Violation, ViolationType};

/// Strip all regex pattern matches (internal leaks) from text.
///
/// Each pattern is compiled with the `(?i)` flag for case-insensitive matching.
/// Invalid patterns are skipped with a warning to stderr (they should have been
/// caught at rules-load time, but we handle gracefully just in case).
pub fn strip_patterns(text: &str, patterns: &[String]) -> (String, Vec<Violation>) {
    let mut violations = Vec::new();
    let mut result = text.to_string();

    for pattern in patterns {
        let re = match Regex::new(&format!("(?i){pattern}")) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("Warning: skipping invalid pattern '{pattern}': {e}");
                continue;
            }
        };

        loop {
            let Some(m) = re.find(&result) else {
                break;
            };
            let line = result[..m.start()].matches('\n').count() + 1;
            violations.push(Violation {
                violation_type: ViolationType::InternalLeak,
                found: m.as_str().to_string(),
                line,
            });
            result.replace_range(m.range(), "");
        }
    }

    (result, violations)
}
