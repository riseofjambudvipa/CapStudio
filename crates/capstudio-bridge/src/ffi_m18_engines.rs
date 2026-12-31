// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI exports for Milestone 18.5 — Wave 1 Core Engines:
//! - `capstudio_time_remap_plan_json` (`capstudio_timeline::time_remap`)
//! - `capstudio_hsl_power_window_json` (`capstudio_shaders::hsl_power_window`)
//! - `capstudio_audio_eq_deesser_json` (`capstudio_audio::parametric_eq_deesser`)
//! - `capstudio_motion_track_2d_json` (`capstudio_vfx::motion_tracker`)

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_audio::parametric_eq_deesser::{
    DeEsserConfig, ParametricEq5Config, process_parametric_eq_and_deesser,
};
use capstudio_shaders::hsl_power_window::{HslPowerWindowGrade, apply_hsl_power_window_rgba8};
use capstudio_timeline::time_remap::{SpeedRampCurve, TimeRemapMode};
use capstudio_vfx::motion_tracker::{
    TrackPoint2D, TrackerConfig, track_single_point_luma, track_two_point_similarity_luma,
};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};

const MAX_HSL_PIXELS: usize = 256 * 256;
const MAX_EQ_SAMPLES: usize = 48_000 * 30;
const MAX_TRACK_FRAMES: usize = 120;
const MAX_TRACK_DIM: u32 = 256;

#[derive(Debug, Deserialize)]
struct TimeRemapRequest {
    curve: SpeedRampCurve,
    #[serde(default = "default_fps")]
    fps: f64,
    source_duration_s: f64,
    #[serde(default = "default_sample_count")]
    sample_count: usize,
}

fn default_fps() -> f64 {
    30.0
}

fn default_sample_count() -> usize {
    16
}

#[derive(Debug, Deserialize)]
struct HslPowerWindowRequest {
    width: u32,
    height: u32,
    #[serde(default)]
    rgba_bytes: Option<Vec<u8>>,
    #[serde(default)]
    use_test_pattern: bool,
    #[serde(default)]
    grade: HslPowerWindowGrade,
}

#[derive(Debug, Deserialize)]
struct AudioEqDeEsserRequest {
    #[serde(default)]
    samples: Vec<f32>,
    #[serde(default)]
    eq: ParametricEq5Config,
    #[serde(default)]
    deesser: DeEsserConfig,
    #[serde(default)]
    target_room_tone_dbfs: Option<f32>,
}

#[derive(Debug, Deserialize)]
struct MotionTrack2dRequest {
    width: u32,
    height: u32,
    frames_luma: Vec<Vec<u8>>,
    anchor_a: TrackPoint2D,
    #[serde(default)]
    anchor_b: Option<TrackPoint2D>,
    #[serde(default)]
    config: TrackerConfig,
}

fn handle_time_remap_plan(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("time remap request JSON must not be empty".to_string());
    }
    let req: TimeRemapRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid time remap JSON: {err}"))?;
    let plan = req
        .curve
        .plan_time_remap(req.fps, req.source_duration_s, req.sample_count)
        .map_err(|err| err.to_string())?;
    let mode_label = match plan.mode {
        TimeRemapMode::Nearest => "Nearest",
        TimeRemapMode::FrameBlend => "FrameBlend",
        TimeRemapMode::OpticalFlowHint => "OpticalFlowHint",
    };
    Ok(json!({
        "ok": true,
        "data": {
            "mode": mode_label,
            "fps": plan.fps,
            "total_output_s": plan.total_output_s,
            "total_source_s": plan.total_source_s,
            "sample_count": plan.samples.len(),
            "samples": plan.samples,
            "audio_segments": plan.audio_segments,
        }
    })
    .to_string())
}

fn build_hsl_test_pattern_rgba8(width: u32, height: u32) -> Vec<u8> {
    let (w, h) = (width as usize, height as usize);
    let mut out = vec![0_u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 4;
            let u = ((x as f32 / w.max(1) as f32) * 255.0).round() as u8;
            let v = ((y as f32 / h.max(1) as f32) * 255.0).round() as u8;
            out[idx] = u;
            out[idx + 1] = v;
            out[idx + 2] = 255_u8.saturating_sub(u);
            out[idx + 3] = 255;
        }
    }
    out
}

