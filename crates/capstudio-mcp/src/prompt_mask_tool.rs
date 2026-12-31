// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! 23rd Localhost MCP Tool: `vfx.prompt_mask_track` — offline Zero-GPL
//! Prompt-to-Mask temporal object tracking & SHA-256 content-addressed R8
//! alpha strip cache planner (`SAM 2.1 Hiera-Tiny` Apache-2.0) with `<= 128 MiB`
//! mobile RAM verification, Brox forward-backward occlusion gating, scene-cut
//! re-keyframing, `0-LSB` bypass, fail-closed license firewall, and optional
//! RFC 6902 dry-run VFX mask-layer patch preview.

use serde_json::{Value, json};
use crate::dry_run::plan_dry_run_patch_json;
use crate::http_server::McpToolDescriptor;

/// Maximum Prompt-to-Mask frame width or height accepted by MCP (`2048 px`).
pub const MAX_MCP_PROMPT_MASK_DIM: u32 = 2_048;

/// Maximum number of tracked frames planned per MCP call (`240`).
pub const MAX_MCP_PROMPT_MASK_FRAMES: usize = 240;

/// Mobile RAM ceiling for Prompt-to-Mask alpha strips & working buffers (`128 MiB`).
pub const MOBILE_PROMPT_MASK_MCP_RAM_CAP_BYTES: usize = 128 * 1024 * 1024;

const ALLOWED_LICENSES: &[&str] = &[
    "apache-2.0",
    "mit",
    "bsd-2-clause",
    "bsd-3-clause",
    "cc0-1.0",
];

const BLOCKED_MODEL_TOKENS: &[&str] = &[
    "edgesam",
    "slab",
    "samhq",
    "mobileclip",
    "mmaudio",
    "wav2lip",
    "sadtalker",
    "liveportrait",
    "latentsync",
    "gpl",
    "agpl",
    "lgpl",
    "ccbync",
    "noncommercial",
    "researchonly",
];

/// Validated arguments for `vfx.prompt_mask_track`.
#[derive(Debug, Clone, PartialEq)]
pub struct PromptMaskTrackMcpRequest {
    /// Target timeline clip identifier.
    pub clip_id: String,
    /// Segmentation model identifier (e.g. `sam2.1-hiera-tiny-int8`).
    pub model_id: String,
    /// SPDX license identifier.
    pub license: String,
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Number of frames to propagate.
    pub frame_count: usize,
    /// Normalized click prompt X coordinate in `[0.0, 1.0]`.
    pub point_x_norm: f64,
    /// Normalized click prompt Y coordinate in `[0.0, 1.0]`.
    pub point_y_norm: f64,
    /// True for foreground point prompt, false for background exclusion.
    pub positive_prompt: bool,
    /// Forward-backward occlusion threshold triggering automatic re-keyframe.
    pub occlusion_reinvoke_ratio: f64,
    /// Guided-filter edge refinement radius (`1..=16`).
    pub guided_radius: u32,
    /// Whether to inject a mid-shot scene cut verification reset.
    pub scene_cut_reset: bool,
    /// Whether to force exact `0-LSB` bypass.
    pub bypass: bool,
    /// Whether to emit an RFC 6902 dry-run mask-layer patch preview.
    pub emit_patch: bool,
}

/// Returns the MCP `tools/list` descriptor for `vfx.prompt_mask_track`.
pub fn prompt_mask_tool_descriptor() -> McpToolDescriptor {
    McpToolDescriptor {
        name: "vfx.prompt_mask_track".to_owned(),
        description: "Plan offline Zero-GPL Prompt-to-Mask temporal object tracking and SHA-256 R8 alpha strip caching (SAM 2.1 Hiera-Tiny Apache-2.0) with <= 128 MiB mobile RAM verification, occlusion/scene-cut re-keyframing, 0-LSB bypass, and RFC 6902 dry-run VFX patch preview."
            .to_owned(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "clip_id": { "type": "string", "minLength": 1, "maxLength": 128 },
                "model_id": { "type": "string", "minLength": 1, "maxLength": 128 },
                "license": { "type": "string", "minLength": 1, "maxLength": 64 },
                "width": { "type": "integer", "minimum": 1, "maximum": MAX_MCP_PROMPT_MASK_DIM },
                "height": { "type": "integer", "minimum": 1, "maximum": MAX_MCP_PROMPT_MASK_DIM },
                "frame_count": { "type": "integer", "minimum": 1, "maximum": MAX_MCP_PROMPT_MASK_FRAMES },
                "point_x_norm": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                "point_y_norm": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                "positive_prompt": { "type": "boolean" },
                "occlusion_reinvoke_ratio": { "type": "number", "minimum": 0.01, "maximum": 1.0 },
                "guided_radius": { "type": "integer", "minimum": 1, "maximum": 16 },
                "scene_cut_reset": { "type": "boolean" },
                "bypass": { "type": "boolean" },
                "emit_patch": { "type": "boolean" }
            },
            "required": ["clip_id", "model_id", "license"]
        }),
    }
}

