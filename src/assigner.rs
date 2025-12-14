//! Agent role assignment

use std::collections::HashMap;
use warhorn::{PlanStep, AgentRole, StepComplexity};

/// Assigns agent roles to plan steps
pub struct AgentAssigner {
    /// Domain keyword mappings
    domain_keywords: HashMap<&'static str, &'static str>,
}

impl AgentAssigner {
    /// Create a new assigner
    pub fn new() -> Self {
        let mut domain_keywords = HashMap::new();
        
        // Frontend domain
        domain_keywords.insert("react", "frontend");
        domain_keywords.insert("css", "frontend");
        domain_keywords.insert("html", "frontend");
        domain_keywords.insert("ui", "frontend");
        domain_keywords.insert("component", "frontend");
        domain_keywords.insert("style", "frontend");
        
        // Backend domain
        domain_keywords.insert("api", "backend");
        domain_keywords.insert("database", "backend");
        domain_keywords.insert("server", "backend");
        domain_keywords.insert("endpoint", "backend");
        domain_keywords.insert("query", "backend");
        domain_keywords.insert("migration", "backend");
        
        // Infrastructure domain
        domain_keywords.insert("deploy", "infrastructure");
        domain_keywords.insert("docker", "infrastructure");
        domain_keywords.insert("kubernetes", "infrastructure");
        domain_keywords.insert("ci/cd", "infrastructure");
        domain_keywords.insert("terraform", "infrastructure");
        
        // Security domain
        domain_keywords.insert("auth", "security");
        domain_keywords.insert("security", "security");
        domain_keywords.insert("encryption", "security");
        domain_keywords.insert("permission", "security");
        
        // Testing domain
        domain_keywords.insert("test", "testing");
        domain_keywords.insert("spec", "testing");
        domain_keywords.insert("coverage", "testing");
        
        Self { domain_keywords }
    }

    /// Assign agents to steps
    pub fn assign(&self, steps: &[PlanStep]) -> HashMap<String, AgentRole> {
        let mut assignments = HashMap::new();
        
        for step in steps {
            let role = self.determine_role(step);
            assignments.insert(step.id.clone(), role);
        }
        
        assignments
    }

    /// Determine the best role for a step
    fn determine_role(&self, step: &PlanStep) -> AgentRole {
        let description_lower = step.description.to_lowercase();
        
        // Check domain keywords
        let mut domain_counts: HashMap<&str, usize> = HashMap::new();
        for (keyword, domain) in &self.domain_keywords {
            if description_lower.contains(keyword) {
                *domain_counts.entry(domain).or_insert(0) += 1;
            }
        }
        
        // Find dominant domain
        if let Some((domain, _)) = domain_counts.iter().max_by_key(|(_, count)| *count) {
            return AgentRole::DomainLead { domain: domain.to_string() };
        }
        
        // Default assignment based on complexity
        match step.complexity {
            StepComplexity::Complex => AgentRole::DomainLead { domain: "general".to_string() },
            StepComplexity::Moderate => AgentRole::Worker,
            StepComplexity::Simple => AgentRole::Worker,
        }
    }

    /// Suggest parallelizable groups
    pub fn suggest_parallel_groups(&self, steps: &[PlanStep]) -> Vec<Vec<String>> {
        // Simple heuristic: group steps by domain
        let assignments = self.assign(steps);
        
        let mut groups: HashMap<String, Vec<String>> = HashMap::new();
        
        for step in steps {
            let role = assignments.get(&step.id).cloned().unwrap_or(AgentRole::Worker);
            let domain = match role {
                AgentRole::DomainLead { domain } => domain,
                _ => "general".to_string(),
            };
            groups.entry(domain).or_default().push(step.id.clone());
        }
        
        groups.into_values().collect()
    }
}

impl Default for AgentAssigner {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // === Frontend Domain Tests ===

    #[test]
    fn test_frontend_assignment_react() {
        let assigner = AgentAssigner::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Create React component for user profile".to_string(),
            expected_outcome: "New component".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        let role = assigner.determine_role(&step);
        assert!(matches!(role, AgentRole::DomainLead { domain } if domain == "frontend"));
    }

