// SPDX-License-Identifier: Apache-2.0

//! AI Shot-to-Shot Oklab Continuity Color Match with vectorscope I-line
//! skin-tone hue protection, paired with a bit-consistent CPU parity oracle
//! and static `naga` WGSL compute shader validation.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;
use crate::uniforms::{linear_srgb_to_oklab, oklab_to_linear_srgb};

/// Minimum allowed overall color-transfer blend strength.
pub const MIN_MATCH_STRENGTH: f32 = 0.0;
/// Maximum allowed overall color-transfer blend strength.
pub const MAX_MATCH_STRENGTH: f32 = 1.0;
/// Minimum allowed luminance transfer weight (`0.0` = chroma-only).
pub const MIN_LUMA_WEIGHT: f32 = 0.0;
/// Maximum allowed luminance transfer weight (`1.0` = full L*a*b* transfer).
pub const MAX_LUMA_WEIGHT: f32 = 1.0;
/// Minimum allowed I-line skin-tone protection strength.
pub const MIN_SKIN_PROTECTION: f32 = 0.0;
/// Maximum allowed I-line skin-tone protection strength.
pub const MAX_SKIN_PROTECTION: f32 = 1.0;
/// Minimum allowed skin-tone hue tolerance in radians.
pub const MIN_SKIN_HUE_TOLERANCE: f32 = 0.05;
/// Maximum allowed skin-tone hue tolerance in radians.
pub const MAX_SKIN_HUE_TOLERANCE: f32 = 0.60;
/// Lower clamp on Reinhard standard-deviation transfer ratio to prevent collapse.
pub const MIN_SCALE_CLAMP: f32 = 0.25;
/// Upper clamp on Reinhard standard-deviation transfer ratio to prevent noise blowup.
pub const MAX_SCALE_CLAMP: f32 = 4.0;
/// Vectorscope I-line skin-tone center hue angle in Oklab (`~41.2°`).
pub const OKLAB_SKIN_I_LINE_RAD: f32 = 0.72;

/// Static WGSL compute shader (`8x8` workgroup) implementing Oklab Reinhard
/// moment color transfer with I-line skin-tone hue protection.
pub const COLOR_MATCH_OKLAB_WGSL: &str = include_str!("wgsl/color_match_oklab.wgsl");

/// User-facing configuration for shot-to-shot Oklab continuity color matching.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ContinuityColorMatchConfig {
    /// Overall color-match blend strength (`0.0..=1.0`).
    pub strength: f32,
    /// Weight applied to Oklab lightness transfer (`0.0` = chroma-only, `1.0` = full).
    pub luma_weight: f32,
    /// I-line skin-tone protection factor (`0.0` = none, `1.0` = full skin preservation).
    pub skin_protection: f32,
    /// Angular half-width around the Oklab I-line skin hue in radians (`0.05..=0.60`).
    pub skin_hue_tolerance: f32,
}

impl Default for ContinuityColorMatchConfig {
    fn default() -> Self {
        Self {
            strength: 0.85,
            luma_weight: 0.75,
            skin_protection: 0.80,
            skin_hue_tolerance: 0.28,
        }
    }
}

impl ContinuityColorMatchConfig {
    /// Validates all configuration bounds fail-closed.
    pub fn validate(&self) -> ShaderResult<()> {
        validate_bound("strength", self.strength, MIN_MATCH_STRENGTH, MAX_MATCH_STRENGTH)?;
        validate_bound("luma_weight", self.luma_weight, MIN_LUMA_WEIGHT, MAX_LUMA_WEIGHT)?;
        validate_bound(
            "skin_protection",
            self.skin_protection,
            MIN_SKIN_PROTECTION,
            MAX_SKIN_PROTECTION,
        )?;
        validate_bound(
            "skin_hue_tolerance",
            self.skin_hue_tolerance,
            MIN_SKIN_HUE_TOLERANCE,
            MAX_SKIN_HUE_TOLERANCE,
        )?;
        Ok(())
    }
}

/// Per-channel Oklab first- and second-moment statistics for a frame.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OklabMomentStats {
    /// Mean `[L, a, b]` across all pixels.
    pub mean: [f32; 3],
    /// Standard deviation `[sigma_L, sigma_a, sigma_b]` across all pixels.
    pub std_dev: [f32; 3],
    /// Fraction of pixels falling within the I-line skin-tone mask (`0.0..=1.0`).
    pub skin_pixel_ratio: f32,
}

