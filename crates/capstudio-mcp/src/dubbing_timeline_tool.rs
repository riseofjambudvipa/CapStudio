// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! 30th localhost MCP tool: `localization.dubbing_timeline_plan` — Batch Multilingual
//! Dubbing & MuseTalk Lip-Sync Timeline Scheduler (`MuseTalk 1.5` Apache-2.0,
//! `<= 128 MiB` mobile RAM ceiling, `0-LSB` bypass, and RFC 6902 dry-run patches).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::http_server::McpToolDescriptor;

/// Canonical MCP tool name for batch multilingual dubbing & lip-sync scheduling.
pub const DUBBING_BATCH_PLAN_TOOL_NAME: &str = "localization.dubbing_timeline_plan";

/// Hard mobile RAM ceiling (`128 MiB`).
pub const MAX_DUBBING_BATCH_MCP_RAM_MIB: u32 = 128;

/// Maximum dialogue segments accepted per batch call.
pub const MAX_DUBBING_BATCH_MCP_SEGMENTS: u32 = 64;

/// Maximum target locales accepted per batch call.
pub const MAX_DUBBING_BATCH_MCP_LOCALES: usize = 12;

/// Validated request for `localization.dubbing_timeline_plan`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DubbingBatchToolRequest {
    /// Target project identifier (RFC 6901 JSON Pointer safe).
    pub project_id: String,
    /// Declared commercial-safe model identifier.
    pub model_id: String,
    /// Declared SPDX license identifier.
    pub license: String,
    /// Estimated peak mobile RAM in MiB (`<= 128`).
    pub estimated_ram_mib: u32,
    /// Target BCP-47 locales (`1..=12`).
    pub target_locales: Vec<String>,
    /// Number of timeline segments (`1..=64`).
    pub segment_count: u32,
    /// Average source segment duration in milliseconds (`10..=600_000`).
    pub avg_source_ms: f64,
    /// Average target dubbed duration in milliseconds (`10..=600_000`).
    pub avg_target_ms: f64,
    /// Timeline FPS (`1.0..=120.0`).
    pub fps: f32,
    /// Explicit `0-LSB` bypass flag.
    pub bypass: bool,
}

fn validate_pointer_token(raw: &str, field: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 128 {
        return Err(format!("{field} must be 1..=128 ASCII bytes"));
    }
    if !trimmed.is_ascii()
        || trimmed.contains('/')
        || trimmed.contains('~')
        || trimmed.bytes().any(|b| b < 0x20 || b == 0x7F)
    {
        return Err(format!(
            "{field} contains forbidden RFC 6901 or control characters"
        ));
    }
    Ok(trimmed.to_owned())
}

/// Validates model and SPDX license against the Zero-GPL & commercial-safe firewall.
pub fn validate_dubbing_timeline_mcp_firewall(model_id: &str, license: &str) -> Result<String, String> {
    let model = model_id.trim();
    let lic = license.trim();
    if model.is_empty() || lic.is_empty() {
        return Err("model_id and license must be non-empty".to_owned());
    }
    if !model.is_ascii() || !lic.is_ascii() {
        return Err("non-ASCII characters rejected by lip-sync license firewall".to_owned());
    }
    let m_lower = model.to_ascii_lowercase();
    let m_compact: String = m_lower
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    for banned in [
        "wav2lip",
        "sadtalker",
        "liveportrait",
        "latentsync",
        "videoretalking",
        "ccbync",
        "noncommercial",
        "researchonly",
        "agpl",
        "gpl",
        "lgpl",
    ] {
        if m_compact.contains(banned) {
            return Err(format!("blocked model '{model}' in {DUBBING_BATCH_PLAN_TOOL_NAME}"));
        }
    }
    if m_lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|t| t == "nc")
    {
        return Err(format!("blocked non-commercial model token in '{model}'"));
    }
    let allowed = m_compact.contains("musetalk")
        || m_compact.contains("purerustlipsync")
        || m_compact.contains("purerustoffline");
    if !allowed {
        return Err(format!(
            "model '{model}' is outside the approved MuseTalk Apache-2.0 allowlist"
        ));
    }
    let l_compact: String = lic
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    let canonical = match l_compact.as_str() {
        "apache20" | "apache2" => "Apache-2.0",
        "mit" => "MIT",
        "bsd3clause" => "BSD-3-Clause",
        "bsd2clause" => "BSD-2-Clause",
        "cc010" | "cc0" => "CC0-1.0",
        _ => {
            return Err(format!(
                "blocked license '{lic}' in {DUBBING_BATCH_PLAN_TOOL_NAME}"
            ));
        }
    };
    Ok(canonical.to_owned())
}

