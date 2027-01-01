// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Localhost MCP tool `ai.nextgen_onnx_plan` (26th studio tool) exposing
//! offline unified 2027 & Post-2027 ONNX sequential LRU residency planning
//! (`SigLIP 2`, `SAM 2.1 Hiera-Tiny`, `Video Depth Anything Small`, `HTDemucs`,
//! `Voxtral Mini 4B Realtime`, `gsplat`, `MuseTalk 1.5`) under the `<= 128 MiB`
//! mobile RAM ceiling, strict commercial-safe positive model-family firewall,
//! `0-LSB` bypass, and optional RFC 6902 dry-run pipeline patch preview.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::http_server::McpToolDescriptor;

/// Hard mobile RAM ceiling in MiB (`128 MiB`).
pub const ONNX_MCP_RAM_CEILING_MIB: u32 = 128;

/// Maximum stages accepted per MCP pipeline planning request (`16`).
pub const MAX_MCP_ONNX_STAGES: usize = 16;

const ALLOWED_SPDX: &[&str] = &["apache20", "mit", "bsd2clause", "bsd3clause", "cc010"];
const BANNED_TOKENS: &[&str] = &[
    "mobileclip",
    "edgesam",
    "slab10",
    "mmaudio",
    "audiocraft",
    "musicgen",
    "wav2lip",
    "sadtalker",
    "liveportrait",
    "latentsync",
    "inria3dgs",
    "depthanythingv2base",
    "depthanythingv2large",
    "depthanythingv2giant",
    "videodepthanythingbase",
    "videodepthanythinglarge",
    "gpl",
    "agpl",
    "lgpl",
    "ccbync",
    "noncommercial",
    "researchonly",
];

/// Single validated ONNX stage in `ai.nextgen_onnx_plan`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NextGenOnnxMcpStage {
    /// Commercial-safe model identifier.
    pub model_id: String,
    /// Declared SPDX license.
    pub license: String,
    /// Estimated peak session RAM in MiB (`1..=128`).
    pub ram_mib: u32,
}

/// Validated request payload for `ai.nextgen_onnx_plan`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NextGenOnnxPlanMcpRequest {
    /// Target pipeline identifier (RFC 6901 sanitized).
    pub pipeline_id: String,
    /// Mobile RAM ceiling in MiB (`1..=128`).
    pub ram_ceiling_mib: u32,
    /// Ordered stages to schedule sequentially (`1..=16`).
    pub stages: Vec<NextGenOnnxMcpStage>,
    /// When true, guarantees exact `0-LSB` bypass with zero model loads.
    pub bypass: bool,
    /// Whether to emit an RFC 6902 dry-run patch preview.
    pub emit_patch: bool,
}

fn norm_ascii_token(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// Fail-closed commercial-safe positive model-family firewall returning canonical RAM MiB.
pub fn validate_nextgen_onnx_mcp_stage(model_id: &str, license: &str) -> Result<u32, String> {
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
                "blocked non-commercial or GPL ONNX model/license: {model_id} ({license})"
            ));
        }
    }
    if !ALLOWED_SPDX.contains(&norm_lic.as_str()) {
        return Err(format!(
            "unapproved SPDX license for ONNX model {model_id}: {license}"
        ));
    }

    let default_ram = if norm_id.contains("siglip2") {
        118
    } else if norm_id.contains("sam21") && norm_id.contains("hieratiny") {
        96
    } else if (norm_id.contains("videodepthanything") || norm_id.contains("depthanythingv2"))
        && norm_id.contains("small")
    {
        88
    } else if norm_id.contains("htdemucs") || norm_id.contains("demucsv4") {
        112
    } else if norm_id.contains("voxtral") && norm_id.contains("realtime") {
        118
    } else if norm_id.contains("gsplat") {
        96
    } else if norm_id.contains("musetalk") {
        116
    } else {
        return Err(format!(
            "unapproved ONNX model family outside commercial-safe allowlist: {model_id}"
        ));
    };
    Ok(default_ram)
}

