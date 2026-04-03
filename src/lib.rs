pub mod filters;
pub mod rules;

// Re-export key types
pub use filters::{FilterResult, Violation, ViolationType};
pub use rules::RuleSet;

/// Filter text: strip violations, return cleaned text + violation list.
pub fn filter(text: &str, rules: &RuleSet) -> FilterResult {
    let pipeline = filters::FilterPipeline::from_rules(rules);
    pipeline.run(text)
}

/// Check text for violations without modifying. Return violation list.
pub fn check(text: &str, rules: &RuleSet) -> Vec<Violation> {
    filter(text, rules).violations
}

/// Error types for quality-gate operations.
#[derive(thiserror::Error, Debug)]
pub enum QualityGateError {
    #[error("Rules file not found: {0}")]
    FileNotFound(std::path::PathBuf),

    #[error("TOML parse error: {0}")]
    ParseError(String),

    #[error("Invalid regex pattern '{pattern}': {source}")]
    InvalidPattern {
        pattern: String,
        source: regex::Error,
    },

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, QualityGateError>;
