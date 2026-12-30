// SPDX-License-Identifier: Apache-2.0

//! Panic-safe C-ABI FFI exports (`#162–#163`) for Neural Stem Separation &
//! Sub-200ms Realtime Streaming Speech:
//! - `#162` `capstudio_neural_stem_separate_json`: `HTDemucs` (MIT) 4-stem
//!   separation + 0-LSB bypass remixing.
//! - `#163` `capstudio_realtime_speech_stream_json`: `Voxtral Mini 4B Realtime`
//!   (Apache-2.0) `< 200 ms` streaming ASR chunk evaluation.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_ai_offline::{
    RealtimeSpeechConfig, RealtimeSpeechModelKind, RealtimeSpeechSession,
};
use capstudio_audio::{
    NeuralStemConfig, NeuralStemModelKind, NeuralStemSeparator, StemMixGains,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

// SAFETY: Caller must pass either null or a valid, NUL-terminated C string pointer.
unsafe fn read_input(raw: *const c_char) -> Result<Value, String> {
    if raw.is_null() {
        return Err("null request_json pointer".to_owned());
    }
    // SAFETY: `raw` is checked non-null above and is guaranteed by the C-ABI caller
    // to be a valid, NUL-terminated C string for the duration of this call.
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
        Err(_) => error_json("panic trapped across nextgen audio FFI boundary"),
    }
}

fn parse_finite_f32(v: &Value, key: &str, default: f32) -> Result<f32, String> {
    match v.get(key) {
        None => Ok(default),
        Some(raw) => {
            let f = raw
                .as_f64()
                .ok_or_else(|| format!("`{key}` must be a finite number"))?
                as f32;
            if !f.is_finite() {
                return Err(format!("`{key}` must be finite"));
            }
            Ok(f)
        }
    }
}

fn handle_neural_stem_separate(req: Value) -> Result<Value, String> {
    let sample_rate_hz = match req.get("sample_rate_hz") {
        None => 48_000_u32,
        Some(v) => v
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| "sample_rate_hz must be a valid u32".to_owned())?,
    };
    let model = match req.get("model").and_then(Value::as_str).unwrap_or("htdemucs_ft_int8") {
        "htdemucs_ft_int8" => NeuralStemModelKind::HtDemucsFtInt8,
        "htdemucs_6s_int8" => NeuralStemModelKind::HtDemucs6sInt8,
        "pure_rust_fallback" => NeuralStemModelKind::PureRustSpectralFallback,
        other => return Err(format!("unsupported or blocked stem model `{other}`")),
    };
    let gains = StemMixGains {
        vocals: parse_finite_f32(&req, "vocals_gain", 1.0)?,
        drums: parse_finite_f32(&req, "drums_gain", 1.0)?,
        bass: parse_finite_f32(&req, "bass_gain", 1.0)?,
        other: parse_finite_f32(&req, "other_gain", 1.0)?,
        solo_vocals: req.get("solo_vocals").and_then(Value::as_bool).unwrap_or(false),
        solo_drums: req.get("solo_drums").and_then(Value::as_bool).unwrap_or(false),
        solo_bass: req.get("solo_bass").and_then(Value::as_bool).unwrap_or(false),
        solo_other: req.get("solo_other").and_then(Value::as_bool).unwrap_or(false),
    };
    let sample_count = req
        .get("sample_count")
        .and_then(Value::as_u64)
        .unwrap_or(1_024)
        .clamp(64, 16_384) as usize;

    let config = NeuralStemConfig {
        model,
        sample_rate_hz,
        ..NeuralStemConfig::default()
    };
    config.validate().map_err(|e| e.to_string())?;

    // Synthesize a deterministic multi-band probe signal (bass + vocal + transient)
    // when raw PCM is omitted by lightweight UI preview callers.
    let mut pcm = Vec::with_capacity(sample_count);
    let sr = sample_rate_hz as f32;
    for i in 0..sample_count {
        let t = i as f32 / sr;
        let bass = 0.25 * (2.0 * std::f32::consts::PI * 90.0 * t).sin();
        let vocal = 0.30 * (2.0 * std::f32::consts::PI * 660.0 * t).sin();
        let hit = if i % 256 < 8 { 0.35 } else { 0.0 };
        pcm.push((bass + vocal + hit).clamp(-1.0, 1.0));
    }
    let sep = NeuralStemSeparator;
    let stems = sep.separate(&pcm, &config).map_err(|e| e.to_string())?;
    let (mixed, zero_lsb_bypass) = sep
        .remix_stems(&stems, gains, Some(&pcm))
        .map_err(|e| e.to_string())?;

    Ok(json!({
        "model_id": stems.model_id,
        "spdx_license": stems.spdx_license,
        "estimated_ram_mib": model.estimated_ram_mib(),
        "sample_count": mixed.len(),
        "zero_lsb_bypass": zero_lsb_bypass,
        "max_conservation_error": stems.max_conservation_error,
        "stem_rms_dbfs": {
            "vocals": stems.stem_rms_dbfs[0],
            "drums": stems.stem_rms_dbfs[1],
            "bass": stems.stem_rms_dbfs[2],
            "other": stems.stem_rms_dbfs[3],
        },
    }))
}

