// SPDX-License-Identifier: Apache-2.0

//! Panic-safe C-ABI FFI exports `#164–#165` for Real-Time 3D/4D Gaussian Splatting
//! (`gsplat` Apache-2.0) and Zero-Shot Local Lip-Sync (`MuseTalk` Apache-2.0).

use std::ffi::{CStr, c_char};
use std::sync::OnceLock;

static GAUSSIAN_SPLAT_WGSL_VALID: OnceLock<Result<(), String>> = OnceLock::new();
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_audio::dubbing_isochrony::{
    DubbingIsochronyConfig, DubbingShotType, align_dubbing_isochrony,
};
use capstudio_shaders::{
    GaussianSplat3D, GaussianSplatCamera, GaussianSplatConfig, GaussianSplatModelKind,
    render_gaussian_splats_rgba8, validate_gaussian_splat_wgsl,
};
use capstudio_vfx::{
    MouthRoiBox, MuseTalkLipSyncConfig, MuseTalkModelKind, apply_musetalk_lipsync_rgba8,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

// SAFETY: Caller must pass either null or a valid, NUL-terminated C string pointer.
unsafe fn read_input(raw: *const c_char) -> Result<Value, String> {
    if raw.is_null() {
        return Err("null request_json pointer".to_owned());
    }
    // SAFETY: `raw` is non-null and guaranteed NUL-terminated by the C-ABI caller contract.
    let bytes = unsafe { CStr::from_ptr(raw) }.to_bytes();
    if bytes.is_empty() {
        return Err("empty request_json payload".to_owned());
    }
    if bytes.len() > MAX_FFI_PAYLOAD_BYTES {
        return Err("request_json exceeds 4 MiB limit".to_owned());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "invalid UTF-8 request_json".to_owned())?;
    serde_json::from_str::<Value>(text).map_err(|e| format!("malformed JSON: {e}"))
}

// SAFETY: Caller must pass either null or a valid, NUL-terminated C string pointer.
unsafe fn run_guarded<F>(request_json: *const c_char, f: F) -> *mut c_char
where
    F: FnOnce(Value) -> Result<Value, String>,
{
    match catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Caller upholds `request_json` C-ABI pointer validity contract.
        let input = unsafe { read_input(request_json) }?;
        let data = f(input)?;
        Ok::<Value, String>(json!({ "ok": true, "data": data }))
    })) {
        Ok(Ok(payload)) => into_c_string(&payload.to_string()),
        Ok(Err(msg)) => error_json(&msg),
        Err(_) => error_json("panic trapped across nextgen 3D/lip-sync FFI boundary"),
    }
}

fn f32_field(v: &Value, key: &str, default: f32) -> Result<f32, String> {
    match v.get(key) {
        None => Ok(default),
        Some(val) => {
            let n = val.as_f64().ok_or_else(|| format!("{key} must be a number"))? as f32;
            if !n.is_finite() {
                return Err(format!("{key} must be finite"));
            }
            Ok(n)
        }
    }
}

fn u32_field(v: &Value, key: &str, default: u32) -> Result<u32, String> {
    match v.get(key) {
        None => Ok(default),
        Some(val) => {
            let raw = val.as_u64().ok_or_else(|| format!("{key} must be a non-negative integer"))?;
            u32::try_from(raw).map_err(|_| format!("{key} exceeds u32::MAX"))
        }
    }
}

