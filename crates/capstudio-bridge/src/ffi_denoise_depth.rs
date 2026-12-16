// SPDX-License-Identifier: Apache-2.0

//! Panic-safe C-ABI FFI surface for Milestone 14.3 exposing:
//! 1. Zero-GPL `<50 MiB` ONNX speech denoiser & `<80 MiB` portrait matting registry
//!    (`capstudio_ai_offline::denoise_matting` + `SpdxModelLicenseFirewall`) with
//!    bounded temporal EMA matte smoothing.
//! 2. 3-layer depth-behind-subject WGSL shader (`naga` validation) and deterministic
//!    CPU parity composite pass (`capstudio_shaders::depth_compositor`).

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_ai_offline::{
    ALLOWED_SPDX_LICENSES, DenoiseMattingDescriptor, DenoiseMattingRegistry, DenoiseOnnxModel,
    DeviceTier, EnhanceMattingTask, PortraitMattingModel, SpdxModelLicenseFirewall, sha256_hex,
    smooth_matte_ema,
};
use capstudio_shaders::{
    DEPTH_BEHIND_SUBJECT_WGSL, DepthCompositeUniforms, composite_depth_behind_subject_rgba8,
    validate_depth_compositor_wgsl,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};

/// Maximum custom models accepted in a single FFI probe call.
const MAX_FFI_CUSTOM_MODELS: usize = 16;
/// Maximum payload bytes accepted for SHA-256 activation verification in FFI probe.
const MAX_FFI_ACTIVATION_PAYLOAD_BYTES: usize = 65_536;
/// Maximum pixel count for bounded temporal EMA matte smoothing probe (`256x256`).
const MAX_FFI_EMA_PIXELS: usize = 65_536;
/// Maximum width or height for the bounded depth-behind-subject CPU parity probe.
const MAX_FFI_DEPTH_DIM: u32 = 256;
/// Maximum total pixels for the bounded depth-behind-subject CPU parity probe (`128x128`).
const MAX_FFI_DEPTH_PIXELS: usize = 16_384;

fn parse_c_json<T: for<'de> Deserialize<'de>>(
    ptr: *const c_char,
    label: &str,
) -> Result<T, String> {
    if ptr.is_null() {
        return Err(format!("{label} pointer must not be null"));
    }
    // SAFETY: Caller passed a non-null NUL-terminated C string for the duration of this call.
    let raw = unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .map_err(|_| format!("{label} must be valid UTF-8"))?;
    if raw.trim().is_empty() {
        return Err(format!("{label} must not be empty"));
    }
    serde_json::from_str::<T>(raw).map_err(|e| format!("invalid {label} JSON: {e}"))
}

const fn default_device_tier() -> DeviceTier {
    DeviceTier::Mobile128Mb
}

const fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum TaskKindDto {
    SpeechDenoise,
    PortraitMatting,
}

impl From<TaskKindDto> for EnhanceMattingTask {
    fn from(value: TaskKindDto) -> Self {
        match value {
            TaskKindDto::SpeechDenoise => Self::SpeechDenoise,
            TaskKindDto::PortraitMatting => Self::PortraitMatting,
        }
    }
}

impl From<EnhanceMattingTask> for TaskKindDto {
    fn from(value: EnhanceMattingTask) -> Self {
        match value {
            EnhanceMattingTask::SpeechDenoise => Self::SpeechDenoise,
            EnhanceMattingTask::PortraitMatting => Self::PortraitMatting,
        }
    }
}