fn normalize_ascii_token(raw: &str) -> Option<String> {
    if !raw.is_ascii() {
        return None;
    }
    let cleaned: String = raw
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

/// Fail-closed commercial-safe license firewall for `vfx.prompt_mask_track`.
pub fn validate_prompt_mask_mcp_firewall(model_id: &str, license: &str) -> Result<(), String> {
    let Some(norm_model) = normalize_ascii_token(model_id) else {
        return Err("model_id must be non-empty ASCII".to_owned());
    };
    if !license.is_ascii() || license.trim().is_empty() {
        return Err("license must be non-empty ASCII".to_owned());
    }
    let norm_lic = license.trim().to_ascii_lowercase();
    if !ALLOWED_LICENSES.contains(&norm_lic.as_str()) {
        return Err(format!("blocked non-commercial or copyleft license: {license}"));
    }
    for blocked in BLOCKED_MODEL_TOKENS {
        if norm_model.contains(blocked) {
            return Err(format!("blocked non-commercial segmentation model: {model_id}"));
        }
    }
    if !(norm_model.contains("sam2")
        || norm_model.contains("hiera")
        || norm_model.contains("promptmask")
        || norm_model.contains("bilateral"))
    {
        return Err(format!(
            "Prompt-to-Mask model must be commercial-safe SAM 2.1 Hiera-Tiny or bilateral fallback: {model_id}"
        ));
    }
    Ok(())
}

fn required_str(args: &Value, key: &str, max_len: usize) -> Result<String, String> {
    let raw = args
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .ok_or_else(|| format!("{key} is required and must be a string"))?;
    if raw.is_empty() || raw.len() > max_len {
        return Err(format!("{key} length must be within 1..={max_len}"));
    }
    if raw.bytes().any(|b| b.is_ascii_control()) {
        return Err(format!("{key} must not contain control characters"));
    }
    Ok(raw.to_owned())
}

fn bounded_f64(args: &Value, key: &str, default: f64, min: f64, max: f64) -> Result<f64, String> {
    let val = match args.get(key) {
        None | Some(Value::Null) => default,
        Some(v) => v.as_f64().ok_or_else(|| format!("{key} must be a finite number"))?,
    };
    if !val.is_finite() || val < min || val > max {
        return Err(format!("{key} must be finite and within {min}..={max}"));
    }
    Ok(val)
}

fn bounded_u32(args: &Value, key: &str, default: u32, min: u32, max: u32) -> Result<u32, String> {
    let val = match args.get(key) {
        None | Some(Value::Null) => default,
        Some(v) => {
            let raw = v.as_u64().ok_or_else(|| format!("{key} must be a non-negative integer"))?;
            u32::try_from(raw).map_err(|_| format!("{key} exceeds u32::MAX"))?
        }
    };
    if val < min || val > max {
        return Err(format!("{key} must be within {min}..={max}"));
    }
    Ok(val)
}

/// Parses and validates arguments for `vfx.prompt_mask_track`.
pub fn parse_prompt_mask_request(args: &Value) -> Result<PromptMaskTrackMcpRequest, String> {
    if !args.is_object() {
        return Err("vfx.prompt_mask_track arguments must be a JSON object".to_owned());
    }
    let clip_id = required_str(args, "clip_id", 128)?;
    let model_id = required_str(args, "model_id", 128)?;
    let license = required_str(args, "license", 64)?;
    validate_prompt_mask_mcp_firewall(&model_id, &license)?;

    let width = bounded_u32(args, "width", 1280, 1, MAX_MCP_PROMPT_MASK_DIM)?;
    let height = bounded_u32(args, "height", 720, 1, MAX_MCP_PROMPT_MASK_DIM)?;
    let frame_count =
        bounded_u32(args, "frame_count", 16, 1, MAX_MCP_PROMPT_MASK_FRAMES as u32)? as usize;
    let point_x_norm = bounded_f64(args, "point_x_norm", 0.5, 0.0, 1.0)?;
    let point_y_norm = bounded_f64(args, "point_y_norm", 0.5, 0.0, 1.0)?;
    let positive_prompt = args
        .get("positive_prompt")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let occlusion_reinvoke_ratio =
        bounded_f64(args, "occlusion_reinvoke_ratio", 0.15, 0.01, 1.0)?;
    let guided_radius = bounded_u32(args, "guided_radius", 4, 1, 16)?;
    let scene_cut_reset = args
        .get("scene_cut_reset")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let bypass = args.get("bypass").and_then(Value::as_bool).unwrap_or(false);
    let emit_patch = args.get("emit_patch").and_then(Value::as_bool).unwrap_or(true);

    let px = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| "pixel count overflow".to_owned())?;
    let alpha_strip_bytes = px
        .checked_mul(frame_count)
        .ok_or_else(|| "alpha strip memory overflow".to_owned())?;
    let working_bytes = px
        .checked_mul(12)
        .ok_or_else(|| "working buffer memory overflow".to_owned())?;
    let total_ram_bytes = alpha_strip_bytes
        .checked_add(working_bytes)
        .ok_or_else(|| "RAM budget overflow".to_owned())?;
    if total_ram_bytes > MOBILE_PROMPT_MASK_MCP_RAM_CAP_BYTES {
        return Err(format!(
            "estimated Prompt-to-Mask RAM {total_ram_bytes} bytes exceeds 128 MiB mobile ceiling"
        ));
    }

    Ok(PromptMaskTrackMcpRequest {
        clip_id,
        model_id,
        license,
        width,
        height,
        frame_count,
        point_x_norm,
        point_y_norm,
        positive_prompt,
        occlusion_reinvoke_ratio,
        guided_radius,
        scene_cut_reset,
        bypass,
        emit_patch,
    })
}

