// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! 22nd Localhost MCP Tool: `vfx.cine_focus_relight` — offline Zero-GPL
//! keyframed CineFocus rack-focus bokeh & 3x3 Sobel depth-normal virtual
//! relighting planner (`Video Depth Anything Small` / `Depth Anything V2 Small`
//! Apache-2.0) with `<= 32 MiB` mobile VRAM verification, `0-LSB` bypass,
//! fail-closed license firewall, and optional RFC 6902 dry-run VFX patch preview.

use serde_json::{Value, json};

use crate::dry_run::plan_dry_run_patch_json;
use crate::http_server::McpToolDescriptor;

/// Maximum CineFocus frame width or height accepted by MCP (`4096 px`).
pub const MAX_MCP_CINE_FOCUS_DIM: u32 = 4_096;

/// Maximum number of rack-focus frames planned per MCP call (`240`).
pub const MAX_MCP_CINE_FOCUS_FRAMES: usize = 240;

/// Mobile VRAM ceiling for CineFocus buffers (`32 MiB`).
pub const MOBILE_CINE_FOCUS_MCP_VRAM_CAP_BYTES: usize = 32 * 1024 * 1024;

const ALLOWED_LICENSES: &[&str] = &[
    "apache-2.0",
    "mit",
    "bsd-2-clause",
    "bsd-3-clause",
    "cc0-1.0",
];

const BLOCKED_MODEL_TOKENS: &[&str] = &[
    "depthanythingv2base",
    "depthanythingv2large",
    "depthanythingv2giant",
    "videodepthanythingbase",
    "videodepthanythinglarge",
    "videodepthanythinggiant",
    "mobileclip",
    "edgesam",
    "mmaudio",
    "wav2lip",
    "gpl",
    "agpl",
    "lgpl",
    "ccbync",
    "noncommercial",
    "researchonly",
];

/// Validated arguments for `vfx.cine_focus_relight`.
#[derive(Debug, Clone, PartialEq)]
pub struct CineFocusMcpRequest {
    /// Target timeline clip identifier.
    pub clip_id: String,
    /// Depth estimation model identifier.
    pub model_id: String,
    /// SPDX license identifier.
    pub license: String,
    /// Output width in pixels.
    pub width: u32,
    /// Output height in pixels.
    pub height: u32,
    /// Frame count for the rack-focus trajectory.
    pub frame_count: usize,
    /// Starting focal depth in `[0.0, 1.0]`.
    pub start_focus_depth: f64,
    /// Ending focal depth in `[0.0, 1.0]`.
    pub end_focus_depth: f64,
    /// Lens aperture f-stop in `[0.7, 32.0]`.
    pub aperture_fstop: f64,
    /// Directional key-light azimuth in degrees (`[-180.0, 360.0]`).
    pub light_azimuth_deg: f64,
    /// Virtual relighting blend intensity in `[0.0, 2.0]`.
    pub relight_intensity: f64,
    /// Whether to force exact `0-LSB` bypass.
    pub bypass: bool,
    /// Whether to emit an RFC 6902 dry-run VFX track patch preview.
    pub emit_patch: bool,
}

