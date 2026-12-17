// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI export for Milestone 16.3b (`capstudio_hdr_pipeline_probe_json`).
//!
//! Bridges `capstudio_render::hdr_pipeline` (`Rgba16Float` -> narrow-range BT.2020 `P010`,
//! `ACES 2.0 JMh` / `AgX` / `AgX Punchy` / `ReinhardExtended` / `HableFilmic`, `naga 31`
//! WGSL validation, and `GpuBudgetPolicy` VRAM accounting) to Flutter's `ProM7Inspector`.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_render::{
    ColorWorkingSpace, HdrPipelineConfig, HdrPipelineToneMapper, HdrRenderPipeline,
    RenderSurfaceTier,
};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};

const MAX_EXPLICIT_PROBE_PIXELS: usize = 4_096;

#[derive(Debug, Deserialize)]
struct HdrPipelineProbeRequest {
    #[serde(default = "default_width")]
    width: u32,
    #[serde(default = "default_height")]
    height: u32,
    #[serde(default = "default_working_space")]
    working_space: ColorWorkingSpace,
    #[serde(default = "default_tone_mapper")]
    tone_mapper: HdrPipelineToneMapper,
    #[serde(default = "default_peak_nits")]
    target_peak_nits: f32,
    #[serde(default)]
    exposure_ev: f32,
    #[serde(default = "default_saturation")]
    saturation: f32,
    #[serde(default = "default_tier")]
    tier: RenderSurfaceTier,
    #[serde(default)]
    rgba16f_pixels: Option<Vec<[f32; 4]>>,
}

fn default_width() -> u32 {
    1_920
}

fn default_height() -> u32 {
    1_080
}

fn default_working_space() -> ColorWorkingSpace {
    ColorWorkingSpace::HdrRec2100Pq
}

fn default_tone_mapper() -> HdrPipelineToneMapper {
    HdrPipelineToneMapper::Aces2Jmh
}

fn default_peak_nits() -> f32 {
    1_000.0
}

fn default_saturation() -> f32 {
    1.0
}

fn default_tier() -> RenderSurfaceTier {
    RenderSurfaceTier::DesktopStandard
}

fn handle_hdr_pipeline_probe(spec_json: &str) -> Result<String, String> {
    if spec_json.trim().is_empty() {
        return Err("HDR pipeline probe spec JSON must not be empty".to_string());
    }
    let req: HdrPipelineProbeRequest = serde_json::from_str(spec_json)
        .map_err(|err| format!("invalid HDR pipeline probe JSON: {err}"))?;

    if let Some(ref pixels) = req.rgba16f_pixels
        && pixels.len() > MAX_EXPLICIT_PROBE_PIXELS
    {
        return Err(format!(
            "rgba16f_pixels count {} exceeds max {}",
            pixels.len(),
            MAX_EXPLICIT_PROBE_PIXELS
        ));
    }

    let config = HdrPipelineConfig {
        width: req.width,
        height: req.height,
        working_space: req.working_space,
        tone_mapper: req.tone_mapper,
        target_peak_nits: req.target_peak_nits,
        exposure_ev: req.exposure_ev,
        saturation: req.saturation,
        tier: req.tier,
    };

    let report = HdrRenderPipeline::probe(&config, req.rgba16f_pixels.as_deref())
        .map_err(|err| err.to_string())?;

    Ok(json!({
        "ok": true,
        "report": report,
        "supported_working_spaces": ["sdr_bt709", "hdr_rec2100_pq", "hdr_rec2100_hlg"],
        "supported_tone_mappers": [
            "ag_x",
            "ag_x_punchy",
            "aces2_jmh",
            "reinhard_extended",
            "hable_filmic"
        ],
    })
    .to_string())
}

/// Probes the 10-bit `Rgba16Float` -> narrow-range BT.2020 `P010` HDR render pipeline.
///
/// # Safety
/// `spec_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_hdr_pipeline_probe_json(spec_json: *const c_char) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if spec_json.is_null() {
            return error_json("spec_json pointer must not be null");
        }
        // SAFETY: Caller guarantees a valid NUL-terminated C string when non-null.
        let raw = unsafe { CStr::from_ptr(spec_json) };
        let Ok(spec) = raw.to_str() else {
            return error_json("spec_json must be valid UTF-8");
        };
        match handle_hdr_pipeline_probe(spec) {
            Ok(payload) => into_c_string(&payload),
            Err(msg) => error_json(&msg),
        }
    }));

    match result {
        Ok(ptr) => ptr,
        Err(_) => error_json("panic caught inside capstudio_hdr_pipeline_probe_json"),
    }
}
