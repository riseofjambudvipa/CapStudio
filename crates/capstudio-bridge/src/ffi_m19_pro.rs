// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI exports for Milestone 19.5 — M19 Pro Engines:
//! - `capstudio_film_emulation_preview_json` (`capstudio_shaders::film_emulation`)
//! - `capstudio_render_assist_overlay_json` (`capstudio_render::assist_overlays`)
//! - `capstudio_audio_multiband_dynamics_json` (`capstudio_audio::multiband_dynamics`)
//! - `capstudio_smart_cache_plan_json` (`capstudio_render::smart_cache_planner`)

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_audio::multiband_dynamics::{
    MultibandDynamicsConfig, process_multiband_dynamics_mono,
};
use capstudio_render::assist_overlays::{
    AssistOverlayMode, FocusPeakingConfig, ZebraConfig, render_assist_overlay_rgba8,
};
use capstudio_render::smart_cache_planner::{CacheSegmentSpec, plan_smart_render_cache};
use capstudio_shaders::film_emulation::{
    FilmEmulationUniforms, apply_film_emulation_rgba8, validate_film_emulation_wgsl,
};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};

const MAX_PIXEL_COUNT: usize = 256 * 256;
const MAX_MULTIBAND_SAMPLES: usize = 48_000 * 10;
const MAX_CACHE_SEGMENTS: usize = 4_096;

#[derive(Debug, Deserialize)]
struct FilmEmulationRequest {
    width: u32,
    height: u32,
    #[serde(default)]
    rgba_bytes: Option<Vec<u8>>,
    #[serde(default)]
    use_test_pattern: bool,
    #[serde(default)]
    uniforms: FilmEmulationUniforms,
}

#[derive(Debug, Deserialize)]
struct AssistOverlayRequest {
    width: u32,
    height: u32,
    #[serde(default)]
    rgba_bytes: Option<Vec<u8>>,
    #[serde(default)]
    use_test_pattern: bool,
    #[serde(default)]
    mode: AssistOverlayMode,
    #[serde(default)]
    zebra: ZebraConfig,
    #[serde(default)]
    peaking: FocusPeakingConfig,
}

#[derive(Debug, Deserialize)]
struct MultibandDynamicsRequest {
    #[serde(default)]
    samples: Vec<f32>,
    #[serde(default)]
    config: MultibandDynamicsConfig,
}

#[derive(Debug, Deserialize)]
struct SmartCachePlanRequest {
    #[serde(default)]
    existing: Vec<CacheSegmentSpec>,
    #[serde(default)]
    desired: Vec<CacheSegmentSpec>,
    max_budget_bytes: u64,
}

fn build_test_pattern_rgba8(width: u32, height: u32) -> Vec<u8> {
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

fn resolve_rgba_frame(
    width: u32,
    height: u32,
    use_test_pattern: bool,
    rgba_bytes: Option<Vec<u8>>,
) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 {
        return Err("width and height must be greater than zero".to_string());
    }
    let total_pixels = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| "frame dimensions overflow pixel count".to_string())?;
    if total_pixels > MAX_PIXEL_COUNT {
        return Err(format!(
            "frame pixel count {total_pixels} exceeds max {MAX_PIXEL_COUNT}"
        ));
    }
    if use_test_pattern {
        Ok(build_test_pattern_rgba8(width, height))
    } else {
        let bytes = rgba_bytes
            .ok_or_else(|| "either rgba_bytes or use_test_pattern=true is required".to_string())?;
        if bytes.len() > MAX_PIXEL_COUNT * 4 {
            return Err(format!(
                "rgba_bytes length {} exceeds max {}",
                bytes.len(),
                MAX_PIXEL_COUNT * 4
            ));
        }
        Ok(bytes)
    }
}

fn handle_film_emulation_preview(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("film emulation request JSON must not be empty".to_string());
    }
    let req: FilmEmulationRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid film emulation JSON: {err}"))?;
    let rgba = resolve_rgba_frame(req.width, req.height, req.use_test_pattern, req.rgba_bytes)?;
    validate_film_emulation_wgsl().map_err(|err| err.to_string())?;
    let out = apply_film_emulation_rgba8(req.width, req.height, &rgba, &req.uniforms)
        .map_err(|err| err.to_string())?;

    let mut luma_sum = 0.0_f64;
    let px_count = (out.len() / 4).max(1) as f64;
    for chunk in out.as_chunks::<4>().0 {
        luma_sum +=
            (0.2126 * f64::from(chunk[0]) + 0.7152 * f64::from(chunk[1]) + 0.0722 * f64::from(chunk[2]))
                / 255.0;
    }

    Ok(json!({
        "ok": true,
        "data": {
            "width": req.width,
            "height": req.height,
            "wgsl_validated": true,
            "mean_luma": luma_sum / px_count,
            "output_rgba_len": out.len(),
        }
    })
    .to_string())
}

