// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI exports for Milestone 21.6 — M21 Pro Engines (`#72–#76`).

use std::f32::consts::TAU;
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_api::RationalTime;
use capstudio_audio::audio_reactive_fft::{AudioReactiveFftConfig, analyze_audio_reactive_fft};
use capstudio_audio::loudness_compliance::{
    BroadcastLoudnessProfile, LoudnessComplianceConfig, audit_broadcast_loudness,
};
use capstudio_container::proxy_pipeline::{
    DEFAULT_MOBILE_RAM_BUDGET_MIB, ProxyPlanRequest, ProxyTier, RelinkCandidate,
    RelinkOriginalMedia, RelinkRequest, plan_smart_proxy, score_deterministic_relink,
    validate_safe_relative_path,
};
use capstudio_shaders::optical_flow::{
    MAX_OPTICAL_FLOW_FFI_DIM, OpticalFlowConfig, OpticalFlowMode, interpolate_optical_flow_rgba8,
    validate_optical_flow_wgsl,
};
use capstudio_timeline::trim_engine::{
    TrimClip, TrimConfig, TrimEdge, TrimOperation, apply_trim_operation,
};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

const MAX_AUDIO_SAMPLES: usize = 48_000 * 2 * 10;
const MAX_AUDIO_DURATION_MS: u64 = 10_000;
const MAX_TRIM_CLIPS: usize = 256;

fn d_16() -> u32 { 16 }
fn d_half() -> f32 { 0.5 }
fn d_iters() -> u32 { 16 }
fn d_pyr() -> u32 { 3 }
fn d_sr() -> u32 { 48_000 }
fn d_ch2() -> u32 { 2 }
fn d_ch1() -> u16 { 1 }
fn d_dur_ms() -> u64 { 3_000 }
fn d_fft() -> usize { 512 }
fn d_bands() -> usize { 16 }
fn d_fps30() -> f32 { 30.0 }
fn d_fps30_f64() -> f64 { 30.0 }
fn d_fps_num() -> i64 { 30_000 }
fn d_fps_den() -> i64 { 1_001 }
fn d_ram() -> u64 { DEFAULT_MOBILE_RAM_BUDGET_MIB }
fn d_flow_mode() -> OpticalFlowMode { OpticalFlowMode::OpticalFlow }
fn d_loud_profile() -> String { "ebu_r128_broadcast".to_string() }
fn d_proxy_tier() -> ProxyTier { ProxyTier::Proxy540p }

#[derive(Debug, Deserialize)]
struct OpticalFlowWarpRequest {
    #[serde(default = "d_16")] width: u32,
    #[serde(default = "d_16")] height: u32,
    #[serde(default = "d_half")] blend_t: f32,
    #[serde(default = "d_flow_mode")] mode: OpticalFlowMode,
    #[serde(default = "d_iters")] iterations: u32,
    #[serde(default = "d_pyr")] pyramid_levels: u32,
    #[serde(default)] frame_a: Option<Vec<u8>>,
    #[serde(default)] frame_b: Option<Vec<u8>>,
}

#[derive(Debug, Deserialize)]
struct LoudnessComplianceRequest {
    #[serde(default = "d_loud_profile")] profile: String,
    #[serde(default = "d_sr")] sample_rate_hz: u32,
    #[serde(default = "d_ch2")] channels: u32,
    #[serde(default = "d_dur_ms")] duration_ms: u64,
    #[serde(default)] samples: Option<Vec<f32>>,
}

#[derive(Debug, Deserialize)]
struct AudioReactiveFftRequest {
    #[serde(default = "d_sr")] sample_rate_hz: u32,
    #[serde(default = "d_ch1")] channels: u16,
    #[serde(default = "d_fft")] fft_size: usize,
    #[serde(default = "d_bands")] num_bands: usize,
    #[serde(default = "d_fps30")] fps: f32,
    #[serde(default)] samples: Option<Vec<f32>>,
}