/// `#164`: Evaluates 3D/4D Gaussian Splatting + virtual-studio relighting (`gsplat` Apache-2.0).
///
/// # Safety
/// `request_json` must be either null or a valid, NUL-terminated UTF-8 C string pointer.
/// The returned pointer must be freed exactly once with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_gaussian_splat_3d_json(
    request_json: *const c_char,
) -> *mut c_char {
    // SAFETY: Caller upholds C-ABI pointer validity for `request_json`.
    unsafe {
        run_guarded(request_json, |input| {
            let width = u32_field(&input, "width", 32)?;
            let height = u32_field(&input, "height", 32)?;
            let splat_count = u32_field(&input, "splat_count", 4)?.min(256) as usize;
            let time_sec = f32_field(&input, "time_sec", 0.0)?;
            let opacity_scale = f32_field(&input, "opacity_scale", 1.0)?;
            let key_light_intensity = f32_field(&input, "key_light_intensity", 0.85)?;
            let rim_light_intensity = f32_field(&input, "rim_light_intensity", 0.25)?;
            let model_id = input
                .get("model_id")
                .and_then(Value::as_str)
                .unwrap_or("gsplat-webgpu-v1")
                .to_owned();
            let license = input
                .get("license")
                .and_then(Value::as_str)
                .unwrap_or("Apache-2.0")
                .to_owned();

            GAUSSIAN_SPLAT_WGSL_VALID
                .get_or_init(|| validate_gaussian_splat_wgsl().map_err(|e| e.to_string()))
                .clone()?;
            let config = GaussianSplatConfig {
                width,
                height,
                time_sec,
                opacity_scale,
                key_light_intensity,
                rim_light_intensity,
                model_kind: GaussianSplatModelKind::GsplatApache2,
                model_id,
                license,
                ..GaussianSplatConfig::default()
            };
            let camera = GaussianSplatCamera::default();
            let pixel_bytes = usize::try_from(width)
                .ok()
                .and_then(|w| usize::try_from(height).ok().and_then(|h| w.checked_mul(h)))
                .and_then(|px| px.checked_mul(4))
                .ok_or_else(|| "frame dimensions overflow RGBA8 byte count".to_owned())?;
            if pixel_bytes > 4 * 1024 * 1024 {
                return Err("preview RGBA8 buffer exceeds 4 MiB FFI probe cap".to_owned());
            }
            let bg = vec![16u8; pixel_bytes];
            let splats: Vec<GaussianSplat3D> = (0..splat_count)
                .map(|i| {
                    let f = i as f32;
                    GaussianSplat3D {
                        position: [(f - 1.5) * 0.35, 0.0, 3.0 + f * 0.6],
                        velocity_4d: [0.2, 0.0, 0.0],
                        scale: [0.5, 0.5, 0.5],
                        rotation_quat: [0.0, 0.0, 0.0, 1.0],
                        opacity: 0.85,
                        color_rgb: [0.9 - 0.1 * (f % 3.0), 0.35, 0.25 + 0.15 * (f % 3.0)],
                    }
                })
                .collect();

            let report = render_gaussian_splats_rgba8(&bg, &splats, &camera, &config)
                .map_err(|e| e.to_string())?;
            Ok(json!({
                "wgsl_valid": true,
                "total_splats": report.total_splats,
                "visible_splats": report.visible_splats,
                "estimated_vram_bytes": report.estimated_vram_bytes,
                "bypassed_zero_lsb": report.bypassed_zero_lsb,
                "verified_license": report.verified_license,
            }))
        })
    }
}

/// `#165`: Evaluates Zero-Shot Local Lip-Sync (`MuseTalk` Apache-2.0).
///
/// # Safety
/// `request_json` must be either null or a valid, NUL-terminated UTF-8 C string pointer.
/// The returned pointer must be freed exactly once with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_musetalk_lipsync_json(
    request_json: *const c_char,
) -> *mut c_char {
    // SAFETY: Caller upholds C-ABI pointer validity for `request_json`.
    unsafe {
        run_guarded(request_json, |input| {
            let width = u32_field(&input, "width", 32)?;
            let height = u32_field(&input, "height", 32)?;
            let blend_strength = f32_field(&input, "blend_strength", 0.85)?;
            let audio_amplitude = f32_field(&input, "audio_amplitude", 0.45)?;
            let fps = f32_field(&input, "fps", 25.0)?;
            let model_id = input
                .get("model_id")
                .and_then(Value::as_str)
                .unwrap_or("musetalk-1.5-int8")
                .to_owned();
            let license = input
                .get("license")
                .and_then(Value::as_str)
                .unwrap_or("Apache-2.0")
                .to_owned();

            if !audio_amplitude.is_finite() || !(0.0..=1.0).contains(&audio_amplitude) {
                return Err("audio_amplitude must be finite and in 0.0..=1.0".to_owned());
            }

            let config = MuseTalkLipSyncConfig {
                frame_width: width,
                frame_height: height,
                fps,
                blend_strength,
                model_kind: MuseTalkModelKind::MuseTalk15Apache2,
                model_id,
                license,
                ..MuseTalkLipSyncConfig::default()
            };
            let pixel_bytes = usize::try_from(width)
                .ok()
                .and_then(|w| usize::try_from(height).ok().and_then(|h| w.checked_mul(h)))
                .and_then(|px| px.checked_mul(4))
                .ok_or_else(|| "frame dimensions overflow RGBA8 byte count".to_owned())?;
            if pixel_bytes > 4 * 1024 * 1024 {
                return Err("preview RGBA8 buffer exceeds 4 MiB FFI probe cap".to_owned());
            }
            if width < 4 || height < 4 {
                return Err("frame dimensions must be at least 4x4".to_owned());
            }
            let frame = vec![196u8; pixel_bytes];
            let roi_w = (width / 2).max(4).min(width);
            let roi_h = (height / 4).max(4).min(height);
            let roi = MouthRoiBox {
                x: (width / 4).min(width.saturating_sub(roi_w)),
                y: (height / 2).min(height.saturating_sub(roi_h)),
                width: roi_w,
                height: roi_h,
            };
            let pcm: Vec<f32> = (0..640)
                .map(|i| {
                    let t = i as f32 / 16_000.0;
                    (2.0 * std::f32::consts::PI * 220.0 * t).sin() * audio_amplitude
                })
                .collect();

            let report = apply_musetalk_lipsync_rgba8(&frame, roi, &pcm, &config)
                .map_err(|e| e.to_string())?;
            Ok(json!({
                "speech_active": report.mouth_state.is_speech_active,
                "mouth_open_norm": report.mouth_state.mouth_open_norm,
                "lip_round_norm": report.mouth_state.lip_round_norm,
                "rms_dbfs": report.mouth_state.rms_dbfs,
                "estimated_ram_bytes": report.estimated_ram_bytes,
                "bypassed_zero_lsb": report.bypassed_zero_lsb,
                "verified_license": report.verified_license,
            }))
        })
    }
}

