// SPDX-License-Identifier: Apache-2.0

//! Declarative Code-to-Video Scene IR for kinetic typography, animated charts, stickman actors,
//! and allowlisted WGSL post-effects.

use serde::{Deserialize, Serialize};

use crate::easing::MotionCurve;

/// Allowlisted built-in WGSL post-processing shader identifiers.
pub const ALLOWED_WGSL_EFFECTS: &[&str] = &[
    "chroma_key_despill",
    "oklab_color_match",
    "virtual_relight_2_5d",
    "gaussian_bloom",
    "film_grain",
];

/// A single labeled bar in an animated data chart.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartDatum {
    pub label: String,
    pub target_value: f32,
}

/// Procedural gesture preset for a Blender-free stickman/roundfolk actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StickmanGesture {
    ExplainPointRight,
    WalkCycle,
    Celebrate,
}

/// Typed procedural element placed on a Code-to-Video scene timeline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ElementKind {
    KineticTypography {
        words: Vec<String>,
        highlight_color_hex: String,
        sfx_trigger_per_word: bool,
        curve: MotionCurve,
    },
    AnimatedBarChart {
        title: String,
        series: Vec<ChartDatum>,
        curve: MotionCurve,
    },
    StickmanActor {
        gesture: StickmanGesture,
        cycles: f32,
    },
    WgslPostEffect {
        shader_id: String,
        intensity: f32,
    },
}

/// Single timed element inside a Code-to-Video scene program (exact integer frame bounds).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneElement {
    pub id: String,
    pub z_index: i32,
    pub start_frame: u64,
    pub end_frame: u64,
    pub kind: ElementKind,
}

/// Complete declarative Code-to-Video program compiled deterministically in pure Rust.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneProgram {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub total_frames: u64,
    pub elements: Vec<SceneElement>,
}
