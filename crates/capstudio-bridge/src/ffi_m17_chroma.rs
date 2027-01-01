// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI export for Milestone 17.8 (53/53 bridge surface):
//! - `capstudio_chroma_key_preview_json`: Broadcast YCbCr Chroma Key
//!   (Green/Blue/Custom screen) with luma-preserving spill suppression,
//!   matte edge gamma, background light-wrap, and `naga` WGSL validation
//!   (`capstudio_shaders::chroma_key`).

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_shaders::chroma_key::{
    ChromaKeyUniforms, apply_chroma_key_rgba8, validate_chroma_key_wgsl,
};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};

const MAX_CHROMA_DIM: u32 = 128;
const DEFAULT_CHROMA_WIDTH: u32 = 32;
const DEFAULT_CHROMA_HEIGHT: u32 = 18;
const SAMPLE_COLS: usize = 8;
const SAMPLE_ROWS: usize = 4;

#[derive(Debug, Deserialize)]
struct ChromaKeyPreviewRequest {
    #[serde(default = "default_preset")]
    preset: String,
    #[serde(default)]
    key_rgb: Option<[f32; 3]>,
    #[serde(default)]
    similarity: Option<f32>,
    #[serde(default)]
    smoothness: Option<f32>,
    #[serde(default)]
    despill_strength: Option<f32>,
    #[serde(default)]
    light_wrap_strength: Option<f32>,
    #[serde(default)]
    edge_gamma: Option<f32>,
    #[serde(default = "default_width")]
    width: u32,
    #[serde(default = "default_height")]
    height: u32,
    #[serde(default)]
    fg_rgba: Option<Vec<u8>>,
    #[serde(default)]
    bg_rgba: Option<Vec<u8>>,
    #[serde(default = "default_true")]
    validate_wgsl: bool,
}

fn default_preset() -> String {
    "green".to_string()
}
fn default_width() -> u32 {
    DEFAULT_CHROMA_WIDTH
}
fn default_height() -> u32 {
    DEFAULT_CHROMA_HEIGHT
}
fn default_true() -> bool {
    true
}

fn preset_base_uniforms(preset: &str) -> Result<(&'static str, ChromaKeyUniforms), String> {
    match preset.trim().to_ascii_lowercase().as_str() {
        "green" => Ok(("green", ChromaKeyUniforms::green_screen_default())),
        "blue" => Ok(("blue", ChromaKeyUniforms::blue_screen_default())),
        "custom" => Ok((
            "custom",
            ChromaKeyUniforms {
                key_rgb: [0.15, 0.72, 0.58],
                ..ChromaKeyUniforms::green_screen_default()
            },
        )),
        other => Err(format!(
            "unsupported chroma key preset `{other}` (expected `green`, `blue`, or `custom`)"
        )),
    }
}

