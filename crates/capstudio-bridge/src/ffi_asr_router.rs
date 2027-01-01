// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI export for Milestone 16.1b (`capstudio_asr_route_json`).
//!
//! Bridges `capstudio_ai_offline::asr_router` (`AsrEngineRouter`, Zero-GPL license
//! firewall, sequential RAM budget enforcement, and Hindi/Hinglish code-switching
//! normalization) to Flutter's `TranscriptionPanel`.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_ai_offline::{
    AsrEngineKind, AsrEngineRouter, MOBILE_ASR_RAM_CAP_MIB, RawAsrToken, ScriptOutputMode,
    normalize_code_switched_tokens, validate_asr_license_and_model_id,
};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};

const MAX_ASR_TOKENS: usize = 512;
const DEFAULT_ROUTER_CAP_MIB: u32 = 1_024;

#[derive(Debug, Deserialize)]
struct CustomAsrModelCheck {
    model_id: String,
    license_spdx: String,
}

#[derive(Debug, Deserialize)]
struct AsrRouteRequest {
    #[serde(default = "default_language_tag")]
    language_tag: String,
    #[serde(default = "default_ram_budget_mib")]
    ram_budget_mib: u32,
    #[serde(default = "default_streaming_required")]
    streaming_required: bool,
    #[serde(default = "default_script_mode")]
    script_mode: String,
    #[serde(default)]
    preferred_engine: Option<String>,
    #[serde(default)]
    tokens: Vec<RawAsrToken>,
    #[serde(default)]
    validate_model: Option<CustomAsrModelCheck>,
}

fn default_language_tag() -> String {
    "hinglish".to_string()
}

const fn default_ram_budget_mib() -> u32 {
    512
}

const fn default_streaming_required() -> bool {
    true
}

fn default_script_mode() -> String {
    "auto_code_switch".to_string()
}

fn parse_script_mode(raw: &str) -> Result<ScriptOutputMode, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "devanagari" => Ok(ScriptOutputMode::Devanagari),
        "roman_hinglish" | "romanhinglish" | "hinglish" => Ok(ScriptOutputMode::RomanHinglish),
        "auto_code_switch" | "autocodeswitch" | "auto" => Ok(ScriptOutputMode::AutoCodeSwitch),
        "latin" => Ok(ScriptOutputMode::Latin),
        other => Err(format!("unsupported script_mode: {other}")),
    }
}

fn parse_preferred_engine(raw: &str) -> Result<Option<AsrEngineKind>, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "auto" => Ok(None),
        "moonshine_v2_streaming" | "moonshine" | "moonshine-v2" => {
            Ok(Some(AsrEngineKind::MoonshineV2Streaming))
        }
        "whisper_large_v3_turbo_int4" | "whisper" | "large-v3-turbo" => {
            Ok(Some(AsrEngineKind::WhisperLargeV3TurboInt4))
        }
        "indic_conformer600_m_multi" | "indic_conformer_600m_multi" | "indic_conformer" | "indic-conformer" => {
            Ok(Some(AsrEngineKind::IndicConformer600MMulti))
        }
        "sra_vaani1" | "sravaani_1" | "sravaani" | "sravaani-1.0" => Ok(Some(AsrEngineKind::SraVaani1)),
        "parakeet_tdt_v3" | "parakeet" | "parakeet-tdt-v3" => {
            Ok(Some(AsrEngineKind::ParakeetTdtV3))
        }
        other => Err(format!("unsupported preferred_engine: {other}")),
    }
}

fn engine_catalog_meta(engine: AsrEngineKind) -> (&'static str, &'static str, u32, bool, bool) {
    match engine {
        AsrEngineKind::MoonshineV2Streaming => {
            ("moonshine-v2-streaming-int8", "MIT", 64, true, false)
        }
        AsrEngineKind::IndicConformer600MMulti => {
            ("indic-conformer-600m-multi-int8", "MIT", 320, false, true)
        }
        AsrEngineKind::SraVaani1 => ("sravaani-1.0-tdt-int8", "MIT", 380, true, true),
        AsrEngineKind::ParakeetTdtV3 => ("parakeet-tdt-0.6b-v3-int8", "CC-BY-4.0", 320, false, false),
        AsrEngineKind::WhisperLargeV3TurboInt4 => {
            ("whisper-large-v3-turbo-int4", "MIT", 450, false, true)
        }
    }
}

fn parse_c_json<T: for<'de> Deserialize<'de>>(
    ptr: *const c_char,
    label: &str,
) -> Result<T, String> {
    if ptr.is_null() {
        return Err(format!("{label} pointer must not be null"));
    }
    // SAFETY: Caller passed a non-null NUL-terminated C string for this call.
    let bytes = unsafe { CStr::from_ptr(ptr) }.to_bytes();
    if bytes.len() > crate::ffi_abi::MAX_FFI_PAYLOAD_BYTES {
        return Err(format!("{label} exceeds FFI payload size limit"));
    }
    let raw = std::str::from_utf8(bytes)
        .map_err(|_| format!("{label} must be valid UTF-8"))?;
    if raw.trim().is_empty() {
        return Err(format!("{label} must not be empty"));
    }
    serde_json::from_str::<T>(raw).map_err(|e| format!("invalid {label} JSON: {e}"))
}