/// Returns the MCP tool descriptor for `ai.nextgen_onnx_plan`.
pub fn nextgen_onnx_tool_descriptor() -> McpToolDescriptor {
    McpToolDescriptor {
        name: "ai.nextgen_onnx_plan".to_owned(),
        description: "Plan sequential LRU ONNX model residency across commercial-safe 2027 & Post-2027 INT8 adapters (SigLIP 2, SAM 2.1 Hiera-Tiny, Video Depth Anything Small, HTDemucs, Voxtral Realtime, gsplat, MuseTalk) under the <= 128 MiB mobile RAM ceiling with 0-LSB bypass and optional RFC 6902 dry-run patch.".to_owned(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "pipeline_id": { "type": "string", "minLength": 1, "maxLength": 128 },
                "ram_ceiling_mib": { "type": "integer", "minimum": 1, "maximum": 128 },
                "stages": {
                    "type": "array",
                    "minItems": 1,
                    "maxItems": 16,
                    "items": {
                        "type": "object",
                        "properties": {
                            "model_id": { "type": "string" },
                            "license": { "type": "string" },
                            "ram_mib": { "type": "integer", "minimum": 1, "maximum": 128 }
                        },
                        "required": ["model_id"]
                    }
                },
                "bypass": { "type": "boolean" },
                "emit_patch": { "type": "boolean" }
            },
            "required": ["pipeline_id"]
        }),
    }
}

/// Parses and fail-closed validates an `ai.nextgen_onnx_plan` MCP request.
pub fn parse_nextgen_onnx_request(args: &Value) -> Result<NextGenOnnxPlanMcpRequest, String> {
    if !args.is_object() {
        return Err("arguments must be a JSON object".to_owned());
    }
    let pipeline_id = args
        .get("pipeline_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| {
            !s.is_empty()
                && s.len() <= 128
                && s.is_ascii()
                && !s.contains('/')
                && !s.contains('~')
                && !s.bytes().any(|b| b.is_ascii_control())
        })
        .ok_or_else(|| {
            "pipeline_id must be a non-empty ASCII string (<= 128 bytes) without '/', '~', or control chars".to_owned()
        })?
        .to_owned();

    let ram_ceiling_mib = match args.get("ram_ceiling_mib") {
        None | Some(Value::Null) => ONNX_MCP_RAM_CEILING_MIB,
        Some(v) => {
            let raw = v
                .as_u64()
                .ok_or_else(|| "ram_ceiling_mib must be a positive integer".to_owned())?;
            let mib = u32::try_from(raw).map_err(|_| "ram_ceiling_mib exceeds u32".to_owned())?;
            if mib == 0 || mib > ONNX_MCP_RAM_CEILING_MIB {
                return Err(format!(
                    "ram_ceiling_mib ({mib}) exceeds mobile ceiling ({ONNX_MCP_RAM_CEILING_MIB} MiB)"
                ));
            }
            mib
        }
    };

    let stages = match args.get("stages") {
        None | Some(Value::Null) => vec![
            NextGenOnnxMcpStage {
                model_id: "siglip2-base-patch16-int8".to_owned(),
                license: "Apache-2.0".to_owned(),
                ram_mib: 118,
            },
            NextGenOnnxMcpStage {
                model_id: "sam2.1-hiera-tiny-int8".to_owned(),
                license: "Apache-2.0".to_owned(),
                ram_mib: 96,
            },
            NextGenOnnxMcpStage {
                model_id: "video-depth-anything-small-int8".to_owned(),
                license: "Apache-2.0".to_owned(),
                ram_mib: 88,
            },
        ],
        Some(v) => {
            let arr = v
                .as_array()
                .ok_or_else(|| "stages must be an array of stage objects".to_owned())?;
            if arr.is_empty() || arr.len() > MAX_MCP_ONNX_STAGES {
                return Err(format!(
                    "stages must contain 1..={MAX_MCP_ONNX_STAGES} entries"
                ));
            }
            let mut out = Vec::with_capacity(arr.len());
            for item in arr {
                let model_id = item
                    .get("model_id")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "each stage requires string model_id".to_owned())?
                    .to_owned();
                let license = item
                    .get("license")
                    .and_then(Value::as_str)
                    .unwrap_or("Apache-2.0")
                    .to_owned();
                let default_ram = validate_nextgen_onnx_mcp_stage(&model_id, &license)?;
                let ram_mib = match item.get("ram_mib") {
                    None | Some(Value::Null) => default_ram,
                    Some(rv) => {
                        let raw = rv
                            .as_u64()
                            .ok_or_else(|| "stage ram_mib must be a positive integer".to_owned())?;
                        u32::try_from(raw).map_err(|_| "stage ram_mib exceeds u32".to_owned())?
                    }
                };
                if ram_mib == 0 || ram_mib > ram_ceiling_mib {
                    return Err(format!(
                        "stage {model_id} RAM ({ram_mib} MiB) exceeds ceiling ({ram_ceiling_mib} MiB)"
                    ));
                }
                out.push(NextGenOnnxMcpStage {
                    model_id,
                    license,
                    ram_mib,
                });
            }
            out
        }
    };

    for st in &stages {
        if st.ram_mib > ram_ceiling_mib {
            return Err(format!(
                "stage {} RAM ({} MiB) exceeds ceiling ({ram_ceiling_mib} MiB)",
                st.model_id, st.ram_mib
            ));
        }
    }

    let bypass = args.get("bypass").and_then(Value::as_bool).unwrap_or(false);
    let emit_patch = args
        .get("emit_patch")
        .and_then(Value::as_bool)
        .unwrap_or(true);

    Ok(NextGenOnnxPlanMcpRequest {
        pipeline_id,
        ram_ceiling_mib,
        stages,
        bypass,
        emit_patch,
    })
}

