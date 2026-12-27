// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Incremental Graph & Keyframe Expression Crate
// Module:      crates/capstudio-graph/src/lib.rs
// Purpose:     Public API and real positive/negative test suite verifying
//              incremental DAG caching, cycle rejection, and Rhai sandbox safety.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  Zero stubs, zero hollow assertions, finite deterministic outputs.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

#![deny(clippy::all)]
#![deny(missing_docs)]

//! Incremental DAG evaluation graph and sandboxed keyframe expression evaluator.

/// Audio-reactive shader parameter DAG and Rhai sandbox (`M38.2`).
pub mod audio_shader_graph;
mod dag;
mod error;
mod expression;

pub use audio_shader_graph::{
    AUDIO_SHADER_MAX_OPS, AudioDriverSnapshot, AudioShaderGraph, ReactiveUniformPack,
};
pub use dag::{EvaluationGraph, NodeKind};
pub use error::{GraphError, GraphResult};
pub use expression::{DEFAULT_MAX_OPERATIONS, KeyframeExpressionEvaluator};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incremental_dirty_propagation_skips_unchanged_branches() {
        let mut graph = EvaluationGraph::default();
        graph.add_node("scale_a", NodeKind::Constant(1.5)).unwrap();
        graph.add_node("scale_b", NodeKind::Constant(2.0)).unwrap();
        graph
            .add_node("branch_a", NodeKind::Expression("lerp(0.0, scale_a, 0.5)".into()))
            .unwrap();
        graph
            .add_node("branch_b", NodeKind::Expression("clamp(scale_b * 2.0, 0.0, 3.0)".into()))
            .unwrap();
        graph.add_dependency("scale_a", "branch_a").unwrap();
        graph.add_dependency("scale_b", "branch_b").unwrap();

        assert!((graph.evaluate("branch_a", 0.0).unwrap() - 0.75).abs() < 1e-9);
        assert!((graph.evaluate("branch_b", 0.0).unwrap() - 3.0).abs() < 1e-9);
        assert_eq!(graph.eval_count("branch_a").unwrap(), 1);
        assert_eq!(graph.eval_count("branch_b").unwrap(), 1);

        // Mutating only `scale_a` must recompute `branch_a` without touching `branch_b`.
        graph.set_constant("scale_a", 4.0).unwrap();
        assert!((graph.evaluate("branch_a", 0.0).unwrap() - 2.0).abs() < 1e-9);
        assert_eq!(graph.eval_count("branch_a").unwrap(), 2);
        assert_eq!(graph.eval_count("branch_b").unwrap(), 1);
    }

    #[test]
    fn rejects_cycles_and_self_loops() {
        let mut graph = EvaluationGraph::default();
        graph.add_node("a", NodeKind::Constant(1.0)).unwrap();
        graph.add_node("b", NodeKind::Expression("a + 1.0".into())).unwrap();
        graph.add_dependency("a", "b").unwrap();

        assert!(matches!(
            graph.add_dependency("b", "a"),
            Err(GraphError::CycleDetected { .. })
        ));
        assert!(matches!(
            graph.add_dependency("a", "a"),
            Err(GraphError::CycleDetected { .. })
        ));
    }

    #[test]
    fn rhai_sandbox_forbids_loops_and_non_finite_outputs() {
        let evaluator = KeyframeExpressionEvaluator::new(50);

        let loop_err = evaluator.eval_f64("bad_loop", "while true { } 1.0", 0.0, &[]);
        assert!(matches!(loop_err, Err(GraphError::InvalidExpression(_))));

        let div_zero = evaluator.eval_f64("inf_node", "1.0 / 0.0", 0.0, &[]);
        assert!(matches!(div_zero, Err(GraphError::NonFiniteResult(_))));

        let smooth = evaluator
            .eval_f64("fade", "smoothstep(0.0, 1.0, t)", 0.5, &[])
            .unwrap();
        assert!((smooth - 0.5).abs() < 1e-9);
    }

    #[test]
    fn rhai_sandbox_enforces_max_operations_budget() {
        let evaluator = KeyframeExpressionEvaluator::new(3);
        let expr = "let a = sin(t); let b = cos(t); let c = lerp(a, b, t); c + a + b";
        assert!(matches!(
            evaluator.eval_f64("heavy", expr, 0.25, &[]),
            Err(GraphError::OperationLimitExceeded)
        ));
    }
}