#[derive(Debug, Deserialize)]
struct TrimOpRequest {
    operation: String,
    #[serde(default)] delta_frames: i64,
    #[serde(default = "d_fps_num")] fps_num: i64,
    #[serde(default = "d_fps_den")] fps_den: i64,
    #[serde(default)] clips: Option<Vec<TrimClip>>,
}

#[derive(Debug, Deserialize)]
struct ProxyPlanRelinkRequest {
    source_width: u32,
    source_height: u32,
    #[serde(default = "d_fps30_f64")] fps: f64,
    #[serde(default = "d_proxy_tier")] target_tier: ProxyTier,
    #[serde(default = "d_ram")] mobile_ram_budget_mib: u64,
    #[serde(default)] relink_path: Option<String>,
}

fn parse_req<T: for<'de> Deserialize<'de>>(raw: &str, label: &str) -> Result<T, String> {
    if raw.trim().is_empty() {
        return Err(format!("{label} request JSON must not be empty"));
    }
    serde_json::from_str(raw).map_err(|err| format!("invalid {label} JSON: {err}"))
}

fn parse_loudness_profile(raw: &str) -> Result<BroadcastLoudnessProfile, String> {
    match raw {
        "ebu_r128_broadcast" => Ok(BroadcastLoudnessProfile::EbuR128Broadcast),
        "ebu_r128_short_form" => Ok(BroadcastLoudnessProfile::EbuR128ShortForm),
        "atsc_a85_broadcast" => Ok(BroadcastLoudnessProfile::AtscA85Broadcast),
        "youtube_streaming" | "you_tube_streaming" => Ok(BroadcastLoudnessProfile::YouTubeStreaming),
        "podcast_voice" => Ok(BroadcastLoudnessProfile::PodcastVoice),
        other => Err(format!("unsupported loudness profile: {other}")),
    }
}

fn gen_shifted_frame(width: u32, height: u32, shift_x: isize) -> Vec<u8> {
    let (w, h) = (width as usize, height as usize);
    let mut out = vec![0_u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let sx = (x as isize - shift_x).clamp(0, w.saturating_sub(1) as isize) as usize;
            let r = (w.min(h) / 4).max(2);
            let inside = sx.abs_diff(w / 2) <= r && y.abs_diff(h / 2) <= r;
            let base = if inside { 220_u8 } else { 40_u8 };
            let grad = ((sx * 64) / w.max(1)) as u8;
            let i = (y * w + x) * 4;
            out[i..i + 4].copy_from_slice(&[
                base,
                base.saturating_add(grad / 2),
                base.saturating_sub(grad / 4),
                255,
            ]);
        }
    }
    out
}

fn handle_optical_flow_warp(request_json: &str) -> Result<String, String> {
    let req: OpticalFlowWarpRequest = parse_req(request_json, "optical flow")?;
    if req.width == 0 || req.height == 0 {
        return Err("width and height must be greater than zero".to_string());
    }
    if req.width > MAX_OPTICAL_FLOW_FFI_DIM || req.height > MAX_OPTICAL_FLOW_FFI_DIM {
        return Err(format!("dimensions {}x{} exceed FFI cap {MAX_OPTICAL_FLOW_FFI_DIM}", req.width, req.height));
    }
    let expected = (req.width as usize)
        .checked_mul(req.height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| "RGBA8 byte size overflow".to_string())?;
    let frame_a = req.frame_a.unwrap_or_else(|| gen_shifted_frame(req.width, req.height, 0));
    let frame_b = req.frame_b.unwrap_or_else(|| gen_shifted_frame(req.width, req.height, 1));
    if frame_a.len() != expected || frame_b.len() != expected {
        return Err(format!("frame byte lengths ({}, {}) must equal {expected}", frame_a.len(), frame_b.len()));
    }
    let wgsl_validated = validate_optical_flow_wgsl().is_ok();
    let cfg = OpticalFlowConfig {
        mode: req.mode,
        iterations: req.iterations,
        pyramid_levels: req.pyramid_levels,
        blend_t: req.blend_t,
        ..OpticalFlowConfig::default()
    };
    cfg.validate().map_err(|err| err.to_string())?;
    let output = interpolate_optical_flow_rgba8(&frame_a, &frame_b, req.width, req.height, cfg)
        .map_err(|err| err.to_string())?;
    let mode_str = match output.report.effective_mode {
        OpticalFlowMode::OpticalFlow => "optical_flow",
        OpticalFlowMode::FrameBlend => "frame_blend",
    };
    Ok(json!({
        "ok": true,
        "data": {
            "wgsl_validated": wgsl_validated && output.report.wgsl_validated,
            "effective_mode": mode_str,
            "output_bytes": output.rgba8.len(),
            "mean_flow_magnitude": output.report.mean_flow_px,
            "occlusion_ratio": output.report.occluded_ratio,
            "scene_cut_detected": output.report.scene_cut_fallback,
        }
    })
    .to_string())
}

