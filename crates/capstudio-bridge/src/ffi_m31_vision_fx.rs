// SPDX-License-Identifier: Apache-2.0
//! Milestone 31.4 — Panic-safe C-ABI FFI exports (`#120–#124`) for Background/Depth FX,
//! Guided-Filter Frequency Separation Face Retouch, OneEuro 9:16 Auto-Reframe,
//! Commercial-Safe Vision ONNX Registry, and Interactive Magic Erase Brush Masking.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_ai_offline::{
    CommercialVisionOnnxRegistry, DeviceTier, MOBILE_RAM_CEILING_MB, SubjectBoundingBox,
    plan_one_euro_reframe_916, validate_commercial_vision_model_id,
};
use capstudio_shaders::{
    BgDepthFxUniforms, apply_background_depth_fx_rgba8, validate_background_depth_fx_wgsl,
};
use capstudio_vfx::{
    FaceRetouchConfig, FaceRoiBox, MagicEraseConfig, MagicEraseStroke, TemporalNeighborFrame,
    apply_face_retouch_rgba8, rasterize_face_roi_mask, run_temporal_magic_erase_rgba8,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

fn read_input(raw: *const c_char) -> Result<Value, String> {
    if raw.is_null() {
        return Err("null request_json pointer".to_string());
    }
    // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
    let bytes = unsafe { CStr::from_ptr(raw) }.to_bytes();
    if bytes.is_empty() {
        return Err("empty request_json payload".to_string());
    }
    if bytes.len() > MAX_FFI_PAYLOAD_BYTES {
        return Err("request_json exceeds 4 MiB limit".to_string());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "invalid UTF-8 request_json".to_string())?;
    serde_json::from_str::<Value>(text).map_err(|e| format!("malformed JSON: {e}"))
}

fn run_guarded<F>(request_json: *const c_char, f: F) -> *mut c_char
where
    F: FnOnce(Value) -> Result<Value, String>,
{
    let result = catch_unwind(AssertUnwindSafe(|| {
        let req = read_input(request_json)?;
        let data = f(req)?;
        Ok::<String, String>(json!({ "ok": true, "data": data }).to_string())
    }));
    match result {
        Ok(Ok(payload)) => into_c_string(&payload),
        Ok(Err(err)) => error_json(&err),
        Err(_) => error_json("panic intercepted at C-ABI boundary"),
    }
}

fn fnv1a_hash(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// `#120` Evaluates M31.1 Foreground Decontamination, Light-Wrap & Depth-Aware Bokeh FX.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_bg_depth_fx_eval(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let width = req.get("width").and_then(Value::as_u64).unwrap_or(24) as usize;
        let height = req.get("height").and_then(Value::as_u64).unwrap_or(24) as usize;
        if width == 0 || height == 0 || width > 256 || height > 256 {
            return Err("width and height must be in 1..=256".to_string());
        }
        let defaults = BgDepthFxUniforms::default();
        let uniforms = BgDepthFxUniforms {
            decontam_strength: req.get("decontam_strength").and_then(Value::as_f64).map_or(defaults.decontam_strength, |v| v as f32),
            light_wrap_strength: req.get("light_wrap_strength").and_then(Value::as_f64).map_or(defaults.light_wrap_strength, |v| v as f32),
            light_wrap_radius_px: req.get("light_wrap_radius_px").and_then(Value::as_f64).map_or(defaults.light_wrap_radius_px, |v| v as f32),
            bokeh_radius_px: req.get("bokeh_radius_px").and_then(Value::as_f64).map_or(defaults.bokeh_radius_px, |v| v as f32),
            focus_depth: req.get("focus_depth").and_then(Value::as_f64).map_or(defaults.focus_depth, |v| v as f32),
            dof_range: req.get("dof_range").and_then(Value::as_f64).map_or(defaults.dof_range, |v| v as f32),
            sky_blend: req.get("sky_blend").and_then(Value::as_f64).map_or(defaults.sky_blend, |v| v as f32),
            ..defaults
        };
        uniforms.validate().map_err(|e| e.to_string())?;
        validate_background_depth_fx_wgsl().map_err(|e| e.to_string())?;

        let px = width * height;
        let mut fg = vec![0_u8; px * 4];
        let mut bg = vec![0_u8; px * 4];
        let mut matte = vec![0_u8; px];
        let mut depth = vec![0_u8; px];
        for y in 0..height {
            for x in 0..width {
                let idx = y * width + x;
                let base = idx * 4;
                fg[base..base + 4].copy_from_slice(&[210, 145, 115, 255]);
                bg[base..base + 4].copy_from_slice(&[40, 120, 230, 255]);
                let dx = (x as f32 + 0.5) / width as f32 - 0.5;
                let dy = (y as f32 + 0.5) / height as f32 - 0.5;
                let dist = (dx * dx + dy * dy).sqrt();
                matte[idx] = if dist < 0.25 { 255 } else if dist < 0.35 { 128 } else { 0 };
                depth[idx] = if dist < 0.30 { 50 } else { 220 };
            }
        }
        let (out, rep) = apply_background_depth_fx_rgba8(&fg, &bg, &matte, &depth, width, height, &uniforms)
            .map_err(|e| e.to_string())?;

        Ok(json!({
            "width": rep.width,
            "height": rep.height,
            "uniform_bytes": std::mem::size_of::<BgDepthFxUniforms>(),
            "edge_pixels": rep.edge_pixels,
            "mean_bg_coc_px": rep.mean_bg_coc_px,
            "wgsl_validated": true,
            "output_checksum": fnv1a_hash(&out)
        }))
    })
}

