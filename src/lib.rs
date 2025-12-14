//! # Ambush
//!
//! Task decomposition and plan mode for AI agents - planning the attack.
//!
//! This crate provides:
//! - Task decomposition into sub-tasks
//! - Plan generation with dependency graphs
//! - Agent assignment strategies
//! - Complexity estimation
//!
//! ## Plan Mode
//!
//! When plan mode is enabled, user requests are converted to structured
//! plans before execution begins:
//!
//! ```text
//! User Request: "Add user authentication"
//!           │
//!           ▼
//!   ┌───────────────────┐
//!   │   TaskPlanner     │
//!   │ ┌───────────────┐ │
//!   │ │  Decomposer   │ │ → Breaks into sub-tasks
//!   │ ├───────────────┤ │
//!   │ │   Analyzer    │ │ → Estimates complexity
//!   │ ├───────────────┤ │
//!   │ │   Assigner    │ │ → Maps to agent roles
//!   │ └───────────────┘ │
//!   └─────────┬─────────┘
//!             │
//!             ▼
//!     ┌───────────────┐
//!     │   TaskPlan    │
//!     │  Steps: 5     │
//!     │  Agents: 3    │
//!     │  Est: 50k tok │
//!     └───────────────┘
//! ```
//!
//! ## Example
//!
//! ```rust,ignore
//! use ambush::{TaskPlanner, PlanConfig};
//!
//! let config = PlanConfig::default();
//! let planner = TaskPlanner::new(config);
//!
//! let plan = planner.plan("Add user authentication to the app").await?;
//! println!("Generated {} steps", plan.steps.len());
//! ```

pub mod planner;
pub mod decomposer;
pub mod analyzer;
pub mod assigner;
pub mod types;
pub mod error;

pub use planner::TaskPlanner;
pub use decomposer::TaskDecomposer;
pub use analyzer::ComplexityAnalyzer;
pub use assigner::AgentAssigner;
pub use types::*;
pub use error::PlannerError;

// Re-export protocol types
pub use warhorn::{TaskPlan, PlanStep, PlanGranularity, StepComplexity, AgentRole};