fn strict_u32(args: &Value, key: &str, default: u32) -> Result<u32, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| format!("{key} must be a non-negative 32-bit integer")),
    }
}

fn finite_f64(args: &Value, key: &str, default: f64) -> Result<f64, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let n = v
                .as_f64()
                .ok_or_else(|| format!("{key} must be a finite number"))?;
            if !n.is_finite() {
                return Err(format!("{key} must be finite"));
            }
            Ok(n)
        }
    }
}

fn parse_locales(args: &Value) -> Result<Vec<String>, String> {
    let Some(val) = args.get("target_locales") else {
        return Ok(vec!["hi-IN".to_owned(), "es-ES".to_owned()]);
    };
    let arr = val
        .as_array()
        .ok_or_else(|| "target_locales must be an array of BCP-47 tags".to_owned())?;
    if arr.is_empty() || arr.len() > MAX_DUBBING_BATCH_MCP_LOCALES {
        return Err(format!(
            "target_locales must contain 1..={MAX_DUBBING_BATCH_MCP_LOCALES} locales"
        ));
    }
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let raw = item
            .as_str()
            .ok_or_else(|| "each locale in target_locales must be a string".to_owned())?
            .trim();
        if raw.is_empty()
            || raw.len() > 32
            || !raw
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(format!("invalid BCP-47 locale '{raw}'"));
        }
        out.push(raw.to_owned());
    }
    Ok(out)
}

/// Parses and validates MCP JSON arguments for `localization.dubbing_timeline_plan`.
pub fn parse_dubbing_timeline_request(args: &Value) -> Result<DubbingBatchToolRequest, String> {
    let project_id = validate_pointer_token(
        args.get("project_id")
            .and_then(Value::as_str)
            .unwrap_or("proj_dub_batch_1"),
        "project_id",
    )?;
    let model_id = args
        .get("model_id")
        .and_then(Value::as_str)
        .unwrap_or("musetalk-1.5-int8")
        .trim()
        .to_owned();
    let license = args
        .get("license")
        .and_then(Value::as_str)
        .unwrap_or("Apache-2.0")
        .trim()
        .to_owned();
    let _ = validate_dubbing_timeline_mcp_firewall(&model_id, &license)?;

    let estimated_ram_mib = strict_u32(args, "estimated_ram_mib", 118)?;
    if estimated_ram_mib > MAX_DUBBING_BATCH_MCP_RAM_MIB {
        return Err(format!(
            "estimated_ram_mib {estimated_ram_mib} exceeds {MAX_DUBBING_BATCH_MCP_RAM_MIB} MiB mobile ceiling"
        ));
    }
    let segment_count = strict_u32(args, "segment_count", 4)?;
    if segment_count == 0 || segment_count > MAX_DUBBING_BATCH_MCP_SEGMENTS {
        return Err(format!(
            "segment_count must be in 1..={MAX_DUBBING_BATCH_MCP_SEGMENTS}"
        ));
    }
    let avg_source_ms = finite_f64(args, "avg_source_ms", 2_000.0)?;
    let avg_target_ms = finite_f64(args, "avg_target_ms", 2_100.0)?;
    if !(10.0..=600_000.0).contains(&avg_source_ms) || !(10.0..=600_000.0).contains(&avg_target_ms)
    {
        return Err("avg_source_ms and avg_target_ms must be in 10..=600000 ms".to_owned());
    }
    let fps = finite_f64(args, "fps", 30.0)? as f32;
    if !fps.is_finite() || !(1.0..=120.0).contains(&fps) {
        return Err("fps must be finite in 1.0..=120.0".to_owned());
    }
    let target_locales = parse_locales(args)?;
    let bypass = args.get("bypass").and_then(Value::as_bool).unwrap_or(false);

    Ok(DubbingBatchToolRequest {
        project_id,
        model_id,
        license,
        estimated_ram_mib,
        target_locales,
        segment_count,
        avg_source_ms,
        avg_target_ms,
        fps,
        bypass,
    })
}

