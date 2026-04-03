pub mod defaults;
pub mod loader;

/// Merged rule set — base + project rules combined.
#[derive(Debug, Clone, Default)]
pub struct RuleSet {
    pub banned_phrases: Vec<String>,
    pub leak_patterns: Vec<String>,
    pub strip_thinking: bool,
}

impl RuleSet {
    /// Load base rules only (embedded at compile time).
    pub fn base() -> crate::Result<Self> {
        loader::parse_toml(defaults::BASE_TOML)
    }

    /// Load project rules from a TOML file.
    pub fn from_toml(path: &std::path::Path) -> crate::Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|_| crate::QualityGateError::FileNotFound(path.to_path_buf()))?;
        loader::parse_toml(&content)
    }

    /// Merge base rules with optional project rules.
    ///
    /// - `banned_phrases`: union (dedup by value)
    /// - `leak_patterns`: union (dedup by pattern string)
    /// - `strip_thinking`: project value overrides base when project is present
    pub fn merged(project_path: Option<&std::path::Path>) -> crate::Result<Self> {
        let base = Self::base()?;
        match project_path {
            None => Ok(base),
            Some(path) => {
                let project = Self::from_toml(path)?;
                Ok(Self::merge(base, project))
            }
        }
    }

    /// Merge two rule sets — union items, project overrides `strip_thinking`.
    fn merge(base: Self, project: Self) -> Self {
        let mut banned = base.banned_phrases;
        for phrase in project.banned_phrases {
            if !banned.contains(&phrase) {
                banned.push(phrase);
            }
        }

        let mut patterns = base.leak_patterns;
        for pattern in project.leak_patterns {
            if !patterns.contains(&pattern) {
                patterns.push(pattern);
            }
        }

        Self {
            banned_phrases: banned,
            leak_patterns: patterns,
            strip_thinking: project.strip_thinking,
        }
    }
}
