// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! 28th localhost MCP tool: `scene.render_3d_relight` — Real-time 3D/4D Gaussian
//! Splatting virtual studio relighting & parabolic `flyTo` camera rig planner
//! (`gsplat` Apache-2.0, `<= 128 MiB` VRAM, `100+ FPS` budget, RFC 6901 `scene_id`
//! sanitization, exact `0-LSB` bypass, and RFC 6902 dry-run patch preview).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::McpError;
use crate::http_server::McpToolDescriptor;

/// Maximum mobile VRAM budget for 3DGS virtual studio relighting (MiB).
pub const MCP_RENDER_3D_RELIGHT_MAX_VRAM_MIB: u32 = 128;

/// Validated request for `scene.render_3d_relight`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Render3dRelightToolRequest {
    /// Target 3D studio scene identifier.
    pub scene_id: String,
    /// Commercial-safe 3DGS model identifier (`gsplat*`, `open-3dgs*`).
    pub model_id: String,
    /// SPDX license identifier for the 3DGS model.
    pub license: String,
    /// Estimated mobile VRAM footprint in MiB (`1..=128`).
    pub estimated_vram_mib: u32,
    /// Number of 3D/4D Gaussian splats (`1..=65536`).
    pub splat_count: u32,
    /// Number of parabolic flyTo frames (`1..=240`).
    pub frame_count: u32,
    /// Parabolic flyTo peak elevation lift (`0.0..=20.0`).
    pub arc_height: f32,
    /// Key light intensity (`0.0..=2.0`).
    pub key_light_intensity: f32,
    /// Key light correlated color temperature in Kelvin (`2000..=10000`).
    pub key_kelvin: f32,
    /// Fill light intensity (`0.0..=1.5`).
    pub fill_light_intensity: f32,
    /// Rim light intensity (`0.0..=2.0`).
    pub rim_light_intensity: f32,
    /// Optional CSG X-axis cutaway plane coordinate.
    pub cutaway_plane_x: Option<f32>,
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

/// Validates commercial-safe `gsplat`/`open-3dgs` allowlist, SPDX license, and VRAM ceiling.
pub fn validate_render_3d_relight_mcp_firewall(
    model_id: &str,
    license: &str,
    estimated_vram_mib: u32,
) -> Result<&'static str, McpError> {
    if model_id.trim().is_empty() || license.trim().is_empty() {
        return Err(McpError::InvalidArgument(
            "model_id and license must be non-empty".to_owned(),
        ));
    }
    if !model_id.is_ascii() || !license.is_ascii() {
        return Err(McpError::InvalidArgument(
            "non-ASCII homoglyphs rejected by 3DGS relight firewall".to_owned(),
        ));
    }
    if estimated_vram_mib == 0 || estimated_vram_mib > MCP_RENDER_3D_RELIGHT_MAX_VRAM_MIB {
        return Err(McpError::InvalidArgument(format!(
            "estimated_vram_mib {estimated_vram_mib} exceeds mobile cap 1..={MCP_RENDER_3D_RELIGHT_MAX_VRAM_MIB}"
        )));
    }
    let m = compact_alnum(model_id);
    for blocked in ["inria", "graphdeco", "gpl", "agpl", "noncommercial", "researchonly"] {
        if m.contains(blocked) {
            return Err(McpError::InvalidArgument(format!(
                "blocked non-commercial/copyleft 3DGS model '{model_id}'"
            )));
        }
    }
    if !m.starts_with("gsplat") && !m.starts_with("open3dgs") {
        return Err(McpError::InvalidArgument(format!(
            "model_id '{model_id}' is outside commercial-safe allowlist (gsplat*, open-3dgs*)"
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
                "blocked license '{license}' in scene.render_3d_relight"
            )));
        }
    };
    Ok(canonical)
}

