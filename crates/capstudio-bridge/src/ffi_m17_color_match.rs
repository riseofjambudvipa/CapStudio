// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI export for Milestone 17.9 (54/54 bridge surface):
//! - `capstudio_color_match_oklab_json`: AI Shot-to-Shot Oklab Continuity Color
//!   Match with vectorscope I-line skin-tone hue protection and `naga` WGSL
//!   validation (`capstudio_shaders::color_match`).

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_shaders::color_match::{
    ContinuityColorMatchConfig, apply_continuity_color_match_rgba8, validate_color_match_oklab_wgsl,
};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};

const MAX_COLOR_MATCH_DIM: u32 = 128;
const DEFAULT_WIDTH: u32 = 32;
const DEFAULT_HEIGHT: u32 = 18;
const SAMPLE_COLS: usize = 6;
const SAMPLE_ROWS: usize = 3;

#[derive(Debug, Deserialize)]
struct ColorMatchOklabRequest {
    #[serde(default = "default_preset")]
    preset: String,
    #[serde(default)]
    strength: Option<f32>,
    #[serde(default)]
    luma_weight: Option<f32>,
    #[serde(default)]
    skin_protection: Option<f32>,
    #[serde(default)]
    skin_hue_tolerance: Option<f32>,
    #[serde(default = "default_width")]
    width: u32,
    #[serde(default = "default_height")]
    height: u32,
    #[serde(default)]
    src_rgba: Option<Vec<u8>>,
    #[serde(default)]
    ref_rgba: Option<Vec<u8>>,
    #[serde(default = "default_true")]
    validate_wgsl: bool,
}

fn default_preset() -> String {
    "warm_to_cool".to_string()
}
fn default_width() -> u32 {
    DEFAULT_WIDTH
}
fn default_height() -> u32 {
    DEFAULT_HEIGHT
}
fn default_true() -> bool {
    true
}

struct PresetSpec {
    name: &'static str,
    src_bg: [u8; 3],
    ref_bg: [u8; 3],
    config: ContinuityColorMatchConfig,
}

fn preset_spec(preset: &str) -> Result<PresetSpec, String> {
    match preset.trim().to_ascii_lowercase().as_str() {
        "warm_to_cool" => Ok(PresetSpec {
            name: "warm_to_cool",
            src_bg: [204, 146, 98],
            ref_bg: [68, 126, 188],
            config: ContinuityColorMatchConfig {
                strength: 0.85,
                luma_weight: 0.75,
                skin_protection: 0.85,
                skin_hue_tolerance: 0.28,
            },
        }),
        "cool_to_warm" => Ok(PresetSpec {
            name: "cool_to_warm",
            src_bg: [72, 124, 186],
            ref_bg: [212, 148, 96],
            config: ContinuityColorMatchConfig {
                strength: 0.85,
                luma_weight: 0.75,
                skin_protection: 0.80,
                skin_hue_tolerance: 0.28,
            },
        }),
        "studio_interview" => Ok(PresetSpec {
            name: "studio_interview",
            src_bg: [128, 118, 108],
            ref_bg: [86, 112, 142],
            config: ContinuityColorMatchConfig {
                strength: 0.75,
                luma_weight: 0.65,
                skin_protection: 0.90,
                skin_hue_tolerance: 0.30,
            },
        }),
        "custom" => Ok(PresetSpec {
            name: "custom",
            src_bg: [186, 134, 104],
            ref_bg: [94, 142, 168],
            config: ContinuityColorMatchConfig::default(),
        }),
        other => Err(format!(
            "unsupported color match preset `{other}` (expected `warm_to_cool`, `cool_to_warm`, `studio_interview`, or `custom`)"
        )),
    }
}

fn generate_synthetic_shot(width: u32, height: u32, bg_rgb: [u8; 3]) -> Vec<u8> {
    let (w, h) = (width as usize, height as usize);
    let mut out = vec![0_u8; w * h * 4];
    let cx = (w as f32 - 1.0) * 0.5;
    let cy = (h as f32 - 1.0) * 0.5;
    let rx = (w as f32 * 0.25).max(1.0);
    let ry = (h as f32 * 0.34).max(1.0);

    for y in 0..h {
        let ny = y as f32 / (h.max(2) - 1) as f32;
        for x in 0..w {
            let nx = x as f32 / (w.max(2) - 1) as f32;
            let base = (y * w + x) * 4;
            let dx = (x as f32 - cx) / rx;
            let dy = (y as f32 - cy) / ry;
            let dist = (dx * dx + dy * dy).sqrt();

            if dist <= 0.85 {
                // Natural skin-tone portrait subject along the Oklab I-line.
                let shade = 0.92 + 0.08 * (1.0 - ny);
                let r = (214.0 * shade).round().clamp(0.0, 255.0) as u8;
                let g = (158.0 * shade).round().clamp(0.0, 255.0) as u8;
                let b = (128.0 * shade).round().clamp(0.0, 255.0) as u8;
                out[base..base + 4].copy_from_slice(&[r, g, b, 255]);
            } else {
                let grad = 0.84 + 0.24 * nx;
                let r = (f32::from(bg_rgb[0]) * grad).round().clamp(0.0, 255.0) as u8;
                let g = (f32::from(bg_rgb[1]) * grad).round().clamp(0.0, 255.0) as u8;
                let b = (f32::from(bg_rgb[2]) * grad).round().clamp(0.0, 255.0) as u8;
                out[base..base + 4].copy_from_slice(&[r, g, b, 255]);
            }
        }
    }
    out
}

