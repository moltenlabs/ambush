//! Complexity analysis

use warhorn::{PlanStep, StepComplexity};

/// Analyzes task complexity
pub struct ComplexityAnalyzer {
    /// Keywords indicating high complexity
    complex_keywords: Vec<&'static str>,
    /// Keywords indicating low complexity
    simple_keywords: Vec<&'static str>,
}

impl ComplexityAnalyzer {
    /// Create a new analyzer
    pub fn new() -> Self {
        Self {
            complex_keywords: vec![
                "refactor", "migrate", "rewrite", "architecture",
                "security", "performance", "optimize", "distributed",
                "concurrent", "async", "database", "authentication",
                "integration", "api", "framework",
            ],
            simple_keywords: vec![
                "rename", "fix typo", "update comment", "format",
                "lint", "move", "copy", "delete", "add comment",
            ],
        }
    }

    /// Analyze complexity of a step
    pub fn analyze(&self, step: &PlanStep) -> StepComplexity {
        let description_lower = step.description.to_lowercase();
        
        // Check for simple keywords
        for keyword in &self.simple_keywords {
            if description_lower.contains(keyword) {
                return StepComplexity::Simple;
            }
        }
        
        // Check for complex keywords
        let complex_count = self.complex_keywords.iter()
            .filter(|keyword| description_lower.contains(*keyword))
            .count();
        
        if complex_count >= 2 {
            return StepComplexity::Complex;
        } else if complex_count == 1 {
            return StepComplexity::Moderate;
        }
        
        // Default based on description length
        if step.description.len() > 100 {
            StepComplexity::Moderate
        } else {
            StepComplexity::Simple
        }
    }

    /// Estimate token usage for a step
    pub fn estimate_tokens(&self, step: &PlanStep) -> u64 {
        match step.complexity {
            StepComplexity::Simple => 5_000,
            StepComplexity::Moderate => 15_000,
            StepComplexity::Complex => 30_000,
        }
    }

    /// Estimate time for a step (in minutes)
    pub fn estimate_time(&self, step: &PlanStep) -> u32 {
        match step.complexity {
            StepComplexity::Simple => 5,
            StepComplexity::Moderate => 15,
            StepComplexity::Complex => 45,
        }
    }
}

