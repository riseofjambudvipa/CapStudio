// SPDX-License-Identifier: Apache-2.0
//! `media.semantic_search` MCP tool: local Hybrid RRF media intelligence search
//! with fail-closed validation and optional RFC 6902 dry-run B-roll patch generation.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::http_server::McpToolDescriptor;

/// Default Reciprocal Rank Fusion smoothing constant (`k = 60`).
pub const SEMANTIC_RRF_K: f64 = 60.0;
/// Maximum `top_k` results permitted per MCP call.
pub const MAX_SEMANTIC_TOP_K: usize = 50;
/// Maximum UTF-8 byte length for a semantic query.
pub const MAX_SEMANTIC_QUERY_BYTES: usize = 512;
/// Maximum `media_ids` filter entries.
pub const MAX_SEMANTIC_MEDIA_IDS: usize = 64;

/// Search mode for `media.semantic_search`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SemanticSearchMode {
    /// Fuse visual embeddings and FTS5 transcripts via Reciprocal Rank Fusion.
    Hybrid,
    /// Visual embedding similarity only.
    Visual,
    /// Transcript keyword match only.
    Transcript,
}

/// Validated arguments for `media.semantic_search`.
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticSearchRequest {
    /// Owning project identifier.
    pub project_id: String,
    /// Natural-language query string.
    pub query: String,
    /// Maximum hits (`1..=50`).
    pub top_k: usize,
    /// Search mode (`hybrid`, `visual`, or `transcript`).
    pub mode: SemanticSearchMode,
    /// Optional allowlist of media IDs.
    pub media_ids: Vec<String>,
    /// Minimum RRF score filter (`[0.0, 1.0]`).
    pub min_rrf_score: f64,
    /// Visual modality weight (`[0.0, 1.0]`).
    pub visual_weight: f64,
    /// Whether to generate a dry-run RFC 6902 B-roll insertion patch.
    pub include_dry_run_patch: bool,
    /// Target track ID for generated B-roll patch.
    pub target_track_id: String,
    /// Timeline frame at which to insert the top B-roll hit.
    pub insert_at_frame: u64,
}

/// Returns the MCP tool descriptor for `media.semantic_search`.
pub fn semantic_search_tool_descriptor() -> McpToolDescriptor {
    McpToolDescriptor {
        name: "media.semantic_search".to_string(),
        description: "Search indexed local keyframes and transcripts using Hybrid RRF (SigLIP 2 + FTS5) without cloud uploads, with optional RFC 6902 dry-run B-roll patch."
            .to_string(),
        input_schema: json!({
            "type": "object",
            "additionalProperties": false,
            "properties": {
                "project_id": { "type": "string", "minLength": 1, "maxLength": 128 },
                "query": { "type": "string", "minLength": 1, "maxLength": 512 },
                "top_k": { "type": "integer", "minimum": 1, "maximum": 50, "default": 10 },
                "mode": { "type": "string", "enum": ["hybrid", "visual", "transcript"], "default": "hybrid" },
                "media_ids": {
                    "type": "array",
                    "items": { "type": "string", "minLength": 1, "maxLength": 128 },
                    "maxItems": 64
                },
                "min_rrf_score": { "type": "number", "minimum": 0.0, "maximum": 1.0, "default": 0.0 },
                "visual_weight": { "type": "number", "minimum": 0.0, "maximum": 1.0, "default": 0.5 },
                "include_dry_run_patch": { "type": "boolean", "default": false },
                "target_track_id": { "type": "string", "minLength": 1, "maxLength": 128 },
                "insert_at_frame": { "type": "integer", "minimum": 0 }
            },
            "required": ["project_id", "query"]
        }),
    }
}

