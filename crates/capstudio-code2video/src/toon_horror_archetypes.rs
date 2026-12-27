// SPDX-License-Identifier: Apache-2.0

//! Stepped on-2s/on-3s motion quantization, per-entity deterministic seed hashing,
//! triple-order determinism verification gate, and 4 clean-room 9:16 visual archetypes
//! for toon, clue-insert, tech-horror, and folk-art parallax storytelling.

use serde::{Deserialize, Serialize};

use crate::choreography::{
    ChoreographyNode, ChoreographyTrack, ContactSheetFrame, EntranceKind, ExitKind, Transform2D,
    VROLL_SAFE_X_MAX, VROLL_SAFE_X_MIN, VROLL_SAFE_Y_MAX, VROLL_SAFE_Y_MIN, parallel,
    sample_contact_sheet, stagger,
};
use crate::compiler::CompiledSceneProgram;
use crate::easing::MotionCurve;
use crate::error::{Code2VideoError, Code2VideoResult};
use crate::scene_ir::{
    ALLOWED_WGSL_EFFECTS, ChartDatum, ElementKind, SceneElement, SceneProgram, StickmanGesture,
};

const VERTICAL_WIDTH: u32 = 1080;
const VERTICAL_HEIGHT: u32 = 1920;
const SAFE_CENTER_X: f32 = (VROLL_SAFE_X_MIN + VROLL_SAFE_X_MAX) * 0.5;
const SAFE_CENTER_Y: f32 = (VROLL_SAFE_Y_MIN + VROLL_SAFE_Y_MAX) * 0.5;
const END_CLAMP_EPS: f64 = 1e-4;
const FNV1A_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Quantizes `time_sec` onto stepped "on-2s / on-3s" holds within `[0, duration_sec)`.
pub fn quantize_stepped_time(time_sec: f64, step_fps: u32, duration_sec: f64) -> Code2VideoResult<f64> {
    if step_fps == 0 {
        return Err(Code2VideoError::InvalidTiming { reason: "character step_fps must be strictly positive" });
    }
    if !time_sec.is_finite() {
        return Err(Code2VideoError::InvalidTiming { reason: "time_sec must be finite" });
    }
    if !duration_sec.is_finite() || duration_sec <= 0.0 {
        return Err(Code2VideoError::InvalidTiming { reason: "duration_sec must be finite and strictly positive" });
    }
    let clamped = time_sec.clamp(0.0, (duration_sec - END_CLAMP_EPS).max(0.0));
    let step_f = f64::from(step_fps);
    Ok((clamped * step_f).floor() / step_f)
}

/// Derives a pure, deterministic FNV-1a 64-bit seed per `(scene_id, entity_id, stepped_frame)`.
#[must_use]
pub fn derive_entity_frame_seed(scene_id: &str, entity_id: &str, stepped_frame: u64) -> u64 {
    let mut hash = FNV1A_OFFSET_BASIS;
    for byte in scene_id.as_bytes() { hash = fnv1a_byte(hash, *byte); }
    hash = fnv1a_byte(hash, 0xff);
    for byte in entity_id.as_bytes() { hash = fnv1a_byte(hash, *byte); }
    hash = fnv1a_byte(hash, 0xff);
    for byte in stepped_frame.to_le_bytes() { hash = fnv1a_byte(hash, byte); }
    hash
}

#[inline]
const fn fnv1a_byte(hash: u64, byte: u8) -> u64 {
    (hash ^ (byte as u64)).wrapping_mul(FNV1A_PRIME)
}

/// Report returned by [`verify_render_determinism`] after triple-order bit-level comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeterminismGateReport {
    pub checked_timestamps: usize,
    pub sequential_vs_jumped_identical: bool,
    pub sequential_vs_fresh_identical: bool,
    pub passed: bool,
}

/// Evaluates `track` in sequential, reversed/jumped, and fresh order, asserting bit-level
/// `f32::to_bits()` equality on every node's `Transform2D`.
pub fn verify_render_determinism(
    track: &ChoreographyTrack,
    timestamps_sec: &[f64],
) -> Code2VideoResult<DeterminismGateReport> {
    let sequential = sample_contact_sheet(track, timestamps_sec)?;
    let reversed_times: Vec<f64> = timestamps_sec.iter().copied().rev().collect();
    let jumped_reordered: Vec<ContactSheetFrame> = sample_contact_sheet(track, &reversed_times)?
        .into_iter().rev().collect();
    let fresh = sample_contact_sheet(track, timestamps_sec)?;

    let sequential_vs_jumped_identical = frames_bit_identical(&sequential, &jumped_reordered);
    let sequential_vs_fresh_identical = frames_bit_identical(&sequential, &fresh);
    Ok(DeterminismGateReport {
        checked_timestamps: timestamps_sec.len(),
        sequential_vs_jumped_identical,
        sequential_vs_fresh_identical,
        passed: sequential_vs_jumped_identical && sequential_vs_fresh_identical,
    })
}