fn sample_grid(rgba: &[u8], width: u32, height: u32) -> Vec<[u8; 4]> {
    let (w, h) = (width as usize, height as usize);
    let mut samples = Vec::with_capacity(SAMPLE_COLS * SAMPLE_ROWS);
    for sy in 0..SAMPLE_ROWS {
        let py = ((sy * h) / SAMPLE_ROWS).min(h - 1);
        for sx in 0..SAMPLE_COLS {
            let px = ((sx * w) / SAMPLE_COLS).min(w - 1);
            let base = (py * w + px) * 4;
            samples.push([rgba[base], rgba[base + 1], rgba[base + 2], rgba[base + 3]]);
        }
    }
    samples
}

fn handle_color_match_oklab(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("color match request JSON must not be empty".to_string());
    }
    let req: ColorMatchOklabRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid color match JSON: {err}"))?;

    if req.width == 0
        || req.height == 0
        || req.width > MAX_COLOR_MATCH_DIM
        || req.height > MAX_COLOR_MATCH_DIM
    {
        return Err(format!(
            "color match dimensions {}x{} must be within 1..={MAX_COLOR_MATCH_DIM}",
            req.width, req.height
        ));
    }

    let spec = preset_spec(&req.preset)?;
    let config = ContinuityColorMatchConfig {
        strength: req.strength.unwrap_or(spec.config.strength),
        luma_weight: req.luma_weight.unwrap_or(spec.config.luma_weight),
        skin_protection: req.skin_protection.unwrap_or(spec.config.skin_protection),
        skin_hue_tolerance: req
            .skin_hue_tolerance
            .unwrap_or(spec.config.skin_hue_tolerance),
    };
    config.validate().map_err(|e| e.to_string())?;

    let wgsl_validated = if req.validate_wgsl {
        validate_color_match_oklab_wgsl().map_err(|e| e.to_string())?;
        true
    } else {
        false
    };

    let src = req
        .src_rgba
        .unwrap_or_else(|| generate_synthetic_shot(req.width, req.height, spec.src_bg));
    let reference = req
        .ref_rgba
        .unwrap_or_else(|| generate_synthetic_shot(req.width, req.height, spec.ref_bg));

    let (matched, report) =
        apply_continuity_color_match_rgba8(&src, &reference, req.width, req.height, &config)
            .map_err(|e| e.to_string())?;

    let delta_e_reduction_pct = if report.mean_delta_e_before > 1e-6 {
        ((report.mean_delta_e_before - report.mean_delta_e_after).max(0.0)
            / report.mean_delta_e_before
            * 100.0)
            .clamp(0.0, 100.0)
    } else {
        0.0
    };

    Ok(json!({
        "ok": true,
        "data": {
            "preset": spec.name,
            "wgsl_validated": wgsl_validated,
            "width": req.width,
            "height": req.height,
            "pixel_count": (req.width as usize) * (req.height as usize),
            "mean_delta_e_before": report.mean_delta_e_before,
            "mean_delta_e_after": report.mean_delta_e_after,
            "delta_e_reduction_pct": delta_e_reduction_pct,
            "skin_delta_e_after": report.skin_delta_e_after,
            "skin_pixel_ratio": report.skin_pixel_ratio,
            "sample_cols": SAMPLE_COLS,
            "sample_rows": SAMPLE_ROWS,
            "src_sample_rgba": sample_grid(&src, req.width, req.height),
            "ref_sample_rgba": sample_grid(&reference, req.width, req.height),
            "matched_sample_rgba": sample_grid(&matched, req.width, req.height),
            "uniforms": report.uniforms,
        }
    })
    .to_string())
}

/// Panic-safe C-ABI endpoint for shot-to-shot Oklab continuity color matching
/// with vectorscope I-line skin-tone protection (`capstudio_shaders::color_match`).
///
/// # Safety
/// `request_json` must be a valid, NUL-terminated UTF-8 C string (or null, which
/// returns a structured JSON error). The returned pointer must be freed via
/// `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_color_match_oklab_json(
    request_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if request_json.is_null() {
            return error_json("null request_json pointer");
        }
        // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
        let bytes = unsafe { CStr::from_ptr(request_json) }.to_bytes();
        if bytes.len() > crate::ffi_abi::MAX_FFI_PAYLOAD_BYTES {
            return error_json("request_json exceeds FFI payload size limit");
        }
        let Ok(text) = std::str::from_utf8(bytes) else {
            return error_json("request_json is not valid UTF-8");
        };
        match handle_color_match_oklab(text) {
            Ok(payload) => into_c_string(&payload),
            Err(err) => error_json(&err),
        }
    }));
    match result {
        Ok(ptr) => ptr,
        Err(_) => error_json("capstudio_color_match_oklab_json panicked"),
    }
}
