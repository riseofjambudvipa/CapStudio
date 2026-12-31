// SPDX-License-Identifier: Apache-2.0
//! Milestone 30.5 — Panic-safe C-ABI FFI exports (`#115–#119`) for Pro Transitions,
//! Speed Ramp, V-Roll 9:16 Safe Zone, Voice FX, and 3-Layer S-Roll Auto-Foley.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_api::RationalTime;
use capstudio_audio::{
    SROLL_PHONE_LPF_HZ, SRollFoleyConfig, SRollFoleyEvent, SRollFoleyEventKind, VoiceFxConfig,
    VoiceFxPreset, apply_voice_fx_mono, render_sroll_foley_mono,
};
use capstudio_shaders::{
    ProTransitionKind, ProTransitionUniforms, eval_pro_transition_rgba8,
    validate_pro_transitions_wgsl,
};
use capstudio_templates::{
    NormalizedRect, VROLL_REF_HEIGHT, VROLL_REF_WIDTH, clamp_rect_to_vroll_safe_zone,
    is_within_vroll_safe_zone, overlay_overlap_px,
};
use capstudio_timeline::{ShutterBlurConfig, SpeedRampEngine, SpeedRampPreset};
use serde_json::{Value, json};

const MAX_FFI_PAYLOAD_BYTES: usize = 4 * 1024 * 1024;

fn into_c_string(payload: &str) -> *mut c_char {
    match CString::new(payload) {
        Ok(cs) => cs.into_raw(),
        Err(_) => match CString::new(r#"{"ok":false,"error":"nul byte in response"}"#) {
            Ok(fallback) => fallback.into_raw(),
            Err(_) => std::ptr::null_mut(),
        },
    }
}

fn error_json(message: &str) -> *mut c_char {
    into_c_string(&json!({ "ok": false, "error": message }).to_string())
}

fn read_input(raw: *const c_char) -> Result<Value, String> {
    if raw.is_null() {
        return Err("null request_json pointer".to_string());
    }
    // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
    let cstr = unsafe { CStr::from_ptr(raw) };
    let bytes = cstr.to_bytes();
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

/// `#115` Evaluates an M30.1 pro linear-light GPU transition preset at progress `t`.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_pro_transition_eval(
    request_json: *const c_char,
) -> *mut c_char {
    run_guarded(request_json, |req| {
        let preset_name = req.get("preset").and_then(Value::as_str).unwrap_or("zoom_through");
        let kind = ProTransitionKind::from_name(preset_name)
            .ok_or_else(|| format!("unknown pro transition preset: {preset_name}"))?;
        let t = req.get("t").and_then(Value::as_f64).unwrap_or(0.5) as f32;
        if !t.is_finite() || !(0.0..=1.0).contains(&t) {
            return Err("t must be finite in 0.0..=1.0".to_string());
        }
        let width = req.get("width").and_then(Value::as_u64).unwrap_or(16).clamp(2, 128) as u32;
        let height = req.get("height").and_then(Value::as_u64).unwrap_or(16).clamp(2, 128) as u32;

        validate_pro_transitions_wgsl().map_err(|e| e.to_string())?;
        let px = (width as usize) * (height as usize);
        let frame_a: Vec<u8> = (0..px).flat_map(|_| [220u8, 45, 35, 255]).collect();
        let frame_b: Vec<u8> = (0..px).flat_map(|_| [35u8, 90, 230, 255]).collect();

        let u0 = ProTransitionUniforms { progress: 0.0, kind: kind.as_u32(), ..Default::default() };
        let u1 = ProTransitionUniforms { progress: 1.0, kind: kind.as_u32(), ..Default::default() };
        let ut = ProTransitionUniforms {
            progress: t,
            aspect: width as f32 / height as f32,
            kind: kind.as_u32(),
            ..Default::default()
        };
        let out0 = eval_pro_transition_rgba8(kind, &frame_a, &frame_b, width, height, &u0)
            .map_err(|e| e.to_string())?;
        let out1 = eval_pro_transition_rgba8(kind, &frame_a, &frame_b, width, height, &u1)
            .map_err(|e| e.to_string())?;
        let out_t = eval_pro_transition_rgba8(kind, &frame_a, &frame_b, width, height, &ut)
            .map_err(|e| e.to_string())?;
        let identity_verified = out0 == frame_a && out1 == frame_b;

        Ok(json!({
            "preset": kind.as_str(),
            "t": t,
            "width": width,
            "height": height,
            "uniform_bytes": std::mem::size_of::<ProTransitionUniforms>(),
            "endpoint_checksum": fnv1a_hash(&out_t),
            "identity_verified": identity_verified,
            "wgsl_validated": true
        }))
    })
}

