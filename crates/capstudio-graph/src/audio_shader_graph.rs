// SPDX-License-Identifier: Apache-2.0

//! Sandboxed `petgraph` + `rhai` (`MAX_OPS = 4096`) audio-reactive expression
//! graph mapping FFT/onset/RMS drivers to WGSL shader uniforms (`M38.2`).

use std::collections::{BTreeMap, BTreeSet};

use compact_str::CompactString;

use crate::dag::{EvaluationGraph, NodeKind};
use crate::error::{GraphError, GraphResult};
use crate::expression::KeyframeExpressionEvaluator;

/// Hard Rhai VM operation ceiling for audio-reactive shader expressions.
pub const AUDIO_SHADER_MAX_OPS: u64 = 4_096;

const AUDIO_DRIVER_KEYS: [&str; 6] = ["bass", "mid", "high", "rms", "onset", "beat_phase"];

/// Frame-aligned audio analysis drivers fed into the reactive shader DAG.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioDriverSnapshot {
    /// Timeline playback timestamp in seconds (`>= 0.0`).
    pub time_sec: f64,
    /// Low-frequency bass energy in `[0.0, 1.0]`.
    pub bass: f64,
    /// Mid-band vocal/harmonic energy in `[0.0, 1.0]`.
    pub mid: f64,
    /// High-frequency transient energy in `[0.0, 1.0]`.
    pub high: f64,
    /// Root-mean-square loudness envelope in `[0.0, 1.0]`.
    pub rms: f64,
    /// Spectral-flux onset impulse in `[0.0, 1.0]`.
    pub onset: f64,
    /// Normalized bar/beat phase in `[0.0, 1.0]`.
    pub beat_phase: f64,
}

impl AudioDriverSnapshot {
    /// Validates finite bounds across all audio drivers.
    pub fn validate(&self) -> GraphResult<()> {
        let fields = [
            ("time_sec", self.time_sec, 0.0, 1e7),
            ("bass", self.bass, 0.0, 1.0),
            ("mid", self.mid, 0.0, 1.0),
            ("high", self.high, 0.0, 1.0),
            ("rms", self.rms, 0.0, 1.0),
            ("onset", self.onset, 0.0, 1.0),
            ("beat_phase", self.beat_phase, 0.0, 1.0),
        ];
        for (name, val, min, max) in fields {
            if !val.is_finite() || val < min || val > max {
                return Err(GraphError::NonFiniteResult(CompactString::from(name)));
            }
        }
        Ok(())
    }
}

/// Resolved WGSL-ready uniform values emitted by [`AudioShaderGraph::evaluate`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReactiveUniformPack {
    /// Scale multiplier `[0.5, 2.0]` (identity `1.0`).
    pub pulse_scale: f32,
    /// Additive bloom/glow gain `[0.0, 2.0]` (identity `0.0`).
    pub glow_intensity: f32,
    /// Chromatic RGB shift `[0.0, 0.08]` (identity `0.0`).
    pub chroma_shift: f32,
    /// Hue rotation in radians `[-PI, PI]` (identity `0.0`).
    pub hue_rotate_rad: f32,
    /// Whether the pass is strictly bypassed (`0-LSB` identity).
    pub bypass: bool,
}

/// Directed acyclic graph of sandboxed Rhai expressions driving WGSL uniforms.
pub struct AudioShaderGraph {
    dag: EvaluationGraph,
    expression_nodes: BTreeSet<CompactString>,
    uniform_targets: BTreeMap<CompactString, CompactString>,
}

impl Default for AudioShaderGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioShaderGraph {
    /// Creates an empty audio-reactive shader graph with `MAX_OPS = 4096`.
    #[must_use]
    pub fn new() -> Self {
        let mut dag = EvaluationGraph::new(KeyframeExpressionEvaluator::new(AUDIO_SHADER_MAX_OPS));
        for key in AUDIO_DRIVER_KEYS {
            let _ = dag.add_node(key, NodeKind::Constant(0.0));
        }
        Self {
            dag,
            expression_nodes: BTreeSet::new(),
            uniform_targets: BTreeMap::new(),
        }
    }

