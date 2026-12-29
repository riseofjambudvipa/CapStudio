// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Sandboxed Keyframe Expression Evaluator
// Module:      crates/capstudio-graph/src/expression.rs
// Purpose:     Deterministic, zero-I/O Rhai expression sandbox for timeline
//              keyframe automation with hard operation caps and disabled loops.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  Looping disabled (`set_allow_looping(false)`), strict operation
//              and depth limits, finite `f64` outputs only.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use compact_str::CompactString;
use rhai::{Dynamic, Engine, EvalAltResult, Scope};

use crate::error::{GraphError, GraphResult};

/// Default maximum Rhai VM operations allowed per expression evaluation.
pub const DEFAULT_MAX_OPERATIONS: u64 = 2_000;

/// Sandboxed Rhai evaluator for CapStudio keyframe expressions.
pub struct KeyframeExpressionEvaluator {
    engine: Engine,
}

impl Default for KeyframeExpressionEvaluator {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_OPERATIONS)
    }
}

impl KeyframeExpressionEvaluator {
    /// Creates a hardened Rhai evaluator with looping disabled and a strict
    /// operation ceiling (`max_operations`).
    #[must_use]
    pub fn new(max_operations: u64) -> Self {
        let mut engine = Engine::new_raw();
        engine.set_max_operations(max_operations);
        engine.set_allow_looping(false);
        engine.set_max_expr_depths(32, 16);
        engine.set_max_string_size(1024);
        engine.set_max_array_size(64);
        engine.set_max_call_levels(8);

        register_pure_math(&mut engine);
        Self { engine }
    }

    /// Evaluates a keyframe expression against named `f64` bindings and time `t`.
    pub fn eval_f64(
        &self,
        node_name: &str,
        expr: &str,
        t: f64,
        bindings: &[(CompactString, f64)],
    ) -> GraphResult<f64> {
        if expr.trim().is_empty() {
            return Err(GraphError::InvalidExpression(
                "expression cannot be empty".into(),
            ));
        }
        if expr.len() > 4096 {
            return Err(GraphError::InvalidExpression(
                "expression exceeds 4096-byte safety ceiling".into(),
            ));
        }

        let mut scope = Scope::new();
        scope.push_constant("t", t);
        for (name, value) in bindings {
            scope.push_constant(name.as_str(), *value);
        }

        let raw: Dynamic = self
            .engine
            .eval_with_scope::<Dynamic>(&mut scope, expr)
            .map_err(|err| map_rhai_error(*err))?;

        let value = if let Ok(v) = raw.as_float() {
            v
        } else if let Ok(v) = raw.as_int() {
            v as f64
        } else {
            return Err(GraphError::InvalidExpression(format!(
                "expected numeric result, got '{}'",
                raw.type_name()
            )));
        };

        if !value.is_finite() {
            return Err(GraphError::NonFiniteResult(CompactString::new(node_name)));
        }
        Ok(value)
    }
}

fn register_pure_math(engine: &mut Engine) {
    engine.register_fn("abs", f64::abs);
    engine.register_fn("sin", f64::sin);
    engine.register_fn("cos", f64::cos);
    engine.register_fn("sqrt", f64::sqrt);
    engine.register_fn("floor", f64::floor);
    engine.register_fn("ceil", f64::ceil);
    engine.register_fn("min", f64::min);
    engine.register_fn("max", f64::max);
    engine.register_fn("clamp", |x: f64, lo: f64, hi: f64| {
        if !x.is_finite() || !lo.is_finite() || !hi.is_finite() || lo > hi {
            f64::NAN
        } else {
            x.clamp(lo, hi)
        }
    });
    engine.register_fn("lerp", |a: f64, b: f64, t: f64| a + (b - a) * t);
    engine.register_fn("smoothstep", |edge0: f64, edge1: f64, x: f64| {
        if (edge1 - edge0).abs() < f64::EPSILON {
            return 0.0;
        }
        let u = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    });
    engine.register_fn("+", |a: f64, b: f64| a + b);
    engine.register_fn("-", |a: f64, b: f64| a - b);
    engine.register_fn("*", |a: f64, b: f64| a * b);
    engine.register_fn("/", |a: f64, b: f64| a / b);
    engine.register_fn("+", |a: i64, b: i64| a.saturating_add(b));
    engine.register_fn("-", |a: i64, b: i64| a.saturating_sub(b));
    engine.register_fn("*", |a: i64, b: i64| a.saturating_mul(b));
    engine.register_fn("+", |a: f64, b: i64| a + (b as f64));
    engine.register_fn("+", |a: i64, b: f64| (a as f64) + b);
    engine.register_fn("-", |a: f64, b: i64| a - (b as f64));
    engine.register_fn("-", |a: i64, b: f64| (a as f64) - b);
    engine.register_fn("*", |a: f64, b: i64| a * (b as f64));
    engine.register_fn("*", |a: i64, b: f64| (a as f64) * b);
    engine.register_fn("/", |a: f64, b: i64| a / (b as f64));
    engine.register_fn("/", |a: i64, b: f64| (a as f64) / b);
    engine.register_fn("-", |a: f64| -a);
    engine.register_fn("-", |a: i64| a.saturating_neg());
}

fn map_rhai_error(err: EvalAltResult) -> GraphError {
    match err {
        EvalAltResult::ErrorTooManyOperations(_) => GraphError::OperationLimitExceeded,
        other => GraphError::InvalidExpression(other.to_string()),
    }
}