/// GPU uniform layout matching `color_match_oklab.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ContinuityColorMatchUniforms {
    /// Source shot mean `[L, a, b, 0.0]` in Oklab.
    pub src_mean: [f32; 4],
    /// Reference shot mean `[L, a, b, 0.0]` in Oklab.
    pub dst_mean: [f32; 4],
    /// Clamped Reinhard standard-deviation transfer ratios `[sL, sa, sb, 0.0]`.
    pub scale: [f32; 4],
    /// Overall blend strength (`0.0..=1.0`).
    pub strength: f32,
    /// Luminance transfer weight (`0.0..=1.0`).
    pub luma_weight: f32,
    /// Skin-tone I-line protection factor (`0.0..=1.0`).
    pub skin_protection: f32,
    /// Skin-tone hue tolerance in radians (`0.05..=0.60`).
    pub skin_hue_tolerance: f32,
}

impl ContinuityColorMatchUniforms {
    /// Validates uniform finiteness and bounds fail-closed.
    pub fn validate(&self) -> ShaderResult<()> {
        for (field, vec) in [
            ("src_mean", self.src_mean),
            ("dst_mean", self.dst_mean),
            ("scale", self.scale),
        ] {
            if vec.iter().any(|x| !x.is_finite()) {
                return Err(ShaderError::InvalidUniform {
                    field,
                    reason: "contains non-finite float".to_string(),
                });
            }
        }
        for &s in self.scale.iter().take(3) {
            validate_bound("scale", s, MIN_SCALE_CLAMP, MAX_SCALE_CLAMP)?;
        }
        validate_bound("strength", self.strength, MIN_MATCH_STRENGTH, MAX_MATCH_STRENGTH)?;
        validate_bound("luma_weight", self.luma_weight, MIN_LUMA_WEIGHT, MAX_LUMA_WEIGHT)?;
        validate_bound(
            "skin_protection",
            self.skin_protection,
            MIN_SKIN_PROTECTION,
            MAX_SKIN_PROTECTION,
        )?;
        validate_bound(
            "skin_hue_tolerance",
            self.skin_hue_tolerance,
            MIN_SKIN_HUE_TOLERANCE,
            MAX_SKIN_HUE_TOLERANCE,
        )?;
        Ok(())
    }
}

/// Complete telemetry report produced by `apply_continuity_color_match_rgba8`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContinuityColorMatchReport {
    /// Resolved GPU/CPU uniforms applied to the frame.
    pub uniforms: ContinuityColorMatchUniforms,
    /// Oklab moment statistics of the source frame.
    pub src_stats: OklabMomentStats,
    /// Oklab moment statistics of the reference frame.
    pub ref_stats: OklabMomentStats,
    /// Oklab moment statistics of the matched output frame.
    pub matched_stats: OklabMomentStats,
    /// Mean Oklab Euclidean distance (`ΔE_ok`) between source and reference means before match.
    pub mean_delta_e_before: f32,
    /// Mean Oklab Euclidean distance (`ΔE_ok`) between matched and reference means after match.
    pub mean_delta_e_after: f32,
    /// Mean Oklab shift (`ΔE_ok`) experienced by skin-tone pixels (lower = stronger protection).
    pub skin_delta_e_after: f32,
    /// Fraction of source pixels detected inside the I-line skin-tone mask (`0.0..=1.0`).
    pub skin_pixel_ratio: f32,
}

/// Statically parses and validates `COLOR_MATCH_OKLAB_WGSL` using `naga`.
pub fn validate_color_match_oklab_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("color_match_oklab", COLOR_MATCH_OKLAB_WGSL)
}

fn validate_bound(field: &'static str, value: f32, min: f32, max: f32) -> ShaderResult<()> {
    if !value.is_finite() || value < min || value > max {
        return Err(ShaderError::InvalidUniform {
            field,
            reason: format!("value {value} must be finite and within [{min}, {max}]"),
        });
    }
    Ok(())
}

fn validate_rgba_buffer(buf: &[u8], width: u32, height: u32, label: &str) -> ShaderResult<usize> {
    if width == 0 || height == 0 {
        return Err(ShaderError::InvalidBuffer {
            reason: "frame dimensions must be non-zero".to_string(),
        });
    }
    let pixel_count = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| ShaderError::InvalidBuffer {
            reason: "frame pixel count overflowed usize".to_string(),
        })?;
    let expected = pixel_count
        .checked_mul(4)
        .ok_or_else(|| ShaderError::InvalidBuffer {
            reason: "RGBA8 buffer byte length overflowed usize".to_string(),
        })?;
    if buf.len() != expected {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "expected {expected} {label} RGBA8 bytes for {width}x{height}, got {}",
                buf.len()
            ),
        });
    }
    Ok(pixel_count)
}

