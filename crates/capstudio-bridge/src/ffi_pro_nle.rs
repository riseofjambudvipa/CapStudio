// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! C-ABI FFI surface for Milestone 7 Pro Multi-Track NLE & On-Device AI engines:
//! - Keyframe Bézier & analytical spring curve evaluation (`capstudio-timeline`)
//! - Adobe `.cube` 1.0 3D LUT validation & VRAM budgeting (`capstudio-shaders::cube_lut`)
//! - Linear-light WGSL GPU transitions catalog (`capstudio-shaders::transitions`)
//! - EBU R128 loudness mastering & sidechain ducking preview (`capstudio-audio::mastering`)
//! - 9:16 1-Euro smart auto-reframe tracking preview (`capstudio-ai-offline::vision_onnx`)

use std::f64::consts::TAU;
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_ai_offline::vision_onnx::{
    AutoReframeConfig, AutoReframeTracker, CropRect, SubjectBoundingBox,
};
use capstudio_api::RationalTime;
use capstudio_audio::mastering::{DuckingConfig, LoudnessTarget, master_loudness_two_pass};
use capstudio_shaders::cube_lut::CubeLut3D;
use capstudio_shaders::transitions::{TransitionKind, TransitionUniforms};
use capstudio_timeline::keyframes::{Keyframe, KeyframeTrack};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};

const DEFAULT_SAMPLE_RATE: u32 = 48_000;
const DEFAULT_CHANNELS: u32 = 2;
const DEFAULT_REFRAME_DT_SECS: f32 = 1.0 / 30.0;
const MAX_SAMPLE_TIMES: usize = 4_096;
const MAX_REFRAME_FRAMES: usize = 4_096;

#[derive(Debug, Deserialize)]
struct KeyframeEvalSpec {
    keyframes: Vec<Keyframe>,
    sample_times: Vec<RationalTime>,
}

#[derive(Debug, Serialize)]
struct KeyframeEvalSample {
    time: RationalTime,
    seconds: f64,
    value: f64,
}

#[derive(Debug, Deserialize)]
struct MasterAudioPreviewSpec {
    target: LoudnessTarget,
    #[serde(default)]
    ducking: DuckingConfig,
    #[serde(default = "default_sample_rate")]
    sample_rate: u32,
    #[serde(default = "default_channels")]
    channels: u32,
    #[serde(default)]
    pcm_samples: Option<Vec<f32>>,
}

#[derive(Debug, Deserialize)]
struct AutoReframeFrameInput {
    #[serde(default)]
    detection: Option<SubjectBoundingBox>,
    #[serde(default)]
    is_shot_boundary: bool,
}

#[derive(Debug, Deserialize)]
struct AutoReframePreviewSpec {
    config: AutoReframeConfig,
    #[serde(default = "default_reframe_dt")]
    dt_seconds: f32,
    frames: Vec<AutoReframeFrameInput>,
}

const fn default_sample_rate() -> u32 {
    DEFAULT_SAMPLE_RATE
}

const fn default_channels() -> u32 {
    DEFAULT_CHANNELS
}

const fn default_reframe_dt() -> f32 {
    DEFAULT_REFRAME_DT_SECS
}

// SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
unsafe fn read_c_str<'a>(ptr: *const c_char, field: &str) -> Result<&'a str, String> {
    if ptr.is_null() {
        return Err(format!("null {field} pointer"));
    }
    // SAFETY: Caller guarantees `ptr` is a valid NUL-terminated C string when non-null.
    let bytes = unsafe { CStr::from_ptr(ptr) }.to_bytes();
    if bytes.len() > crate::ffi_abi::MAX_FFI_PAYLOAD_BYTES {
        return Err(format!("{field} exceeds FFI payload size limit"));
    }
    std::str::from_utf8(bytes)
        .map_err(|_| format!("{field} is not valid UTF-8"))
}