fn finite_f32_arg(args: &Value, key: &str, default: f32, min: f32, max: f32) -> Result<f32, McpError> {
    let Some(v) = args.get(key) else {
        return Ok(default);
    };
    if v.is_null() {
        return Ok(default);
    }
    let raw = v
        .as_f64()
        .ok_or_else(|| McpError::InvalidArgument(format!("{key} must be a finite number")))?;
    let f = raw as f32;
    if !f.is_finite() || !(min..=max).contains(&f) {
        return Err(McpError::InvalidArgument(format!(
            "{key} must be finite and in {min}..={max}"
        )));
    }
    Ok(f)
}

/// Parses and validates MCP JSON arguments for `scene.render_3d_relight`.
pub fn parse_render_3d_relight_request(
    args: &Value,
) -> Result<Render3dRelightToolRequest, McpError> {
    let scene_id = args
        .get("scene_id")
        .and_then(Value::as_str)
        .unwrap_or("studio_scene_1")
        .trim()
        .to_owned();
    if scene_id.is_empty()
        || scene_id.len() > 64
        || scene_id
            .chars()
            .any(|c| c == '/' || c == '~' || c.is_control() || !c.is_ascii())
    {
        return Err(McpError::InvalidArgument(
            "scene_id must be 1..=64 safe ASCII chars without '/', '~', or control chars"
                .to_owned(),
        ));
    }

    let model_id = args
        .get("model_id")
        .and_then(Value::as_str)
        .unwrap_or("gsplat-webgpu-v1")
        .to_owned();
    let license = args
        .get("license")
        .and_then(Value::as_str)
        .unwrap_or("Apache-2.0")
        .to_owned();
    let estimated_vram_mib = args
        .get("estimated_vram_mib")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(96);
    validate_render_3d_relight_mcp_firewall(&model_id, &license, estimated_vram_mib)?;

    let splat_count = args
        .get("splat_count")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(1024);
    if splat_count == 0 || splat_count > 65_536 {
        return Err(McpError::InvalidArgument(
            "splat_count must be in 1..=65536".to_owned(),
        ));
    }
    let frame_count = args
        .get("frame_count")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(12);
    if frame_count == 0 || frame_count > 240 {
        return Err(McpError::InvalidArgument(
            "frame_count must be in 1..=240".to_owned(),
        ));
    }

    let cutaway_plane_x = match args.get("cutaway_plane_x") {
        None | Some(Value::Null) => None,
        Some(_) => Some(finite_f32_arg(args, "cutaway_plane_x", 0.0, -100.0, 100.0)?),
    };

    Ok(Render3dRelightToolRequest {
        scene_id,
        model_id,
        license,
        estimated_vram_mib,
        splat_count,
        frame_count,
        arc_height: finite_f32_arg(args, "arc_height", 2.5, 0.0, 20.0)?,
        key_light_intensity: finite_f32_arg(args, "key_light_intensity", 0.90, 0.0, 2.0)?,
        key_kelvin: finite_f32_arg(args, "key_kelvin", 5600.0, 2000.0, 10000.0)?,
        fill_light_intensity: finite_f32_arg(args, "fill_light_intensity", 0.35, 0.0, 1.5)?,
        rim_light_intensity: finite_f32_arg(args, "rim_light_intensity", 0.40, 0.0, 2.0)?,
        cutaway_plane_x,
        bypass: args.get("bypass").and_then(Value::as_bool).unwrap_or(false),
        emit_patch: args.get("emit_patch").and_then(Value::as_bool).unwrap_or(false),
    })
}