fn frames_bit_identical(a: &[ContactSheetFrame], b: &[ContactSheetFrame]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b.iter()).all(|(fa, fb)| {
            fa.transforms.len() == fb.transforms.len()
                && fa.transforms.iter().zip(fb.transforms.iter())
                    .all(|((ia, ta), (ib, tb))| ia == ib && transform_bits_eq(ta, tb))
        })
}

#[inline]
fn transform_bits_eq(a: &Transform2D, b: &Transform2D) -> bool {
    a.x.to_bits() == b.x.to_bits()
        && a.y.to_bits() == b.y.to_bits()
        && a.scale_x.to_bits() == b.scale_x.to_bits()
        && a.scale_y.to_bits() == b.scale_y.to_bits()
        && a.rotation_rad.to_bits() == b.rotation_rad.to_bits()
        && a.opacity.to_bits() == b.opacity.to_bits()
}

/// Clean-room 9:16 visual archetypes for toon, clue insert, tech-horror, and folk-art.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToonHorrorArchetypeKind {
    ToonDialogueTwoShot,
    ClueDetailInsert,
    TechHorrorShadowReveal,
    FolkArtParallaxScroll,
}

/// Request payload used to compile a [`ToonHorrorArchetypeKind`] into a validated 9:16 spec.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToonHorrorArchetypeRequest {
    pub kind: ToonHorrorArchetypeKind,
    pub title: String,
    pub primary_hex: String,
    pub accent_hex: String,
    pub caption_hex: String,
    pub duration_sec: f32,
    pub fps: u32,
    pub character_step_fps: u32,
    pub tension_0_to_1: f32,
}

/// Validated, deterministic compiled output returned by [`compile_toon_horror_archetype`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToonHorrorCompiledSpec {
    pub kind: ToonHorrorArchetypeKind,
    pub program: SceneProgram,
    pub track: ChoreographyTrack,
    pub contact_sheet_times_sec: Vec<f64>,
    pub active_shaders: Vec<String>,
    pub determinism_passed: bool,
}

