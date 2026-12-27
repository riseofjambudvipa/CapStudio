// SPDX-License-Identifier: Apache-2.0

//! Milestone 34.5 — CLI `m34-probe` Subcommand for Broadcast PSE/EBU R103 QC,
//! ACES 2.0 + Dolby Vision Trim, EBU R128 S1 Loudness Guard & Proxy Conform Audit.

use capstudio_audio::{BroadcastR128GuardConfig, enforce_broadcast_r128_s1_guard};
use capstudio_interchange::{
    MasterMediaRecord, ProxyClipRecord, audit_proxy_to_master_conform,
};
use capstudio_qa::{
    PseFrameSample, analyze_broadcast_pse, audit_ebu_r103_gamut, mitigate_pse_luminance_ema,
};
use capstudio_shaders::{
    Aces2OutputConfig, DolbyVisionTrimMetadata, apply_aces2_output_rgba8,
    validate_aces2_output_wgsl, validate_dolby_vision_trim,
};
use serde_json::json;

/// Runs a deterministic end-to-end probe of all M34.1–M34.4 engines and returns JSON.
pub fn run_m34_probe() -> Result<String, String> {
    let frames = vec![
        PseFrameSample {
            timestamp_ms: 0,
            luminance_nits: 25.0,
            red_linear: 0.2,
            green_linear: 0.2,
            blue_linear: 0.2,
            affected_area_fraction: 0.5,
        },
        PseFrameSample {
            timestamp_ms: 40,
            luminance_nits: 55.0,
            red_linear: 0.5,
            green_linear: 0.5,
            blue_linear: 0.5,
            affected_area_fraction: 0.5,
        },
    ];
    let pse = analyze_broadcast_pse(&frames).map_err(|e| e.to_string())?;
    let mitigated = mitigate_pse_luminance_ema(&frames, 0.25).map_err(|e| e.to_string())?;
    let gamut = audit_ebu_r103_gamut(&[[0.5_f32, 0.5, 0.5]; 8]).map_err(|e| e.to_string())?;

    validate_aces2_output_wgsl().map_err(|e| e.to_string())?;
    let out_px = apply_aces2_output_rgba8(
        &[180, 120, 90, 255, 220, 200, 180, 255],
        &Aces2OutputConfig {
            exposure_scale: 1.0,
            peak_nits: 1000.0,
            chroma_preserve: 0.65,
            bypass: false,
        },
    )
    .map_err(|e| e.to_string())?;
    let dv = validate_dolby_vision_trim(
        &DolbyVisionTrimMetadata {
            l0_target_display_id: 48,
            l1_min_pq: 0.01,
            l1_mid_pq: 0.42,
            l1_max_pq: 0.78,
            shot_duration_ms: 2_500,
            l2_l8_lift: 0.0,
            l5_margins_px: [0, 0, 0, 0],
            l6_max_cll_nits: 1000,
            l6_max_fall_nits: 400,
        },
        None,
    );

    let stereo: Vec<f32> = (0..4_800)
        .flat_map(|i| {
            let s = (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / 48_000.0).sin() * 0.25;
            [s, s]
        })
        .collect();
    let (_, r128) = enforce_broadcast_r128_s1_guard(
        &stereo,
        &BroadcastR128GuardConfig {
            sample_rate_hz: 48_000,
            max_short_term_lufs: -18.0,
            max_true_peak_dbtp: -1.0,
            auto_fix_low_band_phase: true,
        },
    )
    .map_err(|e| e.to_string())?;

    let conform = audit_proxy_to_master_conform(
        &[ProxyClipRecord {
            clip_id: "clip_01".to_owned(),
            reel_name: "A001C001".to_owned(),
            source_in_tc: "01:00:05:00".to_owned(),
            duration_frames: 120,
            fps_num: 24,
            fps_den: 1,
            drop_frame: false,
        }],
        &[MasterMediaRecord {
            master_uri: "camera_raw/A001C001.mov".to_owned(),
            reel_name: "A001C001".to_owned(),
            start_tc: "01:00:00:00".to_owned(),
            total_frames: 1_000,
            fps_num: 24,
            fps_den: 1,
            drop_frame: false,
        }],
    )
    .map_err(|e| e.to_string())?;

    Ok(json!({
        "ok": true,
        "command": "m34-probe",
        "pse_passed": pse.passed,
        "mitigated_frames": mitigated.len(),
        "gamut_passed": gamut.passed,
        "aces2_output_bytes": out_px.len(),
        "dv_valid": dv.valid,
        "r128_compliant": r128.compliant,
        "conform_all_frame_exact": conform.all_frame_exact,
    })
    .to_string())
}

/// Dispatches M34 CLI subcommands.
pub fn try_run_m34_command(subcommand: &str, _args: &[String]) -> Option<Result<(), String>> {
    if subcommand != "m34-probe" {
        return None;
    }
    Some(run_m34_probe().map(|out| println!("{out}")))
}
