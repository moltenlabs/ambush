//! Planner type definitions

use serde::{Deserialize, Serialize};
use warhorn::PlanGranularity;

/// Configuration for the task planner
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanConfig {
    /// Planning granularity
    pub granularity: PlanGranularity,
    /// Maximum steps per plan
    pub max_steps: usize,
    /// Enable parallel step detection
    pub detect_parallel: bool,
    /// Enable agent role assignment
    pub assign_agents: bool,
    /// Token estimation enabled
    pub estimate_tokens: bool,
}

impl Default for PlanConfig {
    fn default() -> Self {
        Self {
            granularity: PlanGranularity::Auto,
            max_steps: 20,
            detect_parallel: true,
            assign_agents: true,
            estimate_tokens: true,
        }
    }
}

/// Result of plan validation
#[derive(Debug, Clone)]
pub struct PlanValidation {
    /// Is the plan valid?
    pub is_valid: bool,
    /// Validation warnings
    pub warnings: Vec<String>,
    /// Validation errors
    pub errors: Vec<String>,
}

impl PlanValidation {
    pub fn valid() -> Self {
        Self {
            is_valid: true,
            warnings: vec![],
            errors: vec![],
        }
    }

    pub fn invalid(errors: Vec<String>) -> Self {
        Self {
            is_valid: false,
            warnings: vec![],
            errors,
        }
    }

    pub fn with_warnings(mut self, warnings: Vec<String>) -> Self {
        self.warnings = warnings;
        self
    }
}

/// Statistics about a plan
#[derive(Debug, Clone, Default)]
pub struct PlanStats {
    /// Total number of steps
    pub total_steps: usize,
    /// Number of simple steps
    pub simple_steps: usize,
    /// Number of moderate steps
    pub moderate_steps: usize,
    /// Number of complex steps
    pub complex_steps: usize,
    /// Number of unique agents
    pub agent_count: usize,
    /// Estimated total tokens
    pub estimated_tokens: u64,
    /// Estimated time in minutes
    pub estimated_minutes: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    // === PlanConfig Tests ===

    #[test]
    fn test_default_config() {
        let config = PlanConfig::default();
        assert_eq!(config.granularity, PlanGranularity::Auto);
        assert!(config.detect_parallel);
        assert!(config.assign_agents);
        assert!(config.estimate_tokens);
        assert_eq!(config.max_steps, 20);
    }

    #[test]
    fn test_config_serialization() {
        let config = PlanConfig {
            granularity: PlanGranularity::Detailed,
            max_steps: 50,
            detect_parallel: false,
            assign_agents: true,
            estimate_tokens: false,
        };
        
        let json = serde_json::to_string(&config).unwrap();
        let parsed: PlanConfig = serde_json::from_str(&json).unwrap();
        
        assert_eq!(parsed.granularity, PlanGranularity::Detailed);
        assert_eq!(parsed.max_steps, 50);
        assert!(!parsed.detect_parallel);
        assert!(parsed.assign_agents);
        assert!(!parsed.estimate_tokens);
    }

    #[test]
    fn test_config_all_granularities() {
        for granularity in [PlanGranularity::Auto, PlanGranularity::Coarse, PlanGranularity::Detailed] {
            let config = PlanConfig {
                granularity,
                ..Default::default()
            };
            
            let json = serde_json::to_string(&config).unwrap();
            let parsed: PlanConfig = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed.granularity, granularity);
        }
    }

    // === PlanValidation Tests ===

    #[test]
    fn test_validation_valid() {
        let validation = PlanValidation::valid();
        assert!(validation.is_valid);
        assert!(validation.warnings.is_empty());
        assert!(validation.errors.is_empty());
    }

    #[test]
    fn test_validation_invalid() {
        let validation = PlanValidation::invalid(vec![
            "Error 1".into(),
            "Error 2".into(),
        ]);
        
        assert!(!validation.is_valid);
        assert!(validation.warnings.is_empty());
        assert_eq!(validation.errors.len(), 2);
        assert_eq!(validation.errors[0], "Error 1");
    }

    #[test]
    fn test_validation_with_warnings() {
        let validation = PlanValidation::valid()
            .with_warnings(vec!["Warning 1".into(), "Warning 2".into()]);
        
        assert!(validation.is_valid);
        assert_eq!(validation.warnings.len(), 2);
        assert!(validation.errors.is_empty());
    }

    #[test]
    fn test_validation_invalid_with_warnings() {
        let validation = PlanValidation::invalid(vec!["Error".into()])
            .with_warnings(vec!["Warning".into()]);
        
        assert!(!validation.is_valid);
        assert_eq!(validation.errors.len(), 1);
        assert_eq!(validation.warnings.len(), 1);
    }

    // === PlanStats Tests ===

    #[test]
    fn test_plan_stats_default() {
        let stats: PlanStats = Default::default();
        assert_eq!(stats.total_steps, 0);
        assert_eq!(stats.simple_steps, 0);
        assert_eq!(stats.moderate_steps, 0);
        assert_eq!(stats.complex_steps, 0);
        assert_eq!(stats.agent_count, 0);
        assert_eq!(stats.estimated_tokens, 0);
        assert_eq!(stats.estimated_minutes, 0);
    }

    #[test]
    fn test_plan_stats_custom() {
        let stats = PlanStats {
            total_steps: 10,
            simple_steps: 3,
            moderate_steps: 5,
            complex_steps: 2,
            agent_count: 4,
            estimated_tokens: 150_000,
            estimated_minutes: 60,
        };
        
        assert_eq!(stats.total_steps, 10);
        assert_eq!(stats.simple_steps + stats.moderate_steps + stats.complex_steps, 10);
        assert_eq!(stats.estimated_minutes, 60);
    }

    #[test]
    fn test_plan_stats_consistency() {
        let stats = PlanStats {
            total_steps: 5,
            simple_steps: 2,
            moderate_steps: 2,
            complex_steps: 1,
            agent_count: 3,
            estimated_tokens: 55_000, // 2*5000 + 2*15000 + 1*30000
            estimated_minutes: 50, // 2*5 + 2*15 + 1*45
        };
        
        assert_eq!(
            stats.simple_steps + stats.moderate_steps + stats.complex_steps,
            stats.total_steps
        );
    }
}