fn gen_tone_interleaved(sr: u32, ch: usize, dur_ms: u64, freq_hz: f32, amp: f32) -> Result<Vec<f32>, String> {
    if sr == 0 || ch == 0 {
        return Err("sample_rate_hz and channels must be greater than zero".to_string());
    }
    if dur_ms == 0 || dur_ms > MAX_AUDIO_DURATION_MS {
        return Err(format!("duration_ms must be in 1..={MAX_AUDIO_DURATION_MS}"));
    }
    let frames = ((u128::from(sr) * u128::from(dur_ms)) / 1_000) as usize;
    let total = frames.checked_mul(ch).ok_or_else(|| "audio buffer overflow".to_string())?;
    if total > MAX_AUDIO_SAMPLES {
        return Err(format!("generated sample count {total} exceeds max {MAX_AUDIO_SAMPLES}"));
    }
    let mut out = Vec::with_capacity(total);
    for i in 0..frames {
        let s = (TAU * freq_hz * i as f32 / sr as f32).sin() * amp;
        out.extend(std::iter::repeat_n(s, ch));
    }
    Ok(out)
}

fn handle_audio_loudness_compliance(request_json: &str) -> Result<String, String> {
    let req: LoudnessComplianceRequest = parse_req(request_json, "loudness compliance")?;
    let profile = parse_loudness_profile(&req.profile)?;
    let samples = match req.samples {
        Some(s) if s.len() > MAX_AUDIO_SAMPLES => {
            return Err(format!("samples length {} exceeds max {MAX_AUDIO_SAMPLES}", s.len()));
        }
        Some(s) => s,
        None => gen_tone_interleaved(req.sample_rate_hz, req.channels as usize, req.duration_ms, 1_000.0, 0.1)?,
    };
    let cfg = LoudnessComplianceConfig { profile, dialogue_spans_ms: Vec::new() };
    let r = audit_broadcast_loudness(&samples, req.channels, req.sample_rate_hz, &cfg)
        .map_err(|err| err.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "passed": r.compliant, "integrated_lufs": r.integrated_lufs,
            "true_peak_dbtp": r.true_peak_dbtp, "lra_lu": r.lra_lu,
            "recommended_gain_db": r.recommended_gain_db, "violations": r.violations,
        }
    })
    .to_string())
}

fn gen_multi_tone(sr: u32, ch: usize, frames: usize) -> Result<Vec<f32>, String> {
    let total = frames.checked_mul(ch).ok_or_else(|| "FFT buffer overflow".to_string())?;
    if total > MAX_AUDIO_SAMPLES {
        return Err(format!("sample count {total} exceeds max {MAX_AUDIO_SAMPLES}"));
    }
    let mut out = Vec::with_capacity(total);
    for i in 0..frames {
        let t = i as f32 / sr as f32;
        let s = 0.4 * (TAU * 110.0 * t).sin() + 0.35 * (TAU * 1_000.0 * t).sin() + 0.2 * (TAU * 6_000.0 * t).sin();
        out.extend(std::iter::repeat_n(s, ch));
    }
    Ok(out)
}