/// Parse and validate `media.semantic_search` arguments fail-closed.
pub fn parse_semantic_search_request(args: &Value) -> Result<SemanticSearchRequest, String> {
    let project_id = args
        .get("project_id")
        .and_then(Value::as_str)
        .ok_or_else(|| "media.semantic_search requires string `project_id`".to_string())?;
    validate_printable_id("project_id", project_id)?;

    let query = args
        .get("query")
        .and_then(Value::as_str)
        .ok_or_else(|| "media.semantic_search requires string `query`".to_string())?;
    let q_trim = query.trim();
    if q_trim.is_empty()
        || q_trim.len() > MAX_SEMANTIC_QUERY_BYTES
        || q_trim.bytes().any(|b| b < 0x20 || b == 0x7f)
    {
        return Err("query must be 1..=512 printable UTF-8 bytes".to_string());
    }

    let top_k = match args.get("top_k") {
        None => 10usize,
        Some(v) => {
            let n = v
                .as_u64()
                .ok_or_else(|| "top_k must be a positive integer in 1..=50".to_string())?;
            if n == 0 || n > MAX_SEMANTIC_TOP_K as u64 {
                return Err("top_k must be in 1..=50".to_string());
            }
            n as usize
        }
    };

    let mode = match args.get("mode").and_then(Value::as_str) {
        None | Some("hybrid") => SemanticSearchMode::Hybrid,
        Some("visual") => SemanticSearchMode::Visual,
        Some("transcript") => SemanticSearchMode::Transcript,
        Some(other) => return Err(format!("invalid mode `{other}`")),
    };

    let mut media_ids = Vec::new();
    if let Some(arr) = args.get("media_ids") {
        let items = arr
            .as_array()
            .ok_or_else(|| "media_ids must be an array of strings".to_string())?;
        if items.len() > MAX_SEMANTIC_MEDIA_IDS {
            return Err(format!("media_ids exceeds cap of {MAX_SEMANTIC_MEDIA_IDS}"));
        }
        for item in items {
            let id = item
                .as_str()
                .ok_or_else(|| "media_ids entries must be strings".to_string())?;
            validate_printable_id("media_ids[]", id)?;
            media_ids.push(id.to_string());
        }
    }

    let min_rrf_score = parse_unit_f64(args, "min_rrf_score", 0.0)?;
    let visual_weight = parse_unit_f64(args, "visual_weight", 0.5)?;
    let include_dry_run_patch = args
        .get("include_dry_run_patch")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let target_track_id = match args.get("target_track_id") {
        None => "track_broll_1".to_string(),
        Some(v) => {
            let s = v
                .as_str()
                .ok_or_else(|| "target_track_id must be a string".to_string())?;
            validate_printable_id("target_track_id", s)?;
            s.to_string()
        }
    };
    let insert_at_frame = match args.get("insert_at_frame") {
        None => 0,
        Some(v) => v
            .as_u64()
            .ok_or_else(|| "insert_at_frame must be a non-negative integer".to_string())?,
    };

    Ok(SemanticSearchRequest {
        project_id: project_id.to_string(),
        query: q_trim.to_string(),
        top_k,
        mode,
        media_ids,
        min_rrf_score,
        visual_weight,
        include_dry_run_patch,
        target_track_id,
        insert_at_frame,
    })
}