/// Executes deterministic sequential LRU planning and optional RFC 6902 dry-run patch preview.
pub fn execute_nextgen_onnx_plan(req: &NextGenOnnxPlanMcpRequest) -> Value {
    let pid = req.pipeline_id.trim();
    if pid.is_empty() || pid.len() > 128 || !pid.is_ascii() || pid.contains('/') || pid.contains('~') || pid.bytes().any(|b| b.is_ascii_control()) {
        return json!({ "ok": false, "error": "invalid pipeline_id (RFC 6901 guard)" });
    }
    if req.ram_ceiling_mib == 0 || req.ram_ceiling_mib > ONNX_MCP_RAM_CEILING_MIB || req.stages.is_empty() || req.stages.len() > MAX_MCP_ONNX_STAGES {
        return json!({ "ok": false, "error": "invalid ram_ceiling_mib or stages count" });
    }
    for st in &req.stages {
        if let Err(e) = validate_nextgen_onnx_mcp_stage(&st.model_id, &st.license) {
            return json!({ "ok": false, "error": e });
        }
        if st.ram_mib == 0 || st.ram_mib > req.ram_ceiling_mib {
            return json!({ "ok": false, "error": "stage ram_mib exceeds ram_ceiling_mib" });
        }
    }
    let mut lru: Vec<(String, u32)> = Vec::new();
    let mut resident: u32 = 0;
    let mut peak: u32 = 0;
    let mut evictions: usize = 0;
    let mut hits: usize = 0;
    let mut steps: Vec<Value> = Vec::new();

    if !req.bypass {
        for (idx, st) in req.stages.iter().enumerate() {
            let mut evicted = Vec::new();
            let hit = if let Some(pos) = lru.iter().position(|(m, _)| m == &st.model_id) {
                let entry = lru.remove(pos);
                lru.push(entry);
                hits += 1;
                true
            } else {
                while resident.saturating_add(st.ram_mib) > req.ram_ceiling_mib {
                    if let Some((ev_m, ev_r)) = lru.first().cloned() {
                        lru.remove(0);
                        resident = resident.saturating_sub(ev_r);
                        evicted.push(ev_m);
                        evictions += 1;
                    } else {
                        break;
                    }
                }
                lru.push((st.model_id.clone(), st.ram_mib));
                resident = resident.saturating_add(st.ram_mib);
                false
            };
            peak = peak.max(resident);
            steps.push(json!({
                "step_index": idx,
                "model_id": st.model_id,
                "license": st.license,
                "ram_mib": st.ram_mib,
                "cache_hit": hit,
                "evicted_models": evicted,
                "resident_after_mib": resident
            }));
        }
    }

    let dry_run_patch = if req.emit_patch && !req.bypass {
        json!([
            {
                "op": "add",
                "path": format!("/onnx_pipelines/{}", req.pipeline_id),
                "value": {
                    "ram_ceiling_mib": req.ram_ceiling_mib,
                    "peak_ram_mib": peak,
                    "total_evictions": evictions,
                    "steps": steps
                }
            }
        ])
    } else {
        json!([])
    };

    json!({
        "pipeline_id": req.pipeline_id,
        "ram_ceiling_mib": req.ram_ceiling_mib,
        "peak_ram_mib": peak,
        "within_mobile_ram_cap": peak <= req.ram_ceiling_mib,
        "stage_count": steps.len(),
        "total_evictions": evictions,
        "total_cache_hits": hits,
        "zero_lsb_bypass": req.bypass,
        "offline_only": true,
        "steps": steps,
        "dry_run_patch": dry_run_patch
    })
}
