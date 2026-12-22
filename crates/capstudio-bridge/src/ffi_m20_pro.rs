// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI exports for Milestone 20.6 — M20 Pro Engines (`#67–#71`):
//! - `capstudio_camera_idt_lut_preview_json`
//! - `capstudio_compound_clip_eval_json`
//! - `capstudio_audio_spatial_binaural_json`
//! - `capstudio_vfx_scene_cut_detect_json`
//! - `capstudio_render_parallax_25d_json`

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_api::RationalTime;
use capstudio_audio::spatial_binaural::{
    BinauralPanConfig, analyze_stereo_field, apply_binaural_pan_mono_to_stereo,
};
use capstudio_render::parallax_25d::{
    ParallaxCamera25D, ParallaxLayerSpec, composite_parallax_25d_rgba8, validate_parallax_25d_wgsl,
};
use capstudio_shaders::camera_idt_lut::{
    CameraIdtLutConfig, CameraLogProfile, CubeLut1D, apply_camera_idt_lut_rgba8,
    validate_camera_idt_lut_wgsl,
};
use capstudio_shaders::cube_lut::CubeLut3D;
use capstudio_timeline::compound_clips::{CompoundClipDef, CompoundRegistry, MAX_NEST_DEPTH};
use capstudio_vfx::scene_cut_detector::{SceneCutConfig, SceneCutKind, detect_scene_cuts_luma_rgba8};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

const MAX_PIXEL_COUNT: usize = 256 * 256;
const MAX_COMPOUND_DEFS: usize = 256;
const MAX_BINAURAL_SAMPLES: usize = 48_000 * 10;
const MAX_SCENE_CUT_FRAMES: usize = 64;
const MAX_SCENE_CUT_PIXELS: usize = 128 * 128;
const MAX_PARALLAX_LAYERS: usize = 16;

fn default_one_f32() -> f32 {
    1.0
}

fn default_zero_time() -> RationalTime {
    RationalTime::ZERO
}

#[derive(Debug, Deserialize)]
struct CameraIdtLutRequest {
    width: u32,
    height: u32,
    #[serde(default)]
    rgba_bytes: Option<Vec<u8>>,
    #[serde(default)]
    use_test_pattern: bool,
    #[serde(default)]
    log_profile: CameraLogProfile,
    #[serde(default)]
    exposure_ev: f32,
    #[serde(default = "default_one_f32")]
    intensity: f32,
    #[serde(default)]
    cube_lut_1d_text: Option<String>,
    #[serde(default)]
    cube_lut_3d_text: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CompoundClipEvalRequest {
    #[serde(default)]
    defs: Vec<CompoundClipDef>,
    root_id: String,
    #[serde(default = "default_zero_time")]
    outer_start: RationalTime,
    #[serde(default = "default_zero_time")]
    outer_in: RationalTime,
    #[serde(default)]
    outer_duration: Option<RationalTime>,
}

#[derive(Debug, Deserialize)]
struct SpatialBinauralRequest {
    #[serde(default)]
    samples: Vec<f32>,
    #[serde(default)]
    config: BinauralPanConfig,
}

#[derive(Debug, Deserialize)]
struct SceneCutDetectRequest {
    width: u32,
    height: u32,
    #[serde(default)]
    frames_rgba: Vec<Vec<u8>>,
    #[serde(default)]
    config: SceneCutConfig,
}

#[derive(Debug, Deserialize)]
struct ParallaxLayerInput {
    spec: ParallaxLayerSpec,
    #[serde(default)]
    rgba_bytes: Option<Vec<u8>>,
    #[serde(default)]
    use_test_pattern: bool,
}

#[derive(Debug, Deserialize)]
struct Parallax25DRequest {
    out_width: u32,
    out_height: u32,
    #[serde(default)]
    camera: ParallaxCamera25D,
    #[serde(default)]
    layers: Vec<ParallaxLayerInput>,
}

fn resolve_rgba_frame(
    w: u32,
    h: u32,
    max_pixels: usize,
    use_test_pattern: bool,
    rgba_bytes: Option<Vec<u8>>,
) -> Result<Vec<u8>, String> {
    if w == 0 || h == 0 {
        return Err("width and height must be greater than zero".to_string());
    }
    let total = (w as usize).checked_mul(h as usize).ok_or_else(|| "dimension overflow".to_string())?;
    if total > max_pixels {
        return Err(format!("pixel count {total} exceeds max {max_pixels}"));
    }
    let expected = total.checked_mul(4).ok_or_else(|| "RGBA8 byte length overflow".to_string())?;
    if use_test_pattern {
        let mut out = vec![0_u8; expected];
        for y in 0..h as usize {
            for x in 0..w as usize {
                let i = (y * w as usize + x) * 4;
                let u = ((x as f32 / w.max(1) as f32) * 255.0).round() as u8;
                let v = ((y as f32 / h.max(1) as f32) * 255.0).round() as u8;
                out[i..i + 4].copy_from_slice(&[u, v, 255_u8.saturating_sub(u), 255]);
            }
        }
        return Ok(out);
    }
    let bytes = rgba_bytes.ok_or_else(|| "rgba_bytes or use_test_pattern=true required".to_string())?;
    if bytes.len() != expected {
        return Err(format!("rgba_bytes length {} != expected {expected}", bytes.len()));
    }
    Ok(bytes)
}

fn parse_req<T: for<'de> Deserialize<'de>>(raw: &str, label: &str) -> Result<T, String> {
    if raw.trim().is_empty() {
        return Err(format!("{label} request JSON must not be empty"));
    }
    serde_json::from_str(raw).map_err(|err| format!("invalid {label} JSON: {err}"))
}

fn handle_camera_idt_lut_preview(request_json: &str) -> Result<String, String> {
    let req: CameraIdtLutRequest = parse_req(request_json, "camera IDT/LUT")?;
    CameraIdtLutConfig {
        log_profile: req.log_profile,
        exposure_ev: req.exposure_ev,
        intensity: req.intensity,
    }
    .validate()
    .map_err(|err| err.to_string())?;
    let mut rgba = resolve_rgba_frame(req.width, req.height, MAX_PIXEL_COUNT, req.use_test_pattern, req.rgba_bytes)?;
    let shaper = req.cube_lut_1d_text.as_deref().map(CubeLut1D::parse_cube_str).transpose().map_err(|e| e.to_string())?;
    let lut3d = req.cube_lut_3d_text.as_deref().map(CubeLut3D::parse_cube_str).transpose().map_err(|e| e.to_string())?;
    validate_camera_idt_lut_wgsl().map_err(|e| e.to_string())?;
    apply_camera_idt_lut_rgba8(&mut rgba, req.log_profile, shaper.as_ref(), lut3d.as_ref(), req.exposure_ev, req.intensity)
        .map_err(|e| e.to_string())?;
    let luma_sum: f64 = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| (0.2126 * f64::from(p[0]) + 0.7152 * f64::from(p[1]) + 0.0722 * f64::from(p[2])) / 255.0)
        .sum();
    let px = (rgba.len() / 4).max(1) as f64;
    Ok(json!({
        "ok": true,
        "data": {
            "width": req.width, "height": req.height, "wgsl_validated": true,
            "has_1d_shaper": shaper.is_some(), "has_3d_lut": lut3d.is_some(),
            "mean_luma": luma_sum / px, "output_rgba_len": rgba.len(),
        }
    })
    .to_string())
}

