//! Main task planner

use tracing::{debug, info};

use warhorn::{TaskPlan, PlanStep, PlanGranularity};
use crate::decomposer::TaskDecomposer;
use crate::analyzer::ComplexityAnalyzer;
use crate::assigner::AgentAssigner;
use crate::types::PlanConfig;
use crate::error::PlannerError;

/// Main task planner
///
/// Coordinates task decomposition, complexity analysis, and agent assignment.
pub struct TaskPlanner {
    /// Configuration
    config: PlanConfig,
    /// Task decomposer
    decomposer: TaskDecomposer,
    /// Complexity analyzer
    analyzer: ComplexityAnalyzer,
    /// Agent assigner
    assigner: AgentAssigner,
}

impl TaskPlanner {
    /// Create a new task planner
    pub fn new(config: PlanConfig) -> Self {
        Self {
            config: config.clone(),
            decomposer: TaskDecomposer::new(config.granularity),
            analyzer: ComplexityAnalyzer::new(),
            assigner: AgentAssigner::new(),
        }
    }

    /// Generate a plan from a user request
    pub async fn plan(&self, request: &str) -> Result<TaskPlan, PlannerError> {
        info!(request = %request, "Generating task plan");
        
        // Step 1: Decompose into sub-tasks
        let steps = self.decomposer.decompose(request).await?;
        debug!(num_steps = steps.len(), "Decomposed request into steps");
        
        // Step 2: Analyze complexity
        let analyzed_steps: Vec<PlanStep> = steps.into_iter()
            .map(|step| {
                let complexity = self.analyzer.analyze(&step);
                PlanStep {
                    complexity,
                    ..step
                }
            })
            .collect();
        
        // Step 3: Determine dependencies
        let dependencies = self.infer_dependencies(&analyzed_steps);
        
        // Step 4: Assign agents
        let agent_assignments = self.assigner.assign(&analyzed_steps);
        
        // Step 5: Estimate tokens
        let estimated_tokens = self.estimate_tokens(&analyzed_steps);
        
        let plan = TaskPlan {
            original_request: request.to_string(),
            steps: analyzed_steps,
            agent_assignments,
            dependencies,
            estimated_tokens,
        };
        
        info!(
            num_steps = plan.steps.len(),
            num_agents = plan.agent_assignments.len(),
            estimated_tokens = plan.estimated_tokens,
            "Generated task plan"
        );
        
        Ok(plan)
    }

    /// Plan with specific granularity override
    pub async fn plan_with_granularity(
        &self,
        request: &str,
        granularity: PlanGranularity,
    ) -> Result<TaskPlan, PlannerError> {
        let decomposer = TaskDecomposer::new(granularity);
        let steps = decomposer.decompose(request).await?;
        
        // Rest same as plan()
        let analyzed_steps: Vec<PlanStep> = steps.into_iter()
            .map(|step| {
                let complexity = self.analyzer.analyze(&step);
                PlanStep {
                    complexity,
                    ..step
                }
            })
            .collect();
        
        let dependencies = self.infer_dependencies(&analyzed_steps);
        let agent_assignments = self.assigner.assign(&analyzed_steps);
        let estimated_tokens = self.estimate_tokens(&analyzed_steps);
        
        Ok(TaskPlan {
            original_request: request.to_string(),
            steps: analyzed_steps,
            agent_assignments,
            dependencies,
            estimated_tokens,
        })
    }

    /// Infer dependencies between steps
    fn infer_dependencies(&self, steps: &[PlanStep]) -> Vec<(String, String)> {
        let mut dependencies = Vec::new();
        
        // Simple sequential dependency inference
        // In a real implementation, this would analyze step descriptions
        for i in 1..steps.len() {
            dependencies.push((steps[i-1].id.clone(), steps[i].id.clone()));
        }
        
        dependencies
    }

    /// Estimate total token usage
    fn estimate_tokens(&self, steps: &[PlanStep]) -> u64 {
        // Rough estimation based on complexity
        steps.iter().map(|step| {
            match step.complexity {
                warhorn::StepComplexity::Simple => 5_000,
                warhorn::StepComplexity::Moderate => 15_000,
                warhorn::StepComplexity::Complex => 30_000,
            }
        }).sum()
    }

    /// Get current configuration
    pub fn config(&self) -> &PlanConfig {
        &self.config
    }
}

impl Default for TaskPlanner {
    fn default() -> Self {
        Self::new(PlanConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_planner_creation() {
        let config = PlanConfig::default();
        let planner = TaskPlanner::new(config);
        
        let plan = planner.plan("Test task").await.unwrap();
        assert!(!plan.steps.is_empty());
    }
}