/// `#166`: Coupled Multilingual Dubbing Isochrony (`capstudio-audio`) + Zero-Shot
/// Local Lip-Sync (`MuseTalk` Apache-2.0) localization pipeline.
///
/// # Safety
/// `request_json` must be either null or a valid, NUL-terminated UTF-8 C string pointer.
/// The returned pointer must be freed exactly once with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_dubbing_lipsync_localize_json(
    request_json: *const c_char,
) -> *mut c_char {
    // SAFETY: Caller upholds C-ABI pointer validity for `request_json`.
    unsafe {
        run_guarded(request_json, |input| {
            let width = u32_field(&input, "width", 32)?;
            let height = u32_field(&input, "height", 32)?;
            let target_duration_ms = f32_field(&input, "target_duration_ms", 200.0)?;
            let source_duration_ms = f32_field(&input, "source_duration_ms", 220.0)?;
            let blend_strength = f32_field(&input, "blend_strength", 0.85)?;
            let audio_amplitude = f32_field(&input, "audio_amplitude", 0.45)?;
            let bypass = input.get("bypass").and_then(Value::as_bool).unwrap_or(false);
            let shot_type = match input
                .get("shot_type")
                .and_then(Value::as_str)
                .unwrap_or("close_up")
            {
                "close_up" => DubbingShotType::CloseUp,
                "medium_wide" => DubbingShotType::MediumWide,
                "voice_over" => DubbingShotType::VoiceOver,
                other => return Err(format!("unsupported shot_type `{other}`")),
            };
            let model_id = input
                .get("model_id")
                .and_then(Value::as_str)
                .unwrap_or("musetalk-1.5-int8")
                .to_owned();
            let license = input
                .get("license")
                .and_then(Value::as_str)
                .unwrap_or("Apache-2.0")
                .to_owned();

            if !source_duration_ms.is_finite() || !(20.0..=5_000.0).contains(&source_duration_ms) {
                return Err("source_duration_ms must be finite and in 20.0..=5000.0".to_owned());
            }
            if !target_duration_ms.is_finite() || !(20.0..=5_000.0).contains(&target_duration_ms) {
                return Err("target_duration_ms must be finite and in 20.0..=5000.0".to_owned());
            }
            if !audio_amplitude.is_finite() || !(0.0..=1.0).contains(&audio_amplitude) {
                return Err("audio_amplitude must be finite and in 0.0..=1.0".to_owned());
            }

            let sample_rate = 16_000_u32;
            let sample_count = ((source_duration_ms / 1000.0) * sample_rate as f32).round() as usize;
            let pcm: Vec<f32> = (0..sample_count.max(320))
                .map(|i| audio_amplitude * (2.0 * std::f32::consts::PI * 220.0 * i as f32 / sample_rate as f32).sin())
                .collect();

            let (aligned_pcm, iso_report) = align_dubbing_isochrony(
                &pcm,
                DubbingIsochronyConfig {
                    sample_rate,
                    target_duration_ms,
                    shot_type,
                    bypass,
                    ..DubbingIsochronyConfig::default()
                },
            )
            .map_err(|e| e.to_string())?;

            let pixel_bytes = usize::try_from(width)
                .ok()
                .and_then(|w| usize::try_from(height).ok().and_then(|h| w.checked_mul(h)))
                .and_then(|px| px.checked_mul(4))
                .ok_or_else(|| "frame dimensions overflow RGBA8 byte count".to_owned())?;
            if pixel_bytes > 4 * 1024 * 1024 {
                return Err("preview RGBA8 buffer exceeds 4 MiB FFI probe cap".to_owned());
            }
            if width < 4 || height < 4 {
                return Err("frame dimensions must be at least 4x4".to_owned());
            }
            let frame = vec![196u8; pixel_bytes];
            let roi_w = (width / 2).max(4).min(width);
            let roi_h = (height / 4).max(4).min(height);
            let roi = MouthRoiBox {
                x: (width / 4).min(width.saturating_sub(roi_w)),
                y: (height / 2).min(height.saturating_sub(roi_h)),
                width: roi_w,
                height: roi_h,
            };
            let ls_cfg = MuseTalkLipSyncConfig {
                frame_width: width,
                frame_height: height,
                blend_strength: if bypass { 0.0 } else { blend_strength },
                model_kind: MuseTalkModelKind::MuseTalk15Apache2,
                model_id,
                license,
                ..MuseTalkLipSyncConfig::default()
            };
            let win_len = aligned_pcm.len().min(640);
            let ls_report = apply_musetalk_lipsync_rgba8(&frame, roi, &aligned_pcm[..win_len], &ls_cfg)
                .map_err(|e| e.to_string())?;

            Ok(json!({
                "aligned_ms": iso_report.aligned_ms,
                "applied_speech_tempo": iso_report.applied_speech_tempo,
                "within_shot_tolerance": iso_report.within_shot_tolerance,
                "needs_script_trim": iso_report.needs_script_trim,
                "speech_active": ls_report.mouth_state.is_speech_active,
                "openness": ls_report.mouth_state.mouth_open_norm,
                "bypassed_zero_lsb": iso_report.bypassed && ls_report.bypassed_zero_lsb,
                "verified_license": ls_report.verified_license,
            }))
        })
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;

    use super::*;
    use crate::ffi_abi::capstudio_string_free;

    fn call_and_parse(
        f: unsafe extern "C" fn(*const c_char) -> *mut c_char,
        payload: &str,
    ) -> Value {
        let cstr = CString::new(payload).expect("valid cstr");
        // SAFETY: `cstr` is a valid NUL-terminated string; returned pointer is freed below.
        let out = unsafe { f(cstr.as_ptr()) };
        assert!(!out.is_null());
        // SAFETY: `out` was allocated by `into_c_string`.
        let text = unsafe { CStr::from_ptr(out) }.to_str().expect("utf8").to_owned();
        // SAFETY: `out` is freed exactly once.
        unsafe { capstudio_string_free(out) };
        serde_json::from_str(&text).expect("valid json")
    }

    #[test]
    fn ffi_nextgen_3d_and_lipsync_roundtrip_and_reject_blocked_licenses() {
        let gs = call_and_parse(
            capstudio_gaussian_splat_3d_json,
            r#"{"width":32,"height":32,"splat_count":3,"time_sec":0.25}"#,
        );
        assert_eq!(gs["ok"], true);
        assert_eq!(gs["data"]["wgsl_valid"], true);
        assert_eq!(gs["data"]["visible_splats"], 3);

        let gs_bad = call_and_parse(
            capstudio_gaussian_splat_3d_json,
            r#"{"model_id":"3dgs-inria","license":"Apache-2.0"}"#,
        );
        assert_eq!(gs_bad["ok"], false);

        let ls = call_and_parse(
            capstudio_musetalk_lipsync_json,
            r#"{"width":32,"height":32,"blend_strength":0.9,"audio_amplitude":0.5}"#,
        );
        assert_eq!(ls["ok"], true);
        assert_eq!(ls["data"]["speech_active"], true);

        let ls_bad = call_and_parse(
            capstudio_musetalk_lipsync_json,
            r#"{"model_id":"wav2lip","license":"Apache-2.0"}"#,
        );
        assert_eq!(ls_bad["ok"], false);

        let dub = call_and_parse(
            capstudio_dubbing_lipsync_localize_json,
            r#"{"width":32,"height":32,"source_duration_ms":220.0,"target_duration_ms":200.0,"shot_type":"close_up"}"#,
        );
        assert_eq!(dub["ok"], true);
        assert_eq!(dub["data"]["within_shot_tolerance"], true);
        assert_eq!(dub["data"]["speech_active"], true);

        let dub_bypass = call_and_parse(
            capstudio_dubbing_lipsync_localize_json,
            r#"{"width":32,"height":32,"bypass":true}"#,
        );
        assert_eq!(dub_bypass["ok"], true);
        assert_eq!(dub_bypass["data"]["bypassed_zero_lsb"], true);

        let dub_bad = call_and_parse(
            capstudio_dubbing_lipsync_localize_json,
            r#"{"shot_type":"invalid_shot"}"#,
        );
        assert_eq!(dub_bad["ok"], false);
    }
}
