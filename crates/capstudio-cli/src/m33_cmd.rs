// SPDX-License-Identifier: Apache-2.0

//! Milestone 33.5 — CLI `m33-probe` Subcommand for Spring Motion, TTML/IMSC 1.1 + MP4 `chpl`,
//! Multi-Aspect Batch Repurpose Factory, and Temporal Deflicker + Rounded-Rect PiP Shadow.

use capstudio_autopilot::{
    BatchRepurposeRequest, HighlightSpanInput, RepurposeAspect, SubjectTrackSample,
    plan_batch_repurpose,
};
use capstudio_interchange::{
    Mp4Chapter, TtmlCue, TtmlDocument, decode_mp4_chpl_box, emit_ttml_imsc11, encode_mp4_chpl_box,
    validate_ttml_imsc11,
};
use capstudio_shaders::{
    DeflickerPipConfig, apply_deflicker_pip_rgba8, validate_deflicker_pip_wgsl,
};
use capstudio_templates::{
    KineticGraphicKind, KineticMotionRequest, SpringConfig, evaluate_kinetic_motion,
};
use serde_json::json;

/// Runs a deterministic end-to-end probe of all M33.1–M33.4 engines and returns JSON.
pub fn run_m33_probe() -> Result<String, String> {
    let spring = evaluate_kinetic_motion(&KineticMotionRequest {
        kind: KineticGraphicKind::SafeLowerThird,
        spring: SpringConfig {
            mass: 1.0,
            stiffness: 100.0,
            damping: 4.0,
            initial_pos: 0.0,
            initial_vel: 0.0,
            target: 1.0,
            ..SpringConfig::default()
        },
        time_sec: 0.25,
        fps: 60.0,
        shutter_angle_deg: 180.0,
        shutter_phase_deg: -90.0,
        blur_samples: 8,
        counter_target: 100.0,
    })
    .map_err(|e| e.to_string())?;

    let xml = emit_ttml_imsc11(&TtmlDocument {
        language: "en".to_owned(),
        cues: vec![TtmlCue {
            begin_ms: 0,
            end_ms: 2_500,
            text: "CapStudio M33 Broadcast".to_owned(),
            region: "bottom".to_owned(),
        }],
    })
    .map_err(|e| e.to_string())?;
    let ttml_rep = validate_ttml_imsc11(&xml).map_err(|e| e.to_string())?;
    let chpl = encode_mp4_chpl_box(&[
        Mp4Chapter { start_ms: 0, title: "Intro".to_owned() },
        Mp4Chapter { start_ms: 12_500, title: "Main".to_owned() },
    ])
    .map_err(|e| e.to_string())?;
    let chpl_rt = decode_mp4_chpl_box(&chpl).map_err(|e| e.to_string())?;

    let repurpose = plan_batch_repurpose(&BatchRepurposeRequest {
        source_width: 1920,
        source_height: 1080,
        target_aspects: vec![
            RepurposeAspect::Vertical9x16,
            RepurposeAspect::Square1x1,
            RepurposeAspect::Portrait4x5,
        ],
        highlight_spans: vec![HighlightSpanInput {
            span_id: "h1".to_owned(),
            start_ms: 0,
            end_ms: 25_000,
            transcript_text: "Why batch repurpose works for creators!".to_owned(),
            acoustic_excitement: 0.89,
            shot_boundary_score: 0.81,
            pause_filler_ratio: 0.04,
        }],
        subject_track: vec![
            SubjectTrackSample { time_ms: 0, subject_x: 0.3, subject_y: 0.45, is_shot_cut: false },
            SubjectTrackSample { time_ms: 12_000, subject_x: 0.7, subject_y: 0.5, is_shot_cut: true },
        ],
        max_clips: 1,
        cooldown_ms: 4_000,
        smoothing_alpha: 0.35,
    })
    .map_err(|e| e.to_string())?;

    validate_deflicker_pip_wgsl().map_err(|e| e.to_string())?;
    let bg = vec![90_u8; 16 * 16 * 4];
    let pip = vec![200_u8; 16 * 16 * 4];
    let deflicker = apply_deflicker_pip_rgba8(
        &bg,
        &pip,
        16,
        16,
        &[0.40, 0.52, 0.44, 0.90],
        &DeflickerPipConfig::default(),
    )
    .map_err(|e| e.to_string())?;

    Ok(json!({
        "ok": true,
        "command": "m33-probe",
        "spring_position": spring.state.position,
        "ttml_valid": ttml_rep.valid,
        "chpl_bytes": chpl.len(),
        "chapter_count": chpl_rt.len(),
        "repurpose_deliveries": repurpose.deliveries.len(),
        "deflicker_wgsl_valid": deflicker.wgsl_valid,
        "deflicker_applied_gain": deflicker.applied_gain,
    })
    .to_string())
}

/// Dispatches Milestone 33 CLI subcommands (`m33-probe`).
pub fn try_run_m33_command(subcommand: &str, _args: &[String]) -> Option<Result<(), String>> {
    match subcommand {
        "m33-probe" => Some(run_m33_probe().map(|payload| println!("{payload}"))),
        _ => None,
    }
}
