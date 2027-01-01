// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI `#172` (`capstudio_neural_stem_six_json`):
//! 6-stem Neural Audio Separation (`HTDemucs-6s` MIT: `vocals`/`drums`/`bass`/
//! `guitar`/`piano`/`other`) with dialogue-priority instrumental ducking,
//! `<= 128 MiB` mobile RAM verification, and exact `0-LSB` bypass.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_audio::neural_stem_six::{
    DEFAULT_SIX_STEM_LICENSE, DEFAULT_SIX_STEM_MODEL_ID, DEFAULT_SIX_STEM_RAM_MIB,
    NeuralSixStemSeparator, SixStemConfig, SixStemKind, SixStemMixGains,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};

const MAX_FFI_JSON_BYTES: usize = 4 * 1024 * 1024;
const DEFAULT_ORACLE_SAMPLES: usize = 2048;
const MAX_ORACLE_SAMPLES: usize = 16_384;

fn f32_field(input: &Value, key: &str, default: f32) -> Result<f32, String> {
    let val = match input.get(key) {
        None | Some(Value::Null) => default,
        Some(v) => {
            let raw = v
                .as_f64()
                .ok_or_else(|| format!("{key} must be a finite number"))?;
            raw as f32
        }
    };
    if !val.is_finite() {
        return Err(format!("{key} must be finite"));
    }
    Ok(val)
}

fn u32_field(input: &Value, key: &str, default: u32) -> Result<u32, String> {
    match input.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let raw = v
                .as_u64()
                .ok_or_else(|| format!("{key} must be a non-negative integer"))?;
            u32::try_from(raw).map_err(|_| format!("{key} exceeds u32::MAX"))
        }
    }
}

fn eval_neural_stem_six_inner(raw: &str) -> Result<Value, String> {
    let input: Value =
        serde_json::from_str(raw).map_err(|e| format!("invalid six-stem json: {e}"))?;
    if !input.is_object() {
        return Err("request_json must be a JSON object".to_owned());
    }

    let model_id = input
        .get("model_id")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_SIX_STEM_MODEL_ID)
        .to_owned();
    let spdx_license = input
        .get("license")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_SIX_STEM_LICENSE)
        .to_owned();
    let sample_rate_hz = u32_field(&input, "sample_rate_hz", 48_000)?;
    if !(8_000..=384_000).contains(&sample_rate_hz) {
        return Err("sample_rate_hz must be in 8000..=384000".to_owned());
    }
    let estimated_ram_mib = u32_field(&input, "estimated_ram_mib", DEFAULT_SIX_STEM_RAM_MIB)?;
    let sample_count = (u32_field(&input, "sample_count", DEFAULT_ORACLE_SAMPLES as u32)? as usize)
        .clamp(256, MAX_ORACLE_SAMPLES);

    let solo_stem = match input.get("solo_stem") {
        None | Some(Value::Null) => None,
        Some(v) => {
            let raw_stem = v
                .as_str()
                .ok_or_else(|| "solo_stem must be a string".to_owned())?;
            if raw_stem.trim().is_empty() || raw_stem.eq_ignore_ascii_case("none") {
                None
            } else {
                Some(
                    SixStemKind::parse_name(raw_stem)
                        .ok_or_else(|| format!("unknown solo_stem: {raw_stem}"))?,
                )
            }
        }
    };

    let gains = SixStemMixGains {
        vocals: f32_field(&input, "vocals_gain", 1.0)?,
        drums: f32_field(&input, "drums_gain", 1.0)?,
        bass: f32_field(&input, "bass_gain", 1.0)?,
        guitar: f32_field(&input, "guitar_gain", 1.0)?,
        piano: f32_field(&input, "piano_gain", 1.0)?,
        other: f32_field(&input, "other_gain", 1.0)?,
        solo_stem,
        vocal_duck_db: f32_field(&input, "vocal_duck_db", 0.0)?,
    };
    let bypass = input.get("bypass").and_then(Value::as_bool).unwrap_or(false);

    let cfg = SixStemConfig {
        model_id,
        spdx_license,
        sample_rate_hz,
        estimated_ram_mib,
        gains,
        bypass,
    };

    let sr = sample_rate_hz as f32;
    let pcm: Vec<f32> = (0..sample_count)
        .map(|i| {
            let t = i as f32 / sr;
            let bass = 0.22 * (2.0 * std::f32::consts::PI * 95.0 * t).sin();
            let vocal = 0.34 * (2.0 * std::f32::consts::PI * 880.0 * t).sin();
            let guitar = 0.18 * (2.0 * std::f32::consts::PI * 2200.0 * t).sin();
            let drum = if i % 480 < 10 { 0.26 } else { 0.0 };
            (bass + vocal + guitar + drum).clamp(-0.95, 0.95)
        })
        .collect();

    let report = NeuralSixStemSeparator::separate_and_remix(&pcm, &cfg)
        .map_err(|e| e.to_string())?;

    Ok(json!({
        "model_id": report.model_id,
        "spdx_license": report.spdx_license,
        "sample_rate_hz": sample_rate_hz,
        "sample_count": sample_count,
        "stem_count": 6,
        "estimated_ram_mib": report.estimated_ram_mib,
        "conservation_max_err": report.conservation_max_err,
        "is_zero_lsb_bypass": report.is_zero_lsb_bypass,
        "vocal_duck_active": report.vocal_duck_active,
        "max_duck_reduction_db": report.max_duck_reduction_db,
        "solo_stem": solo_stem.map(SixStemKind::as_str),
        "stem_rms_dbfs": {
            "vocals": report.stem_rms_dbfs.vocals,
            "drums": report.stem_rms_dbfs.drums,
            "bass": report.stem_rms_dbfs.bass,
            "guitar": report.stem_rms_dbfs.guitar,
            "piano": report.stem_rms_dbfs.piano,
            "other": report.stem_rms_dbfs.other
        }
    }))
}