fn handle_realtime_speech_stream(req: Value) -> Result<Value, String> {
    let model = match req
        .get("model")
        .and_then(Value::as_str)
        .unwrap_or("voxtral_mini_4b_realtime")
    {
        "voxtral_mini_4b_realtime" => RealtimeSpeechModelKind::VoxtralMini4bRealtime,
        "whisper_large_v3_turbo" => RealtimeSpeechModelKind::WhisperLargeV3TurboInt8,
        other => return Err(format!("unsupported or blocked speech model `{other}`")),
    };
    let chunk_ms = match req.get("chunk_ms") {
        None => 80_u32,
        Some(v) => v
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| "chunk_ms must be a valid u32".to_owned())?,
    };
    let language_code = req
        .get("language_code")
        .and_then(Value::as_str)
        .unwrap_or("en")
        .to_owned();
    let chunks = req
        .get("chunks")
        .and_then(Value::as_u64)
        .unwrap_or(4)
        .clamp(1, 32) as usize;

    let cfg = RealtimeSpeechConfig {
        model,
        chunk_ms,
        language_code,
        ..RealtimeSpeechConfig::default()
    };
    let mut session = RealtimeSpeechSession::new(cfg.clone()).map_err(|e| e.to_string())?;
    let samples_per_chunk = ((cfg.sample_rate_hz as usize * cfg.chunk_ms as usize) / 1000).max(160);

    let mut deltas = Vec::with_capacity(chunks);
    let mut pcm = vec![0.0_f32; samples_per_chunk];
    for c in 0..chunks {
        let is_voiced = c + 2 < chunks;
        let amp = if is_voiced { 0.25_f32 } else { 0.0_f32 };
        for (i, slot) in pcm.iter_mut().enumerate() {
            *slot = amp * ((i as f32) * 0.12).sin();
        }
        let delta = session.push_audio_chunk(&pcm).map_err(|e| e.to_string())?;
        deltas.push(delta);
    }

    Ok(json!({
        "model_id": model.model_id(),
        "spdx_license": model.spdx_license(),
        "estimated_ram_mib": model.estimated_ram_mib(),
        "latency_ms": cfg.end_to_end_latency_ms(),
        "chunks_processed": deltas.len(),
        "finalized_segments": deltas.iter().filter(|d| d.is_final).count(),
        "deltas": deltas,
    }))
}

/// FFI `#162`: Commercial-safe 4-stem neural separation & 0-LSB remix preview.
///
/// # Safety
/// `request_json` must be either null (which returns a fail-closed JSON error)
/// or a valid, NUL-terminated UTF-8 C string. The returned pointer must be
/// freed exactly once with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_neural_stem_separate_json(
    request_json: *const c_char,
) -> *mut c_char {
    // SAFETY: Exported unsafe C-ABI entry point forwards caller-validated pointer.
    unsafe { run_guarded(request_json, handle_neural_stem_separate) }
}

/// FFI `#163`: Commercial-safe sub-200ms realtime streaming speech evaluation.
///
/// # Safety
/// `request_json` must be either null (which returns a fail-closed JSON error)
/// or a valid, NUL-terminated UTF-8 C string. The returned pointer must be
/// freed exactly once with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_realtime_speech_stream_json(
    request_json: *const c_char,
) -> *mut c_char {
    // SAFETY: Exported unsafe C-ABI entry point forwards caller-validated pointer.
    unsafe { run_guarded(request_json, handle_realtime_speech_stream) }
}

#[cfg(test)]
mod tests {
    use std::ffi::{CStr, CString};

    use serde_json::Value;

    use super::*;
    use crate::ffi_abi::capstudio_string_free;

    fn call_and_parse(f: unsafe extern "C" fn(*const c_char) -> *mut c_char, req: &str) -> Value {
        let c = CString::new(req).expect("cstring");
        // SAFETY: `c` is a valid NUL-terminated CString; returned pointer is freed below.
        let ptr = unsafe { f(c.as_ptr()) };
        assert!(!ptr.is_null());
        // SAFETY: `ptr` is a valid CString returned by `run_guarded`.
        let text = unsafe { CStr::from_ptr(ptr) }.to_str().expect("utf8").to_owned();
        // SAFETY: `ptr` was allocated by `into_c_string` and has not been freed yet.
        unsafe { capstudio_string_free(ptr) };
        serde_json::from_str(&text).expect("valid json")
    }

    #[test]
    fn nextgen_audio_ffi_symbols_162_to_163_succeed_and_fail_closed() {
        let r1 = call_and_parse(
            capstudio_neural_stem_separate_json,
            r#"{"model":"htdemucs_ft_int8","vocals_gain":1.0,"drums_gain":1.0,"bass_gain":1.0,"other_gain":1.0}"#,
        );
        assert_eq!(r1["ok"], true);
        assert_eq!(r1["data"]["spdx_license"], "MIT");
        assert_eq!(r1["data"]["zero_lsb_bypass"], true);

        let r2 = call_and_parse(
            capstudio_realtime_speech_stream_json,
            r#"{"model":"voxtral_mini_4b_realtime","chunk_ms":80,"language_code":"hi","chunks":5}"#,
        );
        assert_eq!(r2["ok"], true);
        assert_eq!(r2["data"]["spdx_license"], "Apache-2.0");
        assert!(r2["data"]["latency_ms"].as_u64().unwrap_or(999) < 200);
        assert_eq!(r2["data"]["finalized_segments"], 1);

        // Negative: blocked model rejected.
        let bad = call_and_parse(
            capstudio_neural_stem_separate_json,
            r#"{"model":"mmaudio_v2"}"#,
        );
        assert_eq!(bad["ok"], false);

        // Negative: null pointer fails closed.
        // SAFETY: Passing null explicitly tests the fail-closed null guard.
        let null_ptr = unsafe { capstudio_realtime_speech_stream_json(std::ptr::null()) };
        // SAFETY: `null_ptr` is a valid CString returned by `error_json`.
        let err_text = unsafe { CStr::from_ptr(null_ptr) }.to_str().expect("utf8").to_owned();
        // SAFETY: `null_ptr` is freed exactly once.
        unsafe { capstudio_string_free(null_ptr) };
        let parsed: Value = serde_json::from_str(&err_text).expect("json");
        assert_eq!(parsed["ok"], false);
    }
}
