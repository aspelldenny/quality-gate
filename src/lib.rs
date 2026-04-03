pub mod rules;

// Re-export key types
pub use rules::RuleSet;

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
