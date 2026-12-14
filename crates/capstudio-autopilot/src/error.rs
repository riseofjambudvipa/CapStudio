// SPDX-License-Identifier: Apache-2.0

//! Typed error definitions for the autonomous creator pipeline orchestrator.

use thiserror::Error;

/// Result alias for all `capstudio-autopilot` operations.
pub type AutopilotResult<T> = Result<T, AutopilotError>;

/// Errors returned during pipeline validation, stage execution, budget enforcement, or approval.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum AutopilotError {
    /// Job specification contains empty fields or invalid duration/budget bounds.
    #[error("invalid autopilot job specification: {reason}")]
    InvalidJobSpec { reason: &'static str },

    /// Attempted to approve or transition a job before mandatory preceding stages completed.
    #[error("invalid stage transition: {reason}")]
    InvalidStageTransition { reason: &'static str },

    /// Cumulative LLM token usage exceeded the job's hard budget ceiling.
    #[error("LLM token budget exceeded: used {used_tokens} > max {max_tokens}")]
    TokenBudgetExceeded { used_tokens: u32, max_tokens: u32 },

    /// An individual pipeline stage failed and can be retried from the last checkpoint.
    #[error("stage '{stage}' failed: {reason}")]
    StageExecutionFailed { stage: &'static str, reason: String },
}
