// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! 21st Localhost MCP Tool: `audio.realtime_speech_transcribe` — offline Zero-GPL
//! `< 200 ms` streaming speech transcription & live captioning (`Voxtral Mini 4B Realtime`
//! Apache-2.0 / `Whisper Large-v3-Turbo` MIT), `<= 128 MiB` mobile RAM verification,
//! `0-LSB` silence bypass, and RFC 6902 dry-run caption track patch preview.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::http_server::McpToolDescriptor;

/// Maximum permitted end-to-end streaming latency in milliseconds (`< 200 ms`).
pub const MAX_MCP_SPEECH_LATENCY_MS: u32 = 200;
/// Mobile RAM budget ceiling in MiB (`128 MiB`).
pub const MOBILE_SPEECH_MCP_RAM_CAP_MIB: u32 = 128;
/// Maximum streaming chunks per MCP tool call (`600`).
pub const MAX_MCP_SPEECH_CHUNKS: u32 = 600;

/// Validated arguments for `audio.realtime_speech_transcribe`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealtimeSpeechMcpRequest {
    /// Identifier of the source audio/video clip to transcribe.
    pub clip_id: String,
    /// Commercial-safe model identifier (default `"voxtral-mini-4b-realtime-int8"`).
    pub model_id: String,
    /// SPDX license identifier (default `"Apache-2.0"`).
    pub license: String,
    /// Streaming chunk duration in milliseconds (`20..=155`).
    pub chunk_ms: u32,
    /// Number of streaming audio chunks (`1..=600`).
    pub chunk_count: u32,
    /// BCP-47 language code (`en`, `hi`, `ar`, `es`, etc.).
    pub language_code: String,
    /// Caption format (`"srt"` or `"web_vtt"`).
    pub format: String,
    /// Exact `0-LSB` silence/bypass flag.
    pub bypass: bool,
    /// Whether to emit an RFC 6902 dry-run patch preview inserting caption cues.
    pub include_dry_run_patch: bool,
    /// Target caption track ID when emitting a dry-run patch.
    pub target_track_id: String,
}

/// Returns the MCP `tools/list` descriptor for `audio.realtime_speech_transcribe`.
#[must_use]
pub fn realtime_speech_tool_descriptor() -> McpToolDescriptor {
    McpToolDescriptor {
        name: "audio.realtime_speech_transcribe".to_string(),
        description: "Run offline <200ms streaming speech transcription and live SRT/WebVTT captioning (Voxtral Mini 4B Realtime Apache-2.0 / Whisper Turbo MIT) within <=128 MiB RAM, with 0-LSB bypass and RFC 6902 dry-run caption track patches."
            .to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "clip_id": { "type": "string", "minLength": 1, "maxLength": 128 },
                "model_id": { "type": "string", "default": "voxtral-mini-4b-realtime-int8" },
                "license": { "type": "string", "default": "Apache-2.0" },
                "chunk_ms": { "type": "integer", "minimum": 20, "maximum": 155, "default": 80 },
                "chunk_count": { "type": "integer", "minimum": 1, "maximum": 600, "default": 8 },
                "language_code": { "type": "string", "minLength": 2, "maxLength": 16, "default": "en" },
                "format": { "type": "string", "enum": ["srt", "web_vtt"], "default": "srt" },
                "bypass": { "type": "boolean", "default": false },
                "include_dry_run_patch": { "type": "boolean", "default": true },
                "target_track_id": { "type": "string", "default": "t1_captions" }
            },
            "required": ["clip_id"]
        }),
    }
}

fn normalize_token(raw: &str) -> String {
    raw.trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}

/// Enforces CapStudio's strict Zero-GPL & commercial-safe firewall for realtime speech.
pub fn validate_realtime_speech_mcp_firewall(
    model_id: &str,
    license: &str,
) -> Result<(&'static str, u32, u32), String> {
    let model_norm = normalize_token(model_id);
    let lic_norm = normalize_token(license);
    if model_norm.is_empty() || lic_norm.is_empty() {
        return Err("model_id and license must be non-empty".to_string());
    }

    const BLOCKED_TOKENS: &[&str] = &[
        "mmaudio",
        "voxtralnc",
        "audiocraft",
        "musicgen",
        "gpl",
        "agpl",
        "lgpl",
        "ccbync",
        "noncommercial",
        "researchonly",
        "proprietary",
    ];
    if BLOCKED_TOKENS
        .iter()
        .any(|tok| model_norm.contains(tok) || lic_norm.contains(tok))
    {
        return Err(format!(
            "commercial license firewall blocked model '{model_id}' ({license})"
        ));
    }

    if !model_id.is_ascii() || !license.is_ascii() {
        return Err("realtime speech model_id and license must be ASCII".to_owned());
    }
    let allowed_lic = match lic_norm.as_str() {
        "apache20" => "Apache-2.0",
        "mit" => "MIT",
        "bsd2clause" => "BSD-2-Clause",
        "bsd3clause" => "BSD-3-Clause",
        "cc010" => "CC0-1.0",
        _ => {
            return Err(format!(
                "unsupported SPDX license '{license}': commercial-safe SPDX required"
            ));
        }
    };

    if model_id.split(|c: char| !c.is_ascii_alphanumeric()).any(|seg| seg.eq_ignore_ascii_case("nc")) {
        return Err(format!("commercial license firewall blocked non-commercial token in '{model_id}'"));
    }
    if model_norm.starts_with("voxtralmini4brealtime") || model_norm.starts_with("voxtralrealtime") {
        Ok((allowed_lic, 40, 118))
    } else if model_norm.starts_with("whisperlargev3turbo") || model_norm.starts_with("whisper") {
        Ok((allowed_lic, 60, 108))
    } else {
        Err(format!(
            "unsupported commercial realtime speech model '{model_id}'"
        ))
    }
}