/// `#121` Applies M31.2 Guided-Filter Frequency Separation Face Retouch (enforcing `texture_preserve_alpha >= 0.65`).
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_face_retouch_apply(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let width = req.get("width").and_then(Value::as_u64).unwrap_or(32) as usize;
        let height = req.get("height").and_then(Value::as_u64).unwrap_or(32) as usize;
        if width == 0 || height == 0 || width > 256 || height > 256 {
            return Err("width and height must be in 1..=256".to_string());
        }
        let defaults = FaceRetouchConfig::default();
        let cfg = FaceRetouchConfig {
            radius: req.get("radius").and_then(Value::as_u64).map_or(defaults.radius, |v| v as usize),
            eps: req.get("eps").and_then(Value::as_f64).map_or(defaults.eps, |v| v as f32),
            smooth_strength: req.get("smooth_strength").and_then(Value::as_f64).map_or(defaults.smooth_strength, |v| v as f32),
            texture_preserve_alpha: req.get("texture_preserve_alpha").and_then(Value::as_f64).map_or(defaults.texture_preserve_alpha, |v| v as f32),
            protect_eyes_and_lips: req.get("protect_eyes_and_lips").and_then(Value::as_bool).unwrap_or(defaults.protect_eyes_and_lips),
        };
        cfg.validate().map_err(|e| e.to_string())?;
        let roi = FaceRoiBox {
            x: req.get("roi_x").and_then(Value::as_f64).unwrap_or(0.20) as f32,
            y: req.get("roi_y").and_then(Value::as_f64).unwrap_or(0.15) as f32,
            width: req.get("roi_w").and_then(Value::as_f64).unwrap_or(0.60) as f32,
            height: req.get("roi_h").and_then(Value::as_f64).unwrap_or(0.70) as f32,
        };
        let mask = rasterize_face_roi_mask(width, height, &roi, cfg.protect_eyes_and_lips)
            .map_err(|e| e.to_string())?;
        let mut rgba = vec![0_u8; width * height * 4];
        for y in 0..height {
            for x in 0..width {
                let idx = (y * width + x) * 4;
                let pore = if (x + y) % 2 == 0 { 8_u8 } else { 0_u8 };
                rgba[idx] = 205u8.saturating_add(pore);
                rgba[idx + 1] = 160u8.saturating_add(pore);
                rgba[idx + 2] = 135u8.saturating_add(pore);
                rgba[idx + 3] = 255;
            }
        }
        let (out, rep) = apply_face_retouch_rgba8(&rgba, &mask, width, height, &cfg)
            .map_err(|e| e.to_string())?;

        Ok(json!({
            "width": rep.width,
            "height": rep.height,
            "retouched_pixels": rep.retouched_pixels,
            "texture_preserve_alpha": rep.texture_preserve_alpha,
            "high_freq_energy_retained": rep.high_freq_energy_retained,
            "protect_eyes_and_lips": cfg.protect_eyes_and_lips,
            "output_checksum": fnv1a_hash(&out)
        }))
    })
}

/// `#122` Runs M31.3 jitter-free `OneEuroFilter` 9:16 Smart Auto-Reframe tracking with shot-cut snap.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_one_euro_reframe_track(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let frame_width = req.get("frame_width").and_then(Value::as_u64).unwrap_or(1920) as u32;
        let frame_height = req.get("frame_height").and_then(Value::as_u64).unwrap_or(1080) as u32;
        let fps = req.get("fps").and_then(Value::as_f64).unwrap_or(30.0) as f32;
        let min_cutoff_hz = req.get("min_cutoff_hz").and_then(Value::as_f64).unwrap_or(0.7) as f32;
        let beta = req.get("beta").and_then(Value::as_f64).unwrap_or(0.008) as f32;
        let frame_count = req.get("frame_count").and_then(Value::as_u64).unwrap_or(24) as usize;
        if frame_count == 0 || frame_count > 600 {
            return Err("frame_count must be in 1..=600".to_string());
        }
        let mut detections = Vec::with_capacity(frame_count);
        let mut shot_cuts = vec![false; frame_count];
        let cut_idx = frame_count / 2;
        if cut_idx > 0 && cut_idx < frame_count {
            shot_cuts[cut_idx] = true;
        }
        for i in 0..frame_count {
            let jitter = if i % 2 == 0 { 18.0 } else { -18.0 };
            let base_x = if i < cut_idx { 420.0 } else { 1320.0 };
            detections.push(Some(SubjectBoundingBox {
                x: base_x + jitter,
                y: 260.0,
                width: 240.0,
                height: 520.0,
                confidence: 0.92,
            }));
        }
        let rep = plan_one_euro_reframe_916(
            frame_width,
            frame_height,
            &detections,
            &shot_cuts,
            fps,
            min_cutoff_hz,
            beta,
        )
        .map_err(|e| e.to_string())?;
        let first = rep.crops.first().copied();
        let all_in_bounds = rep.crops.iter().all(|c| {
            c.x.saturating_add(c.width) <= frame_width && c.y.saturating_add(c.height) <= frame_height
        });

        Ok(json!({
            "frame_count": rep.crops.len(),
            "shot_snaps": rep.shot_snaps,
            "jitter_reduction_ratio": rep.jitter_reduction_ratio,
            "crop_width": first.map_or(0, |c| c.width),
            "crop_height": first.map_or(0, |c| c.height),
            "all_in_bounds": all_in_bounds
        }))
    })
}