fn handle_compound_clip_eval(request_json: &str) -> Result<String, String> {
    let req: CompoundClipEvalRequest = parse_req(request_json, "compound clip")?;
    if req.root_id.trim().is_empty() {
        return Err("root_id must not be empty".to_string());
    }
    if req.defs.len() > MAX_COMPOUND_DEFS {
        return Err(format!("defs count {} exceeds max {MAX_COMPOUND_DEFS}", req.defs.len()));
    }
    let mut reg = CompoundRegistry::new();
    for def in req.defs {
        reg.register(def).map_err(|e| e.to_string())?;
    }
    reg.validate_acyclic(&req.root_id).map_err(|e| e.to_string())?;
    let duration = reg.compute_compound_duration(&req.root_id).map_err(|e| e.to_string())?;
    let target = req.outer_duration.unwrap_or(duration);
    let flattened = if target.is_positive() {
        reg.flatten_compound_instance(&req.root_id, req.outer_start, req.outer_in, target)
            .map_err(|e| e.to_string())?
    } else {
        Vec::new()
    };
    Ok(json!({
        "ok": true,
        "data": {
            "root_id": req.root_id, "max_nest_depth": MAX_NEST_DEPTH, "def_count": reg.len(),
            "duration": duration, "flattened_count": flattened.len(), "flattened": flattened,
        }
    })
    .to_string())
}

fn handle_audio_spatial_binaural(request_json: &str) -> Result<String, String> {
    let req: SpatialBinauralRequest = parse_req(request_json, "spatial binaural")?;
    if req.samples.len() > MAX_BINAURAL_SAMPLES {
        return Err(format!("samples length {} exceeds max {MAX_BINAURAL_SAMPLES}", req.samples.len()));
    }
    let stereo = apply_binaural_pan_mono_to_stereo(&req.samples, &req.config).map_err(|e| e.to_string())?;
    let r = analyze_stereo_field(&stereo, req.config.sample_rate).map_err(|e| e.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "input_frames": req.samples.len(), "stereo_sample_count": stereo.len(),
            "sample_rate": req.config.sample_rate, "correlation_full": r.correlation_full,
            "correlation_low_150hz": r.correlation_low_150hz, "mid_rms_db": r.mid_rms_db,
            "side_rms_db": r.side_rms_db, "side_to_mid_ratio": r.side_to_mid_ratio,
            "mono_compatible": r.mono_compatible,
        }
    })
    .to_string())
}

