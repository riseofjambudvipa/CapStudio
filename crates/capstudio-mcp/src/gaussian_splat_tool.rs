// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! 20th Localhost MCP Tool: `scene.gaussian_splat_render` — offline Zero-GPL 3D/4D
//! Gaussian Splatting (`gsplat` Apache-2.0) virtual studio relighting, WebGPU bitonic
//! depth-sort planning, `100+ FPS` / `<= 128 MiB` VRAM verification, `0-LSB` bypass,
//! and RFC 6902 dry-run timeline patch preview.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::http_server::McpToolDescriptor;

/// Maximum permitted splat count for WebGPU bitonic sort (`65,536`).
pub const MAX_MCP_SPLAT_COUNT: usize = 65_536;
/// Maximum permitted fly-through frames per MCP tool call (`600`).
pub const MAX_MCP_FLYTHROUGH_FRAMES: u32 = 600;
/// Mobile VRAM budget ceiling in bytes (`128 MiB`).
pub const MOBILE_3DGS_MCP_VRAM_CAP_BYTES: usize = 128 * 1024 * 1024;
/// Maximum supported output dimension (4K UHD).
pub const MAX_MCP_SPLAT_DIM: u32 = 3840;

/// Validated arguments for `scene.gaussian_splat_render`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GaussianSplatMcpRequest {
    /// Identifier of the 3DGS scene asset to render or attach.
    pub scene_id: String,
    /// Commercial-safe model identifier (default `"gsplat-webgpu-v1"`).
    pub model_id: String,
    /// SPDX license identifier (default `"Apache-2.0"`).
    pub license: String,
    /// Output surface width in pixels.
    pub width: u32,
    /// Output surface height in pixels.
    pub height: u32,
    /// Number of 3D/4D splats (`1..=65_536`).
    pub splat_count: usize,
    /// Number of camera fly-through frames (`1..=600`).
    pub frame_count: u32,
    /// Playback frame rate (`1.0..=240.0`).
    pub fps: f32,
    /// Virtual studio key-light intensity (`0.0..=4.0`).
    pub key_light_intensity: f32,
    /// Virtual studio rim-light intensity (`0.0..=4.0`).
    pub rim_light_intensity: f32,
    /// Exact `0-LSB` unity bypass flag.
    pub bypass: bool,
    /// Whether to emit an RFC 6902 dry-run patch preview inserting the 3DGS clip.
    pub include_dry_run_patch: bool,
    /// Target video track ID when emitting a dry-run patch.
    pub target_track_id: String,
    /// Timeline frame index for dry-run clip insertion.
    pub insert_at_frame: u64,
}

/// Returns the MCP `tools/list` descriptor for `scene.gaussian_splat_render`.
#[must_use]
pub fn gaussian_splat_tool_descriptor() -> McpToolDescriptor {
    McpToolDescriptor {
        name: "scene.gaussian_splat_render".to_string(),
        description: "Plan and verify local Apache-2.0 3D/4D Gaussian Splatting (gsplat) camera fly-throughs, WebGPU bitonic depth sort, relighting, 0-LSB bypass, and <=128 MiB VRAM budgets with RFC 6902 dry-run patches."
            .to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "scene_id": { "type": "string", "minLength": 1, "maxLength": 128 },
                "model_id": { "type": "string", "default": "gsplat-webgpu-v1" },
                "license": { "type": "string", "default": "Apache-2.0" },
                "width": { "type": "integer", "minimum": 16, "maximum": 3840, "default": 1920 },
                "height": { "type": "integer", "minimum": 16, "maximum": 3840, "default": 1080 },
                "splat_count": { "type": "integer", "minimum": 1, "maximum": 65536, "default": 256 },
                "frame_count": { "type": "integer", "minimum": 1, "maximum": 600, "default": 30 },
                "fps": { "type": "number", "minimum": 1.0, "maximum": 240.0, "default": 60.0 },
                "key_light_intensity": { "type": "number", "minimum": 0.0, "maximum": 4.0, "default": 0.85 },
                "rim_light_intensity": { "type": "number", "minimum": 0.0, "maximum": 4.0, "default": 0.25 },
                "bypass": { "type": "boolean", "default": false },
                "include_dry_run_patch": { "type": "boolean", "default": true },
                "target_track_id": { "type": "string", "default": "v2_3dgs" },
                "insert_at_frame": { "type": "integer", "minimum": 0, "default": 0 }
            },
            "required": ["scene_id"]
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

/// Enforces CapStudio's strict Zero-GPL & commercial-safe firewall for 3D/4D Gaussian Splatting.
///
/// Permits Apache-2.0 `gsplat` and `capstudio-3dgs`; blocks non-commercial Inria 3DGS,
/// GPL/AGPL/LGPL, CC-BY-NC, research-only, and separator-obfuscated variants.
pub fn validate_gaussian_splat_mcp_firewall(
    model_id: &str,
    license: &str,
) -> Result<&'static str, String> {
    let model_norm = normalize_token(model_id);
    let lic_norm = normalize_token(license);
    if model_norm.is_empty() || lic_norm.is_empty() {
        return Err("model_id and license must be non-empty".to_string());
    }

    const BLOCKED_TOKENS: &[&str] = &[
        "inria",
        "graphdeco",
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
            "license firewall blocked non-commercial or copyleft 3DGS model/license `{model_id}` / `{license}`"
        ));
    }

    if !model_id.is_ascii() || !license.is_ascii() {
        return Err("3DGS model_id and license must be ASCII".to_owned());
    }
    let is_supported = model_norm.contains("gsplat") || model_norm.contains("capstudio3dgs");
    if is_supported && (lic_norm == "apache20" || lic_norm == "apache2") {
        return Ok("Apache-2.0");
    }
    if is_supported && lic_norm == "mit" {
        return Ok("MIT");
    }

    Err(format!(
        "unsupported 3DGS model/license pair (`{model_id}` / `{license}`): use Apache-2.0 gsplat or capstudio-3dgs"
    ))
}