fn generate_synthetic_studio_frames(
    width: u32,
    height: u32,
    key_rgb: [f32; 3],
) -> (Vec<u8>, Vec<u8>) {
    let (w, h) = (width as usize, height as usize);
    let mut fg = vec![0_u8; w * h * 4];
    let mut bg = vec![0_u8; w * h * 4];
    let kr = (key_rgb[0] * 255.0).round().clamp(0.0, 255.0) as u8;
    let kg = (key_rgb[1] * 255.0).round().clamp(0.0, 255.0) as u8;
    let kb = (key_rgb[2] * 255.0).round().clamp(0.0, 255.0) as u8;

    let cx = (w as f32 - 1.0) * 0.5;
    let cy = (h as f32 - 1.0) * 0.52;
    let rx = (w as f32 * 0.24).max(1.0);
    let ry = (h as f32 * 0.36).max(1.0);

    for y in 0..h {
        let ny = y as f32 / (h.max(2) - 1) as f32;
        for x in 0..w {
            let nx = x as f32 / (w.max(2) - 1) as f32;
            let base = (y * w + x) * 4;

            // Warm dusk studio backdrop for light-wrap visibility.
            let br = (28.0 + 180.0 * nx).round().clamp(0.0, 255.0) as u8;
            let bg_g = (44.0 + 82.0 * (1.0 - ny)).round().clamp(0.0, 255.0) as u8;
            let bb = (92.0 + 110.0 * (1.0 - nx)).round().clamp(0.0, 255.0) as u8;
            bg[base..base + 4].copy_from_slice(&[br, bg_g, bb, 255]);

            let dx = (x as f32 - cx) / rx;
            let dy = (y as f32 - cy) / ry;
            let dist = (dx * dx + dy * dy).sqrt();

            if dist <= 0.78 {
                // Opaque warm skin-tone subject core.
                fg[base..base + 4].copy_from_slice(&[214, 158, 128, 255]);
            } else if dist <= 1.05 {
                // Semi-transparent edge with key-color spill contamination.
                let spill = ((dist - 0.78) / 0.27).clamp(0.0, 1.0);
                let sr = (214.0 * (1.0 - 0.45 * spill) + f32::from(kr) * 0.45 * spill)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                let sg = (158.0 * (1.0 - 0.45 * spill) + f32::from(kg) * 0.45 * spill)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                let sb = (128.0 * (1.0 - 0.45 * spill) + f32::from(kb) * 0.45 * spill)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                fg[base..base + 4].copy_from_slice(&[sr, sg, sb, 255]);
            } else {
                // Clean chroma-key screen backdrop.
                fg[base..base + 4].copy_from_slice(&[kr, kg, kb, 255]);
            }
        }
    }
    (fg, bg)
}

fn dominant_channel(key_rgb: [f32; 3]) -> usize {
    if key_rgb[1] >= key_rgb[2] && key_rgb[1] >= key_rgb[0] {
        1
    } else if key_rgb[2] > key_rgb[1] && key_rgb[2] >= key_rgb[0] {
        2
    } else {
        0
    }
}

fn channel_spill(px: &[u8], dom: usize) -> f32 {
    let r = f32::from(px[0]) / 255.0;
    let g = f32::from(px[1]) / 255.0;
    let b = f32::from(px[2]) / 255.0;
    match dom {
        1 => (g - 0.5 * (r + b)).max(0.0),
        2 => (b - 0.5 * (r + g)).max(0.0),
        _ => (r - 0.5 * (g + b)).max(0.0),
    }
}