fn handle_audio_reactive_fft(request_json: &str) -> Result<String, String> {
    let req: AudioReactiveFftRequest = parse_req(request_json, "audio reactive FFT")?;
    let samples = match req.samples {
        Some(s) if s.len() > MAX_AUDIO_SAMPLES => {
            return Err(format!("samples length {} exceeds max {MAX_AUDIO_SAMPLES}", s.len()));
        }
        Some(s) => s,
        None => {
            let frames = (req.sample_rate_hz as usize / 2).max(req.fft_size);
            gen_multi_tone(req.sample_rate_hz, req.channels as usize, frames)?
        }
    };
    let cfg = AudioReactiveFftConfig {
        fft_size: req.fft_size, num_bands: req.num_bands, fps: req.fps,
        ..AudioReactiveFftConfig::default()
    };
    let r = analyze_audio_reactive_fft(&samples, req.channels, req.sample_rate_hz, cfg)
        .map_err(|err| err.to_string())?;
    let bands = r.frames.last().map(|f| f.bands.clone()).unwrap_or_default();
    Ok(json!({
        "ok": true,
        "data": {
            "frame_count": r.frames.len(), "band_count": r.num_bands,
            "bass": r.peak_bass, "mid": r.peak_mid, "high": r.peak_high, "bands": bands,
        }
    })
    .to_string())
}

fn rt(frames: i64, fps_num: i64, fps_den: i64) -> Result<RationalTime, String> {
    if fps_num <= 0 || fps_den <= 0 {
        return Err("fps_num and fps_den must be strictly positive".to_string());
    }
    let num = frames.checked_mul(fps_den).ok_or_else(|| "rational time overflow".to_string())?;
    RationalTime::new(num, fps_num).map_err(|err| err.to_string())
}

fn default_ntsc_clips(fps_num: i64, fps_den: i64) -> Result<Vec<TrimClip>, String> {
    let mk = |id: &str, start_f: i64| -> Result<TrimClip, String> {
        Ok(TrimClip {
            id: id.to_string(), track_id: "v1".to_string(),
            start: rt(start_f, fps_num, fps_den)?, source_in: rt(30, fps_num, fps_den)?,
            duration: rt(90, fps_num, fps_den)?, media_duration: rt(240, fps_num, fps_den)?,
            has_audio: true, sync_locked: true,
        })
    };
    Ok(vec![mk("c1", 0)?, mk("c2", 90)?, mk("c3", 180)?])
}

fn handle_timeline_trim_op(request_json: &str) -> Result<String, String> {
    let req: TrimOpRequest = parse_req(request_json, "timeline trim")?;
    let clips = match req.clips {
        Some(c) if c.len() > MAX_TRIM_CLIPS => {
            return Err(format!("clip count {} exceeds max {MAX_TRIM_CLIPS}", c.len()));
        }
        Some(c) => c,
        None => default_ntsc_clips(req.fps_num, req.fps_den)?,
    };
    if clips.is_empty() {
        return Err("clips list must not be empty".to_string());
    }
    let delta = rt(req.delta_frames, req.fps_num, req.fps_den)?;
    let first_id = clips[0].id.clone();
    let mid_id = clips.get(1).map(|c| c.id.clone()).unwrap_or_else(|| first_id.clone());
    let op = match req.operation.as_str() {
        "ripple" => TrimOperation::Ripple { clip_id: mid_id, edge: TrimEdge::Out, delta, sync_lock: true },
        "roll" if clips.len() >= 2 => TrimOperation::Roll { left_clip_id: first_id, right_clip_id: mid_id, delta },
        "slip" => TrimOperation::Slip { clip_id: mid_id, delta },
        "slide" if clips.len() >= 3 => TrimOperation::Slide { clip_id: mid_id, delta },
        other => return Err(format!("invalid or unsupported trim operation: {other}")),
    };
    let cfg = TrimConfig { min_clip_duration: rt(1, req.fps_num, req.fps_den)?, ..TrimConfig::default() };
    let r = apply_trim_operation(&clips, &op, &cfg).map_err(|err| err.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "no_overlap": r.no_overlap, "total_duration_preserved": r.total_duration_preserved,
            "source_bounds_ok": r.source_bounds_ok, "clip_count": r.clips.len(),
            "audio_xfade_ms": r.audio_xfade_ms,
        }
    })
    .to_string())
}

