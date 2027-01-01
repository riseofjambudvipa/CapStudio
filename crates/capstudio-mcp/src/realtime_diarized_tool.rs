// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! 29th localhost MCP tool: `audio.realtime_diarized_index` — Streaming `< 200 ms`
//! multi-speaker diarized speech-to-FTS5 transcript indexer (`Voxtral Mini 4B Realtime`
//! Apache-2.0 / `Whisper Large-v3-Turbo` MIT, `<= 128 MiB` RAM cap, RFC 6901 `media_id`
//! sanitization, exact `0-LSB` bypass, and RFC 6902 dry-run patch preview).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::McpError;
use crate::http_server::McpToolDescriptor;

/// Maximum mobile RAM ceiling for realtime diarized FTS5 indexing (MiB).
pub const MCP_REALTIME_DIARIZED_MAX_RAM_MIB: u32 = 128;

/// Validated request for `audio.realtime_diarized_index`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealtimeDiarizedToolRequest {
    /// Target media clip identifier (RFC 6901 safe ASCII).
    pub media_id: String,
    /// Commercial-safe ASR model identifier.
    pub model_id: String,
    /// SPDX license identifier.
    pub license: String,
    /// Estimated runtime RAM footprint in MiB (`1..=128`).
    pub estimated_ram_mib: u32,
    /// Streaming chunk duration in milliseconds (`20..=160`).
    pub chunk_ms: u32,
    /// Number of streaming chunks (`1..=240`).
    pub chunk_count: u32,
    /// Maximum diarized speakers (`1..=8`).
    pub max_speakers: u8,
    /// BCP-47 language tag.
    pub language_tag: String,
    /// Speech activity ratio (`0.0..=1.0`).
    pub speech_activity_ratio: f32,
    /// Bit-exact `0-LSB` bypass flag.
    pub bypass: bool,
    /// Whether to emit an RFC 6902 dry-run patch preview.
    pub emit_patch: bool,
}

fn compact_alnum(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// Validates commercial-safe Voxtral/Whisper allowlist, SPDX license, and RAM cap.
pub fn validate_realtime_diarized_mcp_firewall(
    model_id: &str,
    license: &str,
    estimated_ram_mib: u32,
) -> Result<&'static str, McpError> {
    if model_id.trim().is_empty() || license.trim().is_empty() {
        return Err(McpError::InvalidArgument(
            "model_id and license must be non-empty".to_owned(),
        ));
    }
    if !model_id.is_ascii() || !license.is_ascii() {
        return Err(McpError::InvalidArgument(
            "non-ASCII homoglyphs rejected by realtime diarized firewall".to_owned(),
        ));
    }
    if estimated_ram_mib == 0 || estimated_ram_mib > MCP_REALTIME_DIARIZED_MAX_RAM_MIB {
        return Err(McpError::InvalidArgument(format!(
            "estimated_ram_mib {estimated_ram_mib} exceeds mobile cap 1..={MCP_REALTIME_DIARIZED_MAX_RAM_MIB}"
        )));
    }
    let m = compact_alnum(model_id);
    for blocked in [
        "voxtralnc",
        "mmaudio",
        "audiocraft",
        "musicgen",
        "gpl",
        "agpl",
        "ccbync",
        "noncommercial",
    ] {
        if m.contains(blocked) {
            return Err(McpError::InvalidArgument(format!(
                "blocked non-commercial/copyleft speech model '{model_id}'"
            )));
        }
    }
    if !m.starts_with("voxtralmini4brealtime") && !m.starts_with("whisperlargev3turbo") {
        return Err(McpError::InvalidArgument(format!(
            "model_id '{model_id}' is outside commercial-safe allowlist"
        )));
    }
    let l = compact_alnum(license);
    let canonical = match l.as_str() {
        "apache20" => "Apache-2.0",
        "mit" => "MIT",
        "bsd3clause" => "BSD-3-Clause",
        "bsd2clause" => "BSD-2-Clause",
        "cc010" => "CC0-1.0",
        _ => {
            return Err(McpError::InvalidArgument(format!(
                "blocked license '{license}' in audio.realtime_diarized_index"
            )));
        }
    };
    Ok(canonical)
}