    /// Registers a named Rhai expression node in the DAG and wires audio driver inputs.
    pub fn add_expression_node(
        &mut self,
        node_id: &str,
        expression: &str,
    ) -> GraphResult<()> {
        if expression.trim().is_empty() {
            return Err(GraphError::InvalidExpression(
                "expression node cannot be empty".into(),
            ));
        }
        if AUDIO_DRIVER_KEYS.contains(&node_id) {
            return Err(GraphError::DuplicateNode(CompactString::from(node_id)));
        }
        self.dag
            .add_node(node_id, NodeKind::Expression(expression.to_string()))?;
        for driver in AUDIO_DRIVER_KEYS {
            self.dag.add_dependency(driver, node_id)?;
        }
        self.expression_nodes.insert(CompactString::from(node_id));
        Ok(())
    }

    /// Wires `upstream -> downstream` dependency; fails closed on cycles.
    pub fn connect(&mut self, upstream: &str, downstream: &str) -> GraphResult<()> {
        self.dag.add_dependency(upstream, downstream)
    }

    /// Binds an evaluated graph node to one of the WGSL uniform outputs:
    /// `pulse_scale`, `glow_intensity`, `chroma_shift`, or `hue_rotate_rad`.
    pub fn bind_uniform(&mut self, uniform_name: &str, node_id: &str) -> GraphResult<()> {
        match uniform_name {
            "pulse_scale" | "glow_intensity" | "chroma_shift" | "hue_rotate_rad" => {}
            _ => {
                return Err(GraphError::InvalidExpression(format!(
                    "unsupported WGSL reactive uniform `{uniform_name}`"
                )));
            }
        }
        if !self.expression_nodes.contains(node_id) {
            return Err(GraphError::MissingNode(CompactString::from(node_id)));
        }
        self.uniform_targets.insert(
            CompactString::from(uniform_name),
            CompactString::from(node_id),
        );
        Ok(())
    }

    /// Evaluates the DAG in topological order for `drivers` and returns clamped WGSL uniforms.
    pub fn evaluate(&mut self, drivers: &AudioDriverSnapshot) -> GraphResult<ReactiveUniformPack> {
        drivers.validate()?;
        self.dag.set_constant("bass", drivers.bass)?;
        self.dag.set_constant("mid", drivers.mid)?;
        self.dag.set_constant("high", drivers.high)?;
        self.dag.set_constant("rms", drivers.rms)?;
        self.dag.set_constant("onset", drivers.onset)?;
        self.dag.set_constant("beat_phase", drivers.beat_phase)?;

        let mut resolved: BTreeMap<CompactString, f64> = BTreeMap::new();
        for node_id in &self.expression_nodes {
            let val = self.dag.evaluate(node_id, drivers.time_sec)?;
            if !val.is_finite() {
                return Err(GraphError::NonFiniteResult(node_id.clone()));
            }
            resolved.insert(node_id.clone(), val);
        }

        let read_or = |uniform: &str, default: f64| -> f64 {
            self.uniform_targets
                .get(uniform)
                .and_then(|node| resolved.get(node).copied())
                .unwrap_or(default)
        };

        let pulse_scale = read_or("pulse_scale", 1.0).clamp(0.5, 2.0) as f32;
        let glow_intensity = read_or("glow_intensity", 0.0).clamp(0.0, 2.0) as f32;
        let chroma_shift = read_or("chroma_shift", 0.0).clamp(0.0, 0.08) as f32;
        let hue_rotate_rad =
            read_or("hue_rotate_rad", 0.0).clamp(-std::f64::consts::PI, std::f64::consts::PI)
                as f32;

        let bypass = (pulse_scale - 1.0).abs() < 1e-6
            && glow_intensity.abs() < 1e-6
            && chroma_shift.abs() < 1e-6
            && hue_rotate_rad.abs() < 1e-6;

        Ok(ReactiveUniformPack {
            pulse_scale,
            glow_intensity,
            chroma_shift,
            hue_rotate_rad,
            bypass,
        })
    }
}
