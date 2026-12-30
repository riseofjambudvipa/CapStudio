// SPDX-License-Identifier: Apache-2.0

//! Clean-room Apache-2.0 ACES 2.0 Perceptual Output Transform WGSL + CPU Oracle
//! and Dolby Vision L0/L1/L2/L5/L6/L8 Metadata Validator (`M34.2`).

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};

/// Embedded clean-room ACES 2.0 Output Transform WGSL source.
pub const ACES2_OUTPUT_WGSL: &str = include_str!("wgsl/aces2_output.wgsl");

/// Allowed Dolby Vision L0 Target Display IDs (clean-room validation subset).
pub const ALLOWED_DOVI_L0_TIDS: [u16; 4] = [1, 27, 48, 49];

/// Configuration for the ACES 2.0 perceptual tone-scale pass.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Aces2OutputConfig {
    /// Linear exposure scale (`> 0.0`, default `1.0`).
    pub exposure_scale: f32,
    /// Target peak luminance in nits (`100.0..=10_000.0`).
    pub peak_nits: f32,
    /// Blend between per-channel roll-off (`0.0`) and chroma-preserving luma ratio (`1.0`).
    pub chroma_preserve: f32,
    /// Exact `0-LSB` bypass flag.
    pub bypass: bool,
}

impl Default for Aces2OutputConfig {
    fn default() -> Self {
        Self {
            exposure_scale: 1.0,
            peak_nits: 100.0,
            chroma_preserve: 0.65,
            bypass: false,
        }
    }
}

/// Validates [`ACES2_OUTPUT_WGSL`] with `naga` (WebGPU WGSL parser + type/control-flow validator).
pub fn validate_aces2_output_wgsl() -> ShaderResult<()> {
    let module = naga::front::wgsl::parse_str(ACES2_OUTPUT_WGSL).map_err(|err| {
        ShaderError::WgslParse {
            shader: "aces2_output".to_owned(),
            message: err.emit_to_string(ACES2_OUTPUT_WGSL),
        }
    })?;
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    );
    validator
        .validate(&module)
        .map_err(|err| ShaderError::WgslValidation {
            shader: "aces2_output".to_owned(),
            message: err.to_string(),
        })?;
    Ok(())
}

fn aces2_tonescale_cpu(x: f32, peak_nits: f32) -> f32 {
    let clamped = x.max(0.0);
    let m = (peak_nits / 100.0).max(1.0);
    let num = clamped * (clamped + 0.024_578_6) - 0.000_090_537;
    let den = clamped * (0.983_729 * clamped + 0.432_951) + 0.238_081;
    let mapped = (num / den.max(1e-6)).clamp(0.0, 1.0);
    (mapped * m / (1.0 + mapped * (m - 1.0))).clamp(0.0, 1.0)
}

/// CPU oracle matching `aces2_output.wgsl` with exact `0-LSB` bypass identity.
pub fn apply_aces2_output_rgba8(
    rgba: &[u8],
    config: &Aces2OutputConfig,
) -> ShaderResult<Vec<u8>> {
    if !rgba.len().is_multiple_of(4) || rgba.is_empty() {
        return Err(ShaderError::InvalidBuffer {
            reason: "RGBA8 buffer must be non-empty and multiple of 4 bytes".to_owned(),
        });
    }
    if !config.exposure_scale.is_finite() || config.exposure_scale <= 0.0 || config.exposure_scale > 1e6 {
        return Err(ShaderError::InvalidUniform {
            field: "exposure_scale",
            reason: "must be finite in (0.0, 1e6]".to_owned(),
        });
    }
    if !config.chroma_preserve.is_finite() {
        return Err(ShaderError::InvalidUniform {
            field: "chroma_preserve",
            reason: "must be finite".to_owned(),
        });
    }
    if !(100.0..=10_000.0).contains(&config.peak_nits) {
        return Err(ShaderError::InvalidUniform {
            field: "peak_nits",
            reason: "must be within [100.0, 10000.0]".to_owned(),
        });
    }
    if config.bypass {
        return Ok(rgba.to_vec());
    }

    let mix_k = config.chroma_preserve.clamp(0.0, 1.0);
    let mut out = Vec::with_capacity(rgba.len());
    for px in rgba.as_chunks::<4>().0 {
        let r = (f32::from(px[0]) / 255.0) * config.exposure_scale;
        let g = (f32::from(px[1]) / 255.0) * config.exposure_scale;
        let b = (f32::from(px[2]) / 255.0) * config.exposure_scale;
        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let ratio = aces2_tonescale_cpu(luma, config.peak_nits) / luma.max(1e-6);
        let pr = aces2_tonescale_cpu(r, config.peak_nits);
        let pg = aces2_tonescale_cpu(g, config.peak_nits);
        let pb = aces2_tonescale_cpu(b, config.peak_nits);
        let lr = (r * ratio).clamp(0.0, 1.0);
        let lg = (g * ratio).clamp(0.0, 1.0);
        let lb = (b * ratio).clamp(0.0, 1.0);
        out.push(((pr + (lr - pr) * mix_k).clamp(0.0, 1.0) * 255.0).round() as u8);
        out.push(((pg + (lg - pg) * mix_k).clamp(0.0, 1.0) * 255.0).round() as u8);
        out.push(((pb + (lb - pb) * mix_k).clamp(0.0, 1.0) * 255.0).round() as u8);
        out.push(px[3]);
    }
    Ok(out)
}