impl Default for ComplexityAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // === Simple Complexity Tests ===

    #[test]
    fn test_simple_step_fix_typo() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Fix typo in README".to_string(),
            expected_outcome: "Corrected typo".to_string(),
            complexity: StepComplexity::Simple,
        };
        
        assert_eq!(analyzer.analyze(&step), StepComplexity::Simple);
    }

    #[test]
    fn test_simple_step_update_comment() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Add comment to function header".to_string(),
            expected_outcome: "Updated comments".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        assert_eq!(analyzer.analyze(&step), StepComplexity::Simple);
    }

    #[test]
    fn test_simple_step_rename() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Rename variable foo to bar".to_string(),
            expected_outcome: "Renamed variable".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        assert_eq!(analyzer.analyze(&step), StepComplexity::Simple);
    }

    #[test]
    fn test_simple_step_format() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Format the source code".to_string(),
            expected_outcome: "Formatted code".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        assert_eq!(analyzer.analyze(&step), StepComplexity::Simple);
    }

    // === Moderate Complexity Tests ===

    #[test]
    fn test_moderate_step_single_keyword() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Implement API endpoint for user data".to_string(),
            expected_outcome: "New endpoint".to_string(),
            complexity: StepComplexity::Simple,
        };
        
        assert_eq!(analyzer.analyze(&step), StepComplexity::Moderate);
    }

    #[test]
    fn test_moderate_step_optimize() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Optimize the search function".to_string(),
            expected_outcome: "Faster search".to_string(),
            complexity: StepComplexity::Simple,
        };
        
        assert_eq!(analyzer.analyze(&step), StepComplexity::Moderate);
    }

    #[test]
    fn test_moderate_step_security() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Add security checks to input validation".to_string(),
            expected_outcome: "Secure input handling".to_string(),
            complexity: StepComplexity::Simple,
        };
        
        assert_eq!(analyzer.analyze(&step), StepComplexity::Moderate);
    }

    // === Complex Step Tests ===

    #[test]
    fn test_complex_step_multiple_keywords() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Refactor the authentication system to support distributed sessions".to_string(),
            expected_outcome: "New auth system".to_string(),
            complexity: StepComplexity::Simple,
        };
        
        assert_eq!(analyzer.analyze(&step), StepComplexity::Complex);
    }

    #[test]
    fn test_complex_step_database_migration() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Migrate database to new schema with performance optimizations".to_string(),
            expected_outcome: "Migrated database".to_string(),
            complexity: StepComplexity::Simple,
        };
        
        assert_eq!(analyzer.analyze(&step), StepComplexity::Complex);
    }

    #[test]
    fn test_complex_step_async_integration() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Implement async integration with external API".to_string(),
            expected_outcome: "API integration".to_string(),
            complexity: StepComplexity::Simple,
        };
        
        assert_eq!(analyzer.analyze(&step), StepComplexity::Complex);
    }

    #[test]
    fn test_complex_step_rewrite_framework() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Rewrite the authentication framework from scratch".to_string(),
            expected_outcome: "New framework".to_string(),
            complexity: StepComplexity::Simple,
        };
        
        assert_eq!(analyzer.analyze(&step), StepComplexity::Complex);
    }

    // === Long Description Tests ===

    #[test]
    fn test_long_description_moderate() {
        let analyzer = ComplexityAnalyzer::new();
        let long_desc = "a".repeat(150);
        let step = PlanStep {
            id: "1".to_string(),
            description: long_desc,
            expected_outcome: "Done".to_string(),
            complexity: StepComplexity::Simple,
        };
        
        assert_eq!(analyzer.analyze(&step), StepComplexity::Moderate);
    }

    #[test]
    fn test_short_description_simple() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Do something".to_string(),
            expected_outcome: "Done".to_string(),
            complexity: StepComplexity::Complex,
        };
        
        assert_eq!(analyzer.analyze(&step), StepComplexity::Simple);
    }

    // === Token Estimation Tests ===

    #[test]
    fn test_estimate_tokens_simple() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Test".to_string(),
            expected_outcome: "Done".to_string(),
            complexity: StepComplexity::Simple,
        };
        
        assert_eq!(analyzer.estimate_tokens(&step), 5_000);
    }

    #[test]
    fn test_estimate_tokens_moderate() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Test".to_string(),
            expected_outcome: "Done".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        assert_eq!(analyzer.estimate_tokens(&step), 15_000);
    }

    #[test]
    fn test_estimate_tokens_complex() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Test".to_string(),
            expected_outcome: "Done".to_string(),
            complexity: StepComplexity::Complex,
        };
        
        assert_eq!(analyzer.estimate_tokens(&step), 30_000);
    }

    // === Time Estimation Tests ===

    #[test]
    fn test_estimate_time_simple() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Test".to_string(),
            expected_outcome: "Done".to_string(),
            complexity: StepComplexity::Simple,
        };
        
        assert_eq!(analyzer.estimate_time(&step), 5);
    }

    #[test]
    fn test_estimate_time_moderate() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Test".to_string(),
            expected_outcome: "Done".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        assert_eq!(analyzer.estimate_time(&step), 15);
    }

    #[test]
    fn test_estimate_time_complex() {
        let analyzer = ComplexityAnalyzer::new();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Test".to_string(),
            expected_outcome: "Done".to_string(),
            complexity: StepComplexity::Complex,
        };
        
        assert_eq!(analyzer.estimate_time(&step), 45);
    }

    // === Default Implementation Tests ===

    #[test]
    fn test_analyzer_default() {
        let analyzer: ComplexityAnalyzer = Default::default();
        let step = PlanStep {
            id: "1".to_string(),
            description: "Fix typo".to_string(),
            expected_outcome: "Done".to_string(),
            complexity: StepComplexity::Moderate,
        };
        
        // Should still work with default
        assert_eq!(analyzer.analyze(&step), StepComplexity::Simple);
    }

    // === Case Insensitivity Tests ===

    #[test]
    fn test_case_insensitive_keywords() {
        let analyzer = ComplexityAnalyzer::new();
        
        let uppercase = PlanStep {
            id: "1".to_string(),
            description: "REFACTOR THE AUTHENTICATION SYSTEM WITH DISTRIBUTED DESIGN".to_string(),
            expected_outcome: "Done".to_string(),
            complexity: StepComplexity::Simple,
        };
        
        let lowercase = PlanStep {
            id: "2".to_string(),
            description: "refactor the authentication system with distributed design".to_string(),
            expected_outcome: "Done".to_string(),
            complexity: StepComplexity::Simple,
        };
        
        assert_eq!(analyzer.analyze(&uppercase), analyzer.analyze(&lowercase));
    }
}
