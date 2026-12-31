// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI exports for Milestone 17.5 (52/52 bridge surface):
//! - `capstudio_compute_video_scopes_json`: Broadcast luma waveform, RGB parade,
//!   histogram, Cb/Cr vectorscope, and gamut legality telemetry (`capstudio_render::scopes`).
//! - `capstudio_detect_beats_json`: Spectral-flux onset & autocorrelation BPM beat-grid
//!   detection plus beat-synced montage cut snapping (`capstudio_audio::beat_sync`).
//! - `capstudio_multicam_autodirect_json`: Multi-camera podcast/interview auto-director
//!   cut planning (`capstudio_timeline::multicam`).

use std::f32::consts::TAU;
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_audio::beat_sync::{
    BeatDetectConfig, CutSnapConfig, detect_beat_grid, plan_beat_synced_cuts,
};
use capstudio_render::scopes::{ScopeColorSpace, ScopeConfig, compute_scopes_rgba8};
use capstudio_timeline::multicam::{
    CameraAngle, MulticamDirectorConfig, SpeakerActivitySegment, plan_multicam_cuts,
};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};

const MAX_SCOPE_PIXELS: usize = 256 * 256;
const MAX_PCM_SAMPLES: usize = 48_000 * 30;
const MAX_SYNTHETIC_DURATION_MS: u64 = 30_000;
const MIN_SYNTHETIC_DURATION_MS: u64 = 100;
const MAX_SYNTHETIC_BPM: f32 = 300.0;
const MAX_CANDIDATE_CUTS: usize = 4_096;
const MAX_MULTICAM_ANGLES: usize = 64;
const MAX_MULTICAM_SEGMENTS: usize = 16_384;

const SMPTE_BARS_75: [[u8; 3]; 7] = [
    [191, 191, 191],
    [191, 191, 0],
    [0, 191, 191],
    [0, 191, 0],
    [191, 0, 191],
    [191, 0, 0],
    [0, 0, 191],
];

#[derive(Debug, Deserialize)]
struct VideoScopesRequest {
    #[serde(default = "default_scope_width")]
    width: u32,
    #[serde(default = "default_scope_height")]
    height: u32,
    #[serde(default)]
    rgba_bytes: Option<Vec<u8>>,
    #[serde(default)]
    use_smpte_bars: bool,
    #[serde(default = "default_color_space")]
    color_space: String,
    #[serde(default = "default_scope_columns")]
    columns: usize,
    #[serde(default = "default_scope_bins")]
    bins: usize,
    #[serde(default = "default_vectorscope_size")]
    vectorscope_size: usize,
    #[serde(default)]
    legal_range_min: Option<f32>,
    #[serde(default)]
    legal_range_max: Option<f32>,
}

fn default_scope_width() -> u32 { 64 }
fn default_scope_height() -> u32 { 36 }
fn default_color_space() -> String { "rec709".to_string() }
fn default_scope_columns() -> usize { 64 }
fn default_scope_bins() -> usize { 256 }
fn default_vectorscope_size() -> usize { 64 }

#[derive(Debug, Deserialize)]
struct DetectBeatsRequest {
    #[serde(default = "default_sample_rate")]
    sample_rate: u32,
    #[serde(default = "default_min_bpm")]
    min_bpm: f32,
    #[serde(default = "default_max_bpm")]
    max_bpm: f32,
    #[serde(default = "default_sensitivity")]
    sensitivity: f32,
    #[serde(default = "default_beats_per_bar")]
    beats_per_bar: u32,
    #[serde(default)]
    mono_pcm: Option<Vec<f32>>,
    #[serde(default)]
    synthetic_bpm: Option<f32>,
    #[serde(default)]
    duration_ms: Option<u64>,
    #[serde(default)]
    candidate_cuts_ms: Option<Vec<u64>>,
    #[serde(default)]
    min_clip_ms: Option<u64>,
    #[serde(default)]
    max_snap_window_ms: Option<u64>,
    #[serde(default)]
    prefer_downbeats: Option<bool>,
}