/// Dolby Vision L1/L2/L5/L6/L8 trim metadata payload for clean-room compliance validation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DolbyVisionTrimMetadata {
    /// Target Display ID (L0 TID, e.g. `1`, `27`, `48`, `49`).
    pub l0_target_display_id: u16,
    /// L1 min/mid/max PQ values (`0.0..=1.0`).
    pub l1_min_pq: f32,
    /// L1 mid PQ value (`0.0..=1.0`).
    pub l1_mid_pq: f32,
    /// L1 max PQ value (`0.0..=1.0`).
    pub l1_max_pq: f32,
    /// Shot duration in milliseconds (used to flag `> 1000 ms` pure-black L1 shots).
    pub shot_duration_ms: u64,
    /// L2/L8 lift trim offset (positive lift above `0.0` violates broadcast black-floor guard).
    pub l2_l8_lift: f32,
    /// L5 active-area letterboxing margins `(top, bottom, left, right)` in pixels.
    pub l5_margins_px: [u32; 4],
    /// L6 Maximum Content Light Level (MaxCLL) in nits.
    pub l6_max_cll_nits: u32,
    /// L6 Maximum Frame-Average Light Level (MaxFALL) in nits.
    pub l6_max_fall_nits: u32,
}

/// Validation report for Dolby Vision L0/L1/L2/L5/L6/L8 trim metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DolbyVisionValidationReport {
    /// `true` when zero compliance or security issues were found.
    pub valid: bool,
    /// Detailed compliance violation descriptions.
    pub issues: Vec<String>,
}

/// Validates Dolby Vision L0/L1/L2/L5/L6/L8 trim metadata and optional raw XML text
/// against fail-closed XXE/DTD guards and broadcast mastering constraints.
pub fn validate_dolby_vision_trim(
    meta: &DolbyVisionTrimMetadata,
    raw_xml_optional: Option<&str>,
) -> DolbyVisionValidationReport {
    let mut issues = Vec::new();
    if let Some(xml) = raw_xml_optional {
        let upper = xml.to_ascii_uppercase();
        if upper.contains("<!DOCTYPE") || upper.contains("<!ENTITY") {
            issues.push("XML payload rejected: DTD/ENTITY declarations are forbidden (XXE guard)".to_owned());
        }
    }
    if !ALLOWED_DOVI_L0_TIDS.contains(&meta.l0_target_display_id) {
        issues.push(format!(
            "L0 TID {} is not in allowed mastering set {:?}",
            meta.l0_target_display_id, ALLOWED_DOVI_L0_TIDS
        ));
    }
    if meta.l1_min_pq == 0.0 && meta.l1_mid_pq == 0.0 && meta.l1_max_pq == 0.0 && meta.shot_duration_ms > 1_000 {
        issues.push("L1 (0,0,0) pure-black shot exceeds 1000 ms guard".to_owned());
    }
    if !(meta.l1_min_pq <= meta.l1_mid_pq && meta.l1_mid_pq <= meta.l1_max_pq) {
        issues.push("L1 metadata violates monotonic order (min <= mid <= max)".to_owned());
    }
    if !meta.l2_l8_lift.is_finite() || meta.l2_l8_lift > 0.0 {
        issues.push(format!("L2/L8 positive lift ({:.3}) lifts black floor above legal baseline", meta.l2_l8_lift));
    }
    let has_vertical_crop = meta.l5_margins_px[0] > 0 || meta.l5_margins_px[1] > 0;
    let has_horizontal_crop = meta.l5_margins_px[2] > 0 || meta.l5_margins_px[3] > 0;
    if has_vertical_crop && has_horizontal_crop {
        issues.push("L5 active-area violates single-axis rule (cannot letterbox and pillarbox simultaneously)".to_owned());
    }
    if meta.l6_max_fall_nits > meta.l6_max_cll_nits {
        issues.push(format!(
            "L6 MaxFALL ({}) cannot exceed MaxCLL ({})",
            meta.l6_max_fall_nits, meta.l6_max_cll_nits
        ));
    }
    DolbyVisionValidationReport {
        valid: issues.is_empty(),
        issues,
    }
}
