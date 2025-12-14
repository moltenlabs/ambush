//! Task decomposition logic

use warhorn::{PlanStep, PlanGranularity, StepComplexity};
use crate::error::PlannerError;

/// Decomposes tasks into sub-steps
pub struct TaskDecomposer {
    /// Granularity level
    granularity: PlanGranularity,
}

impl TaskDecomposer {
    /// Create a new decomposer
    pub fn new(granularity: PlanGranularity) -> Self {
        Self { granularity }
    }

    /// Decompose a request into steps
    pub async fn decompose(&self, request: &str) -> Result<Vec<PlanStep>, PlannerError> {
        // In a real implementation, this would use an LLM to decompose
        // For now, we use a simple heuristic-based approach
        
        let steps = match self.granularity {
            PlanGranularity::Coarse => self.decompose_coarse(request),
            PlanGranularity::Detailed => self.decompose_detailed(request),
            PlanGranularity::Auto => self.decompose_auto(request),
        };
        
        Ok(steps)
    }

    fn decompose_coarse(&self, request: &str) -> Vec<PlanStep> {
        // High-level steps only
        vec![
            PlanStep {
                id: "1".to_string(),
                description: format!("Analyze requirements: {}", request),
                expected_outcome: "Understanding of what needs to be done".to_string(),
                complexity: StepComplexity::Simple,
            },
            PlanStep {
                id: "2".to_string(),
                description: "Implement solution".to_string(),
                expected_outcome: "Working implementation".to_string(),
                complexity: StepComplexity::Complex,
            },
            PlanStep {
                id: "3".to_string(),
                description: "Verify and test".to_string(),
                expected_outcome: "Validated solution".to_string(),
                complexity: StepComplexity::Moderate,
            },
        ]
    }

    fn decompose_detailed(&self, request: &str) -> Vec<PlanStep> {
        // More granular steps
        vec![
            PlanStep {
                id: "1".to_string(),
                description: "Understand the request".to_string(),
                expected_outcome: "Clear understanding of goals".to_string(),
                complexity: StepComplexity::Simple,
            },
            PlanStep {
                id: "2".to_string(),
                description: "Explore the codebase".to_string(),
                expected_outcome: "Knowledge of relevant files and patterns".to_string(),
                complexity: StepComplexity::Moderate,
            },
            PlanStep {
                id: "3".to_string(),
                description: "Design the solution".to_string(),
                expected_outcome: "Clear implementation approach".to_string(),
                complexity: StepComplexity::Moderate,
            },
            PlanStep {
                id: "4".to_string(),
                description: "Implement core functionality".to_string(),
                expected_outcome: "Main feature implemented".to_string(),
                complexity: StepComplexity::Complex,
            },
            PlanStep {
                id: "5".to_string(),
                description: "Add error handling".to_string(),
                expected_outcome: "Robust error handling".to_string(),
                complexity: StepComplexity::Moderate,
            },
            PlanStep {
                id: "6".to_string(),
                description: "Write tests".to_string(),
                expected_outcome: "Adequate test coverage".to_string(),
                complexity: StepComplexity::Moderate,
            },
            PlanStep {
                id: "7".to_string(),
                description: "Documentation and cleanup".to_string(),
                expected_outcome: "Well-documented code".to_string(),
                complexity: StepComplexity::Simple,
            },
        ]
    }

    fn decompose_auto(&self, request: &str) -> Vec<PlanStep> {
        // Decide based on request complexity
        let word_count = request.split_whitespace().count();
        let has_multiple_parts = request.contains(" and ") || request.contains(", ");
        
        if word_count > 20 || has_multiple_parts {
            self.decompose_detailed(request)
        } else {
            self.decompose_coarse(request)
        }
    }
}

