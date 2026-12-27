// SPDX-License-Identifier: Apache-2.0

//! Clean-room parametric 9:16 visual archetypes compiling into deterministic `SceneProgram`
//! and `ChoreographyTrack` specs with anti-slop validation.

use serde::{Deserialize, Serialize};

use crate::choreography::{
    ChoreographyNode, ChoreographyTrack, EntranceKind, ExitKind, VROLL_SAFE_X_MAX,
    VROLL_SAFE_X_MIN, VROLL_SAFE_Y_MAX, VROLL_SAFE_Y_MIN, parallel, sequence, stagger,
};
use crate::compiler::CompiledSceneProgram;
use crate::easing::MotionCurve;
use crate::error::{Code2VideoError, Code2VideoResult};
use crate::scene_ir::{ChartDatum, ElementKind, SceneElement, SceneProgram, StickmanGesture};

const VERTICAL_WIDTH: u32 = 1080;
const VERTICAL_HEIGHT: u32 = 1920;
const SAFE_CENTER_X: f32 = (VROLL_SAFE_X_MIN + VROLL_SAFE_X_MAX) * 0.5;
const SAFE_CENTER_Y: f32 = (VROLL_SAFE_Y_MIN + VROLL_SAFE_Y_MAX) * 0.5;

/// Parametric 9:16 Code2Video visual archetype presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchetypeKind {
    ExplodedBreakdown6Layer,
    LockstepGrowthGraph,
    BinaryHairlineTree,
    FlatVectorScaleCompare,
    BlockyStoryRig,
}

/// Request payload used to compile a parametric 9:16 visual archetype.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArchetypeRequest {
    pub kind: ArchetypeKind,
    pub title: String,
    pub labels: Vec<String>,
    pub values: Vec<f64>,
    pub duration_sec: f32,
    pub fps: u32,
    pub accent_hex: String,
}

/// Deterministic compiled output produced by [`compile_archetype`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArchetypeCompiledSpec {
    pub kind: ArchetypeKind,
    pub program: SceneProgram,
    pub track: ChoreographyTrack,
    pub contact_sheet_times_sec: Vec<f64>,
    pub anti_slop_verified: bool,
}

