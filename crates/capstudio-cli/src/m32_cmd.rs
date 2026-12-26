// SPDX-License-Identifier: Apache-2.0

//! Milestone 32.5 — CLI `m32-probe` Subcommand for Dual-Kawase Split-Wipe,
//! MLS Eye-Contact Warp, Pro Dialogue Polish & Viral Highlight WIS-DP.

use capstudio_audio::{DialoguePolishConfig, polish_dialogue_mono};
use capstudio_autopilot::{HighlightSpanInput, ViralHighlightRequest, select_viral_highlights};
use capstudio_shaders::{
    ExposureOverlayMode, SplitWipeKawaseConfig, apply_split_wipe_kawase_rgba8,
    validate_split_wipe_kawase_wgsl,
};
use capstudio_vfx::{EyeLandmarkRoi, GazeMlsConfig, GazePoint2D, apply_gaze_mls_warp_rgba8};
use serde_json::json;

/// Runs a deterministic end-to-end probe of all M32.1–M32.4 engines and returns JSON.
pub fn run_m32_probe() -> Result<String, String> {
    validate_split_wipe_kawase_wgsl().map_err(|e| e.to_string())?;
    let before = vec![40_u8; 16 * 16 * 4];
    let after = vec![190_u8; 16 * 16 * 4];
    let (wipe_out, wipe_rep) = apply_split_wipe_kawase_rgba8(
        &before,
        &after,
        16,
        16,
        &SplitWipeKawaseConfig {
            kawase_passes: 2,
            overlay_mode: ExposureOverlayMode::FalseColor,
            export_mode: true,
            ..SplitWipeKawaseConfig::default()
        },
    )
    .map_err(|e| e.to_string())?;

    let eye_frame = vec![180_u8; 64 * 48 * 4];
    let roi = EyeLandmarkRoi {
        inner_corner: GazePoint2D { x: 16.0, y: 24.0 },
        outer_corner: GazePoint2D { x: 48.0, y: 24.0 },
        iris_center: GazePoint2D { x: 32.0, y: 24.0 },
        iris_radius_px: 5.0,
        openness: 0.8,
    };
    let (gaze_out, gaze_rep) = apply_gaze_mls_warp_rgba8(
        &eye_frame,
        64,
        48,
        &roi,
        &GazeMlsConfig {
            target_shift_x_px: 3.5,
            strength: 0.8,
            ..GazeMlsConfig::default()
        },
    )
    .map_err(|e| e.to_string())?;

    let pcm: Vec<f32> = (0..4_800)
        .map(|i| (std::f32::consts::TAU * 220.0 * i as f32 / 48_000.0).sin() * 0.05)
        .collect();
    let (dial_out, dial_rep) = polish_dialogue_mono(&pcm, 48_000, &DialoguePolishConfig::default())
        .map_err(|e| e.to_string())?;

    let hl_plan = select_viral_highlights(&ViralHighlightRequest {
        candidates: vec![
            HighlightSpanInput {
                span_id: "h1".to_owned(),
                start_ms: 0,
                end_ms: 30_000,
                transcript_text: "Why do 3 fast cuts double retention?".to_owned(),
                acoustic_excitement: 0.88,
                shot_boundary_score: 0.82,
                pause_filler_ratio: 0.05,
            },
            HighlightSpanInput {
                span_id: "h2".to_owned(),
                start_ms: 36_000,
                end_ms: 66_000,
                transcript_text: "How to level podcast audio in 1 click?".to_owned(),
                acoustic_excitement: 0.90,
                shot_boundary_score: 0.78,
                pause_filler_ratio: 0.04,
            },
        ],
        max_clips: 2,
        min_cooldown_ms: 5_000,
        target_clip_duration_ms: 30_000,
        min_clip_duration_ms: 10_000,
        max_clip_duration_ms: 90_000,
    })
    .map_err(|e| e.to_string())?;

    let report = json!({
        "milestone": "M32",
        "split_wipe_wgsl_valid": true,
        "split_wipe_bytes": wipe_out.len(),
        "export_overlay_suppressed": wipe_rep.export_overlay_suppressed,
        "gaze_warp_bytes": gaze_out.len(),
        "gaze_min_jacobian": gaze_rep.min_observed_jacobian,
        "dialogue_samples": dial_out.len(),
        "dialogue_output_lufs": dial_rep.output_lufs,
        "viral_highlights_selected": hl_plan.selected_clips.len()
    });
    serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
}

/// Dispatches M32 CLI subcommands if `cmd` matches.
pub fn try_run_m32_command(cmd: &str, _args: &[String]) -> Option<Result<(), String>> {
    if cmd == "m32-probe" {
        return Some(run_m32_probe().map(|json_out| println!("{json_out}")));
    }
    None
}