fn handle_asr_route(req: AsrRouteRequest) -> Result<serde_json::Value, String> {
    if let Some(check) = &req.validate_model {
        validate_asr_license_and_model_id(&check.model_id, &check.license_spdx)
            .map_err(|e| e.to_string())?;
    }
    if req.ram_budget_mib == 0 {
        return Err("ram_budget_mib must be greater than zero".to_string());
    }
    if req.tokens.len() > MAX_ASR_TOKENS {
        return Err(format!(
            "tokens length {} exceeds ceiling {MAX_ASR_TOKENS}",
            req.tokens.len()
        ));
    }

    let script_mode = parse_script_mode(&req.script_mode)?;
    let preferred = match req.preferred_engine.as_deref() {
        Some(raw) => parse_preferred_engine(raw)?,
        None => None,
    };

    let router_cap = req.ram_budget_mib.max(DEFAULT_ROUTER_CAP_MIB);
    let router = AsrEngineRouter::with_default_models(router_cap).map_err(|e| e.to_string())?;

    let (engine, model_id, estimated_ram_mib, license_spdx, supports_streaming, supports_devanagari, reason) =
        if let Some(pref_engine) = preferred {
            let (id, lic, ram, stream, deva) = engine_catalog_meta(pref_engine);
            if ram > req.ram_budget_mib {
                return Err(format!(
                    "preferred engine `{id}` requires {ram} MiB which exceeds ram_budget_mib {}",
                    req.ram_budget_mib
                ));
            }
            (
                pref_engine,
                id.to_string(),
                ram,
                lic,
                stream,
                deva,
                format!(
                    "explicitly selected `{id}` for `{}` (budget={} MiB, streaming={})",
                    req.language_tag.trim(),
                    req.ram_budget_mib,
                    req.streaming_required
                ),
            )
        } else {
            let decision = router
                .select_engine(
                    &req.language_tag,
                    req.ram_budget_mib,
                    req.streaming_required,
                    script_mode,
                )
                .map_err(|e| e.to_string())?;
            let (_, lic, _, stream, deva) = engine_catalog_meta(decision.engine);
            (
                decision.engine,
                decision.model_id,
                decision.estimated_ram_mib,
                lic,
                stream,
                deva,
                decision.reason,
            )
        };

    let normalized_tokens = if req.tokens.is_empty() {
        Vec::new()
    } else {
        normalize_code_switched_tokens(&req.tokens, script_mode).map_err(|e| e.to_string())?
    };

    let available_engines = [
        AsrEngineKind::MoonshineV2Streaming,
        AsrEngineKind::IndicConformer600MMulti,
        AsrEngineKind::SraVaani1,
        AsrEngineKind::ParakeetTdtV3,
        AsrEngineKind::WhisperLargeV3TurboInt4,
    ]
    .into_iter()
    .map(|kind| {
        let (id, lic, ram, stream, deva) = engine_catalog_meta(kind);
        json!({
            "engine": kind,
            "model_id": id,
            "license_spdx": lic,
            "estimated_ram_mib": ram,
            "supports_streaming": stream,
            "supports_devanagari": deva,
            "fits_budget": ram <= req.ram_budget_mib,
        })
    })
    .collect::<Vec<_>>();

    Ok(json!({
        "ok": true,
        "engine": engine,
        "model_id": model_id,
        "estimated_ram_mib": estimated_ram_mib,
        "license_spdx": license_spdx,
        "script_mode": script_mode,
        "streaming_required": req.streaming_required,
        "supports_streaming": supports_streaming,
        "supports_devanagari": supports_devanagari,
        "mobile_ram_cap_mib": MOBILE_ASR_RAM_CAP_MIB,
        "reason": reason,
        "normalized_tokens": normalized_tokens,
        "normalized_token_count": normalized_tokens.len(),
        "available_models": available_engines,
    }))
}

/// Routes a streaming/offline Indic & multilingual ASR request through `AsrEngineRouter`
/// under the Zero-GPL license firewall and optionally normalizes code-switched tokens.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_asr_route_json(request_json: *const c_char) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let req = parse_c_json::<AsrRouteRequest>(request_json, "capstudio_asr_route_json")?;
        handle_asr_route(req)
    }));
    match result {
        Ok(Ok(val)) => into_c_string(&val.to_string()),
        Ok(Err(msg)) => error_json(&msg),
        Err(_) => error_json("panic inside capstudio_asr_route_json"),
    }
}