/// Validates anti-slop invariants and compiles an [`ArchetypeRequest`] into a deterministic
/// 1080x1920 `SceneProgram`, `ChoreographyTrack`, and 4 evenly spaced contact-sheet timestamps.
pub fn compile_archetype(req: &ArchetypeRequest) -> Code2VideoResult<ArchetypeCompiledSpec> {
    validate_request(req)?;
    let total_frames = ((req.duration_sec * req.fps as f32).round() as u64).max(1);
    let words: Vec<String> = req.title.split_whitespace().map(str::to_owned).collect();
    let spring = MotionCurve::AnalyticalSpring { stiffness: 240.0, damping: 22.0, mass: 1.0 };

    let (elements, track) = match req.kind {
        ArchetypeKind::ExplodedBreakdown6Layer => {
            let els = vec![
                caption_el("title_captions", 20, total_frames, words, &req.accent_hex, true, spring),
                chart_el(
                    "layer_stack_chart",
                    10,
                    total_frames,
                    &req.title,
                    build_series(&req.labels, &req.values, &["L1", "L2", "L3", "L4", "L5", "L6"]),
                    MotionCurve::EaseOutExpo,
                ),
                fx_el("bloom_pass", 30, total_frames, "gaussian_bloom", 0.25),
            ];
            let step = (total_frames / 12).max(1);
            let nodes = (0..6)
                .map(|i| {
                    let y = VROLL_SAFE_Y_MIN + (i as f32 / 5.0) * (VROLL_SAFE_Y_MAX - VROLL_SAFE_Y_MIN);
                    let dur = total_frames.saturating_sub(step.saturating_mul(i as u64)).max(1);
                    node(format!("layer_{}", i + 1), dur, SAFE_CENTER_X, y, spring, EntranceKind::SlideUp, ExitKind::FadeOut)
                })
                .collect();
            (els, stagger(req.fps, true, nodes, step))
        }
        ArchetypeKind::LockstepGrowthGraph => {
            let els = vec![
                chart_el(
                    "growth_chart",
                    10,
                    total_frames,
                    &req.title,
                    build_series(&req.labels, &req.values, &[]),
                    MotionCurve::EaseOutCubic,
                ),
                caption_el("growth_title", 20, total_frames, words, &req.accent_hex, false, spring),
            ];
            let nodes = vec![
                node("growth_title", total_frames, SAFE_CENTER_X, VROLL_SAFE_Y_MIN + 0.05, MotionCurve::EaseOutCubic, EntranceKind::FadeIn, ExitKind::FadeOut),
                node("growth_chart", total_frames, SAFE_CENTER_X, SAFE_CENTER_Y, MotionCurve::EaseOutExpo, EntranceKind::WipeRight, ExitKind::FadeOut),
            ];
            (els, parallel(req.fps, true, nodes))
        }
        ArchetypeKind::BinaryHairlineTree => {
            let els = vec![
                caption_el("tree_title", 20, total_frames, words, &req.accent_hex, true, MotionCurve::EaseInOutCubic),
                chart_el(
                    "tree_branches",
                    10,
                    total_frames,
                    &req.title,
                    build_series(&req.labels, &req.values, &["Root", "Left", "Right"]),
                    spring,
                ),
            ];
            let step = (total_frames / 6).max(1);
            let sub = total_frames.saturating_sub(step).max(1);
            let nodes = vec![
                node("tree_root", total_frames, SAFE_CENTER_X, VROLL_SAFE_Y_MIN + 0.08, spring, EntranceKind::PopSpring, ExitKind::FadeOut),
                node("tree_left", sub, VROLL_SAFE_X_MIN + 0.08, SAFE_CENTER_Y, MotionCurve::EaseOutCubic, EntranceKind::SlideLeft, ExitKind::FadeOut),
                node("tree_right", sub, VROLL_SAFE_X_MAX - 0.08, SAFE_CENTER_Y, MotionCurve::EaseOutCubic, EntranceKind::SlideUp, ExitKind::FadeOut),
            ];
            (els, stagger(req.fps, true, nodes, step))
        }
        ArchetypeKind::FlatVectorScaleCompare => {
            let back = MotionCurve::EaseOutBack { overshoot: 1.2 };
            let els = vec![
                chart_el(
                    "compare_chart",
                    10,
                    total_frames,
                    &req.title,
                    build_series(&req.labels, &req.values, &["Baseline", "Scaled"]),
                    back,
                ),
                caption_el("compare_title", 20, total_frames, words, &req.accent_hex, false, spring),
            ];
            let half = (total_frames / 2).max(1);
            let nodes = vec![
                node("scale_a", half, VROLL_SAFE_X_MIN + 0.10, SAFE_CENTER_Y, back, EntranceKind::PopSpring, ExitKind::ShrinkOut),
                node("scale_b", total_frames.saturating_sub(half).max(1), VROLL_SAFE_X_MAX - 0.10, SAFE_CENTER_Y, back, EntranceKind::PopSpring, ExitKind::FadeOut),
            ];
            (els, sequence(req.fps, true, nodes, 0))
        }
        ArchetypeKind::BlockyStoryRig => {
            let els = vec![
                SceneElement {
                    id: "story_host".to_owned(),
                    z_index: 15,
                    start_frame: 0,
                    end_frame: total_frames,
                    kind: ElementKind::StickmanActor {
                        gesture: StickmanGesture::ExplainPointRight,
                        cycles: (req.duration_sec * 0.5).max(1.0),
                    },
                },
                caption_el("story_captions", 25, total_frames, words, &req.accent_hex, true, spring),
                fx_el("story_grain", 30, total_frames, "film_grain", 0.12),
            ];
            let nodes = vec![
                node("story_host", total_frames, SAFE_CENTER_X, SAFE_CENTER_Y + 0.08, spring, EntranceKind::SlideUp, ExitKind::SlideDown),
                node("story_captions", total_frames, SAFE_CENTER_X, VROLL_SAFE_Y_MIN + 0.08, MotionCurve::EaseOutCubic, EntranceKind::FadeIn, ExitKind::FadeOut),
            ];
            (els, parallel(req.fps, true, nodes))
        }
    };

    let program = SceneProgram {
        width: VERTICAL_WIDTH,
        height: VERTICAL_HEIGHT,
        fps: req.fps,
        total_frames,
        elements,
    };
    let _ = CompiledSceneProgram::compile(&program)?;
    let d = f64::from(req.duration_sec);
    Ok(ArchetypeCompiledSpec {
        kind: req.kind,
        program,
        track,
        contact_sheet_times_sec: vec![d * 0.10, d * 0.35, d * 0.65, d * 0.90],
        anti_slop_verified: true,
    })
}