fn handle_hsl_power_window(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("hsl power window request JSON must not be empty".to_string());
    }
    let req: HslPowerWindowRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid hsl power window JSON: {err}"))?;
    if req.width == 0 || req.height == 0 {
        return Err("width and height must be greater than zero".to_string());
    }
    let total_pixels = (req.width as usize)
        .checked_mul(req.height as usize)
        .ok_or_else(|| "frame dimensions overflow pixel count".to_string())?;
    if total_pixels > MAX_HSL_PIXELS {
        return Err(format!(
            "frame pixel count {total_pixels} exceeds max {MAX_HSL_PIXELS}"
        ));
    }

    let rgba = if req.use_test_pattern {
        build_hsl_test_pattern_rgba8(req.width, req.height)
    } else {
        let bytes = req
            .rgba_bytes
            .ok_or_else(|| "either rgba_bytes or use_test_pattern=true is required".to_string())?;
        if bytes.len() > MAX_HSL_PIXELS * 4 {
            return Err(format!(
                "rgba_bytes length {} exceeds max {}",
                bytes.len(),
                MAX_HSL_PIXELS * 4
            ));
        }
        bytes
    };

    let report = apply_hsl_power_window_rgba8(&rgba, req.width, req.height, &req.grade)
        .map_err(|err| err.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "width": report.width,
            "height": report.height,
            "qualified_pixel_ratio": report.qualified_pixel_ratio,
            "mean_matte": report.mean_matte,
            "wgsl_validated": report.wgsl_validated,
            "output_rgba_len": report.output_rgba8.len(),
        }
    })
    .to_string())
}

fn handle_audio_eq_deesser(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("audio eq/deesser request JSON must not be empty".to_string());
    }
    let req: AudioEqDeEsserRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid audio eq/deesser JSON: {err}"))?;
    if req.samples.len() > MAX_EQ_SAMPLES {
        return Err(format!(
            "samples length {} exceeds max {MAX_EQ_SAMPLES}",
            req.samples.len()
        ));
    }
    let report = process_parametric_eq_and_deesser(
        &req.samples,
        &req.eq,
        &req.deesser,
        req.target_room_tone_dbfs,
    )
    .map_err(|err| err.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "peak_in_dbfs": report.peak_in_dbfs,
            "peak_out_dbfs": report.peak_out_dbfs,
            "max_deesser_reduction_db": report.max_deesser_reduction_db,
            "measured_room_tone": report.measured_room_tone,
            "matched_gain_db": report.matched_gain_db,
            "processed_sample_count": report.processed_samples.len(),
        }
    })
    .to_string())
}

fn handle_motion_track_2d(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("motion track 2d request JSON must not be empty".to_string());
    }
    let req: MotionTrack2dRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid motion track 2d JSON: {err}"))?;
    if req.width == 0 || req.height == 0 || req.width > MAX_TRACK_DIM || req.height > MAX_TRACK_DIM
    {
        return Err(format!(
            "frame dimensions {}x{} must be within 1..={MAX_TRACK_DIM}",
            req.width, req.height
        ));
    }
    if req.frames_luma.len() > MAX_TRACK_FRAMES {
        return Err(format!(
            "frames_luma count {} exceeds max {MAX_TRACK_FRAMES}",
            req.frames_luma.len()
        ));
    }

    let slices: Vec<&[u8]> = req.frames_luma.iter().map(Vec::as_slice).collect();
    let result = match req.anchor_b {
        Some(anchor_b) => track_two_point_similarity_luma(
            &slices,
            req.width,
            req.height,
            req.anchor_a,
            anchor_b,
            req.config,
        ),
        None => track_single_point_luma(&slices, req.width, req.height, req.anchor_a, req.config),
    }
    .map_err(|err| err.to_string())?;
    let mode = if req.anchor_b.is_some() {
        "two_point_similarity"
    } else {
        "single_point"
    };
    Ok(json!({
        "ok": true,
        "data": {
            "mode": mode,
            "anchor": result.anchor,
            "occluded_count": result.occluded_count,
            "mean_confidence": result.mean_confidence,
            "frame_count": result.frames.len(),
            "frames": result.frames,
        }
    })
    .to_string())
}

pub(crate) fn invoke_m18_json_ffi(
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

/// Evaluates speed-ramp curves, Gauss-Legendre source times, and audio tempo segments.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_time_remap_plan_json(request_json: *const c_char) -> *mut c_char {
    invoke_m18_json_ffi("capstudio_time_remap_plan_json", request_json, handle_time_remap_plan)
}

/// Runs HSL secondary color qualification and power-window masking with `naga` WGSL check.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_hsl_power_window_json(
    request_json: *const c_char,
) -> *mut c_char {
    invoke_m18_json_ffi("capstudio_hsl_power_window_json", request_json, handle_hsl_power_window)
}

/// Runs 5-band parametric EQ, split-band dynamic de-esser, and room-tone matching.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_audio_eq_deesser_json(
    request_json: *const c_char,
) -> *mut c_char {
    invoke_m18_json_ffi("capstudio_audio_eq_deesser_json", request_json, handle_audio_eq_deesser)
}

/// Runs pure-Rust single-point or 2-point planar similarity NCC motion tracking.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_motion_track_2d_json(request_json: *const c_char) -> *mut c_char {
    invoke_m18_json_ffi("capstudio_motion_track_2d_json", request_json, handle_motion_track_2d)
}