#[derive(Debug, Deserialize)]
struct CustomDenoiseMattingModelInput {
    model_id: String,
    task: TaskKindDto,
    license_spdx: String,
    weight_mib: f32,
    estimated_ram_mb: u32,
    sha256_hex: String,
    #[serde(default)]
    sample_rate_hz: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct MattingModeHint {
    is_export: bool,
    is_object_cutout: bool,
}

#[derive(Debug, Deserialize)]
struct EmaMatteProbeInput {
    prev_matte: Vec<u8>,
    curr_matte: Vec<u8>,
    alpha: f32,
    #[serde(default)]
    include_smoothed_matte: bool,
}

#[derive(Debug, Deserialize)]
struct DenoiseMattingProbeRequest {
    #[serde(default = "default_device_tier")]
    device_tier: DeviceTier,
    #[serde(default = "default_true")]
    include_default_models: bool,
    #[serde(default)]
    custom_models: Vec<CustomDenoiseMattingModelInput>,
    #[serde(default)]
    activate_model_id: Option<String>,
    #[serde(default)]
    activate_payload_utf8: Option<String>,
    #[serde(default)]
    activate_payload_bytes: Option<Vec<u8>>,
    #[serde(default)]
    sample_rate_hz_hint: Option<u32>,
    #[serde(default)]
    matting_mode_hint: Option<MattingModeHint>,
    #[serde(default)]
    ema_probe: Option<EmaMatteProbeInput>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
struct DepthUniformsDto {
    matte_threshold: f32,
    edge_feather: f32,
    spill_suppress: f32,
    caption_opacity: f32,
}

impl From<DepthUniformsDto> for DepthCompositeUniforms {
    fn from(dto: DepthUniformsDto) -> Self {
        Self {
            matte_threshold: dto.matte_threshold,
            edge_feather: dto.edge_feather,
            spill_suppress: dto.spill_suppress,
            caption_opacity: dto.caption_opacity,
        }
    }
}

impl From<DepthCompositeUniforms> for DepthUniformsDto {
    fn from(u: DepthCompositeUniforms) -> Self {
        Self {
            matte_threshold: u.matte_threshold,
            edge_feather: u.edge_feather,
            spill_suppress: u.spill_suppress,
            caption_opacity: u.caption_opacity,
        }
    }
}

#[derive(Debug, Deserialize)]
struct DepthBehindSubjectProbeRequest {
    width: u32,
    height: u32,
    #[serde(default)]
    uniforms: Option<DepthUniformsDto>,
    bg_rgba: Vec<u8>,
    caption_rgba: Vec<u8>,
    fg_rgba: Vec<u8>,
    matte_r8: Vec<u8>,
    #[serde(default)]
    include_output_rgba: bool,
}

fn denoiser_preset_name(preset: DenoiseOnnxModel) -> &'static str {
    match preset {
        DenoiseOnnxModel::DeepFilterNet3 => "deepfilternet3",
        DenoiseOnnxModel::GtcrnInt8 => "gtcrn_int8",
    }
}

fn matting_preset_name(preset: PortraitMattingModel) -> &'static str {
    match preset {
        PortraitMattingModel::MediaPipeSelfie => "mediapipe_selfie",
        PortraitMattingModel::ModNetFp16 => "modnet_fp16",
        PortraitMattingModel::U2Netp => "u2netp",
    }
}

fn descriptor_to_json(desc: &DenoiseMattingDescriptor) -> serde_json::Value {
    json!({
        "model_id": desc.model_id,
        "task": TaskKindDto::from(desc.task),
        "license_spdx": desc.license_spdx,
        "weight_mib": desc.weight_mib,
        "estimated_ram_mb": desc.estimated_ram_mb,
        "sha256_hex": desc.sha256_hex,
        "sample_rate_hz": desc.sample_rate_hz,
    })
}