fn default_sample_rate() -> u32 { 48_000 }
fn default_min_bpm() -> f32 { 60.0 }
fn default_max_bpm() -> f32 { 190.0 }
fn default_sensitivity() -> f32 { 1.0 }
fn default_beats_per_bar() -> u32 { 4 }

#[derive(Debug, Deserialize)]
struct MulticamAutodirectRequest {
    angles: Vec<CameraAngle>,
    #[serde(default)]
    segments: Vec<SpeakerActivitySegment>,
    total_duration_ms: u64,
    #[serde(default)]
    min_shot_duration_ms: Option<u64>,
    #[serde(default)]
    hysteresis_ms: Option<u64>,
    #[serde(default)]
    wide_shot_on_overlap: Option<bool>,
    #[serde(default)]
    wide_shot_on_silence: Option<bool>,
    #[serde(default)]
    fps_num: Option<i64>,
    #[serde(default)]
    fps_den: Option<i64>,
}

fn parse_color_space(raw: &str) -> Result<ScopeColorSpace, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "rec709" => Ok(ScopeColorSpace::Rec709),
        "bt2020" => Ok(ScopeColorSpace::Bt2020),
        other => Err(format!("unsupported color_space `{other}` (expected `rec709` or `bt2020`)")),
    }
}

fn generate_smpte_bars_rgba8(width: u32, height: u32) -> Vec<u8> {
    let (w, h) = (width as usize, height as usize);
    let mut out = vec![0_u8; w * h * 4];
    for y in 0..h {
        let row = y * w * 4;
        for x in 0..w {
            let bar_idx = ((x * SMPTE_BARS_75.len()) / w).min(SMPTE_BARS_75.len() - 1);
            let [r, g, b] = SMPTE_BARS_75[bar_idx];
            let base = row + x * 4;
            out[base..base + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
    out
}

fn generate_synthetic_beat_pcm(
    sample_rate: u32,
    bpm: f32,
    duration_ms: u64,
    beats_per_bar: u32,
) -> Result<Vec<f32>, String> {
    if !bpm.is_finite() || bpm <= 0.0 || bpm > MAX_SYNTHETIC_BPM {
        return Err(format!("synthetic_bpm must be finite and within (0.0..={MAX_SYNTHETIC_BPM}]"));
    }
    if !(MIN_SYNTHETIC_DURATION_MS..=MAX_SYNTHETIC_DURATION_MS).contains(&duration_ms) {
        return Err(format!(
            "duration_ms {duration_ms} out of {MIN_SYNTHETIC_DURATION_MS}..={MAX_SYNTHETIC_DURATION_MS}"
        ));
    }
    let total_samples = ((u128::from(sample_rate) * u128::from(duration_ms)) / 1_000) as usize;
    if total_samples == 0 || total_samples > MAX_PCM_SAMPLES {
        return Err(format!("synthetic PCM length {total_samples} exceeds 1..={MAX_PCM_SAMPLES}"));
    }
    let mut pcm = vec![0.0_f32; total_samples];
    let period_samples = f64::from(sample_rate) * 60.0 / f64::from(bpm);
    let burst_samples = ((f64::from(sample_rate) * 0.030).round() as usize).max(16);
    let bpb = beats_per_bar.max(1) as usize;
    let sr = sample_rate as f32;

    for beat_idx in 0_usize.. {
        let start = (beat_idx as f64 * period_samples).round() as usize;
        if start >= total_samples {
            break;
        }
        let gain = if beat_idx.is_multiple_of(bpb) { 0.95_f32 } else { 0.65_f32 };
        let end = (start + burst_samples).min(total_samples);
        for (offset, slot) in pcm[start..end].iter_mut().enumerate() {
            let t = offset as f32 / sr;
            let env = (-t * 85.0).exp();
            let sig = (TAU * 120.0 * t).sin()
                + 0.55 * (TAU * 440.0 * t).sin()
                + 0.35 * (TAU * 1_320.0 * t).sin();
            *slot = (*slot + gain * env * sig * 0.5).clamp(-1.0, 1.0);
        }
    }
    Ok(pcm)
}

fn handle_compute_video_scopes(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("video scopes request JSON must not be empty".to_string());
    }
    let req: VideoScopesRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid video scopes JSON: {err}"))?;
    if req.width == 0 || req.height == 0 {
        return Err("width and height must be greater than zero".to_string());
    }
    let total_pixels = (req.width as usize)
        .checked_mul(req.height as usize)
        .ok_or_else(|| "frame dimensions overflow pixel count".to_string())?;
    if total_pixels > MAX_SCOPE_PIXELS {
        return Err(format!("frame pixel count {total_pixels} exceeds max {MAX_SCOPE_PIXELS}"));
    }

    let color_space = parse_color_space(&req.color_space)?;
    let defaults = ScopeConfig::default();
    let cfg = ScopeConfig {
        columns: req.columns,
        bins: req.bins,
        vectorscope_size: req.vectorscope_size,
        color_space,
        legal_range_min: req.legal_range_min.unwrap_or(defaults.legal_range_min),
        legal_range_max: req.legal_range_max.unwrap_or(defaults.legal_range_max),
    };

    let rgba = if req.use_smpte_bars {
        generate_smpte_bars_rgba8(req.width, req.height)
    } else {
        let bytes = req
            .rgba_bytes
            .ok_or_else(|| "either rgba_bytes or use_smpte_bars=true is required".to_string())?;
        if bytes.len() > MAX_SCOPE_PIXELS * 4 {
            return Err(format!("rgba_bytes length {} exceeds max {}", bytes.len(), MAX_SCOPE_PIXELS * 4));
        }
        bytes
    };

    let report = compute_scopes_rgba8(req.width, req.height, &rgba, &cfg).map_err(|e| e.to_string())?;
    Ok(json!({ "ok": true, "data": report }).to_string())
}

fn handle_detect_beats(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("beat detection request JSON must not be empty".to_string());
    }
    let req: DetectBeatsRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid beat detection JSON: {err}"))?;
    if let Some(ref cuts) = req.candidate_cuts_ms
        && cuts.len() > MAX_CANDIDATE_CUTS
    {
        return Err(format!("candidate_cuts_ms count {} exceeds max {MAX_CANDIDATE_CUTS}", cuts.len()));
    }

    let cfg = BeatDetectConfig {
        sample_rate: req.sample_rate,
        min_bpm: req.min_bpm,
        max_bpm: req.max_bpm,
        sensitivity: req.sensitivity,
        beats_per_bar: req.beats_per_bar,
    };

    let pcm = if let Some(samples) = req.mono_pcm {
        if samples.len() > MAX_PCM_SAMPLES {
            return Err(format!("mono_pcm sample count {} exceeds max {MAX_PCM_SAMPLES}", samples.len()));
        }
        samples
    } else if let Some(bpm) = req.synthetic_bpm {
        if req.sample_rate == 0 || req.sample_rate > 192_000 {
            return Err(format!("invalid sample_rate {}", req.sample_rate));
        }
        generate_synthetic_beat_pcm(req.sample_rate, bpm, req.duration_ms.unwrap_or(4_000), req.beats_per_bar)?
    } else {
        return Err("either mono_pcm or synthetic_bpm is required".to_string());
    };

    let grid = detect_beat_grid(&pcm, &cfg).map_err(|err| err.to_string())?;
    let snap_defaults = CutSnapConfig::default();
    let snap_cfg = CutSnapConfig {
        min_clip_ms: req.min_clip_ms.unwrap_or(snap_defaults.min_clip_ms),
        max_snap_window_ms: req.max_snap_window_ms.unwrap_or(snap_defaults.max_snap_window_ms),
        prefer_downbeats: req.prefer_downbeats.unwrap_or(snap_defaults.prefer_downbeats),
    };
    let snapped_cuts = match req.candidate_cuts_ms.as_deref() {
        Some(cuts) => plan_beat_synced_cuts(cuts, &grid, &snap_cfg).map_err(|err| err.to_string())?,
        None => Vec::new(),
    };

    Ok(json!({ "ok": true, "data": { "beat_grid": grid, "snapped_cuts": snapped_cuts } }).to_string())
}

fn handle_multicam_autodirect(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("multicam autodirect request JSON must not be empty".to_string());
    }
    let req: MulticamAutodirectRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid multicam autodirect JSON: {err}"))?;
    if req.angles.len() > MAX_MULTICAM_ANGLES {
        return Err(format!("angles count {} exceeds max {MAX_MULTICAM_ANGLES}", req.angles.len()));
    }
    if req.segments.len() > MAX_MULTICAM_SEGMENTS {
        return Err(format!("segments count {} exceeds max {MAX_MULTICAM_SEGMENTS}", req.segments.len()));
    }

    let defaults = MulticamDirectorConfig::default();
    let cfg = MulticamDirectorConfig {
        min_shot_duration_ms: req.min_shot_duration_ms.unwrap_or(defaults.min_shot_duration_ms),
        hysteresis_ms: req.hysteresis_ms.unwrap_or(defaults.hysteresis_ms),
        wide_shot_on_overlap: req.wide_shot_on_overlap.unwrap_or(defaults.wide_shot_on_overlap),
        wide_shot_on_silence: req.wide_shot_on_silence.unwrap_or(defaults.wide_shot_on_silence),
        fps_num: req.fps_num.unwrap_or(defaults.fps_num),
        fps_den: req.fps_den.unwrap_or(defaults.fps_den),
    };

    let plan = plan_multicam_cuts(&req.angles, &req.segments, req.total_duration_ms, &cfg)
        .map_err(|err| err.to_string())?;
    Ok(json!({ "ok": true, "data": plan }).to_string())
}