/// `#116` Evaluates an M30.2 cubic Hermite speed-ramp preset and shutter-blur coupling.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_speed_ramp_eval(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let preset_name = req.get("preset").and_then(Value::as_str).unwrap_or("hero_time");
        let preset = SpeedRampPreset::from_name(preset_name)
            .ok_or_else(|| format!("unknown speed ramp preset: {preset_name}"))?;
        let duration_ms = req.get("duration_ms").and_then(Value::as_u64).unwrap_or(4000);
        if duration_ms == 0 || duration_ms > 3_600_000 {
            return Err("duration_ms must be in 1..=3600000".to_string());
        }
        let fps = req.get("fps").and_then(Value::as_f64).unwrap_or(30.0);
        if !fps.is_finite() || !(1.0..=240.0).contains(&fps) {
            return Err("fps must be finite in 1.0..=240.0".to_string());
        }
        let samples = req.get("samples").and_then(Value::as_u64).unwrap_or(17).clamp(2, 256) as usize;
        let shutter_deg = req.get("shutter_angle_deg").and_then(Value::as_f64).unwrap_or(180.0);
        let dur = RationalTime::new(duration_ms as i64, 1000).map_err(|e| e.to_string())?;
        let shutter = ShutterBlurConfig { shutter_angle_deg: shutter_deg, fps, ..Default::default() };
        let engine = SpeedRampEngine::from_preset(preset, dur, shutter).map_err(|e| e.to_string())?;
        let curve = engine.sample_curve(samples).map_err(|e| e.to_string())?;
        let peak_speed = curve.iter().fold(0.0_f64, |acc, s| acc.max(s.instantaneous_speed));
        let max_blur_px = curve.iter().fold(0.0_f32, |acc, s| acc.max(s.blur_radius_px));
        let duration_preserved = if preset == SpeedRampPreset::Boomerang {
            curve.last().is_some_and(|s| s.source_time.num() == 0)
        } else {
            curve.last().is_some_and(|s| s.source_time.num() == dur.num())
        };

        Ok(json!({
            "preset": preset.as_str(),
            "duration_ms": duration_ms,
            "sample_count": curve.len(),
            "peak_speed": peak_speed,
            "shutter_blur_angle_deg": shutter_deg,
            "max_blur_radius_px": max_blur_px,
            "duration_preserved": duration_preserved
        }))
    })
}

/// `#117` Validates and clamps a 9:16 V-Roll overlay rectangle to the M30.3 cross-platform safe zone.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_vroll_safe_zone_layout(
    request_json: *const c_char,
) -> *mut c_char {
    run_guarded(request_json, |req| {
        let x = req.get("x").and_then(Value::as_f64).unwrap_or(0.08) as f32;
        let y = req.get("y").and_then(Value::as_f64).unwrap_or(0.72) as f32;
        let width = req.get("width").and_then(Value::as_f64).unwrap_or(0.84) as f32;
        let height = req.get("height").and_then(Value::as_f64).unwrap_or(0.16) as f32;
        let platform = req.get("platform").and_then(Value::as_str).unwrap_or("reels_shorts_tiktok");
        if !x.is_finite() || !y.is_finite() || !width.is_finite() || !height.is_finite() {
            return Err("rect coordinates must be finite".to_string());
        }
        let raw = NormalizedRect { x, y, w: width, h: height };
        let was_safe = is_within_vroll_safe_zone(raw);
        let clamped = clamp_rect_to_vroll_safe_zone(raw);
        let overlap_after = overlay_overlap_px(clamped, VROLL_REF_WIDTH, VROLL_REF_HEIGHT);

        Ok(json!({
            "platform": platform,
            "was_clamped": !was_safe,
            "clamped_rect": { "x": clamped.x, "y": clamped.y, "width": clamped.w, "height": clamped.h },
            "overlap_px_after": [overlap_after.0, overlap_after.1, overlap_after.2, overlap_after.3],
            "safe_zone_verified": is_within_vroll_safe_zone(clamped)
        }))
    })
}

