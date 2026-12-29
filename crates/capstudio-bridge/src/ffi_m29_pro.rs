// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI exports for Milestone 29.4:
//! - `#113` `capstudio_temporal_magic_erase_json`
//! - `#114` `capstudio_viral_fx_pack_json`

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_shaders::{
    ViralFxPackConfig, ViralFxPreset, apply_viral_fx_pack_rgba8, validate_viral_fx_pack_wgsl,
};
use capstudio_vfx::{
    MagicEraseBox, MagicEraseConfig, MagicEraseStroke, TemporalNeighborFrame,
    run_temporal_magic_erase_rgba8,
};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

fn d_dim() -> u32 {
    32
}
fn d_telea_r() -> u32 {
    4
}
fn d_dilate() -> u32 {
    2
}
fn d_feather() -> u32 {
    2
}
fn d_collar() -> u32 {
    4
}
fn d_cut_mad() -> f32 {
    0.35
}
fn d_sigma() -> f32 {
    2.0
}
fn d_seed() -> u32 {
    42
}
fn d_preset() -> String {
    "vhs_retro".to_string()
}

#[derive(Deserialize)]
struct MagicEraseFfiInput {
    #[serde(default = "d_dim")]
    width: u32,
    #[serde(default = "d_dim")]
    height: u32,
    #[serde(default = "d_telea_r")]
    telea_radius: u32,
    #[serde(default = "d_dilate")]
    dilate_px: u32,
    #[serde(default = "d_feather")]
    feather_px: u32,
    #[serde(default = "d_collar")]
    collar_px: u32,
    #[serde(default = "d_cut_mad")]
    scene_cut_mad_threshold: f32,
    #[serde(default = "d_sigma")]
    temporal_sigma: f32,
    #[serde(default)]
    use_temporal_neighbor: bool,
    #[serde(default)]
    strokes: Vec<MagicEraseStroke>,
    #[serde(default)]
    boxes: Vec<MagicEraseBox>,
}

#[derive(Deserialize)]
struct ViralFxFfiInput {
    #[serde(default = "d_dim")]
    width: u32,
    #[serde(default = "d_dim")]
    height: u32,
    #[serde(default = "d_preset")]
    preset: String,
    #[serde(default)]
    time_sec: f32,
    #[serde(default = "d_seed")]
    seed: u32,
    #[serde(default)]
    vhs_amount: Option<f32>,
    #[serde(default)]
    glitch_amount: Option<f32>,
    #[serde(default)]
    shake_trauma: Option<f32>,
    #[serde(default)]
    echo_amount: Option<f32>,
    #[serde(default)]
    neon_amount: Option<f32>,
    #[serde(default)]
    kaleidoscope_sectors: Option<u32>,
    #[serde(default)]
    pixelate_block_px: Option<f32>,
    #[serde(default)]
    dreamy_amount: Option<f32>,
    #[serde(default)]
    rgb_split_px: Option<f32>,
    #[serde(default)]
    posterize_levels: Option<u32>,
    #[serde(default)]
    crt_grille_amount: Option<f32>,
}

fn read_input(raw_json: *const c_char) -> Result<String, String> {
    if raw_json.is_null() {
        return Err("request JSON pointer is null".to_owned());
    }
    // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
    let bytes = unsafe { CStr::from_ptr(raw_json) }.to_bytes();
    if bytes.is_empty() {
        return Err("request JSON payload is empty".to_owned());
    }
    if bytes.len() > MAX_FFI_PAYLOAD_BYTES {
        return Err("request JSON payload exceeds 4 MiB limit".to_owned());
    }
    std::str::from_utf8(bytes)
        .map(ToOwned::to_owned)
        .map_err(|_| "request JSON is not valid UTF-8".to_owned())
}

fn parse_viral_preset(s: &str) -> Result<ViralFxPreset, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "none" | "identity" => Ok(ViralFxPreset::None),
        "vhs_retro" | "vhs" => Ok(ViralFxPreset::VhsRetro),
        "cyber_glitch" | "glitch" => Ok(ViralFxPreset::CyberGlitch),
        "handheld_trauma" | "shake" => Ok(ViralFxPreset::HandheldTrauma),
        "neon_synthwave" | "neon" => Ok(ViralFxPreset::NeonSynthwave),
        "dreamy_orton" | "dreamy" => Ok(ViralFxPreset::DreamyOrton),
        "prism_kaleida" | "kaleidoscope" => Ok(ViralFxPreset::PrismKaleida),
        "mosaic_censor" | "pixelate" => Ok(ViralFxPreset::MosaicCensor),
        "duotone_comic" | "duotone" => Ok(ViralFxPreset::DuotoneComic),
        other => Err(format!("unsupported viral fx preset: {other}")),
    }
}