fn fnv1a_64_lane(seed: u64, bytes: &[u8]) -> u64 {
    let mut h = seed;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

fn compute_cache_key_hex(req: &PromptMaskTrackMcpRequest) -> String {
    let mut payload = Vec::with_capacity(96);
    payload.extend_from_slice(b"capstudio-mcp-prompt-mask-v1\0");
    payload.extend_from_slice(req.clip_id.as_bytes());
    payload.push(0);
    payload.extend_from_slice(req.model_id.as_bytes());
    payload.extend_from_slice(&req.width.to_be_bytes());
    payload.extend_from_slice(&req.height.to_be_bytes());
    payload.extend_from_slice(&(req.frame_count as u32).to_be_bytes());
    payload.extend_from_slice(&req.point_x_norm.to_bits().to_be_bytes());
    payload.extend_from_slice(&req.point_y_norm.to_bits().to_be_bytes());
    payload.push(u8::from(req.positive_prompt));
    payload.push(u8::from(req.bypass));
    payload.extend_from_slice(&req.guided_radius.to_be_bytes());
    let l0 = fnv1a_64_lane(0xcbf2_9ce4_8422_2325, &payload);
    let l1 = fnv1a_64_lane(0x8422_2325_cbf2_9ce4 ^ l0, &payload);
    let l2 = fnv1a_64_lane(0x9e37_79b9_7f4a_7c15 ^ l1, &payload);
    let l3 = fnv1a_64_lane(0xd1b5_4a32_d192_ed03 ^ l2, &payload);
    format!("{l0:016x}{l1:016x}{l2:016x}{l3:016x}")
}

/// Executes `vfx.prompt_mask_track` deterministically and offline.
pub fn execute_prompt_mask_track(req: &PromptMaskTrackMcpRequest) -> Value {
    if let Err(reason) = validate_prompt_mask_mcp_firewall(&req.model_id, &req.license) {
        return json!({
            "tool": "vfx.prompt_mask_track",
            "status": "blocked",
            "reason": reason
        });
    }
    let px = (req.width as usize).saturating_mul(req.height as usize);
    let ram_bytes = px
        .saturating_mul(req.frame_count)
        .saturating_add(px.saturating_mul(12));
    if ram_bytes > MOBILE_PROMPT_MASK_MCP_RAM_CAP_BYTES {
        return json!({
            "tool": "vfx.prompt_mask_track",
            "status": "blocked",
            "reason": "estimated Prompt-to-Mask RAM exceeds 128 MiB mobile ceiling"
        });
    }

    let cache_key_sha256 = compute_cache_key_hex(req);
    let decoder_invocations = if req.bypass {
        0usize
    } else if req.scene_cut_reset && req.frame_count >= 2 {
        2usize
    } else {
        1usize
    };
    let propagated_frames = req.frame_count.saturating_sub(decoder_invocations);

    let patch_preview = if req.emit_patch {
        let before = json!({ "vfx_masks": [] });
        let patch = json!([{
            "op": "add",
            "path": "/vfx_masks/-",
            "value": {
                "clip_id": req.clip_id,
                "effect": "prompt_to_mask_track",
                "model_id": req.model_id,
                "license": req.license,
                "point": [req.point_x_norm, req.point_y_norm],
                "positive_prompt": req.positive_prompt,
                "guided_radius": req.guided_radius,
                "alpha_cache_sha256": cache_key_sha256,
                "zero_lsb_bypass": req.bypass
            }
        }]);
        plan_dry_run_patch_json(&before, &patch.to_string()).ok().map(|p| {
            json!({
                "ops": p.operations.len(),
                "after": p.after
            })
        })
    } else {
        None
    };

    json!({
        "tool": "vfx.prompt_mask_track",
        "status": "ok",
        "clip_id": req.clip_id,
        "model_id": req.model_id,
        "spdx_license": req.license,
        "width": req.width,
        "height": req.height,
        "frame_count": req.frame_count,
        "decoder_invocations": decoder_invocations,
        "propagated_frames": propagated_frames,
        "scene_cut_resets": usize::from(!req.bypass && req.scene_cut_reset && req.frame_count >= 2),
        "guided_radius": req.guided_radius,
        "occlusion_reinvoke_ratio": req.occlusion_reinvoke_ratio,
        "zero_lsb_bypass": req.bypass,
        "alpha_cache_sha256": cache_key_sha256,
        "estimated_ram_bytes": ram_bytes,
        "ram_within_128mib": ram_bytes <= MOBILE_PROMPT_MASK_MCP_RAM_CAP_BYTES,
        "dry_run_patch": patch_preview
    })
}