/// `#118` Applies one of the 6 M30.4 pure-Rust Voice FX presets to a PCM or synthetic probe buffer.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_voice_fx_apply(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let preset_name = req.get("preset").and_then(Value::as_str).unwrap_or("podcast_warm");
        let preset = VoiceFxPreset::from_name(preset_name)
            .ok_or_else(|| format!("unknown voice_fx preset: {preset_name}"))?;
        let sr = req.get("sample_rate_hz").and_then(Value::as_u64).unwrap_or(48_000) as u32;
        let mix = req.get("mix").and_then(Value::as_f64).unwrap_or(1.0) as f32;
        let drive = req.get("drive").and_then(Value::as_f64).unwrap_or(0.4) as f32;
        let samples: Vec<f32> = if let Some(arr) = req.get("samples").and_then(Value::as_array) {
            let mut out = Vec::with_capacity(arr.len());
            for v in arr {
                let Some(f) = v.as_f64() else {
                    return Err("samples must contain numbers".to_string());
                };
                out.push(f as f32);
            }
            out
        } else {
            (0..2400)
                .map(|i| {
                    let t = i as f64 / f64::from(sr.max(8_000));
                    (0.35 * (2.0 * std::f64::consts::PI * 220.0 * t).sin()
                        + 0.15 * (2.0 * std::f64::consts::PI * 1100.0 * t).sin()) as f32
                })
                .collect()
        };
        let cfg = VoiceFxConfig { preset, sample_rate_hz: sr, mix, drive, ceiling_dbfs: -1.0 };
        let rep = apply_voice_fx_mono(&samples, cfg).map_err(|e| e.to_string())?;

        Ok(json!({
            "preset": rep.preset.as_str(),
            "sample_count": rep.processed_samples.len(),
            "rms_db": rep.rms_out_dbfs,
            "peak_db": rep.peak_out_dbfs,
            "rms_in_db": rep.rms_in_dbfs
        }))
    })
}

/// `#119` Renders the M30.4 3-layer procedural S-Roll auto-foley bed with 12 kHz phone LPF.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_sroll_foley_render(
    request_json: *const c_char,
) -> *mut c_char {
    run_guarded(request_json, |req| {
        let duration_ms = req.get("duration_ms").and_then(Value::as_u64).unwrap_or(1000);
        if !(100..=600_000).contains(&duration_ms) {
            return Err(format!("duration_ms ({duration_ms}) must be within 100..=600000"));
        }
        let sr_raw = req.get("sample_rate_hz").and_then(Value::as_u64).unwrap_or(48_000);
        let sr = u32::try_from(sr_raw)
            .map_err(|_| format!("sample_rate_hz ({sr_raw}) exceeds u32 range"))?;
        let lpf = req
            .get("lpf_cutoff_hz")
            .and_then(Value::as_f64)
            .unwrap_or(f64::from(SROLL_PHONE_LPF_HZ)) as f32;
        let cfg = SRollFoleyConfig {
            sample_rate_hz: sr,
            duration_ms,
            phone_lpf_hz: lpf,
            ..Default::default()
        };
        let t_mid = (duration_ms / 3).min(duration_ms);
        let t_late = (duration_ms.saturating_mul(2) / 3).min(duration_ms);
        let events = [
            SRollFoleyEvent { timestamp_ms: 0, kind: SRollFoleyEventKind::Click, duration_ms: 8, gain_offset_db: 0.0 },
            SRollFoleyEvent { timestamp_ms: t_mid, kind: SRollFoleyEventKind::Whoosh, duration_ms: 200, gain_offset_db: 0.0 },
            SRollFoleyEvent { timestamp_ms: t_late, kind: SRollFoleyEventKind::Impact, duration_ms: 180, gain_offset_db: 0.0 },
        ];
        let rep = render_sroll_foley_mono(&events, &cfg).map_err(|e| e.to_string())?;

        Ok(json!({
            "layers": 3,
            "lpf_cutoff_hz": lpf,
            "bed_rms_db": rep.bed_stats.rms_dbfs,
            "tactile_peak_db": rep.tactile_stats.peak_dbfs,
            "transition_peak_db": rep.transition_stats.peak_dbfs,
            "rms_db": rep.bed_stats.rms_dbfs,
            "peak_db": rep.mix_peak_dbfs,
            "sample_count": rep.samples.len()
        }))
    })
}
