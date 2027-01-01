// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Pillar 3 Prompt-to-Mask Behind-Subject Text & Selective Subject/Background
//! Grade Compositor.
//!
//! Composites 3 layers in linear-safe sRGB RGBA8:
//! 1. Graded background (`bg_desaturate`, `bg_gain`)
//! 2. Behind-subject caption / graphic plate (`caption_opacity`), occluded cleanly
//!    by the foreground subject matte
//! 3. Foreground subject (`subject_gain`) blended with an optional R8 edge feather
//!
//! Enforces CapStudio's Zero-GPL commercial-safe license firewall (strict positive
//! allowlist for `SAM 2.1` / `capstudio-bilateral-fallback` Apache-2.0, blocking
//! `EdgeSAM`, `S-Lab-1.0`, `SAM-HQ`, GPL/AGPL, CC-BY-NC & non-ASCII homoglyphs),
//! `<= 128 MiB` mobile RAM ceiling, and exact `0-LSB` identity bypass.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::VfxError;

/// Maximum mobile RAM budget for Prompt-to-Mask compositing (MiB).
pub const MASK_COMPOSITE_MAX_RAM_MIB: u32 = 128;

/// Maximum pixel count per frame for CPU oracle compositing (1920x1080).
pub const MASK_COMPOSITE_MAX_PIXELS: usize = 2_073_600;

/// Request parameters for behind-subject text and selective grade compositing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptMaskCompositeRequest {
    pub model_id: String,
    pub license: String,
    pub estimated_ram_mib: u32,
    pub width: u32,
    pub height: u32,
    /// Background desaturation strength (`0.0` = original color, `1.0` = full mono).
    pub bg_desaturate: f32,
    /// Background exposure gain (`0.25..=2.0`, `1.0` = neutral).
    pub bg_gain: f32,
    /// Foreground subject exposure gain (`0.5..=1.5`, `1.0` = neutral).
    pub subject_gain: f32,
    /// Behind-subject caption plate opacity (`0.0..=1.0`).
    pub caption_opacity: f32,
    /// Box-feather radius in pixels (`0..=4`) applied to the R8 alpha matte.
    pub feather_radius: u8,
    /// Exact `0-LSB` bypass flag.
    pub bypass: bool,
}

impl Default for PromptMaskCompositeRequest {
    fn default() -> Self {
        Self {
            model_id: "sam2.1-hiera-tiny-int8".to_owned(),
            license: "Apache-2.0".to_owned(),
            estimated_ram_mib: 96,
            width: 16,
            height: 16,
            bg_desaturate: 0.35,
            bg_gain: 0.85,
            subject_gain: 1.05,
            caption_opacity: 0.90,
            feather_radius: 1,
            bypass: false,
        }
    }
}

/// Output summary and RGBA8 buffer from `composite_behind_subject_rgba8`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptMaskCompositeReport {
    pub model_id: String,
    pub canonical_license: String,
    pub estimated_ram_mib: u32,
    pub ram_within_mobile_cap: bool,
    pub width: u32,
    pub height: u32,
    pub is_zero_lsb_bypass: bool,
    pub foreground_coverage_ratio: f32,
    pub caption_occluded_pixels: usize,
    pub output_sha256: String,
    #[serde(skip_serializing)]
    pub output_rgba8: Vec<u8>,
}

