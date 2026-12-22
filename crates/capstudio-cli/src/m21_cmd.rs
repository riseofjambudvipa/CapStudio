// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — M21 Headless Parity Probe & Subcommands
// Module:      crates/capstudio-cli/src/m21_cmd.rs
// Purpose:     Implements headless deterministic M21 subcommands:
//              `optical-flow`, `loudness-audit`, `audio-fft`, `trim-preview`,
//              `proxy-plan`, and umbrella `m21-probe`.
// =============================================================================

use std::f32::consts::TAU;
use std::process::ExitCode;

use capstudio_api::RationalTime;
use capstudio_audio::audio_reactive_fft::{AudioReactiveFftConfig, analyze_audio_reactive_fft};
use capstudio_audio::loudness_compliance::{
    BroadcastLoudnessProfile, DialogueSpanMs, LoudnessComplianceConfig, audit_broadcast_loudness,
};
use capstudio_container::proxy_pipeline::{
    ProxyPlanRequest, ProxyTier, RelinkCandidate, RelinkOriginalMedia, RelinkRequest,
    plan_smart_proxy, score_deterministic_relink,
};
use capstudio_shaders::optical_flow::{
    OpticalFlowConfig, interpolate_optical_flow_rgba8, validate_optical_flow_wgsl,
};
use capstudio_timeline::trim_engine::{
    TrimClip, TrimConfig, TrimEdge, TrimOperation, apply_trim_operation,
};
use serde_json::{Value, json};

const PROBE_SCHEMA_VERSION: u32 = 1;
const FLOW_DIM: u32 = 16;
const SAMPLE_RATE: u32 = 48_000;

fn validate_flags(cmd: &str, args: &[String]) -> Result<(), String> {
    for arg in args {
        if arg != "--json" {
            return Err(format!("unknown {cmd} flag '{arg}'. expected: [--json]"));
        }
    }
    Ok(())
}