/// Validates and compiles a [`ToonHorrorArchetypeRequest`] into a deterministic `1080x1920`
/// `SceneProgram`, safe-zone-clamped `ChoreographyTrack`, allowlisted WGSL shader list, and
/// triple-order determinism verification result.
pub fn compile_toon_horror_archetype(
    req: &ToonHorrorArchetypeRequest,
) -> Code2VideoResult<ToonHorrorCompiledSpec> {
    validate_request(req)?;
    let total_frames = ((req.duration_sec * req.fps as f32).round() as u64).max(1);
    let words: Vec<String> = req.title.split_whitespace().map(str::to_owned).collect();
    let tension = req.tension_0_to_1;
    let toon_spring = MotionCurve::AnalyticalSpring {
        stiffness: 260.0 + f64::from(tension) * 60.0, damping: 20.0, mass: 1.0,
    };
    let dread_curve = MotionCurve::EaseInOutCubic;

    let (elements, track, active_shaders) = match req.kind {
        ToonHorrorArchetypeKind::ToonDialogueTwoShot => {
            let step = (total_frames / 10).max(1);
            let els = vec![
                actor_el("speaker_left", 10, total_frames, StickmanGesture::ExplainPointRight, 2.0),
                actor_el("speaker_right", 12, total_frames, StickmanGesture::Celebrate, 1.5),
                caption_el("dialogue_caption", 20, total_frames, words, &req.caption_hex, toon_spring),
                fx_el("toon_bloom", 30, total_frames, "gaussian_bloom", 0.22 + tension * 0.15),
                fx_el("toon_grain", 31, total_frames, "film_grain", 0.08),
            ];
            let nodes = vec![
                node("speaker_left", total_frames, VROLL_SAFE_X_MIN + 0.14, SAFE_CENTER_Y + 0.05, toon_spring, EntranceKind::PopSpring, ExitKind::FadeOut),
                node("speaker_right", total_frames.saturating_sub(step).max(1), VROLL_SAFE_X_MAX - 0.14, SAFE_CENTER_Y + 0.05, toon_spring, EntranceKind::PopSpring, ExitKind::FadeOut),
                node("dialogue_caption", total_frames, SAFE_CENTER_X, VROLL_SAFE_Y_MAX - 0.08, toon_spring, EntranceKind::SlideUp, ExitKind::FadeOut),
            ];
            (els, stagger(req.fps, true, nodes, step), vec!["gaussian_bloom", "film_grain"])
        }
        ToonHorrorArchetypeKind::ClueDetailInsert => {
            let els = vec![
                chart_el("clue_markers", 10, total_frames, &req.title, tension, dread_curve),
                caption_el("clue_caption", 20, total_frames, words, &req.accent_hex, dread_curve),
                fx_el("clue_relight", 30, total_frames, "virtual_relight_2_5d", 0.35 + tension * 0.45),
                fx_el("clue_grain", 31, total_frames, "film_grain", 0.18 + tension * 0.12),
            ];
            let nodes = vec![
                node("clue_surface", total_frames, SAFE_CENTER_X, SAFE_CENTER_Y, dread_curve, EntranceKind::FadeIn, ExitKind::FadeOut),
                node("clue_callout", total_frames, SAFE_CENTER_X, VROLL_SAFE_Y_MIN + 0.10, dread_curve, EntranceKind::SlideLeft, ExitKind::FadeOut),
                node("clue_caption", total_frames, SAFE_CENTER_X, VROLL_SAFE_Y_MAX - 0.07, dread_curve, EntranceKind::SlideUp, ExitKind::FadeOut),
            ];
            (els, parallel(req.fps, true, nodes), vec!["virtual_relight_2_5d", "film_grain"])
        }
        ToonHorrorArchetypeKind::TechHorrorShadowReveal => {
            let step = (total_frames / 8).max(1);
            let els = vec![
                actor_el("silhouette_subject", 10, total_frames, StickmanGesture::WalkCycle, 1.0 + tension),
                caption_el("dread_caption", 20, total_frames, words, &req.caption_hex, dread_curve),
                fx_el("horror_relight", 30, total_frames, "virtual_relight_2_5d", 0.45 + tension * 0.45),
                fx_el("horror_grain", 31, total_frames, "film_grain", 0.25 + tension * 0.20),
                fx_el("horror_bloom", 32, total_frames, "gaussian_bloom", 0.18 + tension * 0.22),
            ];
            let nodes = vec![
                node("shadow_veil", total_frames, SAFE_CENTER_X, SAFE_CENTER_Y, dread_curve, EntranceKind::FadeIn, ExitKind::FadeOut),
                node("silhouette_subject", total_frames.saturating_sub(step).max(1), SAFE_CENTER_X, SAFE_CENTER_Y + 0.08, dread_curve, EntranceKind::SlideLeft, ExitKind::ShrinkOut),
                node("dread_caption", total_frames.saturating_sub(step * 2).max(1), SAFE_CENTER_X, VROLL_SAFE_Y_MAX - 0.06, dread_curve, EntranceKind::FadeIn, ExitKind::FadeOut),
            ];
            (els, stagger(req.fps, true, nodes, step), vec!["virtual_relight_2_5d", "film_grain", "gaussian_bloom"])
        }
        ToonHorrorArchetypeKind::FolkArtParallaxScroll => {
            let els = vec![
                actor_el("folk_dancer", 12, total_frames, StickmanGesture::WalkCycle, 2.0),
                caption_el("folk_title", 20, total_frames, words, &req.accent_hex, dread_curve),
                fx_el("folk_grain", 30, total_frames, "film_grain", 0.20),
                fx_el("folk_bloom", 31, total_frames, "gaussian_bloom", 0.20 + tension * 0.10),
            ];
            let nodes = vec![
                node("parallax_bg", total_frames, SAFE_CENTER_X, VROLL_SAFE_Y_MIN + 0.12, dread_curve, EntranceKind::WipeRight, ExitKind::FadeOut),
                node("parallax_mid", total_frames, SAFE_CENTER_X, SAFE_CENTER_Y, dread_curve, EntranceKind::SlideLeft, ExitKind::SlideRight),
                node("parallax_fg", total_frames, SAFE_CENTER_X, VROLL_SAFE_Y_MAX - 0.10, dread_curve, EntranceKind::SlideUp, ExitKind::FadeOut),
            ];
            (els, parallel(req.fps, true, nodes), vec!["film_grain", "gaussian_bloom"])
        }
    };

    for shader_id in &active_shaders {
        if !ALLOWED_WGSL_EFFECTS.contains(shader_id) {
            return Err(Code2VideoError::UnknownShaderEffect { shader_id: (*shader_id).to_owned() });
        }
    }

    let program = SceneProgram { width: VERTICAL_WIDTH, height: VERTICAL_HEIGHT, fps: req.fps, total_frames, elements };
    let _compiled = CompiledSceneProgram::compile(&program)?;

    let dur = f64::from(req.duration_sec);
    let mut contact_sheet_times_sec = Vec::with_capacity(4);
    for frac in [0.10_f64, 0.35, 0.65, 0.90] {
        contact_sheet_times_sec.push(quantize_stepped_time(dur * frac, req.character_step_fps, dur)?);
    }
    let report = verify_render_determinism(&track, &contact_sheet_times_sec)?;

    Ok(ToonHorrorCompiledSpec {
        kind: req.kind,
        program,
        track,
        contact_sheet_times_sec,
        active_shaders: active_shaders.into_iter().map(str::to_owned).collect(),
        determinism_passed: report.passed,
    })
}

