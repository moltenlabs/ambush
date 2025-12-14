//! Planner error types

use thiserror::Error;

/// Errors that can occur in planning operations
#[derive(Debug, Error)]
pub enum PlannerError {
    /// Failed to decompose task
    #[error("Failed to decompose task: {0}")]
    DecompositionError(String),

    /// Invalid plan configuration
    #[error("Invalid configuration: {0}")]
    ConfigError(String),

    /// Plan validation failed
    #[error("Plan validation failed: {0}")]
    ValidationError(String),

    /// Too many steps generated
    #[error("Too many steps: {count} (max: {max})")]
    TooManySteps { count: usize, max: usize },

    /// Circular dependency detected
    #[error("Circular dependency detected: {0}")]
    CircularDependency(String),
}
