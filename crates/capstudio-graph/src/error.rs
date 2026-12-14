// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Evaluation Graph & Expression Error Types
// Module:      crates/capstudio-graph/src/error.rs
// Purpose:     Typed error variants for incremental DAG evaluation and
//              sandboxed Rhai keyframe expression execution.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  All cycle, missing-node, sandbox, and NaN/Inf errors fail closed.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use compact_str::CompactString;
use thiserror::Error;

/// Result alias for `capstudio-graph` operations.
pub type GraphResult<T> = Result<T, GraphError>;

/// Errors returned by [`crate::EvaluationGraph`] and [`crate::KeyframeExpressionEvaluator`].
#[derive(Debug, Error)]
pub enum GraphError {
    /// Adding an edge would introduce a cycle into the DAG.
    #[error("cycle detected between '{from}' and '{to}'")]
    CycleDetected {
        /// Source node identifier.
        from: CompactString,
        /// Destination node identifier.
        to: CompactString,
    },

    /// Referenced node does not exist in the graph.
    #[error("missing node '{0}'")]
    MissingNode(CompactString),

    /// Duplicate node identifier was registered.
    #[error("duplicate node '{0}'")]
    DuplicateNode(CompactString),

    /// Expression failed syntax validation or sandbox policy (e.g., loops forbidden).
    #[error("invalid expression: {0}")]
    InvalidExpression(String),

    /// Expression exceeded the deterministic operation budget.
    #[error("expression exceeded max operations limit")]
    OperationLimitExceeded,

    /// Expression or node evaluated to `NaN` or `±Infinity`.
    #[error("non-finite numeric result in node '{0}'")]
    NonFiniteResult(CompactString),
}