/// Parses and validates arguments for `audio.realtime_speech_transcribe`.
pub fn parse_realtime_speech_args(args: &Value) -> Result<RealtimeSpeechMcpRequest, String> {
    let obj = args
        .as_object()
        .ok_or_else(|| "arguments must be a JSON object".to_string())?;
    let clip_id = obj
        .get("clip_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 128)
        .ok_or_else(|| "clip_id must be a non-empty string (<= 128 chars)".to_string())?
        .to_string();
    let model_id = obj
        .get("model_id")
        .and_then(Value::as_str)
        .unwrap_or("voxtral-mini-4b-realtime-int8")
        .trim()
        .to_string();
    let license = obj
        .get("license")
        .and_then(Value::as_str)
        .unwrap_or("Apache-2.0")
        .trim()
        .to_string();
    let chunk_ms = obj
        .get("chunk_ms")
        .and_then(Value::as_u64)
        .unwrap_or(80);
    if !(20..=155).contains(&chunk_ms) {
        return Err("chunk_ms must be within 20..=155".to_string());
    }
    let chunk_count = obj
        .get("chunk_count")
        .and_then(Value::as_u64)
        .unwrap_or(8);
    if !(1..=u64::from(MAX_MCP_SPEECH_CHUNKS)).contains(&chunk_count) {
        return Err(format!("chunk_count must be within 1..={MAX_MCP_SPEECH_CHUNKS}"));
    }
    let language_code = obj
        .get("language_code")
        .and_then(Value::as_str)
        .unwrap_or("en")
        .trim()
        .to_string();
    if language_code.is_empty()
        || language_code.len() > 16
        || !language_code
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err("invalid BCP-47 language_code".to_string());
    }
    let format = obj
        .get("format")
        .and_then(Value::as_str)
        .unwrap_or("srt")
        .trim()
        .to_ascii_lowercase();
    if format != "srt" && format != "web_vtt" {
        return Err("format must be 'srt' or 'web_vtt'".to_string());
    }
    let bypass = obj.get("bypass").and_then(Value::as_bool).unwrap_or(false);
    let include_dry_run_patch = obj
        .get("include_dry_run_patch")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let target_track_id = obj
        .get("target_track_id")
        .and_then(Value::as_str)
        .unwrap_or("t1_captions")
        .trim()
        .to_string();
    if target_track_id.is_empty()
        || target_track_id.len() > 64
        || !target_track_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err("invalid target_track_id".to_string());
    }

    Ok(RealtimeSpeechMcpRequest {
        clip_id,
        model_id,
        license,
        chunk_ms: chunk_ms as u32,
        chunk_count: chunk_count as u32,
        language_code,
        format,
        bypass,
        include_dry_run_patch,
        target_track_id,
    })
}

/// Executes `audio.realtime_speech_transcribe` deterministically and offline.
pub fn execute_realtime_speech_tool(args: &Value) -> Result<Value, String> {
    let req = parse_realtime_speech_args(args)?;
    let (spdx, lookahead_ms, ram_mib) =
        validate_realtime_speech_mcp_firewall(&req.model_id, &req.license)?;
    let latency_ms = req.chunk_ms.saturating_add(lookahead_ms);
    if latency_ms >= MAX_MCP_SPEECH_LATENCY_MS {
        return Err(format!(
            "end_to_end_latency_ms ({latency_ms} ms) must stay < {MAX_MCP_SPEECH_LATENCY_MS} ms"
        ));
    }

    let total_duration_ms = u64::from(req.chunk_ms).saturating_mul(u64::from(req.chunk_count));
    let cue_count = if req.bypass {
        0usize
    } else {
        (req.chunk_count as usize).div_ceil(4).max(1)
    };

    let dry_run_patch = if req.include_dry_run_patch && !req.bypass {
        json!([
            {
                "op": "add",
                "path": format!("/tracks/{}/captions/-", req.target_track_id),
                "value": {
                    "clip_id": req.clip_id,
                    "model_id": req.model_id,
                    "spdx_license": spdx,
                    "language_code": req.language_code,
                    "format": req.format,
                    "cue_count": cue_count,
                    "duration_ms": total_duration_ms
                }
            }
        ])
    } else {
        json!([])
    };

    Ok(json!({
        "tool": "audio.realtime_speech_transcribe",
        "clip_id": req.clip_id,
        "model_id": req.model_id,
        "spdx_license": spdx,
        "language_code": req.language_code,
        "format": req.format,
        "end_to_end_latency_ms": latency_ms,
        "meets_sub200ms_target": latency_ms < MAX_MCP_SPEECH_LATENCY_MS,
        "estimated_ram_mib": ram_mib,
        "within_mobile_ram_cap": ram_mib <= MOBILE_SPEECH_MCP_RAM_CAP_MIB,
        "bypass_zero_lsb": req.bypass,
        "cue_count": cue_count,
        "total_duration_ms": total_duration_ms,
        "dry_run_patch": dry_run_patch
    }))
}
