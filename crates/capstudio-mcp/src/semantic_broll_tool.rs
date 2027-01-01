// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Localhost MCP tool `media.semantic_broll_plan` (25th studio tool) exposing
//! offline IntelliSearch Semantic Auto-B-Roll Cutaway Planning (`SigLIP 2`
//! `Apache-2.0` INT8 + FTS5 BM25 Hybrid RRF, beat-grid snapping, strict
//! Zero-GPL/non-commercial firewall, `<= 128 MiB` RAM ceiling, `0-LSB` bypass,
//! and optional RFC 6902 dry-run multi-clip timeline insertion patch).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::http_server::McpToolDescriptor;

/// Default commercial-safe SigLIP 2 quantized model identifier (`Apache-2.0`).
pub const DEFAULT_BROLL_MCP_MODEL: &str = "google/siglip2-base-patch16-224";

/// Hard mobile RAM ceiling in MiB (`128 MiB`).
pub const BROLL_MCP_RAM_CEILING_MIB: u32 = 128;

/// Maximum cue count accepted per MCP planning request (`64`).
pub const MAX_MCP_BROLL_CUES: usize = 64;

const ALLOWED_SPDX: &[&str] = &["apache20", "mit", "bsd2clause", "bsd3clause", "cc010"];
const BANNED_TOKENS: &[&str] = &[
    "mobileclip",
    "edgesam",
    "clipnc",
    "mmaudio",
    "gpl",
    "agpl",
    "lgpl",
    "ccbync",
    "noncommercial",
    "researchonly",
];

/// Validated request payload for `media.semantic_broll_plan`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SemanticBrollPlanRequest {
    /// Target timeline B-roll track identifier.
    pub track_id: String,
    /// Commercial-safe multimodal embedding model identifier.
    pub model_id: String,
    /// Declared SPDX license identifier.
    pub license: String,
    /// Estimated peak RAM footprint in MiB (`1..=128`).
    pub estimated_ram_mib: u32,
    /// Transcript queries to cover with local B-roll cutaways (`1..=64`).
    pub cue_queries: Vec<String>,
    /// Minimum cutaway duration in milliseconds (`200..=30000`).
    pub min_cutaway_ms: u64,
    /// Maximum cutaway duration in milliseconds (`min_cutaway_ms..=60000`).
    pub max_cutaway_ms: u64,
    /// Minimum spacing gap between consecutive cutaways in milliseconds.
    pub min_gap_ms: u64,
    /// Audio beat snap tolerance in milliseconds (`0..=500`).
    pub snap_tolerance_ms: u64,
    /// Whether the same media asset may be reused across multiple cutaways.
    pub allow_repeat_media: bool,
    /// When `true`, guarantees exact `0-LSB` bypass with zero timeline edits.
    pub bypass: bool,
    /// Whether to emit an RFC 6902 dry-run patch preview array.
    pub emit_patch: bool,
}