fn run_denoise_matting_probe(req: DenoiseMattingProbeRequest) -> Result<serde_json::Value, String> {
    if req.custom_models.len() > MAX_FFI_CUSTOM_MODELS {
        return Err(format!(
            "custom_models length {} exceeds FFI ceiling {MAX_FFI_CUSTOM_MODELS}",
            req.custom_models.len()
        ));
    }

    let mut registry = if req.include_default_models {
        DenoiseMattingRegistry::with_default_permissive_models(req.device_tier)
            .map_err(|e| format!("failed to initialize default models: {e}"))?
    } else {
        DenoiseMattingRegistry::new(req.device_tier)
    };

    for model in req.custom_models {
        SpdxModelLicenseFirewall::validate(&model.model_id, &model.license_spdx)
            .map_err(|e| format!("license firewall rejected model: {e}"))?;
        let desc = DenoiseMattingDescriptor {
            model_id: model.model_id,
            task: model.task.into(),
            license_spdx: model.license_spdx,
            weight_mib: model.weight_mib,
            estimated_ram_mb: model.estimated_ram_mb,
            sha256_hex: model.sha256_hex,
            sample_rate_hz: model.sample_rate_hz,
        };
        registry
            .register(desc)
            .map_err(|e| format!("model registration failed: {e}"))?;
    }

    let active_model_json = match req.activate_model_id {
        Some(model_id) => {
            let payload: Vec<u8> = match (req.activate_payload_utf8, req.activate_payload_bytes) {
                (Some(text), None) => text.into_bytes(),
                (None, Some(bytes)) => bytes,
                (Some(_), Some(_)) => {
                    return Err(
                        "provide only one of activate_payload_utf8 or activate_payload_bytes"
                            .to_string(),
                    );
                }
                (None, None) => {
                    return Err(
                        "activate_model_id requires activate_payload_utf8 or activate_payload_bytes"
                            .to_string(),
                    );
                }
            };
            if payload.len() > MAX_FFI_ACTIVATION_PAYLOAD_BYTES {
                return Err(format!(
                    "activation payload length {} exceeds FFI ceiling {MAX_FFI_ACTIVATION_PAYLOAD_BYTES}",
                    payload.len()
                ));
            }
            let active = registry
                .activate_sequential(&model_id, &payload)
                .map_err(|e| format!("model activation failed: {e}"))?;
            Some(descriptor_to_json(active))
        }
        None => None,
    };

    let ema_json = match req.ema_probe {
        Some(ema) => {
            if ema.prev_matte.len() > MAX_FFI_EMA_PIXELS
                || ema.curr_matte.len() > MAX_FFI_EMA_PIXELS
            {
                return Err(format!(
                    "ema matte buffer exceeds FFI ceiling {MAX_FFI_EMA_PIXELS} pixels"
                ));
            }
            let smoothed = smooth_matte_ema(&ema.prev_matte, &ema.curr_matte, ema.alpha)
                .map_err(|e| format!("ema matte smoothing failed: {e}"))?;
            let min_val = smoothed.iter().copied().min().unwrap_or(0);
            let max_val = smoothed.iter().copied().max().unwrap_or(0);
            let sum: u64 = smoothed.iter().map(|&v| u64::from(v)).sum();
            let mean = sum as f64 / smoothed.len() as f64;
            let mut obj = json!({
                "pixel_count": smoothed.len(),
                "alpha": ema.alpha,
                "min": min_val,
                "max": max_val,
                "mean": mean,
            });
            if ema.include_smoothed_matte {
                obj["smoothed_matte"] = json!(smoothed);
            }
            Some(obj)
        }
        None => None,
    };

    let recommended_denoiser = req
        .sample_rate_hz_hint
        .map(|sr| denoiser_preset_name(DenoiseMattingRegistry::select_denoiser_for_rate(sr)));
    let recommended_matting = req.matting_mode_hint.map(|hint| {
        matting_preset_name(DenoiseMattingRegistry::select_matting_for_mode(
            hint.is_export,
            hint.is_object_cutout,
        ))
    });

    Ok(json!({
        "ok": true,
        "device_tier": req.device_tier,
        "registered_model_count": registry.len(),
        "allowed_spdx_licenses": ALLOWED_SPDX_LICENSES,
        "active_model": active_model_json,
        "recommended_denoiser": recommended_denoiser,
        "recommended_matting": recommended_matting,
        "ema_result": ema_json,
    }))
}