fn handle_render_assist_overlay(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("assist overlay request JSON must not be empty".to_string());
    }
    let req: AssistOverlayRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid assist overlay JSON: {err}"))?;
    let rgba = resolve_rgba_frame(req.width, req.height, req.use_test_pattern, req.rgba_bytes)?;
    let (out, stats) = render_assist_overlay_rgba8(
        req.width,
        req.height,
        &rgba,
        req.mode,
        &req.zebra,
        &req.peaking,
    )
    .map_err(|err| err.to_string())?;

    let mode_label = match req.mode {
        AssistOverlayMode::FalseColor => "false_color",
        AssistOverlayMode::Zebra => "zebra",
        AssistOverlayMode::FocusPeaking => "focus_peaking",
    };

    Ok(json!({
        "ok": true,
        "data": {
            "width": req.width,
            "height": req.height,
            "mode": mode_label,
            "output_rgba_len": out.len(),
            "clipped_high_pct": stats.clipped_high_pct,
            "crushed_low_pct": stats.crushed_low_pct,
            "focus_edge_pct": stats.focus_edge_pct,
            "mean_ire": stats.mean_ire,
        }
    })
    .to_string())
}

fn handle_audio_multiband_dynamics(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("multiband dynamics request JSON must not be empty".to_string());
    }
    let req: MultibandDynamicsRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid multiband dynamics JSON: {err}"))?;
    if req.samples.len() > MAX_MULTIBAND_SAMPLES {
        return Err(format!(
            "samples length {} exceeds max {MAX_MULTIBAND_SAMPLES}",
            req.samples.len()
        ));
    }
    let (processed, report) = process_multiband_dynamics_mono(&req.samples, &req.config)
        .map_err(|err| err.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "sample_rate": report.sample_rate,
            "frames": report.frames,
            "processed_sample_count": processed.len(),
            "max_gain_reduction_db": report.max_gain_reduction_db,
            "band_rms_in_dbfs": report.band_rms_in_dbfs,
            "band_rms_out_dbfs": report.band_rms_out_dbfs,
            "peak_out_dbfs": report.peak_out_dbfs,
        }
    })
    .to_string())
}

fn handle_smart_cache_plan(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("smart cache plan request JSON must not be empty".to_string());
    }
    let req: SmartCachePlanRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid smart cache plan JSON: {err}"))?;
    if req.existing.len() > MAX_CACHE_SEGMENTS {
        return Err(format!(
            "existing segment count {} exceeds max {MAX_CACHE_SEGMENTS}",
            req.existing.len()
        ));
    }
    if req.desired.len() > MAX_CACHE_SEGMENTS {
        return Err(format!(
            "desired segment count {} exceeds max {MAX_CACHE_SEGMENTS}",
            req.desired.len()
        ));
    }
    let plan = plan_smart_render_cache(&req.existing, &req.desired, req.max_budget_bytes)
        .map_err(|err| err.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "cache_hits": plan.cache_hits,
            "dirty_segments": plan.dirty_segments,
            "evicted_segments": plan.evicted_segments,
            "projected_bytes": plan.projected_bytes,
            "hit_ratio": plan.hit_ratio,
        }
    })
    .to_string())
}

fn invoke_m19_json_ffi(
    symbol: &str,
    req_json: *const c_char,
    handler: fn(&str) -> Result<String, String>,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if req_json.is_null() {
            return error_json("req_json pointer must not be null");
        }
        // SAFETY: Caller guarantees a valid NUL-terminated C string when non-null.
        let bytes = unsafe { CStr::from_ptr(req_json) }.to_bytes();
        if bytes.len() > crate::ffi_abi::MAX_FFI_PAYLOAD_BYTES {
            return error_json("req_json exceeds FFI payload size limit");
        }
        let Ok(spec) = std::str::from_utf8(bytes) else {
            return error_json("req_json must be valid UTF-8");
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

/// Validates WGSL and applies film emulation (halation, grain, vignette, CA) on RGBA8 pixels.
///
/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_film_emulation_preview_json(
    req_json: *const c_char,
) -> *mut c_char {
    invoke_m19_json_ffi(
        "capstudio_film_emulation_preview_json",
        req_json,
        handle_film_emulation_preview,
    )
}

/// Renders exposure/focus assist overlays (`false_color`, `zebra`, `focus_peaking`) on RGBA8 pixels.
///
/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_render_assist_overlay_json(
    req_json: *const c_char,
) -> *mut c_char {
    invoke_m19_json_ffi(
        "capstudio_render_assist_overlay_json",
        req_json,
        handle_render_assist_overlay,
    )
}

/// Runs pure-Rust 3-band LR4 multiband dynamics processing on mono PCM samples.
///
/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_audio_multiband_dynamics_json(
    req_json: *const c_char,
) -> *mut c_char {
    invoke_m19_json_ffi(
        "capstudio_audio_multiband_dynamics_json",
        req_json,
        handle_audio_multiband_dynamics,
    )
}

/// Plans smart render-cache reuse, dirty invalidation, and deterministic budget eviction.
///
/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_smart_cache_plan_json(req_json: *const c_char) -> *mut c_char {
    invoke_m19_json_ffi(
        "capstudio_smart_cache_plan_json",
        req_json,
        handle_smart_cache_plan,
    )
}