/// Executes `localization.dubbing_timeline_plan` and emits an RFC 6902 dry-run patch preview.
pub fn execute_dubbing_timeline_tool(req: &DubbingBatchToolRequest) -> Result<Value, String> {
    let project_id = validate_pointer_token(&req.project_id, "project_id")?;
    let canonical_license = validate_dubbing_timeline_mcp_firewall(&req.model_id, &req.license)?;
    if req.estimated_ram_mib > MAX_DUBBING_BATCH_MCP_RAM_MIB {
        return Err(format!(
            "estimated_ram_mib {} exceeds {} MiB mobile ceiling",
            req.estimated_ram_mib, MAX_DUBBING_BATCH_MCP_RAM_MIB
        ));
    }
    if req.segment_count == 0 || req.segment_count > MAX_DUBBING_BATCH_MCP_SEGMENTS {
        return Err(format!(
            "segment_count must be in 1..={MAX_DUBBING_BATCH_MCP_SEGMENTS}"
        ));
    }
    if req.target_locales.is_empty() || req.target_locales.len() > MAX_DUBBING_BATCH_MCP_LOCALES {
        return Err(format!(
            "target_locales must contain 1..={MAX_DUBBING_BATCH_MCP_LOCALES} locales"
        ));
    }

    let raw_ratio = req.avg_source_ms / req.avg_target_ms;
    let clamped_ratio = raw_ratio.clamp(0.85, 1.18);
    let needs_script_trim = !(0.85..=1.18).contains(&raw_ratio);
    let frames_per_seg = if req.bypass {
        0u64
    } else {
        ((req.avg_source_ms / 1000.0) * f64::from(req.fps))
            .ceil()
            .clamp(1.0, u32::MAX as f64) as u64
    };
    let total_lipsync_frames = frames_per_seg
        .saturating_mul(u64::from(req.segment_count))
        .saturating_mul(req.target_locales.len() as u64);

    let patch = vec![json!({
        "op": "add",
        "path": format!("/tracks/dubbing_timeline/{project_id}"),
        "value": {
            "model_id": req.model_id,
            "license": canonical_license,
            "estimated_ram_mib": req.estimated_ram_mib,
            "target_locales": req.target_locales,
            "segment_count": req.segment_count,
            "clamped_stretch_ratio": clamped_ratio,
            "needs_script_trim": needs_script_trim,
            "total_lipsync_frames": total_lipsync_frames,
            "zero_lsb_bypass": req.bypass,
        }
    })];

    Ok(json!({
        "tool": DUBBING_BATCH_PLAN_TOOL_NAME,
        "dry_run": true,
        "project_id": project_id,
        "model_id": req.model_id,
        "license": canonical_license,
        "estimated_ram_mib": req.estimated_ram_mib,
        "target_locales": req.target_locales,
        "segment_count": req.segment_count,
        "raw_stretch_ratio": raw_ratio,
        "clamped_stretch_ratio": clamped_ratio,
        "needs_script_trim": needs_script_trim,
        "total_lipsync_frames": total_lipsync_frames,
        "zero_lsb_bypass": req.bypass,
        "rfc6902_patch": patch,
    }))
}

/// Returns the MCP tool descriptor for `localization.dubbing_timeline_plan`.
pub fn dubbing_timeline_tool_descriptor() -> McpToolDescriptor {
    McpToolDescriptor {
        name: DUBBING_BATCH_PLAN_TOOL_NAME.to_owned(),
        description: "Plan multi-segment, multi-locale offline dubbing & Apache-2.0 MuseTalk 1.5 lip-sync tracks within the 128 MiB mobile RAM ceiling with RFC 6902 dry-run patches.".to_owned(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "project_id": { "type": "string" },
                "model_id": { "type": "string" },
                "license": { "type": "string" },
                "estimated_ram_mib": { "type": "integer" },
                "target_locales": { "type": "array", "items": { "type": "string" } },
                "segment_count": { "type": "integer" },
                "avg_source_ms": { "type": "number" },
                "avg_target_ms": { "type": "number" },
                "fps": { "type": "number" },
                "bypass": { "type": "boolean" }
            }
        }),
    }
}