fn run_depth_probe(req: DepthBehindSubjectProbeRequest) -> Result<serde_json::Value, String> {
    if req.width == 0 || req.height == 0 {
        return Err("width and height must be positive".to_string());
    }
    if req.width > MAX_FFI_DEPTH_DIM || req.height > MAX_FFI_DEPTH_DIM {
        return Err(format!(
            "dimensions {}x{} exceed FFI ceiling {MAX_FFI_DEPTH_DIM}x{MAX_FFI_DEPTH_DIM}",
            req.width, req.height
        ));
    }
    let pixel_count = (req.width as usize)
        .checked_mul(req.height as usize)
        .ok_or_else(|| "dimension multiplication overflow".to_string())?;
    if pixel_count > MAX_FFI_DEPTH_PIXELS {
        return Err(format!(
            "pixel_count {pixel_count} exceeds FFI ceiling {MAX_FFI_DEPTH_PIXELS}"
        ));
    }
    if req.matte_r8.len() != pixel_count {
        return Err(format!(
            "matte_r8 length {} does not match width*height ({pixel_count})",
            req.matte_r8.len()
        ));
    }

    let uniforms: DepthCompositeUniforms = req
        .uniforms
        .map(DepthCompositeUniforms::from)
        .unwrap_or_default();
    uniforms
        .validate()
        .map_err(|e| format!("invalid depth uniforms: {e}"))?;

    validate_depth_compositor_wgsl()
        .map_err(|e| format!("depth WGSL naga validation failed: {e}"))?;

    let out_rgba = composite_depth_behind_subject_rgba8(
        &req.bg_rgba,
        &req.caption_rgba,
        &req.fg_rgba,
        &req.matte_r8,
        &uniforms,
    )
    .map_err(|e| format!("depth composite pass failed: {e}"))?;

    let mut sum_r: u64 = 0;
    let mut sum_g: u64 = 0;
    let mut sum_b: u64 = 0;
    let mut opaque_alpha_verified = true;
    for px in out_rgba.as_chunks::<4>().0 {
        sum_r += u64::from(px[0]);
        sum_g += u64::from(px[1]);
        sum_b += u64::from(px[2]);
        if px[3] != 255 {
            opaque_alpha_verified = false;
        }
    }

    let foreground_pixel_count = req
        .matte_r8
        .iter()
        .filter(|&&m| f32::from(m) / 255.0 >= uniforms.matte_threshold)
        .count();
    let background_pixel_count = pixel_count.saturating_sub(foreground_pixel_count);
    let denom = pixel_count as f64;

    let mut payload = json!({
        "ok": true,
        "width": req.width,
        "height": req.height,
        "wgsl_validated": true,
        "wgsl_entry_point": "main",
        "wgsl_workgroup_size": [8, 8, 1],
        "wgsl_bytes": DEPTH_BEHIND_SUBJECT_WGSL.len(),
        "uniforms": DepthUniformsDto::from(uniforms),
        "pixel_stats": {
            "pixel_count": pixel_count,
            "foreground_pixel_count": foreground_pixel_count,
            "background_pixel_count": background_pixel_count,
            "mean_r": sum_r as f64 / denom,
            "mean_g": sum_g as f64 / denom,
            "mean_b": sum_b as f64 / denom,
            "opaque_alpha_verified": opaque_alpha_verified,
            "output_sha256_hex": sha256_hex(&out_rgba),
        }
    });
    if req.include_output_rgba {
        payload["output_rgba"] = json!(out_rgba);
    }
    Ok(payload)
}

/// Validates ONNX speech denoiser & portrait matting model registration/activation against
/// `DenoiseMattingRegistry` + `SpdxModelLicenseFirewall` (failing closed on banned
/// non-commercial/GPL models, oversized weights/RAM, or tampered SHA-256 digests) and
/// optionally runs a bounded temporal EMA matte smoothing probe.
///
/// The caller must free the returned pointer with [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `req_json` must be null or point to a valid NUL-terminated UTF-8 JSON string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_denoise_matting_probe_json(
    req_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let req: DenoiseMattingProbeRequest =
            match parse_c_json(req_json, "denoise_matting_probe") {
                Ok(v) => v,
                Err(msg) => return error_json(&msg),
            };
        match run_denoise_matting_probe(req) {
            Ok(payload) => into_c_string(&payload.to_string()),
            Err(msg) => error_json(&msg),
        }
    }));
    result.unwrap_or_else(|_| error_json("panic in capstudio_denoise_matting_probe_json"))
}

/// Validates `DepthCompositeUniforms`, statically verifies `DEPTH_BEHIND_SUBJECT_WGSL` via
/// `naga`, and executes a bounded CPU parity 3-layer depth-behind-subject composite pass
/// (`BG -> caption -> foreground subject matte`), returning verified pixel stats and WGSL
/// validation metadata.
///
/// The caller must free the returned pointer with [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `req_json` must be null or point to a valid NUL-terminated UTF-8 JSON string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_depth_behind_subject_probe_json(
    req_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let req: DepthBehindSubjectProbeRequest =
            match parse_c_json(req_json, "depth_behind_subject_probe") {
                Ok(v) => v,
                Err(msg) => return error_json(&msg),
            };
        match run_depth_probe(req) {
            Ok(payload) => into_c_string(&payload.to_string()),
            Err(msg) => error_json(&msg),
        }
    }));
    result.unwrap_or_else(|_| error_json("panic in capstudio_depth_behind_subject_probe_json"))
}