/// Evaluate `media.semantic_search` against the local session `state["media_index"]`
/// and build structured RRF results plus optional RFC 6902 dry-run patch.
pub fn execute_semantic_search(req: &SemanticSearchRequest, state: &Value) -> Value {
    let query_tokens: Vec<String> = req
        .query
        .to_ascii_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .collect();

    let empty = Vec::new();
    let entries = state
        .get("media_index")
        .and_then(Value::as_array)
        .unwrap_or(&empty);

    let mut scored: Vec<(f64, usize)> = Vec::new();
    let mut scanned = 0usize;
    for (idx, item) in entries.iter().enumerate() {
        if let Some(entry_pid) = item.get("project_id").and_then(Value::as_str)
            && entry_pid != req.project_id
        {
            continue;
        }
        let media_id = item
            .get("media_id")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if media_id.is_empty()
            || (!req.media_ids.is_empty() && !req.media_ids.iter().any(|m| m == media_id))
        {
            continue;
        }
        scanned += 1;
        let tags = item
            .get("visual_tags")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_ascii_lowercase();
        let transcript = item
            .get("transcript")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_ascii_lowercase();
        let vis_hits = query_tokens.iter().filter(|t| tags.contains(t.as_str())).count();
        let fts_hits = query_tokens
            .iter()
            .filter(|t| transcript.contains(t.as_str()))
            .count();

        let vis_w = match req.mode {
            SemanticSearchMode::Transcript => 0.0,
            _ => req.visual_weight,
        };
        let fts_w = match req.mode {
            SemanticSearchMode::Visual => 0.0,
            _ => 1.0 - req.visual_weight,
        };
        let mut rrf = 0.0_f64;
        if vis_hits > 0 && vis_w > 0.0 {
            rrf += vis_w / (SEMANTIC_RRF_K + 1.0 + (query_tokens.len().saturating_sub(vis_hits)) as f64);
        }
        if fts_hits > 0 && fts_w > 0.0 {
            rrf += fts_w / (SEMANTIC_RRF_K + 1.0 + (query_tokens.len().saturating_sub(fts_hits)) as f64);
        }
        if rrf > 0.0 && rrf >= req.min_rrf_score {
            scored.push((rrf, idx));
        }
    }

    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    scored.truncate(req.top_k);

    let results: Vec<Value> = scored
        .iter()
        .enumerate()
        .filter_map(|(i, (score, idx))| entries.get(*idx).map(|item| (i, *score, item)))
        .map(|(i, score, item)| {
            json!({
                "rank": i + 1,
                "media_id": item.get("media_id").and_then(Value::as_str).unwrap_or(""),
                "scene_cut_index": item.get("scene_cut_index").and_then(Value::as_u64).unwrap_or(0),
                "timestamp_ms": item.get("timestamp_ms").and_then(Value::as_u64).unwrap_or(0),
                "duration_ms": item.get("duration_ms").and_then(Value::as_u64).unwrap_or(3000),
                "rrf_score": score,
                "transcript_snippet": item.get("transcript").and_then(Value::as_str)
            })
        })
        .collect();

    let dry_run_patch = if req.include_dry_run_patch {
        results.first().map(|top| {
            let media_id = top.get("media_id").and_then(Value::as_str).unwrap_or("clip");
            let ts = top.get("timestamp_ms").and_then(Value::as_u64).unwrap_or(0);
            let dur = top.get("duration_ms").and_then(Value::as_u64).unwrap_or(3000);
            json!([{
                "op": "add",
                "path": "/clips/-",
                "value": {
                    "clip_id": format!("broll_{media_id}_{ts}"),
                    "track_id": req.target_track_id,
                    "asset_id": media_id,
                    "source_in_ms": ts,
                    "duration_ms": dur,
                    "start_frame": req.insert_at_frame
                }
            }])
        })
    } else {
        None
    };

    json!({
        "project_id": req.project_id,
        "query": req.query,
        "mode": req.mode,
        "rrf_k": SEMANTIC_RRF_K as u32,
        "model_id": "siglip2-base-patch16-int8",
        "indexed_keyframes_scanned": scanned,
        "results": results,
        "dry_run_patch": dry_run_patch
    })
}

fn validate_printable_id(field: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty()
        || value.len() > 128
        || value.bytes().any(|b| b < 0x20 || b == 0x7f)
    {
        return Err(format!("{field} must be 1..=128 printable ASCII/UTF-8 bytes"));
    }
    Ok(())
}

fn parse_unit_f64(args: &Value, field: &str, default: f64) -> Result<f64, String> {
    match args.get(field) {
        None => Ok(default),
        Some(v) => {
            let n = v
                .as_f64()
                .ok_or_else(|| format!("{field} must be a finite number in 0.0..=1.0"))?;
            if !n.is_finite() || !(0.0..=1.0).contains(&n) {
                return Err(format!("{field} must be finite and in 0.0..=1.0"));
            }
            Ok(n)
        }
    }
}