/// `#123` Probes M31.3 Commercial-Safe Vision ONNX Registry & SPDX license firewall (`Apache-2.0`/`MIT`).
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_vision_model_registry_probe(
    request_json: *const c_char,
) -> *mut c_char {
    run_guarded(request_json, |req| {
        let tier_str = req.get("device_tier").and_then(Value::as_str).unwrap_or("mobile");
        let tier = match tier_str {
            "mobile" | "mobile_128mb" => DeviceTier::Mobile128Mb,
            "desktop" => DeviceTier::Desktop,
            other => return Err(format!("unknown device_tier: {other}")),
        };
        if let Some(probe_id) = req.get("probe_model_id").and_then(Value::as_str) {
            validate_commercial_vision_model_id(probe_id).map_err(|e| e.to_string())?;
        }
        let reg = CommercialVisionOnnxRegistry::with_m31_commercial_defaults(tier)
            .map_err(|e| e.to_string())?;
        Ok(json!({
            "device_tier": tier_str,
            "registered_count": reg.len(),
            "mobile_ceiling_mb": MOBILE_RAM_CEILING_MB,
            "all_commercial_safe": true,
            "model_ids": reg.model_ids()
        }))
    })
}

/// `#124` Evaluates M31.4 interactive brush-stroke polylines through Temporal Magic Erase + Telea FMM.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_magic_erase_brush_mask_eval(
    request_json: *const c_char,
) -> *mut c_char {
    run_guarded(request_json, |req| {
        let width = req.get("width").and_then(Value::as_u64).unwrap_or(32) as u32;
        let height = req.get("height").and_then(Value::as_u64).unwrap_or(32) as u32;
        if width == 0 || height == 0 || width > 256 || height > 256 {
            return Err("width and height must be in 1..=256".to_string());
        }
        let use_temporal = req.get("use_temporal_neighbor").and_then(Value::as_bool).unwrap_or(true);
        let strokes: Vec<MagicEraseStroke> = if let Some(val) = req.get("strokes") {
            serde_json::from_value(val.clone()).map_err(|e| format!("invalid strokes: {e}"))?
        } else {
            vec![MagicEraseStroke {
                points: vec![[0.35, 0.50], [0.50, 0.50], [0.65, 0.50]],
                radius_norm: 0.08,
                is_eraser: false,
            }]
        };
        if strokes.is_empty() {
            return Err("at least one brush stroke is required".to_string());
        }
        let px = (width as usize) * (height as usize);
        let mut target = vec![0_u8; px * 4];
        let mut clean = vec![0_u8; px * 4];
        for y in 0..height {
            for x in 0..width {
                let idx = ((y * width + x) as usize) * 4;
                let bg = [((x * 6 + 30) % 200) as u8, ((y * 6 + 60) % 200) as u8, 150, 255];
                clean[idx..idx + 4].copy_from_slice(&bg);
                let in_occ = x >= width / 3 && x < (width * 2) / 3 && y >= height / 3 && y < (height * 2) / 3;
                target[idx..idx + 4].copy_from_slice(if in_occ { &[235, 35, 35, 255] } else { &bg });
            }
        }
        let nb_mask = vec![0.0_f32; px];
        let neighbors = if use_temporal {
            vec![TemporalNeighborFrame { frame_delta: -1, rgba: &clean, mask_alpha: &nb_mask }]
        } else {
            Vec::new()
        };
        let stroke_count = strokes.len();
        let cfg = MagicEraseConfig { strokes, ..Default::default() };
        let res = run_temporal_magic_erase_rgba8(width, height, &target, None, &neighbors, &cfg)
            .map_err(|e| e.to_string())?;

        Ok(json!({
            "width": width,
            "height": height,
            "stroke_count": stroke_count,
            "masked_pixels": res.metrics.total_masked_pixels,
            "temporal_filled_pixels": res.metrics.temporal_filled_pixels,
            "spatial_fallback_pixels": res.metrics.spatial_fallback_pixels,
            "mean_collar_gain": res.metrics.mean_collar_gain,
            "output_checksum": fnv1a_hash(&res.rgba)
        }))
    })
}