fn finite_or_null(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

fn synthesize_preview_tone(sample_rate: u32, channels: u32) -> Vec<f32> {
    let frames = (sample_rate.min(384_000) as usize / 2).max(1);
    let ch = channels.min(32) as usize;
    let total = frames.checked_mul(ch).unwrap_or(0);
    let mut out = Vec::with_capacity(total);
    for i in 0..frames {
        let t = (i as f64) / f64::from(sample_rate);
        let sample = (0.18 * (TAU * 440.0 * t).sin() + 0.06 * (TAU * 880.0 * t).sin()) as f32;
        for _ in 0..ch {
            out.push(sample);
        }
    }
    out
}

const fn transition_display_name(kind: TransitionKind) -> &'static str {
    match kind {
        TransitionKind::Crossfade => "Crossfade",
        TransitionKind::DirectionalWipe => "Directional Wipe",
        TransitionKind::ZoomBlur => "Zoom Blur",
        TransitionKind::WhipPan => "Whip Pan",
    }
}

/// Evaluates a Bézier or Analytical Spring [`KeyframeTrack`] across requested rational timestamps.
///
/// Returns `{"ok":true,"keyframe_count":...,"samples":[{"time":...,"seconds":...,"value":...},...]}`
/// or `{"ok":false,"error":...}`. Caller must free with [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `spec_json` must be null or a valid NUL-terminated UTF-8 C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_eval_keyframe_curve_json(
    spec_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
        let raw = match unsafe { read_c_str(spec_json, "spec_json") } {
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };
        let spec: KeyframeEvalSpec = match serde_json::from_str(raw) {
            Ok(s) => s,
            Err(e) => return error_json(&format!("invalid keyframe spec json: {e}")),
        };
        if spec.sample_times.len() > MAX_SAMPLE_TIMES {
            return error_json("sample_times exceeds maximum batch size of 4096");
        }
        let track = match KeyframeTrack::from_keyframes(spec.keyframes) {
            Ok(t) => t,
            Err(e) => return error_json(&format!("invalid keyframe track: {e}")),
        };
        let samples: Vec<KeyframeEvalSample> = spec
            .sample_times
            .into_iter()
            .map(|time| KeyframeEvalSample {
                time,
                seconds: time.to_display_seconds(),
                value: track.evaluate(time),
            })
            .collect();
        let payload = json!({
            "ok": true,
            "keyframe_count": track.len(),
            "samples": samples,
        })
        .to_string();
        into_c_string(&payload)
    }));
    result.unwrap_or_else(|_| error_json("panic in capstudio_eval_keyframe_curve_json"))
}

/// Validates an Adobe `.cube` 1.0 3D LUT string via `capstudio-shaders::cube_lut`,
/// returning its title, grid size, and `Rgba16Float` VRAM footprint in bytes.
///
/// Caller must free the returned string with [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `cube_text` must be null or a valid NUL-terminated UTF-8 C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_validate_cube_lut_json(cube_text: *const c_char) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
        let raw = match unsafe { read_c_str(cube_text, "cube_text") } {
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };
        let lut = match CubeLut3D::parse_cube_str(raw) {
            Ok(l) => l,
            Err(e) => return error_json(&format!("invalid .cube LUT: {e}")),
        };
        let payload = json!({
            "ok": true,
            "title": lut.title(),
            "grid_size": lut.size(),
            "entry_count": lut.table().len(),
            "vram_bytes_rgba16f": lut.vram_bytes_rgba16f(),
            "fits_mobile_vram_budget": lut.fits_mobile_vram_budget(),
            "domain_min": lut.domain_min(),
            "domain_max": lut.domain_max(),
        })
        .to_string();
        into_c_string(&payload)
    }));
    result.unwrap_or_else(|_| error_json("panic in capstudio_validate_cube_lut_json"))
}

/// Returns the 4 built-in linear-light WGSL GPU transitions (`Crossfade`, `DirectionalWipe`,
/// `ZoomBlur`, `WhipPan`) along with their default [`TransitionUniforms`].
///
/// Caller must free the returned string with [`crate::ffi_abi::capstudio_string_free`].
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_list_gpu_transitions_json() -> *mut c_char {
    let result = catch_unwind(|| {
        let default_uniforms = TransitionUniforms::default();
        let transitions: Vec<serde_json::Value> = TransitionKind::all()
            .into_iter()
            .map(|kind| {
                json!({
                    "kind": kind,
                    "shader_id": kind.as_str(),
                    "display_name": transition_display_name(kind),
                    "wgsl_bytes": kind.wgsl_source().len(),
                    "default_uniforms": default_uniforms,
                })
            })
            .collect();
        let payload = json!({
            "ok": true,
            "count": transitions.len(),
            "transitions": transitions,
        })
        .to_string();
        into_c_string(&payload)
    });
    result.unwrap_or_else(|_| error_json("panic in capstudio_list_gpu_transitions_json"))
}

