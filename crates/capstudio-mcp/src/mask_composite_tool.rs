// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! 27th localhost MCP tool: `vfx.prompt_mask_composite` — Prompt-to-Mask
//! behind-subject caption & selective subject/background grade compositor
//! with strict commercial-safe license firewall, RFC 6901 `clip_id`
//! sanitization, `<= 128 MiB` mobile RAM ceiling, exact `0-LSB` bypass,
//! and RFC 6902 dry-run patch preview.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::McpError;
use crate::http_server::McpToolDescriptor;

/// Maximum mobile RAM budget for Prompt-to-Mask compositing (MiB).
pub const MCP_MASK_COMPOSITE_MAX_RAM_MIB: u32 = 128;

/// Validated request for `vfx.prompt_mask_composite`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaskCompositeToolRequest {
    /// Target timeline clip identifier.
    pub clip_id: String,
    /// Mask segmentation model identifier.
    pub model_id: String,
    /// SPDX license identifier for the mask model.
    pub license: String,
    /// Estimated runtime RAM footprint in MiB.
    pub estimated_ram_mib: u32,
    /// Background desaturation strength (`0.0..=1.0`).
    pub bg_desaturate: f32,
    /// Background luminance gain (`0.25..=2.0`).
    pub bg_gain: f32,
    /// Foreground subject luminance gain (`0.5..=1.5`).
    pub subject_gain: f32,
    /// Behind-subject caption opacity (`0.0..=1.0`).
    pub caption_opacity: f32,
    /// Mask edge feather radius in pixels (`0..=4`).
    pub feather_radius: u8,
    /// Bit-exact `0-LSB` bypass flag.
    pub bypass: bool,
    /// Whether to emit an RFC 6902 dry-run patch.
    pub emit_patch: bool,
}

fn compact_alnum(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// Validates commercial-safe SAM 2.1 / bilateral allowlist, SPDX license, and RAM ceiling.
pub fn validate_mask_composite_mcp_firewall(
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
            "non-ASCII homoglyphs rejected by mask composite firewall".to_owned(),
        ));
    }
    if estimated_ram_mib == 0 || estimated_ram_mib > MCP_MASK_COMPOSITE_MAX_RAM_MIB {
        return Err(McpError::InvalidArgument(format!(
            "estimated_ram_mib {estimated_ram_mib} exceeds mobile cap {MCP_MASK_COMPOSITE_MAX_RAM_MIB} MiB"
        )));
    }
    let m = compact_alnum(model_id);
    for banned in ["edgesam", "slab", "samhq", "rmbg", "rvm", "robustvideomatting"] {
        if m.contains(banned) {
            return Err(McpError::InvalidArgument(format!(
                "blocked non-commercial or copyleft model '{model_id}'"
            )));
        }
    }
    if !(m.starts_with("sam21") || m.starts_with("sam2") || m.starts_with("capstudiobilateral")) {
        return Err(McpError::InvalidArgument(format!(
            "model '{model_id}' is not in commercial-safe SAM 2.1 / bilateral allowlist"
        )));
    }
    let l = compact_alnum(license);
    for banned_lic in ["gpl", "agpl", "lgpl", "ccbync", "noncommercial", "slab", "research"] {
        if l.contains(banned_lic) {
            return Err(McpError::InvalidArgument(format!(
                "blocked license '{license}' in vfx.prompt_mask_composite"
            )));
        }
    }
    match l.as_str() {
        "apache20" | "apache2" => Ok("Apache-2.0"),
        "mit" => Ok("MIT"),
        "bsd3clause" => Ok("BSD-3-Clause"),
        "bsd2clause" => Ok("BSD-2-Clause"),
        "cc010" => Ok("CC0-1.0"),
        _ => Err(McpError::InvalidArgument(format!(
            "unsupported license '{license}'"
        ))),
    }
}

fn validate_clip_id(id: &str) -> Result<String, McpError> {
    let trimmed = id.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return Err(McpError::InvalidArgument(
            "clip_id must be 1..=64 ASCII characters".to_owned(),
        ));
    }
    if !trimmed.is_ascii()
        || trimmed.contains('/')
        || trimmed.contains('~')
        || trimmed.bytes().any(|b| b < 0x20 || b == 0x7F)
    {
        return Err(McpError::InvalidArgument(
            "clip_id contains forbidden JSON-Pointer or control characters".to_owned(),
        ));
    }
    Ok(trimmed.to_owned())
}

