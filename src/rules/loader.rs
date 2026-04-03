use serde::Deserialize;

use super::RuleSet;
use crate::{QualityGateError, Result};

/// Top-level TOML config structure.
#[derive(Deserialize, Default)]
struct TomlConfig {
    banned_phrases: Option<BannedPhrasesConfig>,
    internal_leaks: Option<InternalLeaksConfig>,
    thinking: Option<ThinkingConfig>,
}

#[derive(Deserialize, Default)]
struct BannedPhrasesConfig {
    items: Vec<String>,
}

#[derive(Deserialize, Default)]
struct InternalLeaksConfig {
    patterns: Vec<String>,
}

#[derive(Deserialize, Default)]
struct ThinkingConfig {
    strip: bool,
}

/// Parse a TOML string into a [`RuleSet`].
///
/// Every regex pattern in `[internal_leaks]` is validated at load time so
/// that callers get a clear error instead of a runtime surprise.
pub fn parse_toml(toml_str: &str) -> Result<RuleSet> {
    let config: TomlConfig =
        toml::from_str(toml_str).map_err(|e| QualityGateError::ParseError(e.to_string()))?;

    // Validate regex patterns — fail fast if any pattern is invalid
    if let Some(ref leaks) = config.internal_leaks {
        for pattern in &leaks.patterns {
            regex::Regex::new(&format!("(?i){pattern}")).map_err(|e| {
                QualityGateError::InvalidPattern {
                    pattern: pattern.clone(),
                    source: e,
                }
            })?;
        }
    }

    Ok(RuleSet {
        banned_phrases: config
            .banned_phrases
            .map_or_else(Vec::new, |c| c.items),
        leak_patterns: config
            .internal_leaks
            .map_or_else(Vec::new, |c| c.patterns),
        strip_thinking: config.thinking.is_none_or(|c| c.strip),
    })
}