#[inline]
fn srgb_to_linear_channel(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_to_srgb_channel(c: f32) -> f32 {
    let clamped = c.clamp(0.0, 1.0);
    if clamped <= 0.003_130_8 {
        clamped * 12.92
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    }
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Evaluates the vectorscope I-line skin-tone protection mask (`0.0..=1.0`) in Oklab.
#[must_use]
pub fn evaluate_skin_i_line_mask(lab: [f32; 3], skin_hue_tolerance: f32) -> f32 {
    let chroma = (lab[1] * lab[1] + lab[2] * lab[2]).sqrt();
    let hue = lab[2].atan2(lab[1]);
    let delta = hue - OKLAB_SKIN_I_LINE_RAD;
    let d_hue = delta.sin().atan2(delta.cos()).abs();
    let hue_mask = 1.0 - smoothstep(skin_hue_tolerance * 0.5, skin_hue_tolerance, d_hue);
    let chroma_mask = smoothstep(0.02, 0.05, chroma) * (1.0 - smoothstep(0.16, 0.24, chroma));
    let luma_mask = smoothstep(0.18, 0.28, lab[0]) * (1.0 - smoothstep(0.86, 0.96, lab[0]));
    (hue_mask * chroma_mask * luma_mask).clamp(0.0, 1.0)
}

#[inline]
fn rgba_pixel_to_oklab(px: &[u8]) -> [f32; 3] {
    let lin = [
        srgb_to_linear_channel(f32::from(px[0]) / 255.0),
        srgb_to_linear_channel(f32::from(px[1]) / 255.0),
        srgb_to_linear_channel(f32::from(px[2]) / 255.0),
    ];
    linear_srgb_to_oklab(lin)
}

/// Computes Oklab mean, standard deviation, and skin-tone ratio for an `RGBA8` frame.
pub fn compute_oklab_stats_rgba8(
    rgba: &[u8],
    width: u32,
    height: u32,
    skin_hue_tolerance: f32,
) -> ShaderResult<OklabMomentStats> {
    validate_bound(
        "skin_hue_tolerance",
        skin_hue_tolerance,
        MIN_SKIN_HUE_TOLERANCE,
        MAX_SKIN_HUE_TOLERANCE,
    )?;
    let pixel_count = validate_rgba_buffer(rgba, width, height, "frame")?;
    let mut sum = [0.0_f64; 3];
    let mut labs = Vec::with_capacity(pixel_count);
    let mut skin_hits = 0_usize;

    for idx in 0..pixel_count {
        let base = idx * 4;
        let lab = rgba_pixel_to_oklab(&rgba[base..base + 4]);
        for c in 0..3 {
            sum[c] += f64::from(lab[c]);
        }
        if evaluate_skin_i_line_mask(lab, skin_hue_tolerance) >= 0.35 {
            skin_hits += 1;
        }
        labs.push(lab);
    }

    let n = pixel_count as f64;
    let mean = [(sum[0] / n) as f32, (sum[1] / n) as f32, (sum[2] / n) as f32];
    let mut var = [0.0_f64; 3];
    for lab in &labs {
        for c in 0..3 {
            let d = f64::from(lab[c] - mean[c]);
            var[c] += d * d;
        }
    }
    let std_dev = [
        (var[0] / n).sqrt() as f32,
        (var[1] / n).sqrt() as f32,
        (var[2] / n).sqrt() as f32,
    ];
    Ok(OklabMomentStats {
        mean,
        std_dev,
        skin_pixel_ratio: (skin_hits as f64 / n) as f32,
    })
}

/// Computes validated Oklab Reinhard moment transfer uniforms from source and reference shots.
pub fn compute_continuity_uniforms(
    src_rgba: &[u8],
    ref_rgba: &[u8],
    width: u32,
    height: u32,
    config: &ContinuityColorMatchConfig,
) -> ShaderResult<(ContinuityColorMatchUniforms, OklabMomentStats, OklabMomentStats)> {
    config.validate()?;
    let src_stats = compute_oklab_stats_rgba8(src_rgba, width, height, config.skin_hue_tolerance)?;
    let ref_stats = compute_oklab_stats_rgba8(ref_rgba, width, height, config.skin_hue_tolerance)?;

    let mut scale = [1.0_f32; 4];
    for c in 0..3 {
        let ratio = if src_stats.std_dev[c] > 1e-4 {
            (ref_stats.std_dev[c] / src_stats.std_dev[c]).clamp(MIN_SCALE_CLAMP, MAX_SCALE_CLAMP)
        } else {
            1.0
        };
        scale[c] = ratio;
    }
    scale[3] = 0.0;

    let uniforms = ContinuityColorMatchUniforms {
        src_mean: [src_stats.mean[0], src_stats.mean[1], src_stats.mean[2], 0.0],
        dst_mean: [ref_stats.mean[0], ref_stats.mean[1], ref_stats.mean[2], 0.0],
        scale,
        strength: config.strength,
        luma_weight: config.luma_weight,
        skin_protection: config.skin_protection,
        skin_hue_tolerance: config.skin_hue_tolerance,
    };
    uniforms.validate()?;
    Ok((uniforms, src_stats, ref_stats))
}

#[inline]
fn oklab_delta_e(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dl = a[0] - b[0];
    let da = a[1] - b[1];
    let db = a[2] - b[2];
    (dl * dl + da * da + db * db).sqrt()
}

/// Deterministic CPU parity oracle matching `COLOR_MATCH_OKLAB_WGSL`.
///
/// Transfers Oklab first- and second-moment color statistics from `ref_rgba`
/// onto `src_rgba` while protecting skin-tone pixels along the vectorscope I-line.
pub fn apply_continuity_color_match_rgba8(
    src_rgba: &[u8],
    ref_rgba: &[u8],
    width: u32,
    height: u32,
    config: &ContinuityColorMatchConfig,
) -> ShaderResult<(Vec<u8>, ContinuityColorMatchReport)> {
    let (uniforms, src_stats, ref_stats) =
        compute_continuity_uniforms(src_rgba, ref_rgba, width, height, config)?;
    let pixel_count = validate_rgba_buffer(src_rgba, width, height, "source")?;
    let mut out = vec![0_u8; pixel_count * 4];
    let mut skin_delta_sum = 0.0_f64;
    let mut skin_count = 0_usize;

    for idx in 0..pixel_count {
        let base = idx * 4;
        let lab = rgba_pixel_to_oklab(&src_rgba[base..base + 4]);

        let matched_l = uniforms.dst_mean[0] + (lab[0] - uniforms.src_mean[0]) * uniforms.scale[0];
        let matched_a = uniforms.dst_mean[1] + (lab[1] - uniforms.src_mean[1]) * uniforms.scale[1];
        let matched_b = uniforms.dst_mean[2] + (lab[2] - uniforms.src_mean[2]) * uniforms.scale[2];

        let transferred = [
            lab[0] * (1.0 - uniforms.luma_weight) + matched_l * uniforms.luma_weight,
            matched_a,
            matched_b,
        ];

        let skin_mask = evaluate_skin_i_line_mask(lab, uniforms.skin_hue_tolerance);
        let eff_strength =
            (uniforms.strength * (1.0 - skin_mask * uniforms.skin_protection)).clamp(0.0, 1.0);
        let out_lab = [
            lab[0] * (1.0 - eff_strength) + transferred[0] * eff_strength,
            lab[1] * (1.0 - eff_strength) + transferred[1] * eff_strength,
            lab[2] * (1.0 - eff_strength) + transferred[2] * eff_strength,
        ];

        let lin = oklab_to_linear_srgb(out_lab);
        out[base] = (linear_to_srgb_channel(lin[0]) * 255.0).round() as u8;
        out[base + 1] = (linear_to_srgb_channel(lin[1]) * 255.0).round() as u8;
        out[base + 2] = (linear_to_srgb_channel(lin[2]) * 255.0).round() as u8;
        out[base + 3] = src_rgba[base + 3];

        if skin_mask >= 0.35 {
            let quantized_lab = rgba_pixel_to_oklab(&out[base..base + 4]);
            skin_delta_sum += f64::from(oklab_delta_e(lab, quantized_lab));
            skin_count += 1;
        }
    }

    let matched_stats =
        compute_oklab_stats_rgba8(&out, width, height, config.skin_hue_tolerance)?;
    let mean_delta_e_before = oklab_delta_e(src_stats.mean, ref_stats.mean);
    let mean_delta_e_after = oklab_delta_e(matched_stats.mean, ref_stats.mean);
    let skin_delta_e_after = if skin_count > 0 {
        (skin_delta_sum / skin_count as f64) as f32
    } else {
        0.0
    };

    let report = ContinuityColorMatchReport {
        uniforms,
        src_stats,
        ref_stats,
        matched_stats,
        mean_delta_e_before,
        mean_delta_e_after,
        skin_delta_e_after,
        skin_pixel_ratio: src_stats.skin_pixel_ratio,
    };
    Ok((out, report))
}