fn parse_safe_id(args: &Value, key: &str, default_val: Option<&str>) -> Result<String, String> {
    match args.get(key) {
        None | Some(Value::Null) => default_val
            .map(str::to_owned)
            .ok_or_else(|| format!("{key} must be a non-empty string (1..=128 bytes)")),
        Some(v) => v
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty() && s.len() <= 128 && !s.bytes().any(|b| b.is_ascii_control()))
            .map(str::to_owned)
            .ok_or_else(|| format!("{key} must be a safe non-empty string (1..=128 bytes)")),
    }
}

/// Parses and validates `tools/call` arguments for `scene.gaussian_splat_render`.
pub fn parse_gaussian_splat_request(args: &Value) -> Result<GaussianSplatMcpRequest, String> {
    let scene_id = parse_safe_id(args, "scene_id", None)?;
    let model_id = parse_safe_id(args, "model_id", Some("gsplat-webgpu-v1"))?;
    let license = parse_safe_id(args, "license", Some("Apache-2.0"))?;
    validate_gaussian_splat_mcp_firewall(&model_id, &license)?;

    let width = args.get("width").and_then(Value::as_u64).unwrap_or(1920);
    let height = args.get("height").and_then(Value::as_u64).unwrap_or(1080);
    if !(16..=u64::from(MAX_MCP_SPLAT_DIM)).contains(&width)
        || !(16..=u64::from(MAX_MCP_SPLAT_DIM)).contains(&height)
    {
        return Err(format!("width and height must be within 16..={MAX_MCP_SPLAT_DIM}"));
    }

    let splat_count_u64 = args.get("splat_count").and_then(Value::as_u64).unwrap_or(256);
    if splat_count_u64 == 0 || splat_count_u64 > MAX_MCP_SPLAT_COUNT as u64 {
        return Err(format!("splat_count must be within 1..={MAX_MCP_SPLAT_COUNT}"));
    }
    let splat_count = usize::try_from(splat_count_u64)
        .map_err(|_| format!("splat_count must be within 1..={MAX_MCP_SPLAT_COUNT}"))?;

    let frame_count = args.get("frame_count").and_then(Value::as_u64).unwrap_or(30);
    if frame_count == 0 || frame_count > u64::from(MAX_MCP_FLYTHROUGH_FRAMES) {
        return Err(format!("frame_count must be within 1..={MAX_MCP_FLYTHROUGH_FRAMES}"));
    }

    let fps = args.get("fps").and_then(Value::as_f64).unwrap_or(60.0) as f32;
    if !fps.is_finite() || !(1.0..=240.0).contains(&fps) {
        return Err("fps must be finite within 1.0..=240.0".to_string());
    }

    let key_light_intensity =
        args.get("key_light_intensity").and_then(Value::as_f64).unwrap_or(0.85) as f32;
    let rim_light_intensity =
        args.get("rim_light_intensity").and_then(Value::as_f64).unwrap_or(0.25) as f32;
    if !key_light_intensity.is_finite()
        || !(0.0..=4.0).contains(&key_light_intensity)
        || !rim_light_intensity.is_finite()
        || !(0.0..=4.0).contains(&rim_light_intensity)
    {
        return Err("key_light_intensity and rim_light_intensity must be within 0.0..=4.0".to_string());
    }

    let bypass = args.get("bypass").and_then(Value::as_bool).unwrap_or(false);
    let include_dry_run_patch =
        args.get("include_dry_run_patch").and_then(Value::as_bool).unwrap_or(true);
    let target_track_id = parse_safe_id(args, "target_track_id", Some("v2_3dgs"))?;
    let insert_at_frame = args.get("insert_at_frame").and_then(Value::as_u64).unwrap_or(0);

    Ok(GaussianSplatMcpRequest {
        scene_id,
        model_id,
        license,
        width: width as u32,
        height: height as u32,
        splat_count,
        frame_count: frame_count as u32,
        fps,
        key_light_intensity,
        rim_light_intensity,
        bypass,
        include_dry_run_patch,
        target_track_id,
        insert_at_frame,
    })
}