/// Panic-safe C-ABI `#172` evaluating 6-stem neural separation (`HTDemucs-6s` MIT)
/// and dialogue-priority instrumental ducking.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string (or null).
/// The returned pointer must be freed via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_neural_stem_six_json(
    request_json: *const c_char,
) -> *mut c_char {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        if request_json.is_null() {
            return error_json("request_json pointer is null");
        }
        // SAFETY: caller guarantees NUL-terminated C string.
        let cstr = unsafe { CStr::from_ptr(request_json) };
        let bytes = cstr.to_bytes();
        if bytes.len() > MAX_FFI_JSON_BYTES {
            return error_json("request_json exceeds 4 MiB payload limit");
        }
        let raw = match std::str::from_utf8(bytes) {
            Ok(s) => s,
            Err(_) => return error_json("request_json must be valid UTF-8"),
        };
        match eval_neural_stem_six_inner(raw) {
            Ok(data) => into_c_string(&json!({ "ok": true, "data": data }).to_string()),
            Err(msg) => error_json(&msg),
        }
    }));

    match outcome {
        Ok(ptr) => ptr,
        Err(_) => error_json("panic caught in capstudio_neural_stem_six_json"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffi_abi::capstudio_string_free;
    use std::ffi::CString;

    fn call_ffi(payload: &str) -> Value {
        let c_req = CString::new(payload).expect("valid cstr");
        // SAFETY: valid CString pointer; freed via capstudio_string_free.
        let ptr = unsafe { capstudio_neural_stem_six_json(c_req.as_ptr()) };
        assert!(!ptr.is_null());
        let out_str = unsafe { CStr::from_ptr(ptr) }
            .to_str()
            .expect("utf8")
            .to_owned();
        unsafe { capstudio_string_free(ptr) };
        serde_json::from_str(&out_str).expect("valid json")
    }

    #[test]
    fn ffi_six_stem_duck_and_firewall_behave_cleanly() {
        let ok = call_ffi(r#"{"guitar_gain":0.6,"vocal_duck_db":10.0}"#);
        assert_eq!(ok["ok"], true);
        assert_eq!(ok["data"]["stem_count"], 6);
        assert_eq!(ok["data"]["vocal_duck_active"], true);
        assert_eq!(ok["data"]["is_zero_lsb_bypass"], false);

        let blocked = call_ffi(r#"{"model_id":"mmaudio-v2","license":"MIT"}"#);
        assert_eq!(blocked["ok"], false);
    }
}