fn validate_request(req: &ToonHorrorArchetypeRequest) -> Code2VideoResult<()> {
    let invalid_el = |id: &str, reason: &'static str| {
        Err(Code2VideoError::InvalidElement { element_id: id.to_owned(), reason })
    };
    let trimmed = req.title.trim();
    if trimmed.is_empty() { return invalid_el("title", "title must not be empty"); }
    if trimmed.contains('—') { return invalid_el("title", "title must not contain raw em-dash characters"); }
    validate_hex("primary_hex", &req.primary_hex)?;
    validate_hex("accent_hex", &req.accent_hex)?;
    validate_hex("caption_hex", &req.caption_hex)?;

    if !req.duration_sec.is_finite() || !(1.0..=180.0).contains(&req.duration_sec) {
        return Err(Code2VideoError::InvalidTiming { reason: "duration_sec must be finite and in 1.0..=180.0" });
    }
    if !(24..=60).contains(&req.fps) {
        return Err(Code2VideoError::InvalidTiming { reason: "fps must be in 24..=60" });
    }
    if !(6..=60).contains(&req.character_step_fps) {
        return Err(Code2VideoError::InvalidTiming { reason: "character_step_fps must be in 6..=60" });
    }
    if !req.tension_0_to_1.is_finite() || !(0.0..=1.0).contains(&req.tension_0_to_1) {
        return invalid_el("tension_0_to_1", "tension_0_to_1 must be finite and in 0.0..=1.0");
    }
    Ok(())
}

fn validate_hex(field: &str, value: &str) -> Code2VideoResult<()> {
    let bytes = value.as_bytes();
    if bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(u8::is_ascii_hexdigit) {
        Ok(())
    } else {
        Err(Code2VideoError::InvalidElement {
            element_id: field.to_owned(),
            reason: "color must be a valid #RRGGBB hex string",
        })
    }
}

fn caption_el(id: &str, z_index: i32, end_frame: u64, words: Vec<String>, color_hex: &str, curve: MotionCurve) -> SceneElement {
    SceneElement {
        id: id.to_owned(), z_index, start_frame: 0, end_frame,
        kind: ElementKind::KineticTypography {
            words, highlight_color_hex: color_hex.to_owned(), sfx_trigger_per_word: true, curve,
        },
    }
}

fn actor_el(id: &str, z_index: i32, end_frame: u64, gesture: StickmanGesture, cycles: f32) -> SceneElement {
    SceneElement { id: id.to_owned(), z_index, start_frame: 0, end_frame, kind: ElementKind::StickmanActor { gesture, cycles } }
}

fn chart_el(id: &str, z_index: i32, end_frame: u64, title: &str, tension: f32, curve: MotionCurve) -> SceneElement {
    SceneElement {
        id: id.to_owned(), z_index, start_frame: 0, end_frame,
        kind: ElementKind::AnimatedBarChart {
            title: title.to_owned(),
            series: vec![
                ChartDatum { label: "Clue A".to_owned(), target_value: 35.0 + tension * 30.0 },
                ChartDatum { label: "Clue B".to_owned(), target_value: 60.0 + tension * 35.0 },
            ],
            curve,
        },
    }
}

fn fx_el(id: &str, z_index: i32, end_frame: u64, shader_id: &str, intensity: f32) -> SceneElement {
    SceneElement {
        id: id.to_owned(), z_index, start_frame: 0, end_frame,
        kind: ElementKind::WgslPostEffect { shader_id: shader_id.to_owned(), intensity: intensity.clamp(0.0, 1.0) },
    }
}

fn node(
    id: impl Into<String>, duration_frames: u64, base_x: f32, base_y: f32,
    curve: MotionCurve, entrance: EntranceKind, exit: ExitKind,
) -> ChoreographyNode {
    ChoreographyNode {
        id: id.into(), start_frame: 0, duration_frames: duration_frames.max(1),
        base_x, base_y, curve, entrance, exit, safe_zone_clamp: true,
    }
}