fn validate_request(req: &ArchetypeRequest) -> Code2VideoResult<()> {
    let invalid_el = |id: &str, reason| Err(Code2VideoError::InvalidElement { element_id: id.to_owned(), reason });
    if req.title.trim().is_empty() {
        return invalid_el("archetype_title", "archetype title must not be empty");
    }
    if req.title.contains('—') || req.labels.iter().any(|l| l.contains('—')) {
        return invalid_el("archetype_text", "anti-slop check rejected raw em-dash in title or labels");
    }
    if !req.duration_sec.is_finite() || !(1.0..=180.0).contains(&req.duration_sec) {
        return Err(Code2VideoError::InvalidTiming { reason: "archetype duration_sec must be in 1.0..=180.0" });
    }
    if !(24..=60).contains(&req.fps) {
        return Err(Code2VideoError::InvalidTiming { reason: "archetype fps must be in 24..=60" });
    }
    let hex = req.accent_hex.as_bytes();
    if !(hex.len() == 7 && hex[0] == b'#' && hex[1..].iter().all(u8::is_ascii_hexdigit)) {
        return invalid_el("accent_hex", "accent_hex must be a #RRGGBB hex color");
    }
    if req.values.iter().any(|v| !v.is_finite() || *v < 0.0) {
        return invalid_el("archetype_values", "archetype values must be finite and non-negative");
    }
    if req.kind == ArchetypeKind::LockstepGrowthGraph && req.values.is_empty() {
        return invalid_el("lockstep_growth_graph", "LockstepGrowthGraph requires non-empty verified values");
    }
    Ok(())
}

fn caption_el(
    id: &str,
    z_index: i32,
    end_frame: u64,
    words: Vec<String>,
    accent_hex: &str,
    sfx_trigger_per_word: bool,
    curve: MotionCurve,
) -> SceneElement {
    SceneElement {
        id: id.to_owned(),
        z_index,
        start_frame: 0,
        end_frame,
        kind: ElementKind::KineticTypography {
            words,
            highlight_color_hex: accent_hex.to_owned(),
            sfx_trigger_per_word,
            curve,
        },
    }
}

fn chart_el(
    id: &str,
    z_index: i32,
    end_frame: u64,
    title: &str,
    series: Vec<ChartDatum>,
    curve: MotionCurve,
) -> SceneElement {
    SceneElement {
        id: id.to_owned(),
        z_index,
        start_frame: 0,
        end_frame,
        kind: ElementKind::AnimatedBarChart { title: title.to_owned(), series, curve },
    }
}

fn fx_el(id: &str, z_index: i32, end_frame: u64, shader_id: &str, intensity: f32) -> SceneElement {
    SceneElement {
        id: id.to_owned(),
        z_index,
        start_frame: 0,
        end_frame,
        kind: ElementKind::WgslPostEffect { shader_id: shader_id.to_owned(), intensity },
    }
}

fn node(
    id: impl Into<String>,
    duration_frames: u64,
    base_x: f32,
    base_y: f32,
    curve: MotionCurve,
    entrance: EntranceKind,
    exit: ExitKind,
) -> ChoreographyNode {
    ChoreographyNode {
        id: id.into(),
        start_frame: 0,
        duration_frames: duration_frames.max(1),
        base_x,
        base_y,
        curve,
        entrance,
        exit,
        safe_zone_clamp: true,
    }
}

fn build_series(labels: &[String], values: &[f64], fallback_labels: &[&str]) -> Vec<ChartDatum> {
    if values.is_empty() {
        return fallback_labels
            .iter()
            .enumerate()
            .map(|(i, lbl)| ChartDatum {
                label: labels.get(i).filter(|s| !s.trim().is_empty()).cloned().unwrap_or_else(|| (*lbl).to_owned()),
                target_value: (i + 1) as f32 * 10.0,
            })
            .collect();
    }
    values
        .iter()
        .enumerate()
        .map(|(i, &val)| ChartDatum {
            label: labels.get(i).filter(|s| !s.trim().is_empty()).cloned().unwrap_or_else(|| format!("S{}", i + 1)),
            target_value: val as f32,
        })
        .collect()
}