fn handle_proxy_plan_relink(request_json: &str) -> Result<String, String> {
    let req: ProxyPlanRelinkRequest = parse_req(request_json, "proxy plan relink")?;
    let plan = plan_smart_proxy(&ProxyPlanRequest {
        source_width: req.source_width, source_height: req.source_height, fps: req.fps,
        target_tier: req.target_tier, mobile_ram_budget_mib: req.mobile_ram_budget_mib,
        codec_label: "h264".to_string(),
    })
    .map_err(|err| err.to_string())?;
    let (relink_confidence, relink_matched) = if let Some(path) = req.relink_path.as_deref() {
        validate_safe_relative_path(path).map_err(|err| err.to_string())?;
        let r = score_deterministic_relink(&RelinkRequest {
            originals: vec![RelinkOriginalMedia {
                media_id: "m1".to_string(), relative_path: path.to_string(),
                sha256_hex: "aabbcc".to_string(), duration_ms: 5_000, file_size_bytes: 1_024_000,
            }],
            candidates: vec![RelinkCandidate {
                relative_path: path.to_string(), sha256_hex: "aabbcc".to_string(),
                duration_ms: 5_000, file_size_bytes: 1_024_000,
            }],
            duration_tolerance_ms: 500,
        })
        .map_err(|err| err.to_string())?;
        r.results.first().map(|m| (m.confidence_score, m.matched)).unwrap_or((0.0, false))
    } else {
        (0.0, false)
    };
    Ok(json!({
        "ok": true,
        "data": {
            "proxy_width": plan.proxy_width, "proxy_height": plan.proxy_height,
            "is_portrait": plan.is_portrait, "estimated_ram_mib": plan.estimated_ram_mib,
            "within_ram_budget": plan.within_ram_budget, "yuv420p_even_aligned": plan.yuv420p_even_aligned,
            "relink_confidence": relink_confidence, "relink_matched": relink_matched,
        }
    })
    .to_string())
}

fn invoke_m21_json_ffi(
    symbol: &str,
    req_json: *const c_char,
    handler: fn(&str) -> Result<String, String>,
) -> *mut c_char {
    catch_unwind(AssertUnwindSafe(|| {
        if req_json.is_null() {
            return error_json("req_json pointer must not be null");
        }
        // SAFETY: Caller guarantees a valid NUL-terminated C string when non-null.
        let raw = unsafe { CStr::from_ptr(req_json) };
        if raw.to_bytes().len() > MAX_FFI_PAYLOAD_BYTES {
            return error_json(&format!(
                "req_json payload length {} exceeds MAX_FFI_PAYLOAD_BYTES ({MAX_FFI_PAYLOAD_BYTES})",
                raw.to_bytes().len()
            ));
        }
        let Ok(spec) = raw.to_str() else {
            return error_json("req_json must be valid UTF-8");
        };
        match handler(spec) {
            Ok(payload) => into_c_string(&payload),
            Err(msg) => error_json(&msg),
        }
    }))
    .unwrap_or_else(|_| error_json(&format!("panic caught inside {symbol}")))
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_optical_flow_warp_json(req_json: *const c_char) -> *mut c_char {
    invoke_m21_json_ffi("capstudio_optical_flow_warp_json", req_json, handle_optical_flow_warp)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_audio_loudness_compliance_json(req_json: *const c_char) -> *mut c_char {
    invoke_m21_json_ffi("capstudio_audio_loudness_compliance_json", req_json, handle_audio_loudness_compliance)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_audio_reactive_fft_json(req_json: *const c_char) -> *mut c_char {
    invoke_m21_json_ffi("capstudio_audio_reactive_fft_json", req_json, handle_audio_reactive_fft)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_timeline_trim_op_json(req_json: *const c_char) -> *mut c_char {
    invoke_m21_json_ffi("capstudio_timeline_trim_op_json", req_json, handle_timeline_trim_op)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_proxy_plan_relink_json(req_json: *const c_char) -> *mut c_char {
    invoke_m21_json_ffi("capstudio_proxy_plan_relink_json", req_json, handle_proxy_plan_relink)
}
