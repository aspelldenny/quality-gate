pub mod banned;
pub mod patterns;
pub mod thinking;

use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

use crate::rules::RuleSet;

/// Regex to collapse 3+ consecutive newlines into 2.
static WHITESPACE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\n{3,}").unwrap());

/// Category of a detected violation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum ViolationType {
    BannedPhrase,
    InternalLeak,
    ThinkingArtifact,
}

/// A single violation found in the input text.
#[derive(Debug, Clone, Serialize)]
pub struct Violation {
    pub violation_type: ViolationType,
    pub found: String,
    pub line: usize,
}

/// Result of running the filter pipeline.
#[derive(Debug, Clone, Serialize)]
pub struct FilterResult {
    pub filtered: String,
    pub violations: Vec<Violation>,
}

/// Ordered pipeline of filters applied to input text.
pub struct FilterPipeline {
    strip_thinking: bool,
    leak_patterns: Vec<String>,
    banned_phrases: Vec<String>,
}

impl FilterPipeline {
    /// Build a pipeline from a merged [`RuleSet`].
    pub fn from_rules(rules: &RuleSet) -> Self {
        Self {
            strip_thinking: rules.strip_thinking,
            leak_patterns: rules.leak_patterns.clone(),
            banned_phrases: rules.banned_phrases.clone(),
        }
    }

    /// Execute all filters in order: Thinking → Patterns → Banned → Whitespace collapse.
    pub fn run(&self, text: &str) -> FilterResult {
        let mut all_violations = Vec::new();

        // 1. Thinking filter
        let (text, violations) = if self.strip_thinking {
            thinking::strip_thinking(text)
        } else {
            (text.to_string(), Vec::new())
        };
        all_violations.extend(violations);

        // 2. Pattern filter (internal leaks)
        let (text, violations) = patterns::strip_patterns(&text, &self.leak_patterns);
        all_violations.extend(violations);

        // 3. Banned phrase filter
        let (text, violations) = banned::strip_banned(&text, &self.banned_phrases);
        all_violations.extend(violations);

        // 4. Collapse whitespace — 3+ newlines → 2
        let filtered = WHITESPACE_RE.replace_all(&text, "\n\n").into_owned();

        FilterResult {
            filtered,
            violations: all_violations,
        }
    }
}