fn synth_test_frame(w: u32, h: u32, with_occluder: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity((w as usize) * (h as usize) * 4);
    for y in 0..h {
        for x in 0..w {
            let in_box = with_occluder
                && x >= w * 3 / 8
                && x < w * 5 / 8
                && y >= h * 3 / 8
                && y < h * 5 / 8;
            if in_box {
                out.extend_from_slice(&[240, 30, 30, 255]);
            } else {
                let r = ((x.wrapping_mul(5) + 40) % 200) as u8;
                let g = ((y.wrapping_mul(5) + 70) % 200) as u8;
                out.extend_from_slice(&[r, g, 160, 255]);
            }
        }
    }
    out
}

/// `#113` Runs Temporal Magic Erase (brush/box mask + collar-matched temporal propagation +
/// Telea FMM residual fallback) and returns JSON metrics.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string. Caller must free the
/// returned pointer with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_temporal_magic_erase_json(
    request_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| -> Result<String, String> {
        let raw = read_input(request_json)?;
        let input: MagicEraseFfiInput =
            serde_json::from_str(&raw).map_err(|e| format!("invalid magic erase json: {e}"))?;
        if input.width == 0 || input.height == 0 || input.width > 512 || input.height > 512 {
            return Err("preview width/height must be in 1..=512".to_owned());
        }
        let target = synth_test_frame(input.width, input.height, true);
        let nb_rgba = synth_test_frame(input.width, input.height, false);
        let nb_mask = vec![0.0_f32; (input.width as usize) * (input.height as usize)];
        let neighbors = if input.use_temporal_neighbor {
            vec![TemporalNeighborFrame {
                frame_delta: -1,
                rgba: &nb_rgba,
                mask_alpha: &nb_mask,
            }]
        } else {
            Vec::new()
        };
        let boxes = if input.strokes.is_empty() && input.boxes.is_empty() {
            vec![MagicEraseBox {
                x: 0.375,
                y: 0.375,
                width: 0.25,
                height: 0.25,
            }]
        } else {
            input.boxes
        };
        let cfg = MagicEraseConfig {
            telea_radius: input.telea_radius,
            dilate_px: input.dilate_px,
            feather_px: input.feather_px,
            collar_px: input.collar_px,
            scene_cut_mad_threshold: input.scene_cut_mad_threshold,
            temporal_sigma: input.temporal_sigma,
            strokes: input.strokes,
            boxes,
        };
        let res = run_temporal_magic_erase_rgba8(
            input.width,
            input.height,
            &target,
            None,
            &neighbors,
            &cfg,
        )
        .map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true, "data": res.metrics }).to_string())
    }));
    match result {
        Ok(Ok(s)) => into_c_string(&s),
        Ok(Err(e)) => error_json(&e),
        Err(_) => error_json("capstudio_temporal_magic_erase_json panicked"),
    }
}

/// `#114` Runs the naga-validated 10-effect Viral Effects FX Pack preview and returns JSON report.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string. Caller must free the
/// returned pointer with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_viral_fx_pack_json(
    request_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| -> Result<String, String> {
        let raw = read_input(request_json)?;
        let input: ViralFxFfiInput =
            serde_json::from_str(&raw).map_err(|e| format!("invalid viral fx json: {e}"))?;
        if input.width == 0 || input.height == 0 || input.width > 512 || input.height > 512 {
            return Err("preview width/height must be in 1..=512".to_owned());
        }
        let preset = parse_viral_preset(&input.preset)?;
        validate_viral_fx_pack_wgsl().map_err(|e| e.to_string())?;
        let mut cfg = ViralFxPackConfig::from_preset(preset, input.time_sec);
        cfg.seed = input.seed;
        if let Some(v) = input.vhs_amount {
            cfg.vhs_amount = v;
        }
        if let Some(v) = input.glitch_amount {
            cfg.glitch_amount = v;
        }
        if let Some(v) = input.shake_trauma {
            cfg.shake_trauma = v;
        }
        if let Some(v) = input.echo_amount {
            cfg.echo_amount = v;
        }
        if let Some(v) = input.neon_amount {
            cfg.neon_amount = v;
        }
        if let Some(v) = input.kaleidoscope_sectors {
            cfg.kaleidoscope_sectors = v;
        }
        if let Some(v) = input.pixelate_block_px {
            cfg.pixelate_block_px = v;
        }
        if let Some(v) = input.dreamy_amount {
            cfg.dreamy_amount = v;
        }
        if let Some(v) = input.rgb_split_px {
            cfg.rgb_split_px = v;
        }
        if let Some(v) = input.posterize_levels {
            cfg.posterize_levels = v;
        }
        if let Some(v) = input.crt_grille_amount {
            cfg.crt_grille_amount = v;
        }
        let src = synth_test_frame(input.width, input.height, true);
        let (_, report) = apply_viral_fx_pack_rgba8(input.width, input.height, &src, &cfg)
            .map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true, "wgsl_validated": true, "data": report }).to_string())
    }));
    match result {
        Ok(Ok(s)) => into_c_string(&s),
        Ok(Err(e)) => error_json(&e),
        Err(_) => error_json("capstudio_viral_fx_pack_json panicked"),
    }
}