fn handle_chroma_key_preview(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("chroma key preview request JSON must not be empty".to_string());
    }
    let req: ChromaKeyPreviewRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid chroma key preview JSON: {err}"))?;

    if req.width == 0 || req.height == 0 || req.width > MAX_CHROMA_DIM || req.height > MAX_CHROMA_DIM
    {
        return Err(format!(
            "chroma key preview dimensions {}x{} must be within 1..={MAX_CHROMA_DIM}",
            req.width, req.height
        ));
    }

    let (preset_name, base) = preset_base_uniforms(&req.preset)?;
    let uniforms = ChromaKeyUniforms {
        key_rgb: req.key_rgb.unwrap_or(base.key_rgb),
        similarity: req.similarity.unwrap_or(base.similarity),
        smoothness: req.smoothness.unwrap_or(base.smoothness),
        despill_strength: req.despill_strength.unwrap_or(base.despill_strength),
        light_wrap_strength: req.light_wrap_strength.unwrap_or(base.light_wrap_strength),
        edge_gamma: req.edge_gamma.unwrap_or(base.edge_gamma),
    };
    uniforms.validate().map_err(|e| e.to_string())?;

    let wgsl_validated = if req.validate_wgsl {
        validate_chroma_key_wgsl().map_err(|e| e.to_string())?;
        true
    } else {
        false
    };

    let (synth_fg, synth_bg) = if req.fg_rgba.is_none() || req.bg_rgba.is_none() {
        generate_synthetic_studio_frames(req.width, req.height, uniforms.key_rgb)
    } else {
        (Vec::new(), Vec::new())
    };
    let fg = req.fg_rgba.unwrap_or(synth_fg);
    let bg = req.bg_rgba.unwrap_or(synth_bg);

    let keyed = apply_chroma_key_rgba8(&fg, &bg, req.width, req.height, &uniforms)
        .map_err(|e| e.to_string())?;

    let pixel_count = (req.width as usize) * (req.height as usize);
    let dom = dominant_channel(uniforms.key_rgb);
    let mut keyed_bg_pixels = 0_usize;
    let mut fg_preserved_pixels = 0_usize;
    let mut fg_spill_sum = 0.0_f64;
    let mut out_spill_sum = 0.0_f64;

    for idx in 0..pixel_count {
        let base = idx * 4;
        let f = &fg[base..base + 4];
        let b = &bg[base..base + 4];
        let o = &keyed[base..base + 4];

        let dist_bg = (i32::from(o[0]) - i32::from(b[0])).abs()
            + (i32::from(o[1]) - i32::from(b[1])).abs()
            + (i32::from(o[2]) - i32::from(b[2])).abs();
        if dist_bg <= 18 {
            keyed_bg_pixels += 1;
        } else {
            fg_preserved_pixels += 1;
            fg_spill_sum += f64::from(channel_spill(f, dom));
            out_spill_sum += f64::from(channel_spill(o, dom));
        }
    }

    let keyed_transparent_ratio = keyed_bg_pixels as f64 / pixel_count as f64;
    let foreground_preserved_ratio = fg_preserved_pixels as f64 / pixel_count as f64;
    let edge_spill_reduction_pct = if fg_spill_sum > 1e-6 {
        ((fg_spill_sum - out_spill_sum).max(0.0) / fg_spill_sum * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };

    let (w, h) = (req.width as usize, req.height as usize);
    let mut sample_pixels_rgba = Vec::with_capacity(SAMPLE_COLS * SAMPLE_ROWS);
    for sy in 0..SAMPLE_ROWS {
        let py = ((sy * h) / SAMPLE_ROWS).min(h - 1);
        for sx in 0..SAMPLE_COLS {
            let px = ((sx * w) / SAMPLE_COLS).min(w - 1);
            let base = (py * w + px) * 4;
            sample_pixels_rgba.push([
                keyed[base],
                keyed[base + 1],
                keyed[base + 2],
                keyed[base + 3],
            ]);
        }
    }

    Ok(json!({
        "ok": true,
        "data": {
            "preset": preset_name,
            "wgsl_validated": wgsl_validated,
            "width": req.width,
            "height": req.height,
            "pixel_count": pixel_count,
            "keyed_transparent_ratio": keyed_transparent_ratio,
            "foreground_preserved_ratio": foreground_preserved_ratio,
            "edge_spill_reduction_pct": edge_spill_reduction_pct,
            "sample_cols": SAMPLE_COLS,
            "sample_rows": SAMPLE_ROWS,
            "sample_pixels_rgba": sample_pixels_rgba,
            "uniforms": uniforms,
        }
    })
    .to_string())
}

/// Panic-safe C-ABI preview & telemetry endpoint for the broadcast YCbCr Chroma Key
/// WGSL shader and CPU parity oracle (`capstudio_shaders::chroma_key`).
///
/// # Safety
/// `request_json` must be a valid, NUL-terminated UTF-8 C string (or null, which
/// returns a structured JSON error). The returned pointer must be freed via
/// `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_chroma_key_preview_json(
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
        match handle_chroma_key_preview(text) {
            Ok(payload) => into_c_string(&payload),
            Err(err) => error_json(&err),
        }
    }));
    match result {
        Ok(ptr) => ptr,
        Err(_) => error_json("capstudio_chroma_key_preview_json panicked"),
    }
}