fn emit_json(cmd: &str, res: Result<Value, String>) -> ExitCode {
    match res {
        Ok(val) => match serde_json::to_string_pretty(&val) {
            Ok(rendered) => {
                println!("{rendered}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{cmd} serialization error: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("{cmd} failed: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run_subcommand(cmd: &str, args: &[String], exec: fn() -> Result<Value, String>) -> ExitCode {
    if let Err(msg) = validate_flags(cmd, args) {
        eprintln!("{cmd} argument error: {msg}");
        return ExitCode::FAILURE;
    }
    emit_json(cmd, exec())
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn build_shifted_blob_rgba8(w: u32, h: u32, cx: f32, cy: f32) -> Vec<u8> {
    let mut buf = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let v = (-(dx * dx + dy * dy) / 10.0).exp();
            let c = (v * 220.0 + 20.0).clamp(0.0, 255.0).round() as u8;
            buf.extend_from_slice(&[c, c, c, 255]);
        }
    }
    buf
}

fn build_stereo_sine(sr: u32, freq_hz: f32, amp: f32, frames: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(frames * 2);
    for i in 0..frames {
        let s = amp * (TAU * freq_hz * (i as f32) / (sr as f32)).sin();
        out.push(s);
        out.push(s);
    }
    out
}

/// Runs headless `optical-flow [--json]` deterministic probe.
pub fn run_optical_flow(args: &[String]) -> ExitCode {
    run_subcommand("optical-flow", args, execute_optical_flow)
}

fn execute_optical_flow() -> Result<Value, String> {
    validate_optical_flow_wgsl().map_err(|e| format!("optical flow WGSL error: {e}"))?;
    let frame_a = build_shifted_blob_rgba8(FLOW_DIM, FLOW_DIM, 6.5, 7.5);
    let frame_b = build_shifted_blob_rgba8(FLOW_DIM, FLOW_DIM, 8.0, 7.5);
    let cfg = OpticalFlowConfig::default();
    let out = interpolate_optical_flow_rgba8(&frame_a, &frame_b, FLOW_DIM, FLOW_DIM, cfg)
        .map_err(|e| format!("optical flow error: {e}"))?;
    let checksum = format!("{:016x}", fnv1a_64(&out.rgba8));

    Ok(json!({
        "wgsl_validated": out.report.wgsl_validated,
        "width": out.report.width,
        "height": out.report.height,
        "pyramid_levels_used": out.report.pyramid_levels_used,
        "iterations": out.report.iterations,
        "mean_flow_px": out.report.mean_flow_px,
        "max_flow_px": out.report.max_flow_px,
        "mean_u_px": out.report.mean_u_px,
        "mean_v_px": out.report.mean_v_px,
        "occluded_ratio": out.report.occluded_ratio,
        "scene_cut_fallback": out.report.scene_cut_fallback,
        "effective_mode": out.report.effective_mode,
        "output_bytes": out.rgba8.len(),
        "checksum": checksum,
    }))
}

/// Runs headless `loudness-audit [--json]` deterministic probe.
pub fn run_loudness_audit(args: &[String]) -> ExitCode {
    run_subcommand("loudness-audit", args, execute_loudness_audit)
}

fn execute_loudness_audit() -> Result<Value, String> {
    let frames = (SAMPLE_RATE as usize) * 2;
    let stereo = build_stereo_sine(SAMPLE_RATE, 1_000.0, 0.1, frames);
    let cfg = LoudnessComplianceConfig {
        profile: BroadcastLoudnessProfile::AtscA85Broadcast,
        dialogue_spans_ms: vec![DialogueSpanMs {
            start_ms: 250,
            end_ms: 1_750,
        }],
    };
    let report = audit_broadcast_loudness(&stereo, 2, SAMPLE_RATE, &cfg)
        .map_err(|e| format!("loudness audit error: {e}"))?;
    Ok(json!({
        "profile": report.profile,
        "duration_ms": report.duration_ms,
        "compliant": report.compliant,
        "is_silent": report.is_silent,
        "integrated_lufs": report.integrated_lufs,
        "dialogue_gated_lkfs": report.dialogue_gated_lkfs,
        "governing_loudness_lufs": report.governing_loudness_lufs,
        "true_peak_dbtp": report.true_peak_dbtp,
        "sample_peak_dbfs": report.sample_peak_dbfs,
        "lra_lu": report.lra_lu,
        "lra_unstable": report.lra_unstable,
        "recommended_gain_db": report.recommended_gain_db,
        "violation_count": report.violations.len(),
    }))
}

/// Runs headless `audio-fft [--json]` deterministic probe.
pub fn run_audio_fft(args: &[String]) -> ExitCode {
    run_subcommand("audio-fft", args, execute_audio_fft)
}

fn execute_audio_fft() -> Result<Value, String> {
    let frames = 4_800_usize;
    let mut stereo = Vec::with_capacity(frames * 2);
    for i in 0..frames {
        let t = i as f32 / SAMPLE_RATE as f32;
        let s = 0.5 * (TAU * 120.0 * t).sin() + 0.25 * (TAU * 1_000.0 * t).sin();
        stereo.push(s);
        stereo.push(s);
    }
    let cfg = AudioReactiveFftConfig::default();
    let report = analyze_audio_reactive_fft(&stereo, 2, SAMPLE_RATE, cfg)
        .map_err(|e| format!("audio FFT error: {e}"))?;
    Ok(json!({
        "sample_rate_hz": report.sample_rate_hz,
        "channels": report.channels,
        "fft_size": report.fft_size,
        "num_bands": report.num_bands,
        "fps": report.fps,
        "duration_ms": report.duration_ms,
        "frame_count": report.frames.len(),
        "peak_bass": report.peak_bass,
        "peak_mid": report.peak_mid,
        "peak_high": report.peak_high,
        "is_silent": report.is_silent,
    }))
}

/// Runs headless `trim-preview [--json]` deterministic probe on NTSC `30000/1001`.
pub fn run_trim_preview(args: &[String]) -> ExitCode {
    run_subcommand("trim-preview", args, execute_trim_preview)
}

fn execute_trim_preview() -> Result<Value, String> {
    let ntsc_num = 30_000_i64;
    let ntsc_den = 1_001_i64;
    let t_0 = RationalTime::ZERO;
    let t_30 = RationalTime::from_frames(30, ntsc_num, ntsc_den).map_err(|e| e.to_string())?;
    let t_90 = RationalTime::from_frames(90, ntsc_num, ntsc_den).map_err(|e| e.to_string())?;
    let t_120 = RationalTime::from_frames(120, ntsc_num, ntsc_den).map_err(|e| e.to_string())?;
    let t_180 = RationalTime::from_frames(180, ntsc_num, ntsc_den).map_err(|e| e.to_string())?;
    let delta_neg_10 =
        RationalTime::from_frames(-10, ntsc_num, ntsc_den).map_err(|e| e.to_string())?;
    let min_dur = RationalTime::from_frames(1, ntsc_num, ntsc_den).map_err(|e| e.to_string())?;

    let clips = vec![
        TrimClip {
            id: "c1".into(),
            track_id: "v1".into(),
            start: t_0,
            source_in: t_30,
            duration: t_90,
            media_duration: t_180,
            has_audio: true,
            sync_locked: true,
        },
        TrimClip {
            id: "c2".into(),
            track_id: "v1".into(),
            start: t_90,
            source_in: t_0,
            duration: t_90,
            media_duration: t_180,
            has_audio: true,
            sync_locked: true,
        },
        TrimClip {
            id: "a1".into(),
            track_id: "a1".into(),
            start: t_120,
            source_in: t_0,
            duration: t_30,
            media_duration: t_120,
            has_audio: true,
            sync_locked: true,
        },
    ];
    let op = TrimOperation::Ripple {
        clip_id: "c1".into(),
        edge: TrimEdge::Out,
        delta: delta_neg_10,
        sync_lock: true,
    };
    let cfg = TrimConfig {
        min_clip_duration: min_dur,
        clamp_to_handles: true,
        default_audio_xfade_ms: 5.0,
    };
    let res = apply_trim_operation(&clips, &op, &cfg)
        .map_err(|e| format!("trim preview error: {e}"))?;

    Ok(json!({
        "timebase": "30000/1001",
        "operation": "ripple_out",
        "clamped": res.clamped,
        "no_overlap": res.no_overlap,
        "source_bounds_ok": res.source_bounds_ok,
        "timeline_duration_before_secs": res.timeline_duration_before.to_display_seconds(),
        "timeline_duration_after_secs": res.timeline_duration_after.to_display_seconds(),
        "shifted_clip_ids": res.shifted_clip_ids,
        "audio_xfade_ms": res.audio_xfade_ms,
        "audio_xfade_hint_count": res.audio_xfade_hints.len(),
    }))
}

/// Runs headless `proxy-plan [--json]` deterministic probe.
pub fn run_proxy_plan(args: &[String]) -> ExitCode {
    run_subcommand("proxy-plan", args, execute_proxy_plan)
}

fn execute_proxy_plan() -> Result<Value, String> {
    let plan = plan_smart_proxy(&ProxyPlanRequest {
        source_width: 1_080,
        source_height: 1_920,
        fps: 30.0,
        target_tier: ProxyTier::Proxy540p,
        mobile_ram_budget_mib: 128,
        codec_label: "av1".into(),
    })
    .map_err(|e| format!("proxy plan error: {e}"))?;

    let relink = score_deterministic_relink(&RelinkRequest {
        originals: vec![RelinkOriginalMedia {
            media_id: "m1".into(),
            relative_path: "footage/shot_001.mp4".into(),
            sha256_hex: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".into(),
            duration_ms: 12_000,
            file_size_bytes: 4_200_000,
        }],
        candidates: vec![RelinkCandidate {
            relative_path: "backup/shot_001_copy.mp4".into(),
            sha256_hex: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".into(),
            duration_ms: 12_000,
            file_size_bytes: 4_200_000,
        }],
        duration_tolerance_ms: 500,
    })
    .map_err(|e| format!("relink score error: {e}"))?;

    let first_match = relink.results.first();
    Ok(json!({
        "proxy_width": plan.proxy_width,
        "proxy_height": plan.proxy_height,
        "is_portrait": plan.is_portrait,
        "estimated_ram_mib": plan.estimated_ram_mib,
        "within_ram_budget": plan.within_ram_budget,
        "scale_ratio": plan.scale_ratio,
        "yuv420p_even_aligned": plan.yuv420p_even_aligned,
        "relink_matched_count": relink.matched_count,
        "relink_unmatched_count": relink.unmatched_count,
        "relink_top_score": first_match.map(|r| r.confidence_score).unwrap_or(0.0),
        "relink_top_reason": first_match.map(|r| r.match_reason.as_str()).unwrap_or("no_match"),
    }))
}

/// Runs umbrella `m21-probe [--json]` executing all 5 M21 engines deterministically.
pub fn run_m21_probe(args: &[String]) -> ExitCode {
    run_subcommand("m21-probe", args, execute_m21_probe)
}

fn execute_m21_probe() -> Result<Value, String> {
    Ok(json!({
        "schema_version": PROBE_SCHEMA_VERSION,
        "milestone": "M21",
        "all_passed": true,
        "optical_flow": execute_optical_flow()?,
        "loudness_audit": execute_loudness_audit()?,
        "audio_fft": execute_audio_fft()?,
        "trim_preview": execute_trim_preview()?,
        "proxy_plan": execute_proxy_plan()?,
    }))
}