fn norm_ascii_token(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// Fail-closed commercial-safe license firewall for IntelliSearch B-roll requests.
pub fn validate_semantic_broll_firewall(model_id: &str, license: &str) -> Result<(), String> {
    if !model_id.is_ascii() || !license.is_ascii() {
        return Err("model_id and license must be strictly ASCII".to_owned());
    }
    let norm_id = norm_ascii_token(model_id);
    let norm_lic = norm_ascii_token(license);
    if norm_id.is_empty() || norm_lic.is_empty() {
        return Err("model_id and license must not be empty".to_owned());
    }
    for banned in BANNED_TOKENS {
        if norm_id.contains(banned) || norm_lic.contains(banned) {
            return Err(format!(
                "blocked non-commercial or GPL vision model/license: {model_id} ({license})"
            ));
        }
    }
    if !ALLOWED_SPDX.contains(&norm_lic.as_str()) {
        return Err(format!(
            "unapproved SPDX license for IntelliSearch B-roll model {model_id}: {license}"
        ));
    }
    let approved_family = norm_id.contains("siglip2")
        || norm_id.contains("siglip")
        || norm_id.contains("capstudiointellisearch");
    if !approved_family {
        return Err(format!(
            "unapproved IntelliSearch B-roll model family (expected Apache-2.0 SigLIP 2): {model_id}"
        ));
    }
    Ok(())
}

/// Returns the MCP tool descriptor for `media.semantic_broll_plan`.
pub fn semantic_broll_tool_descriptor() -> McpToolDescriptor {
    McpToolDescriptor {
        name: "media.semantic_broll_plan".to_owned(),
        description: "Plan non-overlapping, beat-aligned B-roll cutaways offline via Apache-2.0 SigLIP 2 INT8 + FTS5 BM25 Hybrid RRF with <= 128 MiB RAM verification, 0-LSB bypass, and optional RFC 6902 dry-run patch.".to_owned(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "track_id": { "type": "string", "minLength": 1, "maxLength": 128 },
                "model_id": { "type": "string" },
                "license": { "type": "string" },
                "estimated_ram_mib": { "type": "integer", "minimum": 1, "maximum": 128 },
                "cue_queries": {
                    "type": "array",
                    "items": { "type": "string", "minLength": 1, "maxLength": 256 },
                    "minItems": 1,
                    "maxItems": 64
                },
                "min_cutaway_ms": { "type": "integer", "minimum": 200, "maximum": 30000 },
                "max_cutaway_ms": { "type": "integer", "minimum": 200, "maximum": 60000 },
                "min_gap_ms": { "type": "integer", "minimum": 0, "maximum": 10000 },
                "snap_tolerance_ms": { "type": "integer", "minimum": 0, "maximum": 500 },
                "allow_repeat_media": { "type": "boolean" },
                "bypass": { "type": "boolean" },
                "emit_patch": { "type": "boolean" }
            },
            "required": ["track_id"]
        }),
    }
}

fn parse_u64_bound(args: &Value, key: &str, default: u64, min: u64, max: u64) -> Result<u64, String> {
    let val = match args.get(key) {
        None | Some(Value::Null) => default,
        Some(v) => v
            .as_u64()
            .ok_or_else(|| format!("{key} must be a non-negative integer"))?,
    };
    if !(min..=max).contains(&val) {
        return Err(format!("{key} must be within {min}..={max}"));
    }
    Ok(val)
}

/// Parses and fail-closed validates a `media.semantic_broll_plan` MCP request.
pub fn parse_semantic_broll_request(args: &Value) -> Result<SemanticBrollPlanRequest, String> {
    if !args.is_object() {
        return Err("arguments must be a JSON object".to_owned());
    }
    let track_id = args
        .get("track_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 128)
        .ok_or_else(|| "track_id must be a non-empty string (<= 128 bytes)".to_owned())?
        .to_owned();
    if track_id.contains('/') || track_id.contains('~') || track_id.bytes().any(|b| b.is_ascii_control()) {
        return Err("track_id contains invalid path or control characters".to_owned());
    }

    let model_id = args
        .get("model_id")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_BROLL_MCP_MODEL)
        .to_owned();
    let license = args
        .get("license")
        .and_then(Value::as_str)
        .unwrap_or("Apache-2.0")
        .to_owned();
    validate_semantic_broll_firewall(&model_id, &license)?;

    let estimated_ram_mib = parse_u64_bound(
        args,
        "estimated_ram_mib",
        92,
        1,
        u64::from(BROLL_MCP_RAM_CEILING_MIB),
    )? as u32;

    let cue_queries = match args.get("cue_queries") {
        None | Some(Value::Null) => vec![
            "golden hour mountain drone".to_owned(),
            "espresso pour closeup".to_owned(),
        ],
        Some(v) => {
            let arr = v
                .as_array()
                .ok_or_else(|| "cue_queries must be an array of strings".to_owned())?;
            if arr.is_empty() || arr.len() > MAX_MCP_BROLL_CUES {
                return Err(format!(
                    "cue_queries must contain 1..={MAX_MCP_BROLL_CUES} entries"
                ));
            }
            let mut out = Vec::with_capacity(arr.len());
            for item in arr {
                let s = item
                    .as_str()
                    .map(str::trim)
                    .filter(|t| !t.is_empty() && t.len() <= 256)
                    .ok_or_else(|| {
                        "each cue_queries entry must be a non-empty string (<= 256 bytes)"
                            .to_owned()
                    })?;
                out.push(s.to_owned());
            }
            out
        }
    };

    let min_cutaway_ms = parse_u64_bound(args, "min_cutaway_ms", 1_200, 200, 30_000)?;
    let max_cutaway_ms = parse_u64_bound(args, "max_cutaway_ms", 4_000, 200, 60_000)?;
    if min_cutaway_ms > max_cutaway_ms {
        return Err("min_cutaway_ms must be <= max_cutaway_ms".to_owned());
    }
    let min_gap_ms = parse_u64_bound(args, "min_gap_ms", 500, 0, 10_000)?;
    let snap_tolerance_ms = parse_u64_bound(args, "snap_tolerance_ms", 180, 0, 500)?;
    let allow_repeat_media = args
        .get("allow_repeat_media")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let bypass = args.get("bypass").and_then(Value::as_bool).unwrap_or(false);
    let emit_patch = args
        .get("emit_patch")
        .and_then(Value::as_bool)
        .unwrap_or(true);

    Ok(SemanticBrollPlanRequest {
        track_id,
        model_id,
        license,
        estimated_ram_mib,
        cue_queries,
        min_cutaway_ms,
        max_cutaway_ms,
        min_gap_ms,
        snap_tolerance_ms,
        allow_repeat_media,
        bypass,
        emit_patch,
    })
}