/// Executes deterministic 3D/4D Gaussian Splatting render planning and emits optional RFC 6902 patch.
#[must_use]
pub fn execute_gaussian_splat_render(req: &GaussianSplatMcpRequest) -> Value {
    let spdx = match validate_gaussian_splat_mcp_firewall(&req.model_id, &req.license) {
        Ok(lic) => lic,
        Err(reason) => {
            return json!({
                "ok": false,
                "blocked": true,
                "error": reason
            });
        }
    };
    let padded_n = req.splat_count.next_power_of_two().max(2);
    let log_n = padded_n.trailing_zeros() as usize;
    let bitonic_passes = if req.bypass { 0 } else { log_n * (log_n + 1) / 2 };

    let framebuffer_bytes = (req.width as usize)
        .saturating_mul(req.height as usize)
        .saturating_mul(8);
    let splat_buf_bytes = req.splat_count.saturating_mul(64);
    let sort_buf_bytes = padded_n.saturating_mul(8);
    let vram_bytes = framebuffer_bytes
        .saturating_add(splat_buf_bytes)
        .saturating_add(sort_buf_bytes);
    let within_mobile_vram_cap = vram_bytes <= MOBILE_3DGS_MCP_VRAM_CAP_BYTES;

    let estimated_frame_ms = if req.bypass {
        0.0_f32
    } else {
        let mpix = (req.width as f32 * req.height as f32) / 1_000_000.0;
        mpix * 1.55 + (req.splat_count as f32 / 65_536.0) * 5.2
    };

    let dry_run_patch = if req.include_dry_run_patch {
        json!([
            {
                "op": "add",
                "path": "/clips/-",
                "value": {
                    "id": format!("3dgs_{}", req.scene_id),
                    "kind": "gaussian_splat_3d",
                    "track_id": req.target_track_id,
                    "start_frame": req.insert_at_frame,
                    "duration_frames": req.frame_count,
                    "model_id": req.model_id,
                    "spdx_license": spdx,
                    "splat_count": req.splat_count,
                    "key_light_intensity": req.key_light_intensity,
                    "rim_light_intensity": req.rim_light_intensity,
                    "bypass_zero_lsb": req.bypass
                }
            }
        ])
    } else {
        json!([])
    };

    json!({
        "tool": "scene.gaussian_splat_render",
        "scene_id": req.scene_id,
        "model_id": req.model_id,
        "spdx_license": spdx,
        "width": req.width,
        "height": req.height,
        "splat_count": req.splat_count,
        "padded_splat_count": padded_n,
        "bitonic_passes": bitonic_passes,
        "frame_count": req.frame_count,
        "fps": req.fps,
        "vram_bytes": vram_bytes,
        "within_mobile_vram_cap": within_mobile_vram_cap,
        "estimated_frame_ms": estimated_frame_ms,
        "meets_100fps_target": estimated_frame_ms <= 10.0,
        "bypass_zero_lsb": req.bypass,
        "dry_run_patch": dry_run_patch
    })
}