/// Validates EBU R128 loudness target + sidechain ducking config and computes 2-pass mastering
/// preview metrics via `capstudio-audio::mastering`.
///
/// Caller must free the returned string with [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `spec_json` must be null or a valid NUL-terminated UTF-8 C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_master_audio_preview_json(
    spec_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
        let raw = match unsafe { read_c_str(spec_json, "spec_json") } {
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };
        let spec: MasterAudioPreviewSpec = match serde_json::from_str(raw) {
            Ok(s) => s,
            Err(e) => return error_json(&format!("invalid audio mastering spec json: {e}")),
        };
        let (target_lufs, ceiling_dbtp) = match spec.target.validated_params() {
            Ok(p) => p,
            Err(e) => return error_json(&format!("invalid loudness target: {e}")),
        };
        if let Err(e) = spec.ducking.validate() {
            return error_json(&format!("invalid ducking config: {e}"));
        }
        if !(8_000..=384_000).contains(&spec.sample_rate) || spec.channels == 0 || spec.channels > 32 {
            return error_json("sample_rate must be in 8000..=384000 and channels in 1..=32");
        }
        let samples = spec
            .pcm_samples
            .unwrap_or_else(|| synthesize_preview_tone(spec.sample_rate, spec.channels));
        let (_mastered, report) =
            match master_loudness_two_pass(&samples, spec.channels, spec.sample_rate, spec.target) {
                Ok(res) => res,
                Err(e) => return error_json(&format!("audio mastering failed: {e}")),
            };
        let payload = json!({
            "ok": true,
            "target_lufs": target_lufs,
            "true_peak_ceiling_dbtp": ceiling_dbtp,
            "ducking": spec.ducking,
            "report": {
                "input_lufs": finite_or_null(report.input_lufs),
                "output_lufs": finite_or_null(report.output_lufs),
                "applied_gain_db": finite_or_null(report.applied_gain_db),
                "output_peak_dbtp": finite_or_null(report.output_peak_dbtp),
                "samples_limited": report.samples_limited,
            },
        })
        .to_string();
        into_c_string(&payload)
    }));
    result.unwrap_or_else(|_| error_json("panic in capstudio_master_audio_preview_json"))
}

/// Runs `capstudio-ai-offline::vision_onnx::AutoReframeTracker` across a sequence of subject
/// detections to compute smoothed, strictly in-bounds 9:16 crop rectangles.
///
/// Caller must free the returned string with [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `spec_json` must be null or a valid NUL-terminated UTF-8 C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_auto_reframe_preview_json(
    spec_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
        let raw = match unsafe { read_c_str(spec_json, "spec_json") } {
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };
        let spec: AutoReframePreviewSpec = match serde_json::from_str(raw) {
            Ok(s) => s,
            Err(e) => return error_json(&format!("invalid auto-reframe spec json: {e}")),
        };
        if spec.frames.len() > MAX_REFRAME_FRAMES {
            return error_json("frames exceeds maximum batch size of 4096");
        }
        let mut tracker = match AutoReframeTracker::new(spec.config) {
            Ok(t) => t,
            Err(e) => return error_json(&format!("invalid auto-reframe config: {e}")),
        };
        let (crop_width, crop_height) = tracker.crop_dimensions();
        let mut crops: Vec<CropRect> = Vec::with_capacity(spec.frames.len());
        for frame in &spec.frames {
            match tracker.update(frame.detection.as_ref(), spec.dt_seconds, frame.is_shot_boundary)
            {
                Ok(crop) => crops.push(crop),
                Err(e) => return error_json(&format!("auto-reframe update failed: {e}")),
            }
        }
        let payload = json!({
            "ok": true,
            "crop_width": crop_width,
            "crop_height": crop_height,
            "crops": crops,
        })
        .to_string();
        into_c_string(&payload)
    }));
    result.unwrap_or_else(|_| error_json("panic in capstudio_auto_reframe_preview_json"))
}