fn compact_ascii_alnum(input: &str) -> String {
    input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// Validates commercial-safe model-family allowlist, SPDX license, and `<= 128 MiB` cap.
pub fn validate_mask_composite_firewall(
    model_id: &str,
    license: &str,
    estimated_ram_mib: u32,
) -> Result<&'static str, VfxError> {
    if model_id.trim().is_empty() || license.trim().is_empty() {
        return Err(VfxError::InvalidConfig { reason: "model_id and license must be non-empty" });
    }
    if !model_id.is_ascii() || !license.is_ascii() {
        return Err(VfxError::InvalidConfig { reason: "non-ASCII homoglyph characters rejected by license firewall" });
    }
    if estimated_ram_mib == 0 || estimated_ram_mib > MASK_COMPOSITE_MAX_RAM_MIB {
        return Err(VfxError::InvalidConfig { reason: "estimated_ram_mib exceeds 128 MiB mobile cap" });
    }

    let m = compact_ascii_alnum(model_id);
    for banned in ["edgesam", "slab", "samhq", "rmbg", "rvm", "robustvideomatting"] {
        if m.contains(banned) {
            return Err(VfxError::InvalidConfig { reason: "blocked non-commercial or copyleft segmentation model" });
        }
    }
    let is_allowed_family = m.starts_with("sam21")
        || m.starts_with("sam2")
        || m.starts_with("capstudiobilateral");
    if !is_allowed_family {
        return Err(VfxError::InvalidConfig { reason: "model is not in commercial-safe SAM 2.1 / bilateral allowlist" });
    }

    let l = compact_ascii_alnum(license);
    let has_nc_segment = model_id
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|seg| seg.eq_ignore_ascii_case("nc"));
    if has_nc_segment {
        return Err(VfxError::InvalidConfig { reason: "blocked non-commercial model segment in Prompt-to-Mask compositor" });
    }
    for banned_lic in ["gpl", "agpl", "lgpl", "ccbync", "noncommercial", "slab", "research"] {
        if l.contains(banned_lic) || m.contains(banned_lic) {
            return Err(VfxError::InvalidConfig { reason: "blocked license in Prompt-to-Mask compositor" });
        }
    }
    let canonical = match l.as_str() {
        "apache20" | "apache2" => "Apache-2.0",
        "mit" => "MIT",
        "bsd3clause" => "BSD-3-Clause",
        "bsd2clause" => "BSD-2-Clause",
        "cc010" => "CC0-1.0",
        _ => {
            return Err(VfxError::InvalidConfig { reason: "unrecognized or non-permissive license" });
        }
    };
    Ok(canonical)
}

fn validate_params(req: &PromptMaskCompositeRequest) -> Result<usize, VfxError> {
    if req.width == 0 || req.height == 0 {
        return Err(VfxError::InvalidConfig { reason: "width and height must be positive" });
    }
    let pixels = (req.width as usize)
        .checked_mul(req.height as usize)
        .ok_or(VfxError::InvalidConfig { reason: "frame dimensions overflow" })?;
    if pixels > MASK_COMPOSITE_MAX_PIXELS {
        return Err(VfxError::InvalidConfig { reason: "frame pixel count exceeds 1080p cap" });
    }
    if !req.bg_desaturate.is_finite() || !(0.0..=1.0).contains(&req.bg_desaturate) {
        return Err(VfxError::InvalidConfig { reason: "bg_desaturate must be in 0.0..=1.0" });
    }
    if !req.bg_gain.is_finite() || !(0.25..=2.0).contains(&req.bg_gain) {
        return Err(VfxError::InvalidConfig { reason: "bg_gain must be in 0.25..=2.0" });
    }
    if !req.subject_gain.is_finite() || !(0.5..=1.5).contains(&req.subject_gain) {
        return Err(VfxError::InvalidConfig { reason: "subject_gain must be in 0.5..=1.5" });
    }
    if !req.caption_opacity.is_finite() || !(0.0..=1.0).contains(&req.caption_opacity) {
        return Err(VfxError::InvalidConfig { reason: "caption_opacity must be in 0.0..=1.0" });
    }
    if req.feather_radius > 4 {
        return Err(VfxError::InvalidConfig { reason: "feather_radius must be in 0..=4" });
    }
    Ok(pixels)
}

fn feather_matte_r8(matte: &[u8], w: usize, h: usize, radius: usize) -> Vec<u8> {
    if radius == 0 {
        return matte.to_vec();
    }
    let mut out = vec![0u8; matte.len()];
    for y in 0..h {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius).min(h - 1);
        for x in 0..w {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius).min(w - 1);
            let mut sum = 0u32;
            let mut cnt = 0u32;
            for yy in y0..=y1 {
                let row = yy * w;
                for xx in x0..=x1 {
                    sum += u32::from(matte[row + xx]);
                    cnt += 1;
                }
            }
            out[y * w + x] = (sum / cnt.max(1)) as u8;
        }
    }
    out
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