/// Returns the MCP `tools/list` descriptor for `vfx.cine_focus_relight`.
pub fn cine_focus_tool_descriptor() -> McpToolDescriptor {
    McpToolDescriptor {
        name: "vfx.cine_focus_relight".to_owned(),
        description: "Plan offline Zero-GPL CineFocus keyframed rack-focus bokeh and Sobel depth-normal virtual relighting (Video Depth Anything Small Apache-2.0) with <= 32 MiB mobile VRAM verification, 0-LSB bypass, and RFC 6902 dry-run VFX patch preview."
            .to_owned(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "clip_id": { "type": "string", "minLength": 1, "maxLength": 128 },
                "model_id": { "type": "string", "minLength": 1, "maxLength": 128 },
                "license": { "type": "string", "minLength": 1, "maxLength": 64 },
                "width": { "type": "integer", "minimum": 1, "maximum": MAX_MCP_CINE_FOCUS_DIM },
                "height": { "type": "integer", "minimum": 1, "maximum": MAX_MCP_CINE_FOCUS_DIM },
                "frame_count": { "type": "integer", "minimum": 1, "maximum": MAX_MCP_CINE_FOCUS_FRAMES },
                "start_focus_depth": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                "end_focus_depth": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                "aperture_fstop": { "type": "number", "minimum": 0.7, "maximum": 32.0 },
                "light_azimuth_deg": { "type": "number", "minimum": -180.0, "maximum": 360.0 },
                "relight_intensity": { "type": "number", "minimum": 0.0, "maximum": 2.0 },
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

/// Fail-closed commercial-safe license firewall for `vfx.cine_focus_relight`.
pub fn validate_cine_focus_mcp_firewall(model_id: &str, license: &str) -> Result<(), String> {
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
            return Err(format!("blocked non-commercial depth model: {model_id}"));
        }
    }
    if !(norm_model.contains("small") || norm_model.contains("tiny") || norm_model.contains("cinefocus")) {
        return Err(format!(
            "CineFocus depth model must be a commercial-safe Small/Tiny variant: {model_id}"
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

/// Parses and validates arguments for `vfx.cine_focus_relight`.
pub fn parse_cine_focus_request(args: &Value) -> Result<CineFocusMcpRequest, String> {
    if !args.is_object() {
        return Err("vfx.cine_focus_relight arguments must be a JSON object".to_owned());
    }
    let clip_id = required_str(args, "clip_id", 128)?;
    let model_id = required_str(args, "model_id", 128)?;
    let license = required_str(args, "license", 64)?;
    validate_cine_focus_mcp_firewall(&model_id, &license)?;

    let width = bounded_u32(args, "width", 1920, 1, MAX_MCP_CINE_FOCUS_DIM)?;
    let height = bounded_u32(args, "height", 1080, 1, MAX_MCP_CINE_FOCUS_DIM)?;
    let frame_count = bounded_u32(args, "frame_count", 12, 1, MAX_MCP_CINE_FOCUS_FRAMES as u32)? as usize;
    let start_focus_depth = bounded_f64(args, "start_focus_depth", 0.25, 0.0, 1.0)?;
    let end_focus_depth = bounded_f64(args, "end_focus_depth", 0.78, 0.0, 1.0)?;
    let aperture_fstop = bounded_f64(args, "aperture_fstop", 2.0, 0.7, 32.0)?;
    let light_azimuth_deg = bounded_f64(args, "light_azimuth_deg", 45.0, -180.0, 360.0)?;
    let relight_intensity = bounded_f64(args, "relight_intensity", 0.55, 0.0, 2.0)?;
    let bypass = args.get("bypass").and_then(Value::as_bool).unwrap_or(false);
    let emit_patch = args.get("emit_patch").and_then(Value::as_bool).unwrap_or(true);

    let vram_bytes = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(16))
        .ok_or_else(|| "VRAM calculation overflow".to_owned())?;
    if vram_bytes > MOBILE_CINE_FOCUS_MCP_VRAM_CAP_BYTES {
        return Err(format!(
            "estimated CineFocus VRAM {vram_bytes} bytes exceeds 32 MiB mobile ceiling"
        ));
    }

    Ok(CineFocusMcpRequest {
        clip_id,
        model_id,
        license,
        width,
        height,
        frame_count,
        start_focus_depth,
        end_focus_depth,
        aperture_fstop,
        light_azimuth_deg,
        relight_intensity,
        bypass,
        emit_patch,
    })
}

/// Executes `vfx.cine_focus_relight` deterministically and offline.
pub fn execute_cine_focus_relight(req: &CineFocusMcpRequest) -> Value {
    if let Err(reason) = validate_cine_focus_mcp_firewall(&req.model_id, &req.license) {
        return json!({
            "tool": "vfx.cine_focus_relight",
            "status": "blocked",
            "reason": reason
        });
    }
    let vram_bytes = (req.width as usize)
        .saturating_mul(req.height as usize)
        .saturating_mul(16);
    let zero_lsb_bypass =
        req.bypass || (req.aperture_fstop >= 32.0 && req.relight_intensity <= 0.0);

    let dry_run_patch = if req.emit_patch {
        let before = json!({
            "clip_id": req.clip_id,
            "vfx_cine_focus": null
        });
        let patch_ops = json!([
            {
                "op": "replace",
                "path": "/vfx_cine_focus",
                "value": {
                    "model_id": req.model_id,
                    "license": req.license,
                    "start_focus_depth": req.start_focus_depth,
                    "end_focus_depth": req.end_focus_depth,
                    "aperture_fstop": req.aperture_fstop,
                    "light_azimuth_deg": req.light_azimuth_deg,
                    "relight_intensity": req.relight_intensity,
                    "frame_count": req.frame_count,
                    "zero_lsb_bypass": zero_lsb_bypass
                }
            }
        ]);
        plan_dry_run_patch_json(&before, &patch_ops.to_string())
            .ok()
            .and_then(|preview| serde_json::to_value(preview).ok())
    } else {
        None
    };

    json!({
        "tool": "vfx.cine_focus_relight",
        "status": "planned",
        "clip_id": req.clip_id,
        "model_id": req.model_id,
        "spdx_license": req.license,
        "frame_count": req.frame_count,
        "start_focus_depth": req.start_focus_depth,
        "end_focus_depth": req.end_focus_depth,
        "aperture_fstop": req.aperture_fstop,
        "light_azimuth_deg": req.light_azimuth_deg,
        "relight_intensity": req.relight_intensity,
        "vram_bytes": vram_bytes,
        "vram_within_mobile_cap": vram_bytes <= MOBILE_CINE_FOCUS_MCP_VRAM_CAP_BYTES,
        "zero_lsb_bypass": zero_lsb_bypass,
        "dry_run_patch": dry_run_patch
    })
}