/// Parses and validates MCP JSON arguments for `vfx.prompt_mask_composite`.
pub fn parse_mask_composite_request(args: &Value) -> Result<MaskCompositeToolRequest, McpError> {
    let clip_id = validate_clip_id(
        args.get("clip_id")
            .and_then(Value::as_str)
            .unwrap_or("clip_main_01"),
    )?;
    let model_id = args
        .get("model_id")
        .and_then(Value::as_str)
        .unwrap_or("sam2.1-hiera-tiny-int8")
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
        .unwrap_or(96);
    validate_mask_composite_mcp_firewall(&model_id, &license, estimated_ram_mib)?;

    let bg_desaturate = args
        .get("bg_desaturate")
        .and_then(Value::as_f64)
        .unwrap_or(0.35) as f32;
    let bg_gain = args.get("bg_gain").and_then(Value::as_f64).unwrap_or(0.85) as f32;
    let subject_gain = args
        .get("subject_gain")
        .and_then(Value::as_f64)
        .unwrap_or(1.05) as f32;
    let caption_opacity = args
        .get("caption_opacity")
        .and_then(Value::as_f64)
        .unwrap_or(0.90) as f32;
    let feather_raw = args
        .get("feather_radius")
        .and_then(Value::as_u64)
        .unwrap_or(1);
    if !bg_desaturate.is_finite() || !(0.0..=1.0).contains(&bg_desaturate) {
        return Err(McpError::InvalidArgument("bg_desaturate must be in 0.0..=1.0".to_owned()));
    }
    if !bg_gain.is_finite() || !(0.25..=2.0).contains(&bg_gain) {
        return Err(McpError::InvalidArgument("bg_gain must be in 0.25..=2.0".to_owned()));
    }
    if !subject_gain.is_finite() || !(0.5..=1.5).contains(&subject_gain) {
        return Err(McpError::InvalidArgument("subject_gain must be in 0.5..=1.5".to_owned()));
    }
    if !caption_opacity.is_finite() || !(0.0..=1.0).contains(&caption_opacity) {
        return Err(McpError::InvalidArgument("caption_opacity must be in 0.0..=1.0".to_owned()));
    }
    if feather_raw > 4 {
        return Err(McpError::InvalidArgument("feather_radius must be in 0..=4".to_owned()));
    }

    Ok(MaskCompositeToolRequest {
        clip_id,
        model_id,
        license,
        estimated_ram_mib,
        bg_desaturate,
        bg_gain,
        subject_gain,
        caption_opacity,
        feather_radius: feather_raw as u8,
        bypass: args.get("bypass").and_then(Value::as_bool).unwrap_or(false),
        emit_patch: args
            .get("emit_patch")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
}

/// Executes deterministic behind-subject compositor planning and optional RFC 6902 patch.
pub fn execute_mask_composite_tool(req: &MaskCompositeToolRequest) -> Result<Value, McpError> {
    let clip_id = validate_clip_id(&req.clip_id)?;
    let canonical_license =
        validate_mask_composite_mcp_firewall(&req.model_id, &req.license, req.estimated_ram_mib)?;
    let neutral = req.bg_desaturate == 0.0
        && (req.bg_gain - 1.0).abs() < 1e-6
        && (req.subject_gain - 1.0).abs() < 1e-6
        && req.caption_opacity == 0.0;
    let is_zero_lsb_bypass = req.bypass || neutral;

    let mut out = json!({
        "tool": "vfx.prompt_mask_composite",
        "clip_id": clip_id,
        "model_id": req.model_id,
        "canonical_license": canonical_license,
        "estimated_ram_mib": req.estimated_ram_mib,
        "ram_within_mobile_cap": true,
        "bg_desaturate": req.bg_desaturate,
        "bg_gain": req.bg_gain,
        "subject_gain": req.subject_gain,
        "caption_opacity": req.caption_opacity,
        "feather_radius": req.feather_radius,
        "is_zero_lsb_bypass": is_zero_lsb_bypass,
        "layer_order": ["graded_background", "behind_subject_caption", "foreground_subject"],
    });

    if req.emit_patch {
        out["dry_run_patch"] = json!([
            {
                "op": "add",
                "path": format!("/clips/{clip_id}/mask_composite"),
                "value": {
                    "model_id": req.model_id,
                    "bg_desaturate": req.bg_desaturate,
                    "bg_gain": req.bg_gain,
                    "subject_gain": req.subject_gain,
                    "caption_opacity": req.caption_opacity,
                    "feather_radius": req.feather_radius,
                    "bypass": is_zero_lsb_bypass,
                }
            }
        ]);
    }
    Ok(out)
}

/// Returns the MCP tool descriptor for `vfx.prompt_mask_composite`.
pub fn mask_composite_tool_descriptor() -> McpToolDescriptor {
    McpToolDescriptor {
        name: "vfx.prompt_mask_composite".to_owned(),
        description: "Composite behind-subject captions and selective subject/background color grading using commercial-safe SAM 2.1 Hiera-Tiny (Apache-2.0, <= 128 MiB) with 0-LSB bypass and optional RFC 6902 dry-run patch.".to_owned(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "clip_id": {"type": "string"},
                "model_id": {"type": "string"},
                "license": {"type": "string"},
                "estimated_ram_mib": {"type": "integer", "minimum": 1, "maximum": 128},
                "bg_desaturate": {"type": "number", "minimum": 0.0, "maximum": 1.0},
                "bg_gain": {"type": "number", "minimum": 0.25, "maximum": 2.0},
                "subject_gain": {"type": "number", "minimum": 0.5, "maximum": 1.5},
                "caption_opacity": {"type": "number", "minimum": 0.0, "maximum": 1.0},
                "feather_radius": {"type": "integer", "minimum": 0, "maximum": 4},
                "bypass": {"type": "boolean"},
                "emit_patch": {"type": "boolean"}
            }
        }),
    }
}