/// Composites a behind-subject caption/graphic plate and selective subject/background
/// color grade over `frame_rgba8` using R8 `matte_r8`, with exact `0-LSB` bypass.
pub fn composite_behind_subject_rgba8(
    req: &PromptMaskCompositeRequest,
    frame_rgba8: &[u8],
    matte_r8: &[u8],
    caption_rgba8: &[u8],
) -> Result<PromptMaskCompositeReport, VfxError> {
    let canonical_license =
        validate_mask_composite_firewall(&req.model_id, &req.license, req.estimated_ram_mib)?;
    let pixels = validate_params(req)?;
    let rgba_len = pixels
        .checked_mul(4)
        .ok_or(VfxError::InvalidConfig { reason: "RGBA buffer size overflow" })?;
    if frame_rgba8.len() != rgba_len || caption_rgba8.len() != rgba_len {
        return Err(VfxError::InvalidConfig { reason: "frame_rgba8 and caption_rgba8 must match width*height*4" });
    }
    if matte_r8.len() != pixels {
        return Err(VfxError::InvalidConfig { reason: "matte_r8 must match width*height" });
    }

    let neutral_grade = req.bg_desaturate == 0.0
        && (req.bg_gain - 1.0).abs() < 1e-6
        && (req.subject_gain - 1.0).abs() < 1e-6
        && req.caption_opacity == 0.0;
    let is_bypass = req.bypass || neutral_grade;
    if is_bypass {
        let output_rgba8 = frame_rgba8.to_vec();
        return Ok(PromptMaskCompositeReport {
            model_id: req.model_id.clone(),
            canonical_license: canonical_license.to_owned(),
            estimated_ram_mib: req.estimated_ram_mib,
            ram_within_mobile_cap: true,
            width: req.width,
            height: req.height,
            is_zero_lsb_bypass: true,
            foreground_coverage_ratio: 0.0,
            caption_occluded_pixels: 0,
            output_sha256: sha256_hex(&output_rgba8),
            output_rgba8,
        });
    }

    let feathered = feather_matte_r8(
        matte_r8,
        req.width as usize,
        req.height as usize,
        req.feather_radius as usize,
    );
    let mut out = vec![0u8; rgba_len];
    let mut fg_sum = 0.0f32;
    let mut occluded = 0usize;

    for (i, &mask_u8) in feathered.iter().enumerate().take(pixels) {
        let idx = i * 4;
        let fr = f32::from(frame_rgba8[idx]);
        let fg = f32::from(frame_rgba8[idx + 1]);
        let fb = f32::from(frame_rgba8[idx + 2]);
        let fa = frame_rgba8[idx + 3];

        // Layer 1: Graded background (desaturation + gain).
        let luma = 0.2126 * fr + 0.7152 * fg + 0.0722 * fb;
        let bg_r = (fr + (luma - fr) * req.bg_desaturate) * req.bg_gain;
        let bg_g = (fg + (luma - fg) * req.bg_desaturate) * req.bg_gain;
        let bg_b = (fb + (luma - fb) * req.bg_desaturate) * req.bg_gain;

        // Layer 2: Behind-subject caption plate over graded background.
        let cap_a = (f32::from(caption_rgba8[idx + 3]) / 255.0) * req.caption_opacity;
        let mid_r = bg_r * (1.0 - cap_a) + f32::from(caption_rgba8[idx]) * cap_a;
        let mid_g = bg_g * (1.0 - cap_a) + f32::from(caption_rgba8[idx + 1]) * cap_a;
        let mid_b = bg_b * (1.0 - cap_a) + f32::from(caption_rgba8[idx + 2]) * cap_a;

        // Layer 3: Foreground subject over mid-layer using feathered R8 matte.
        let m = f32::from(mask_u8) / 255.0;
        fg_sum += m;
        if m >= 0.5 && cap_a > 0.05 {
            occluded += 1;
        }
        let sub_r = (fr * req.subject_gain).clamp(0.0, 255.0);
        let sub_g = (fg * req.subject_gain).clamp(0.0, 255.0);
        let sub_b = (fb * req.subject_gain).clamp(0.0, 255.0);

        out[idx] = (mid_r * (1.0 - m) + sub_r * m).round().clamp(0.0, 255.0) as u8;
        out[idx + 1] = (mid_g * (1.0 - m) + sub_g * m).round().clamp(0.0, 255.0) as u8;
        out[idx + 2] = (mid_b * (1.0 - m) + sub_b * m).round().clamp(0.0, 255.0) as u8;
        out[idx + 3] = fa;
    }

    Ok(PromptMaskCompositeReport {
        model_id: req.model_id.clone(),
        canonical_license: canonical_license.to_owned(),
        estimated_ram_mib: req.estimated_ram_mib,
        ram_within_mobile_cap: true,
        width: req.width,
        height: req.height,
        is_zero_lsb_bypass: false,
        foreground_coverage_ratio: fg_sum / (pixels as f32),
        caption_occluded_pixels: occluded,
        output_sha256: sha256_hex(&out),
        output_rgba8: out,
    })
}
