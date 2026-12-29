// SPDX-License-Identifier: Apache-2.0

//! Milestone 40.5 — CLI `m40-probe` Subcommand for Temporal Denoise + 3D Tetrahedral LUT,
//! Dugan Automixer + Dubbing Isochrony, Retention Pacing AI + Timeline Repair, and
//! Perceptual Quality (SSIMULACRA2/XPSNR) + 2-Pass ABR Rate-Control Planning.

use std::f32::consts::TAU;

use capstudio_api::RationalTime;
use capstudio_audio::dubbing_isochrony::{
    DubbingIsochronyConfig, DubbingShotType, align_dubbing_isochrony,
};
use capstudio_audio::dugan_automixer::{DuganAutomixerConfig, process_dugan_automix};
use capstudio_autopilot::{
    RetentionFeatureBin, RetentionPacingConfig, analyze_retention_and_plan_repairs,
};
use capstudio_container::{
    AbrRungTarget, RateControlCodec, SceneProbePoint, SceneRateControlInput,
    plan_perceptual_abr_ladder,
};
use capstudio_qa::{ColorRange, MatrixCoefficients, evaluate_perceptual_quality_rgba8};
use capstudio_shaders::{
    TemporalDenoiseConfig, TetrahedralLut3D, TetrahedralLutConfig, apply_temporal_denoise_rgba8,
    apply_tetrahedral_lut_rgba8, validate_temporal_denoise_wgsl, validate_tetrahedral_lut_wgsl,
};
use capstudio_timeline::TimelineEngine;
use capstudio_timeline::pacing_repair_cmd::{
    PacingRepairClipSpec, PacingRepairTransaction, apply_pacing_repair_transaction,
};
use serde_json::json;

/// Runs a deterministic end-to-end probe of all M40.1–M40.4 engines and returns JSON.
pub fn run_m40_probe() -> Result<String, String> {
    validate_temporal_denoise_wgsl().map_err(|e| e.to_string())?;
    validate_tetrahedral_lut_wgsl().map_err(|e| e.to_string())?;
    let frame: Vec<u8> = (0..64)
        .flat_map(|i| [(i * 4) as u8, 120, 60, 255])
        .collect();
    let mut hist = vec![0_u8; 64];
    let (denoised, td) = apply_temporal_denoise_rgba8(
        &frame,
        None,
        None,
        &mut hist,
        8,
        8,
        TemporalDenoiseConfig::default(),
    )
    .map_err(|e| e.to_string())?;
    let lut = TetrahedralLut3D::identity(5).map_err(|e| e.to_string())?;
    let graded = apply_tetrahedral_lut_rgba8(&denoised, &lut, TetrahedralLutConfig::default())
        .map_err(|e| e.to_string())?;

    let fs = 48_000_u32;
    let active: Vec<f32> = (0..2_400)
        .map(|i| 0.35 * (TAU * 200.0 * i as f32 / fs as f32).sin())
        .collect();
    let (_, dugan) = process_dugan_automix(
        &[vec![0.001_f32; 2_400], active.clone()],
        &DuganAutomixerConfig {
            sample_rate: fs,
            num_channels: 2,
            weights: vec![1.0, 1.0],
            ..DuganAutomixerConfig::default()
        },
    )
    .map_err(|e| e.to_string())?;
    let (_, dub) = align_dubbing_isochrony(
        &active,
        DubbingIsochronyConfig {
            sample_rate: fs,
            target_duration_ms: 48.0,
            shot_type: DubbingShotType::CloseUp,
            ..DubbingIsochronyConfig::default()
        },
    )
    .map_err(|e| e.to_string())?;

    let bins: Vec<RetentionFeatureBin> = (0..16)
        .map(|i| {
            let dead = (4..12).contains(&i);
            RetentionFeatureBin {
                time_sec: i as f64 * 0.5,
                audio_rms_db: if dead { -18.0 } else { -2.0 },
                speech_wpm: if dead { 0.0 } else { 175.0 },
                secs_since_last_cut: if dead { 12.0 } else { 1.0 },
                motion_entropy_01: if dead { 0.05 } else { 0.8 },
                caption_cps: if dead { 0.0 } else { 16.0 },
            }
        })
        .collect();
    let pacing = analyze_retention_and_plan_repairs(&bins, &RetentionPacingConfig::default())
        .map_err(|e| e.to_string())?;
    let mut engine = TimelineEngine::new();
    let committed = apply_pacing_repair_transaction(
        &mut engine,
        &PacingRepairTransaction {
            label: "M40 CLI Probe".to_owned(),
            track_id: "v-m40".to_owned(),
            repair_clips: vec![PacingRepairClipSpec {
                clip_id: "c1".to_owned(),
                asset_ref: "a1".to_owned(),
                start: RationalTime::new(60, 30).map_err(|e| e.to_string())?,
                source_in: RationalTime::ZERO,
                duration: RationalTime::new(60, 30).map_err(|e| e.to_string())?,
            }],
        },
    )
    .map_err(|e| e.to_string())?;

    let qa = evaluate_perceptual_quality_rgba8(
        &frame,
        &graded,
        None,
        8,
        8,
        ColorRange::Full,
        MatrixCoefficients::Bt709,
    )
    .map_err(|e| e.to_string())?;
    let rc = plan_perceptual_abr_ladder(
        &SceneRateControlInput {
            scene_id: "cli-m40".to_owned(),
            frame_sad_scores: vec![0.05, 0.25, 0.1],
            probes: vec![
                SceneProbePoint {
                    crf: 20.0,
                    quality_score: 85.0,
                    bitrate_bps: 11_000_000.0,
                },
                SceneProbePoint {
                    crf: 35.0,
                    quality_score: 68.0,
                    bitrate_bps: 3_000_000.0,
                },
            ],
        },
        RateControlCodec::Av1,
        &[AbrRungTarget {
            label: "1080p".to_owned(),
            target_quality: 78.0,
            vbv_max_bps: 8_000_000.0,
        }],
    )
    .map_err(|e| e.to_string())?;

    Ok(json!({
        "milestone": "M40",
        "m40_1_vram_bytes": td.vram_bytes,
        "m40_2_dugan_dominant": dugan.dominant_channel,
        "m40_2_dub_within_tol": dub.within_shot_tolerance,
        "m40_3_dead_segments": pacing.dead_segments.len(),
        "m40_3_committed_clips": committed,
        "m40_4_ssimulacra2": qa.ssimulacra2_score,
        "m40_4_solved_crf": rc.rungs[0].solved_crf,
    })
    .to_string())
}

/// Dispatches `m40-probe` when matched.
pub fn try_run_m40_command(cmd: &str, _args: &[String]) -> Option<Result<(), String>> {
    if cmd != "m40-probe" {
        return None;
    }
    Some(run_m40_probe().map(|out| println!("{out}")))
}