fn handle_vfx_scene_cut_detect(request_json: &str) -> Result<String, String> {
    let req: SceneCutDetectRequest = parse_req(request_json, "scene cut detect")?;
    if req.width == 0 || req.height == 0 {
        return Err("width and height must be greater than zero".to_string());
    }
    let px = (req.width as usize).checked_mul(req.height as usize).ok_or_else(|| "dimension overflow".to_string())?;
    if px > MAX_SCENE_CUT_PIXELS {
        return Err(format!("pixel count {px} exceeds max {MAX_SCENE_CUT_PIXELS}"));
    }
    if req.frames_rgba.len() > MAX_SCENE_CUT_FRAMES {
        return Err(format!("frame count {} exceeds max {MAX_SCENE_CUT_FRAMES}", req.frames_rgba.len()));
    }
    if req.frames_rgba.len() < 2 {
        return Err("at least 2 frames are required for scene cut detection".to_string());
    }
    let refs: Vec<&[u8]> = req.frames_rgba.iter().map(Vec::as_slice).collect();
    let events = detect_scene_cuts_luma_rgba8(&refs, req.width, req.height, &req.config).map_err(|e| e.to_string())?;
    let hard = events.iter().filter(|e| e.kind == SceneCutKind::HardCut).count();
    let flash = events.iter().filter(|e| e.kind == SceneCutKind::FlashIgnored).count();
    let gradual = events.iter().filter(|e| e.kind == SceneCutKind::GradualTransition).count();
    Ok(json!({
        "ok": true,
        "data": {
            "width": req.width, "height": req.height, "frame_count": req.frames_rgba.len(),
            "event_count": events.len(), "hard_cut_count": hard,
            "flash_ignored_count": flash, "gradual_count": gradual, "events": events,
        }
    })
    .to_string())
}

fn handle_render_parallax_25d(request_json: &str) -> Result<String, String> {
    let req: Parallax25DRequest = parse_req(request_json, "parallax 2.5D")?;
    if req.out_width == 0 || req.out_height == 0 {
        return Err("out_width and out_height must be greater than zero".to_string());
    }
    let out_px = (req.out_width as usize).checked_mul(req.out_height as usize).ok_or_else(|| "dimension overflow".to_string())?;
    if out_px > MAX_PIXEL_COUNT {
        return Err(format!("output pixel count {out_px} exceeds max {MAX_PIXEL_COUNT}"));
    }
    if req.layers.len() > MAX_PARALLAX_LAYERS {
        return Err(format!("layer count {} exceeds max {MAX_PARALLAX_LAYERS}", req.layers.len()));
    }
    let mut owned = Vec::with_capacity(req.layers.len());
    for l in req.layers {
        let b = resolve_rgba_frame(l.spec.width, l.spec.height, MAX_PIXEL_COUNT, l.use_test_pattern, l.rgba_bytes)?;
        owned.push((l.spec, b));
    }
    let refs: Vec<(&ParallaxLayerSpec, &[u8])> = owned.iter().map(|(s, b)| (s, b.as_slice())).collect();
    validate_parallax_25d_wgsl().map_err(|e| e.to_string())?;
    let (out, r) = composite_parallax_25d_rgba8(&refs, req.out_width, req.out_height, &req.camera).map_err(|e| e.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "out_width": req.out_width, "out_height": req.out_height, "wgsl_validated": true,
            "layers_composited": r.layers_composited, "max_blur_radius_px": r.max_blur_radius_px,
            "pixel_checksum": r.pixel_checksum, "output_rgba_len": out.len(),
        }
    })
    .to_string())
}

fn invoke_m20_json_ffi(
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

/// Validates WGSL and applies camera log-to-linear IDT + optional 1D/3D tetrahedral LUT.
/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_camera_idt_lut_preview_json(req_json: *const c_char) -> *mut c_char {
    invoke_m20_json_ffi("capstudio_camera_idt_lut_preview_json", req_json, handle_camera_idt_lut_preview)
}

/// Validates acyclic compound clips, computes duration, and flattens instances in rational time.
/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_compound_clip_eval_json(req_json: *const c_char) -> *mut c_char {
    invoke_m20_json_ffi("capstudio_compound_clip_eval_json", req_json, handle_compound_clip_eval)
}

/// Applies Woodworth spherical-head binaural panning and reports stereo field correlation.
/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_audio_spatial_binaural_json(req_json: *const c_char) -> *mut c_char {
    invoke_m20_json_ffi("capstudio_audio_spatial_binaural_json", req_json, handle_audio_spatial_binaural)
}

/// Detects hard cuts, suppressed flashes, and gradual transitions across RGBA8 frames.
/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_vfx_scene_cut_detect_json(req_json: *const c_char) -> *mut c_char {
    invoke_m20_json_ffi("capstudio_vfx_scene_cut_detect_json", req_json, handle_vfx_scene_cut_detect)
}

/// Validates WGSL and composites 2.5D parallax layers with near-plane culling and CoC blur.
/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_render_parallax_25d_json(req_json: *const c_char) -> *mut c_char {
    invoke_m20_json_ffi("capstudio_render_parallax_25d_json", req_json, handle_render_parallax_25d)
}