    #[test]
    fn test_frontend_assignment_css() {
        let assigner = AgentAssigner::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Style the buttons with CSS".to_string(),
            expected_outcome: "Styled buttons".to_string(),
            complexity: StepComplexity::Simple,
        };
        
        let role = assigner.determine_role(&step);
        assert!(matches!(role, AgentRole::DomainLead { domain } if domain == "frontend"));
    }

    #[test]
    fn test_frontend_assignment_ui() {
        let assigner = AgentAssigner::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Build the UI for settings page".to_string(),
            expected_outcome: "Settings UI".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        let role = assigner.determine_role(&step);
        assert!(matches!(role, AgentRole::DomainLead { domain } if domain == "frontend"));
    }

    // === Backend Domain Tests ===

    #[test]
    fn test_backend_assignment_api() {
        let assigner = AgentAssigner::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Create API endpoint for user data".to_string(),
            expected_outcome: "New endpoint".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        let role = assigner.determine_role(&step);
        assert!(matches!(role, AgentRole::DomainLead { domain } if domain == "backend"));
    }

    #[test]
    fn test_backend_assignment_database() {
        let assigner = AgentAssigner::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Add database table for orders".to_string(),
            expected_outcome: "New table".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        let role = assigner.determine_role(&step);
        assert!(matches!(role, AgentRole::DomainLead { domain } if domain == "backend"));
    }

    #[test]
    fn test_backend_assignment_migration() {
        let assigner = AgentAssigner::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Create migration for new schema".to_string(),
            expected_outcome: "Migration file".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        let role = assigner.determine_role(&step);
        assert!(matches!(role, AgentRole::DomainLead { domain } if domain == "backend"));
    }

    // === Infrastructure Domain Tests ===

    #[test]
    fn test_infra_assignment_docker() {
        let assigner = AgentAssigner::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Create Docker image for the app".to_string(),
            expected_outcome: "Dockerfile".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        let role = assigner.determine_role(&step);
        assert!(matches!(role, AgentRole::DomainLead { domain } if domain == "infrastructure"));
    }

    #[test]
    fn test_infra_assignment_kubernetes() {
        let assigner = AgentAssigner::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Deploy to Kubernetes cluster".to_string(),
            expected_outcome: "Deployed app".to_string(),
            complexity: StepComplexity::Complex,
        };
        
        let role = assigner.determine_role(&step);
        assert!(matches!(role, AgentRole::DomainLead { domain } if domain == "infrastructure"));
    }

    #[test]
    fn test_infra_assignment_terraform() {
        let assigner = AgentAssigner::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Configure Terraform for AWS".to_string(),
            expected_outcome: "Terraform config".to_string(),
            complexity: StepComplexity::Complex,
        };
        
        let role = assigner.determine_role(&step);
        assert!(matches!(role, AgentRole::DomainLead { domain } if domain == "infrastructure"));
    }

    // === Security Domain Tests ===

    #[test]
    fn test_security_assignment_auth() {
        let assigner = AgentAssigner::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Implement auth middleware".to_string(),
            expected_outcome: "Auth middleware".to_string(),
            complexity: StepComplexity::Complex,
        };
        
        let role = assigner.determine_role(&step);
        assert!(matches!(role, AgentRole::DomainLead { domain } if domain == "security"));
    }

    #[test]
    fn test_security_assignment_encryption() {
        let assigner = AgentAssigner::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Add encryption to sensitive data".to_string(),
            expected_outcome: "Encrypted data".to_string(),
            complexity: StepComplexity::Complex,
        };
        
        let role = assigner.determine_role(&step);
        assert!(matches!(role, AgentRole::DomainLead { domain } if domain == "security"));
    }

    // === Testing Domain Tests ===

    #[test]
    fn test_testing_assignment() {
        let assigner = AgentAssigner::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Write test cases for user service".to_string(),
            expected_outcome: "Tests".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        let role = assigner.determine_role(&step);
        assert!(matches!(role, AgentRole::DomainLead { domain } if domain == "testing"));
    }

    #[test]
    fn test_testing_assignment_coverage() {
        let assigner = AgentAssigner::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Improve test coverage to 90%".to_string(),
            expected_outcome: "Better coverage".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        let role = assigner.determine_role(&step);
        assert!(matches!(role, AgentRole::DomainLead { domain } if domain == "testing"));
    }

    // === Default Assignment Tests ===

    #[test]
    fn test_default_assignment_no_keywords() {
        let assigner = AgentAssigner::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Do something general".to_string(),
            expected_outcome: "Done".to_string(),
            complexity: StepComplexity::Simple,
        };
        
        let role = assigner.determine_role(&step);
        assert!(matches!(role, AgentRole::Worker));
    }

    #[test]
    fn test_default_assignment_complex() {
        let assigner = AgentAssigner::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Something very complex".to_string(),
            expected_outcome: "Done".to_string(),
            complexity: StepComplexity::Complex,
        };
        
        let role = assigner.determine_role(&step);
        assert!(matches!(role, AgentRole::DomainLead { domain } if domain == "general"));
    }

    // === Batch Assignment Tests ===

    #[test]
    fn test_assign_multiple_steps() {
        let assigner = AgentAssigner::new();
        let steps = vec![
            PlanStep {
                id: "1".to_string(),
                description: "Create React component".to_string(),
                expected_outcome: "Component".to_string(),
                complexity: StepComplexity::Moderate,
            },
            PlanStep {
                id: "2".to_string(),
                description: "Add API endpoint".to_string(),
                expected_outcome: "Endpoint".to_string(),
                complexity: StepComplexity::Moderate,
            },
            PlanStep {
                id: "3".to_string(),
                description: "Write tests".to_string(),
                expected_outcome: "Tests".to_string(),
                complexity: StepComplexity::Simple,
            },
        ];
        
        let assignments = assigner.assign(&steps);
        assert_eq!(assignments.len(), 3);
        
        // Verify each assignment
        assert!(matches!(assignments.get("1").unwrap(), AgentRole::DomainLead { domain } if domain == "frontend"));
        assert!(matches!(assignments.get("2").unwrap(), AgentRole::DomainLead { domain } if domain == "backend"));
        assert!(matches!(assignments.get("3").unwrap(), AgentRole::DomainLead { domain } if domain == "testing"));
    }

    // === Parallel Group Tests ===

    #[test]
    fn test_parallel_groups() {
        let assigner = AgentAssigner::new();
        let steps = vec![
            PlanStep {
                id: "1".to_string(),
                description: "Create React component".to_string(),
                expected_outcome: "Component".to_string(),
                complexity: StepComplexity::Moderate,
            },
            PlanStep {
                id: "2".to_string(),
                description: "Style with CSS".to_string(),
                expected_outcome: "Styles".to_string(),
                complexity: StepComplexity::Simple,
            },
            PlanStep {
                id: "3".to_string(),
                description: "Add API endpoint".to_string(),
                expected_outcome: "Endpoint".to_string(),
                complexity: StepComplexity::Moderate,
            },
        ];
        
        let groups = assigner.suggest_parallel_groups(&steps);
        
        // Should group frontend tasks together
        assert!(!groups.is_empty());
        let frontend_group = groups.iter().find(|g| g.contains(&"1".to_string()));
        assert!(frontend_group.is_some());
    }

    // === Default Implementation Test ===

    #[test]
    fn test_assigner_default() {
        let assigner: AgentAssigner = Default::default();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Create API endpoint".to_string(),
            expected_outcome: "Endpoint".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        let role = assigner.determine_role(&step);
        assert!(matches!(role, AgentRole::DomainLead { domain } if domain == "backend"));
    }

    // === Case Insensitivity Tests ===

    #[test]
    fn test_case_insensitive_keywords() {
        let assigner = AgentAssigner::new();
        
        let uppercase = PlanStep {
            id: "1".to_string(),
            description: "CREATE REACT COMPONENT".to_string(),
            expected_outcome: "Component".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        let lowercase = PlanStep {
            id: "2".to_string(),
            description: "create react component".to_string(),
            expected_outcome: "Component".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        let upper_role = assigner.determine_role(&uppercase);
        let lower_role = assigner.determine_role(&lowercase);
        
        // Both should be frontend
        assert!(matches!(upper_role, AgentRole::DomainLead { domain } if domain == "frontend"));
        assert!(matches!(lower_role, AgentRole::DomainLead { domain } if domain == "frontend"));
    }
}