/// Executes deterministic 3DGS virtual studio relighting plan and optional RFC 6902 patch.
pub fn execute_render_3d_relight_tool(
    req: &Render3dRelightToolRequest,
) -> Result<Value, McpError> {
    if req.scene_id.is_empty()
        || req.scene_id.len() > 64
        || req
            .scene_id
            .chars()
            .any(|c| c == '/' || c == '~' || c.is_control() || !c.is_ascii())
    {
        return Err(McpError::InvalidArgument(
            "scene_id must be 1..=64 safe ASCII chars without '/', '~', or control chars"
                .to_owned(),
        ));
    }
    let canonical_license =
        validate_render_3d_relight_mcp_firewall(&req.model_id, &req.license, req.estimated_vram_mib)?;
    let is_zero_lsb_bypass = req.bypass
        || (req.key_light_intensity == 0.0
            && req.fill_light_intensity == 0.0
            && req.rim_light_intensity == 0.0);

    let splat_k = req.splat_count as f32 / 1024.0;
    let relight_cost = if is_zero_lsb_bypass { 0.15 } else { 0.45 };
    let cutaway_cost = if req.cutaway_plane_x.is_some() { 0.12 } else { 0.0 };
    let estimated_frame_ms = (1.10 + splat_k * 0.085 + relight_cost + cutaway_cost).max(0.5);
    let estimated_fps = 1000.0 / estimated_frame_ms;

    let mut out = json!({
        "tool": "scene.render_3d_relight",
        "scene_id": req.scene_id,
        "model_id": req.model_id,
        "canonical_license": canonical_license,
        "estimated_vram_mib": req.estimated_vram_mib,
        "vram_within_mobile_cap": true,
        "splat_count": req.splat_count,
        "frame_count": req.frame_count,
        "estimated_frame_ms": estimated_frame_ms,
        "estimated_fps": estimated_fps,
        "meets_100fps_budget": estimated_frame_ms <= 10.0,
        "is_zero_lsb_bypass": is_zero_lsb_bypass,
        "cutaway_enabled": req.cutaway_plane_x.is_some(),
    });

    if req.emit_patch {
        out["dry_run_patch"] = json!([
            {
                "op": "add",
                "path": format!("/scenes/{}/splat_studio_relight", req.scene_id),
                "value": {
                    "model_id": req.model_id,
                    "splat_count": req.splat_count,
                    "frame_count": req.frame_count,
                    "arc_height": req.arc_height,
                    "key_light_intensity": req.key_light_intensity,
                    "key_kelvin": req.key_kelvin,
                    "fill_light_intensity": req.fill_light_intensity,
                    "rim_light_intensity": req.rim_light_intensity,
                    "cutaway_plane_x": req.cutaway_plane_x,
                    "bypass": is_zero_lsb_bypass,
                }
            }
        ]);
    }
    Ok(out)
}

/// Returns the MCP tool descriptor for `scene.render_3d_relight`.
pub fn render_3d_relight_tool_descriptor() -> McpToolDescriptor {
    McpToolDescriptor {
        name: "scene.render_3d_relight".to_owned(),
        description: "Plan 100+ FPS 3D/4D Gaussian Splatting virtual studio 3-point relighting, parabolic flyTo camera rig, and CSG cutaway clipping (Apache-2.0 gsplat, <= 128 MiB VRAM) with 0-LSB bypass and RFC 6902 dry-run patch.".to_owned(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "scene_id": {"type": "string"},
                "model_id": {"type": "string"},
                "license": {"type": "string"},
                "estimated_vram_mib": {"type": "integer", "minimum": 1, "maximum": 128},
                "splat_count": {"type": "integer", "minimum": 1, "maximum": 65536},
                "frame_count": {"type": "integer", "minimum": 1, "maximum": 240},
                "arc_height": {"type": "number", "minimum": 0.0, "maximum": 20.0},
                "key_light_intensity": {"type": "number", "minimum": 0.0, "maximum": 2.0},
                "key_kelvin": {"type": "number", "minimum": 2000.0, "maximum": 10000.0},
                "fill_light_intensity": {"type": "number", "minimum": 0.0, "maximum": 1.5},
                "rim_light_intensity": {"type": "number", "minimum": 0.0, "maximum": 2.0},
                "cutaway_plane_x": {"type": "number", "minimum": -100.0, "maximum": 100.0},
                "bypass": {"type": "boolean"},
                "emit_patch": {"type": "boolean"}
            }
        }),
    }
}