fn invoke_json_ffi(
    symbol: &str,
    request_json: *const c_char,
    handler: fn(&str) -> Result<String, String>,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if request_json.is_null() {
            return error_json("request_json pointer must not be null");
        }
        // SAFETY: Caller guarantees a valid NUL-terminated C string when non-null.
        let raw = unsafe { CStr::from_ptr(request_json) };
        if raw.to_bytes().len() > crate::ffi_abi::MAX_FFI_PAYLOAD_BYTES {
            return error_json("request_json exceeds 16 MiB FFI payload cap");
        }
        let Ok(spec) = raw.to_str() else {
            return error_json("request_json must be valid UTF-8");
        };
        match handler(spec) {
            Ok(payload) => into_c_string(&payload),
            Err(msg) => error_json(&msg),
        }
    }));

    match result {
        Ok(ptr) => ptr,
        Err(_) => error_json(&format!("panic caught inside {symbol}")),
    }
}

/// Computes broadcast video scopes (waveform, RGB parade, histogram, vectorscope, gamut).
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_compute_video_scopes_json(
    request_json: *const c_char,
) -> *mut c_char {
    invoke_json_ffi("capstudio_compute_video_scopes_json", request_json, handle_compute_video_scopes)
}

/// Detects spectral-flux onsets, BPM beat grid, and optional beat-synced montage cuts.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_detect_beats_json(request_json: *const c_char) -> *mut c_char {
    invoke_json_ffi("capstudio_detect_beats_json", request_json, handle_detect_beats)
}

/// Plans contiguous multi-camera auto-director cuts from speaker activity segments.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_multicam_autodirect_json(
    request_json: *const c_char,
) -> *mut c_char {
    invoke_json_ffi("capstudio_multicam_autodirect_json", request_json, handle_multicam_autodirect)
}
