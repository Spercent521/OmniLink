// Semantic mapping engine - converts raw input to platform-specific commands
use crate::{config::MappingRule, OperatingSystem, error::OmniLinkError, Result};
use std::collections::HashMap;
use tracing::{debug, warn};

pub struct SemanticMapper {
    /// HashMap for O(1) lookup: (source_os, keys) -> semantic
    mappings: HashMap<(String, Vec<String>), String>,
    /// Reverse mappings: (semantic, target_os) -> target_keys
    reverse_mappings: HashMap<(String, String), Vec<String>>,
}

impl SemanticMapper {
    /// Create a new semantic mapper from mapping rules
    pub fn new(rules: Vec<MappingRule>) -> Result<Self> {
        let mut mappings = HashMap::new();
        let mut reverse_mappings = HashMap::new();

        for rule in rules {
            // Forward mapping: source -> semantic
            let key = (rule.source_os.clone(), rule.source_keys.clone());
            if mappings.contains_key(&key) {
                warn!(
                    "Duplicate mapping for {:?}, overwriting",
                    key
                );
            }
            mappings.insert(key, rule.semantic.clone());

            // Reverse mapping: semantic + target_os -> target_keys
            let reverse_key = (rule.semantic.clone(), rule.target_os.clone());
            reverse_mappings.insert(reverse_key, rule.target_keys.clone());
        }

        debug!(
            "Semantic mapper initialized with {} rules",
            mappings.len()
        );

        Ok(SemanticMapper {
            mappings,
            reverse_mappings,
        })
    }

    /// Map input from source OS to semantic action, then to target OS
    pub fn map_input(
        &self,
        source_keys: Vec<String>,
        source_os: &str,
        target_os: &str,
    ) -> Result<Vec<String>> {
        // Step 1: Look up semantic from source
        let lookup_key = (source_os.to_string(), source_keys.clone());
        let semantic = self
            .mappings
            .get(&lookup_key)
            .ok_or_else(|| {
                debug!(
                    "No mapping found for {:?}::{:?}",
                    source_os, source_keys
                );
                OmniLinkError::Mapping(format!("No mapping found for {:?}", source_keys))
            })?
            .clone();

        debug!("{:?} -> {}", source_keys, semantic);

        // Step 2: Look up target keys from semantic
        let reverse_key = (semantic, target_os.to_string());
        let target_keys = self
            .reverse_mappings
            .get(&reverse_key)
            .cloned()
            .ok_or_else(|| {
                debug!(
                    "No target mapping found for semantic -> {}",
                    target_os
                );
                OmniLinkError::Mapping(format!("No mapping for target OS: {}", target_os))
            })?;

        debug!("{} -> {:?}", target_os, target_keys);

        Ok(target_keys)
    }

    /// Resolve semantic to target keys for a specific OS
    pub fn resolve_semantic(&self, semantic: &str, target_os: &str) -> Result<Vec<String>> {
        let key = (semantic.to_string(), target_os.to_string());
        self.reverse_mappings
            .get(&key)
            .cloned()
            .ok_or_else(|| {
                OmniLinkError::Mapping(format!(
                    "Cannot resolve semantic '{}' for OS '{}'",
                    semantic, target_os
                ))
            })
    }

    /// Get mapping statistics
    pub fn stats(&self) -> MappingStats {
        MappingStats {
            total_rules: self.mappings.len(),
            total_semantics: self
                .reverse_mappings
                .keys()
                .map(|(s, _)| s.clone())
                .collect::<std::collections::HashSet<_>>()
                .len(),
            total_targets: self
                .reverse_mappings
                .keys()
                .map(|(_, os)| os.clone())
                .collect::<std::collections::HashSet<_>>()
                .len(),
        }
    }
}

impl Default for SemanticMapper {
    fn default() -> Self {
        SemanticMapper {
            mappings: HashMap::new(),
            reverse_mappings: HashMap::new(),
        }
    }
}

pub struct MappingStats {
    pub total_rules: usize,
    pub total_semantics: usize,
    pub total_targets: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semantic_mapper_creation() {
        let rules = vec![MappingRule {
            source_os: "macos".to_string(),
            source_keys: vec!["cmd".to_string(), "c".to_string()],
            semantic: "COPY".to_string(),
            target_os: "windows".to_string(),
            target_keys: vec!["ctrl".to_string(), "c".to_string()],
        }];

        let mapper = SemanticMapper::new(rules).unwrap();
        let stats = mapper.stats();
        assert_eq!(stats.total_rules, 1);
    }

    #[test]
    fn test_map_input() {
        let rules = vec![MappingRule {
            source_os: "macos".to_string(),
            source_keys: vec!["cmd".to_string(), "c".to_string()],
            semantic: "COPY".to_string(),
            target_os: "windows".to_string(),
            target_keys: vec!["ctrl".to_string(), "c".to_string()],
        }];

        let mapper = SemanticMapper::new(rules).unwrap();
        let result = mapper.map_input(
            vec!["cmd".to_string(), "c".to_string()],
            "macos",
            "windows",
        );

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), vec!["ctrl", "c"]);
    }

    #[test]
    fn test_missing_mapping() {
        let rules = vec![];
        let mapper = SemanticMapper::new(rules).unwrap();
        let result = mapper.map_input(
            vec!["cmd".to_string(), "c".to_string()],
            "macos",
            "windows",
        );

        assert!(result.is_err());
    }
}