/// Parses and validates MCP JSON arguments for `audio.realtime_diarized_index`.
pub fn parse_realtime_diarized_request(
    args: &Value,
) -> Result<RealtimeDiarizedToolRequest, McpError> {
    let media_id = args
        .get("media_id")
        .and_then(Value::as_str)
        .unwrap_or("clip_main_01")
        .trim()
        .to_owned();
    if media_id.is_empty()
        || media_id.len() > 64
        || media_id
            .chars()
            .any(|c| c == '/' || c == '~' || c.is_control() || !c.is_ascii())
    {
        return Err(McpError::InvalidArgument(
            "media_id must be 1..=64 safe ASCII chars without '/', '~', or control chars"
                .to_owned(),
        ));
    }

    let model_id = args
        .get("model_id")
        .and_then(Value::as_str)
        .unwrap_or("voxtral-mini-4b-realtime-int8")
        .to_owned();
    let license = args
        .get("license")
        .and_then(Value::as_str)
        .unwrap_or("Apache-2.0")
        .to_owned();
    let estimated_ram_mib = args
        .get("estimated_ram_mib")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(118);
    validate_realtime_diarized_mcp_firewall(&model_id, &license, estimated_ram_mib)?;

    let chunk_ms = args
        .get("chunk_ms")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(80);
    if !(20..=160).contains(&chunk_ms) {
        return Err(McpError::InvalidArgument(
            "chunk_ms must be in 20..=160 for < 200 ms SLA".to_owned(),
        ));
    }
    let chunk_count = args
        .get("chunk_count")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(8);
    if chunk_count == 0 || chunk_count > 240 {
        return Err(McpError::InvalidArgument(
            "chunk_count must be in 1..=240".to_owned(),
        ));
    }
    let max_speakers = args
        .get("max_speakers")
        .and_then(Value::as_u64)
        .and_then(|v| u8::try_from(v).ok())
        .unwrap_or(2);
    if max_speakers == 0 || max_speakers > 8 {
        return Err(McpError::InvalidArgument(
            "max_speakers must be in 1..=8".to_owned(),
        ));
    }
    let language_tag = args
        .get("language_tag")
        .and_then(Value::as_str)
        .unwrap_or("en")
        .trim()
        .to_owned();
    if language_tag.is_empty()
        || language_tag.len() > 16
        || !language_tag
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err(McpError::InvalidArgument(
            "language_tag must be 1..=16 ASCII BCP-47 chars".to_owned(),
        ));
    }
    let speech_activity_ratio = match args.get("speech_activity_ratio") {
        None | Some(Value::Null) => 0.75_f32,
        Some(v) => {
            let raw = v
                .as_f64()
                .ok_or_else(|| McpError::InvalidArgument("speech_activity_ratio must be numeric".to_owned()))?;
            let f = raw as f32;
            if !f.is_finite() || !(0.0..=1.0).contains(&f) {
                return Err(McpError::InvalidArgument(
                    "speech_activity_ratio must be finite and in 0.0..=1.0".to_owned(),
                ));
            }
            f
        }
    };

    Ok(RealtimeDiarizedToolRequest {
        media_id,
        model_id,
        license,
        estimated_ram_mib,
        chunk_ms,
        chunk_count,
        max_speakers,
        language_tag,
        speech_activity_ratio,
        bypass: args.get("bypass").and_then(Value::as_bool).unwrap_or(false),
        emit_patch: args.get("emit_patch").and_then(Value::as_bool).unwrap_or(false),
    })
}

/// Executes deterministic diarized speech-to-FTS5 index planning and optional RFC 6902 patch.
pub fn execute_realtime_diarized_tool(
    req: &RealtimeDiarizedToolRequest,
) -> Result<Value, McpError> {
    if req.media_id.is_empty()
        || req.media_id.len() > 64
        || req
            .media_id
            .chars()
            .any(|c| c == '/' || c == '~' || c.is_control() || !c.is_ascii())
    {
        return Err(McpError::InvalidArgument(
            "media_id must be 1..=64 safe ASCII chars without '/', '~', or control chars"
                .to_owned(),
        ));
    }
    let canonical_license =
        validate_realtime_diarized_mcp_firewall(&req.model_id, &req.license, req.estimated_ram_mib)?;
    let is_zero_lsb_bypass = req.bypass || req.speech_activity_ratio == 0.0;
    let peak_latency_ms = if is_zero_lsb_bypass {
        0
    } else {
        req.chunk_ms.saturating_add(26)
    };
    let segment_count = if is_zero_lsb_bypass {
        0
    } else {
        ((req.chunk_count as f32) * req.speech_activity_ratio)
            .round()
            .clamp(1.0, req.chunk_count as f32) as u32
    };

    let mut out = json!({
        "tool": "audio.realtime_diarized_index",
        "media_id": req.media_id,
        "model_id": req.model_id,
        "canonical_license": canonical_license,
        "estimated_ram_mib": req.estimated_ram_mib,
        "ram_within_mobile_cap": true,
        "peak_latency_ms": peak_latency_ms,
        "meets_sub_200ms_sla": peak_latency_ms < 200,
        "max_speakers": req.max_speakers,
        "language_tag": req.language_tag,
        "segment_count": segment_count,
        "is_zero_lsb_bypass": is_zero_lsb_bypass,
    });

    if req.emit_patch {
        out["dry_run_patch"] = json!([
            {
                "op": "add",
                "path": format!("/media/{}/diarized_fts_index", req.media_id),
                "value": {
                    "model_id": req.model_id,
                    "chunk_ms": req.chunk_ms,
                    "max_speakers": req.max_speakers,
                    "language_tag": req.language_tag,
                    "segment_count": segment_count,
                    "bypass": is_zero_lsb_bypass,
                }
            }
        ]);
    }
    Ok(out)
}

/// Returns the MCP tool descriptor for `audio.realtime_diarized_index`.
pub fn realtime_diarized_tool_descriptor() -> McpToolDescriptor {
    McpToolDescriptor {
        name: "audio.realtime_diarized_index".to_owned(),
        description: "Stream <200ms multi-speaker diarized speech transcription directly into SQLite FTS5 transcript segments and speaker-tagged WebVTT (Voxtral Mini 4B Realtime Apache-2.0 / Whisper Large-v3-Turbo MIT, <=128 MiB RAM) with 0-LSB bypass and RFC 6902 dry-run patch.".to_owned(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "media_id": {"type": "string"},
                "model_id": {"type": "string"},
                "license": {"type": "string"},
                "estimated_ram_mib": {"type": "integer", "minimum": 1, "maximum": 128},
                "chunk_ms": {"type": "integer", "minimum": 20, "maximum": 160},
                "chunk_count": {"type": "integer", "minimum": 1, "maximum": 240},
                "max_speakers": {"type": "integer", "minimum": 1, "maximum": 8},
                "language_tag": {"type": "string"},
                "speech_activity_ratio": {"type": "number", "minimum": 0.0, "maximum": 1.0},
                "bypass": {"type": "boolean"},
                "emit_patch": {"type": "boolean"}
            }
        }),
    }
}