impl Default for TaskDecomposer {
    fn default() -> Self {
        Self::new(PlanGranularity::Auto)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // === Coarse Granularity Tests ===

    #[tokio::test]
    async fn test_decompose_coarse() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Coarse);
        let steps = decomposer.decompose("Add feature X").await.unwrap();
        assert_eq!(steps.len(), 3);
    }

    #[tokio::test]
    async fn test_decompose_coarse_has_analyze_step() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Coarse);
        let steps = decomposer.decompose("Build something").await.unwrap();
        
        let has_analyze = steps.iter().any(|s| s.description.contains("Analyze"));
        assert!(has_analyze, "Coarse plan should have analyze step");
    }

    #[tokio::test]
    async fn test_decompose_coarse_has_implement_step() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Coarse);
        let steps = decomposer.decompose("Build something").await.unwrap();
        
        let has_implement = steps.iter().any(|s| s.description.contains("Implement"));
        assert!(has_implement, "Coarse plan should have implement step");
    }

    #[tokio::test]
    async fn test_decompose_coarse_has_verify_step() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Coarse);
        let steps = decomposer.decompose("Build something").await.unwrap();
        
        let has_verify = steps.iter().any(|s| s.description.contains("Verify") || s.description.contains("test"));
        assert!(has_verify, "Coarse plan should have verify step");
    }

    // === Detailed Granularity Tests ===

    #[tokio::test]
    async fn test_decompose_detailed() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Detailed);
        let steps = decomposer.decompose("Add feature X").await.unwrap();
        assert!(steps.len() > 3, "Detailed plan should have more than 3 steps");
    }

    #[tokio::test]
    async fn test_decompose_detailed_count() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Detailed);
        let steps = decomposer.decompose("Add feature X").await.unwrap();
        assert_eq!(steps.len(), 7, "Detailed plan should have 7 steps");
    }

    #[tokio::test]
    async fn test_decompose_detailed_has_explore_step() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Detailed);
        let steps = decomposer.decompose("Build something").await.unwrap();
        
        let has_explore = steps.iter().any(|s| s.description.contains("Explore") || s.description.contains("codebase"));
        assert!(has_explore, "Detailed plan should have explore step");
    }

    #[tokio::test]
    async fn test_decompose_detailed_has_design_step() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Detailed);
        let steps = decomposer.decompose("Build something").await.unwrap();
        
        let has_design = steps.iter().any(|s| s.description.contains("Design"));
        assert!(has_design, "Detailed plan should have design step");
    }

    #[tokio::test]
    async fn test_decompose_detailed_has_error_handling_step() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Detailed);
        let steps = decomposer.decompose("Build something").await.unwrap();
        
        let has_error = steps.iter().any(|s| s.description.contains("error") || s.description.contains("Error"));
        assert!(has_error, "Detailed plan should have error handling step");
    }

    #[tokio::test]
    async fn test_decompose_detailed_has_test_step() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Detailed);
        let steps = decomposer.decompose("Build something").await.unwrap();
        
        let has_test = steps.iter().any(|s| s.description.contains("test") || s.description.contains("Test"));
        assert!(has_test, "Detailed plan should have test step");
    }

    // === Auto Granularity Tests ===

    #[tokio::test]
    async fn test_decompose_auto_short_request() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Auto);
        let steps = decomposer.decompose("Add feature").await.unwrap();
        
        // Short request should use coarse
        assert_eq!(steps.len(), 3);
    }

    #[tokio::test]
    async fn test_decompose_auto_long_request() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Auto);
        let long_request = "Add a new feature that includes user authentication, database migrations, API endpoints, and frontend components with proper styling";
        let steps = decomposer.decompose(long_request).await.unwrap();
        
        // Long request should use detailed
        assert!(steps.len() > 3, "Long request should produce detailed plan");
    }

    #[tokio::test]
    async fn test_decompose_auto_multiple_parts() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Auto);
        let multi_part = "Add login and registration";
        let steps = decomposer.decompose(multi_part).await.unwrap();
        
        // Multiple parts should use detailed
        assert!(steps.len() > 3, "Multi-part request should produce detailed plan");
    }

    #[tokio::test]
    async fn test_decompose_auto_comma_separated() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Auto);
        let multi_part = "Add login, registration, password reset";
        let steps = decomposer.decompose(multi_part).await.unwrap();
        
        // Comma-separated should use detailed
        assert!(steps.len() > 3, "Comma-separated request should produce detailed plan");
    }

    // === Step Properties Tests ===

    #[tokio::test]
    async fn test_steps_have_unique_ids() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Detailed);
        let steps = decomposer.decompose("Build something").await.unwrap();
        
        let ids: Vec<_> = steps.iter().map(|s| &s.id).collect();
        let unique_ids: std::collections::HashSet<_> = ids.iter().collect();
        
        assert_eq!(ids.len(), unique_ids.len(), "All step IDs should be unique");
    }

    #[tokio::test]
    async fn test_steps_have_expected_outcomes() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Coarse);
        let steps = decomposer.decompose("Build something").await.unwrap();
        
        for step in &steps {
            assert!(!step.expected_outcome.is_empty(), "Each step should have an expected outcome");
        }
    }

    #[tokio::test]
    async fn test_steps_have_descriptions() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Detailed);
        let steps = decomposer.decompose("Build something").await.unwrap();
        
        for step in &steps {
            assert!(!step.description.is_empty(), "Each step should have a description");
        }
    }

    // === Default Implementation Tests ===

    #[tokio::test]
    async fn test_decomposer_default() {
        let decomposer: TaskDecomposer = Default::default();
        let steps = decomposer.decompose("Short task").await.unwrap();
        
        // Default uses Auto, short task should use coarse
        assert_eq!(steps.len(), 3);
    }

    // === Complexity Assignment Tests ===

    #[tokio::test]
    async fn test_coarse_complexity_distribution() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Coarse);
        let steps = decomposer.decompose("Build something").await.unwrap();
        
        // Should have at least one complex step (implement)
        let has_complex = steps.iter().any(|s| matches!(s.complexity, StepComplexity::Complex));
        assert!(has_complex, "Coarse plan should have at least one complex step");
    }

    #[tokio::test]
    async fn test_detailed_complexity_distribution() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Detailed);
        let steps = decomposer.decompose("Build something").await.unwrap();
        
        let simple_count = steps.iter().filter(|s| matches!(s.complexity, StepComplexity::Simple)).count();
        let moderate_count = steps.iter().filter(|s| matches!(s.complexity, StepComplexity::Moderate)).count();
        let complex_count = steps.iter().filter(|s| matches!(s.complexity, StepComplexity::Complex)).count();
        
        assert!(simple_count > 0, "Should have some simple steps");
        assert!(moderate_count > 0, "Should have some moderate steps");
        assert!(complex_count > 0, "Should have some complex steps");
    }

    // === Request Inclusion Tests ===

    #[tokio::test]
    async fn test_coarse_includes_request() {
        let decomposer = TaskDecomposer::new(PlanGranularity::Coarse);
        let request = "Add user authentication";
        let steps = decomposer.decompose(request).await.unwrap();
        
        // First step should include the request
        let first_step_has_request = steps[0].description.contains(request);
        assert!(first_step_has_request, "First step should reference the original request");
    }
}