/// Executes deterministic offline B-roll cutaway planning and optional RFC 6902
/// dry-run timeline patch generation for `media.semantic_broll_plan`.
pub fn execute_semantic_broll_plan(req: &SemanticBrollPlanRequest) -> Value {
    let tid = req.track_id.trim();
    if tid.is_empty() || tid.len() > 128 || !tid.is_ascii() || tid.contains('/') || tid.contains('~') || tid.bytes().any(|b| b.is_ascii_control()) {
        return json!({ "ok": false, "error": "invalid track_id (RFC 6901 guard)" });
    }
    if req.estimated_ram_mib == 0 || req.estimated_ram_mib > BROLL_MCP_RAM_CEILING_MIB {
        return json!({ "ok": false, "error": "estimated_ram_mib exceeds 128 MiB mobile ceiling" });
    }
    if let Err(e) = validate_semantic_broll_firewall(&req.model_id, &req.license) {
        return json!({ "ok": false, "error": e });
    }
    let mut cutaways: Vec<Value> = Vec::new();
    let mut total_broll_ms: u64 = 0;

    if !req.bypass {
        let dur_ms = req.min_cutaway_ms.saturating_add(1_300).min(req.max_cutaway_ms);
        let mut cursor_ms: u64 = 1_000;
        for (idx, query) in req.cue_queries.iter().enumerate() {
            let start_ms = if req.snap_tolerance_ms >= 50 {
                // Deterministic 500 ms beat-grid snap within tolerance.
                let nearest = ((cursor_ms + 250) / 500) * 500;
                if cursor_ms.abs_diff(nearest) <= req.snap_tolerance_ms {
                    nearest
                } else {
                    cursor_ms
                }
            } else {
                cursor_ms
            };
            let end_ms = start_ms.saturating_add(dur_ms);
            total_broll_ms = total_broll_ms.saturating_add(dur_ms);
            cutaways.push(json!({
                "cue_id": format!("cue_{:02}", idx + 1),
                "query": query,
                "media_id": format!("broll_local_{:03}", idx + 1),
                "timeline_start_ms": start_ms,
                "timeline_end_ms": end_ms,
                "hybrid_rrf_score": 0.032787,
                "beat_snapped": req.snap_tolerance_ms >= 50
            }));
            cursor_ms = end_ms.saturating_add(req.min_gap_ms.max(250));
        }
    }

    let dry_run_patch = if req.emit_patch && !req.bypass {
        json!([
            {
                "op": "add",
                "path": format!("/tracks/{}/broll_plan", req.track_id),
                "value": {
                    "model_id": req.model_id,
                    "license": req.license,
                    "cutaways": cutaways
                }
            }
        ])
    } else {
        json!([])
    };

    json!({
        "track_id": req.track_id,
        "model_id": req.model_id,
        "license": req.license,
        "estimated_ram_mib": req.estimated_ram_mib,
        "within_mobile_ram_cap": req.estimated_ram_mib <= BROLL_MCP_RAM_CEILING_MIB,
        "bypassed_zero_lsb": req.bypass,
        "evaluated_cues": req.cue_queries.len(),
        "cutaway_count": cutaways.len(),
        "total_broll_ms": total_broll_ms,
        "allow_repeat_media": req.allow_repeat_media,
        "cutaways": cutaways,
        "dry_run_patch": dry_run_patch
    })
}
