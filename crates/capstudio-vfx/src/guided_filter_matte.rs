// SPDX-License-Identifier: Apache-2.0

//! Fast `O(N)` Guided Image Filter matte refiner (He, Sun & Tang, ECCV 2010 / TPAMI 2013).
//!
//! Refines coarse portrait or chroma-key alpha mattes against a luma or 3-channel RGB
//! guidance frame in linear time independent of filter radius, with optional separable
//! `O(N)` morphological fringe cleanup.

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};
use crate::guided_filter_ops::{guided_filter_rgb, guided_filter_scalar, separable_morph_f32};

/// Maximum supported image dimension (8K UHD width ceiling).
pub const MAX_GUIDED_DIM: u32 = 8192;
/// Maximum supported total pixel count (8K UHD = 7680 x 4320 ~ 33.18M).
pub const MAX_GUIDED_PIXELS: usize = 33_554_432;
/// Maximum supported guided-filter window radius in pixels.
pub const MAX_GUIDED_RADIUS: u32 = 256;
/// Maximum supported morphological pre-pass radius in pixels.
pub const MAX_MORPH_RADIUS: u32 = 32;

/// Guidance channel mode for matte refinement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuidedGuidanceMode {
    /// Rec.709 scalar luminance guidance (fast 1-channel variance model).
    Luma,
    /// Full 3-channel RGB covariance guidance (preserves isoluminant color edges).
    Rgb,
}

/// Optional separable morphological pre-pass applied to the coarse alpha matte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatteMorphology {
    /// Bypass morphological pre-pass.
    None,
    /// Shrinks foreground edges to suppress outer spill fringes.
    Erode,
    /// Expands foreground edges to recover thin hair or wispy edges.
    Dilate,
    /// Erode followed by dilate: removes isolated background speckles.
    Open,
    /// Dilate followed by erode: fills small interior pinholes.
    Close,
}

/// Configuration for the `O(N)` Guided Image Filter matte refiner.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GuidedMatteConfig {
    /// Local box window radius (`1..=256`).
    pub radius: u32,
    /// Regularization parameter `eps` in `(0.0, 1.0]` controlling edge vs. smooth tradeoff.
    pub eps: f64,
    /// Scalar luma or full 3x3 RGB covariance guidance.
    pub guidance_mode: GuidedGuidanceMode,
    /// Optional morphological pre-pass on the coarse matte.
    pub morphology: MatteMorphology,
    /// Radius for the morphological pre-pass (`0..=32`).
    pub morph_radius: u32,
}

impl Default for GuidedMatteConfig {
    fn default() -> Self {
        Self {
            radius: 8,
            eps: 1e-3,
            guidance_mode: GuidedGuidanceMode::Rgb,
            morphology: MatteMorphology::None,
            morph_radius: 0,
        }
    }
}

impl GuidedMatteConfig {
    /// Validates all configuration bounds fail-closed.
    pub fn validate(&self) -> VfxResult<()> {
        if self.radius == 0 || self.radius > MAX_GUIDED_RADIUS {
            return Err(VfxError::InvalidConfig {
                reason: "guided filter radius must be in 1..=256",
            });
        }
        if !self.eps.is_finite() || self.eps <= 0.0 || self.eps > 1.0 {
            return Err(VfxError::InvalidConfig {
                reason: "guided filter eps must be finite and in (0.0, 1.0]",
            });
        }
        if self.morph_radius > MAX_MORPH_RADIUS {
            return Err(VfxError::InvalidConfig {
                reason: "morphology radius must be in 0..=32",
            });
        }
        Ok(())
    }
}

/// Summary telemetry emitted alongside a refined matte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuidedMatteMetrics {
    pub width: u32,
    pub height: u32,
    pub radius: u32,
    pub eps: f64,
    pub guidance_mode: GuidedGuidanceMode,
    pub morphology: MatteMorphology,
    pub morph_radius: u32,
    pub mean_alpha_before: f64,
    pub mean_alpha_after: f64,
    pub mean_abs_delta: f64,
    pub min_alpha: f32,
    pub max_alpha: f32,
    pub opaque_ratio: f64,
    pub transparent_ratio: f64,
    pub soft_edge_ratio: f64,
}

/// Output of `refine_matte_luma_f32` or `refine_matte_rgba8`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuidedMatteResult {
    pub refined_alpha: Vec<f32>,
    pub metrics: GuidedMatteMetrics,
}

fn validate_dimensions(width: u32, height: u32) -> VfxResult<(usize, usize, usize)> {
    if width == 0 || height == 0 {
        return Err(VfxError::InvalidConfig {
            reason: "guided matte dimensions must be non-zero",
        });
    }
    if width > MAX_GUIDED_DIM || height > MAX_GUIDED_DIM {
        return Err(VfxError::InvalidConfig {
            reason: "guided matte dimensions exceed 8K ceiling",
        });
    }
    let w = width as usize;
    let h = height as usize;
    let pixels = w.checked_mul(h).ok_or(VfxError::InvalidConfig {
        reason: "guided matte pixel count overflow",
    })?;
    if pixels > MAX_GUIDED_PIXELS {
        return Err(VfxError::InvalidConfig {
            reason: "guided matte pixel count exceeds 8K ceiling",
        });
    }
    Ok((w, h, pixels))
}

fn validate_alpha_slice(coarse_alpha: &[f32], pixels: usize) -> VfxResult<()> {
    if coarse_alpha.len() != pixels {
        return Err(VfxError::InvalidConfig {
            reason: "coarse alpha length must equal width * height",
        });
    }
    if !coarse_alpha.iter().all(|v| v.is_finite()) {
        return Err(VfxError::InvalidConfig {
            reason: "coarse alpha contains non-finite values",
        });
    }
    Ok(())
}

fn preprocess_alpha(
    coarse_alpha: &[f32],
    w: usize,
    h: usize,
    morphology: MatteMorphology,
    morph_radius: u32,
) -> Vec<f64> {
    let clamped: Vec<f32> = coarse_alpha.iter().map(|v| v.clamp(0.0, 1.0)).collect();
    let r = morph_radius as usize;
    let morphed = if r == 0 {
        clamped
    } else {
        match morphology {
            MatteMorphology::None => clamped,
            MatteMorphology::Erode => separable_morph_f32(&clamped, w, h, r, false),
            MatteMorphology::Dilate => separable_morph_f32(&clamped, w, h, r, true),
            MatteMorphology::Open => {
                let eroded = separable_morph_f32(&clamped, w, h, r, false);
                separable_morph_f32(&eroded, w, h, r, true)
            }
            MatteMorphology::Close => {
                let dilated = separable_morph_f32(&clamped, w, h, r, true);
                separable_morph_f32(&dilated, w, h, r, false)
            }
        }
    };
    morphed.into_iter().map(f64::from).collect()
}

fn summarize_metrics(
    width: u32,
    height: u32,
    config: &GuidedMatteConfig,
    guidance_mode: GuidedGuidanceMode,
    coarse_alpha: &[f32],
    refined_alpha: &[f32],
) -> GuidedMatteMetrics {
    let n = refined_alpha.len() as f64;
    let mut sum_before = 0.0_f64;
    let mut sum_after = 0.0_f64;
    let mut sum_abs_delta = 0.0_f64;
    let mut min_alpha = 1.0_f32;
    let mut max_alpha = 0.0_f32;
    let mut opaque = 0_usize;
    let mut transparent = 0_usize;

    for (&before, &after) in coarse_alpha.iter().zip(refined_alpha.iter()) {
        let b_clamped = before.clamp(0.0, 1.0);
        sum_before += f64::from(b_clamped);
        sum_after += f64::from(after);
        sum_abs_delta += f64::from((after - b_clamped).abs());
        if after < min_alpha {
            min_alpha = after;
        }
        if after > max_alpha {
            max_alpha = after;
        }
        if after >= 0.98 {
            opaque += 1;
        } else if after <= 0.02 {
            transparent += 1;
        }
    }

    let soft = refined_alpha.len().saturating_sub(opaque + transparent);
    GuidedMatteMetrics {
        width,
        height,
        radius: config.radius,
        eps: config.eps,
        guidance_mode,
        morphology: config.morphology,
        morph_radius: config.morph_radius,
        mean_alpha_before: sum_before / n,
        mean_alpha_after: sum_after / n,
        mean_abs_delta: sum_abs_delta / n,
        min_alpha,
        max_alpha,
        opaque_ratio: (opaque as f64) / n,
        transparent_ratio: (transparent as f64) / n,
        soft_edge_ratio: (soft as f64) / n,
    }
}

/// Refines a coarse alpha matte `[0.0, 1.0]` using a scalar luma guidance frame `[0.0, 1.0]`.
pub fn refine_matte_luma_f32(
    guidance_luma: &[f32],
    coarse_alpha: &[f32],
    width: u32,
    height: u32,
    config: &GuidedMatteConfig,
) -> VfxResult<GuidedMatteResult> {
    config.validate()?;
    let (w, h, pixels) = validate_dimensions(width, height)?;
    if guidance_luma.len() != pixels {
        return Err(VfxError::InvalidConfig {
            reason: "guidance luma length must equal width * height",
        });
    }
    if !guidance_luma.iter().all(|v| v.is_finite()) {
        return Err(VfxError::InvalidConfig {
            reason: "guidance luma contains non-finite values",
        });
    }
    validate_alpha_slice(coarse_alpha, pixels)?;

    let guide: Vec<f64> = guidance_luma
        .iter()
        .map(|v| f64::from(v.clamp(0.0, 1.0)))
        .collect();
    let p = preprocess_alpha(coarse_alpha, w, h, config.morphology, config.morph_radius);
    let refined_alpha = guided_filter_scalar(&guide, &p, w, h, config.radius as usize, config.eps);
    let metrics = summarize_metrics(
        width,
        height,
        config,
        GuidedGuidanceMode::Luma,
        coarse_alpha,
        &refined_alpha,
    );

    Ok(GuidedMatteResult {
        refined_alpha,
        metrics,
    })
}

/// Refines a coarse alpha matte `[0.0, 1.0]` using an interleaved `RGBA8` guidance frame.
pub fn refine_matte_rgba8(
    guidance_rgba8: &[u8],
    coarse_alpha: &[f32],
    width: u32,
    height: u32,
    config: &GuidedMatteConfig,
) -> VfxResult<GuidedMatteResult> {
    config.validate()?;
    let (w, h, pixels) = validate_dimensions(width, height)?;
    let expected_bytes = pixels.checked_mul(4).ok_or(VfxError::InvalidConfig {
        reason: "guidance RGBA8 byte count overflow",
    })?;
    if guidance_rgba8.len() != expected_bytes {
        return Err(VfxError::InvalidConfig {
            reason: "guidance RGBA8 length must equal width * height * 4",
        });
    }
    validate_alpha_slice(coarse_alpha, pixels)?;

    let p = preprocess_alpha(coarse_alpha, w, h, config.morphology, config.morph_radius);
    let radius = config.radius as usize;
    let (rgba_chunks, _) = guidance_rgba8.as_chunks::<4>();

    let refined_alpha = match config.guidance_mode {
        GuidedGuidanceMode::Luma => {
            let mut luma = Vec::with_capacity(pixels);
            for px in rgba_chunks {
                let r = f64::from(px[0]) / 255.0;
                let g = f64::from(px[1]) / 255.0;
                let b = f64::from(px[2]) / 255.0;
                luma.push(0.2126 * r + 0.7152 * g + 0.0722 * b);
            }
            guided_filter_scalar(&luma, &p, w, h, radius, config.eps)
        }
        GuidedGuidanceMode::Rgb => {
            let mut r_ch = Vec::with_capacity(pixels);
            let mut g_ch = Vec::with_capacity(pixels);
            let mut b_ch = Vec::with_capacity(pixels);
            for px in rgba_chunks {
                r_ch.push(f64::from(px[0]) / 255.0);
                g_ch.push(f64::from(px[1]) / 255.0);
                b_ch.push(f64::from(px[2]) / 255.0);
            }
            guided_filter_rgb([&r_ch, &g_ch, &b_ch], &p, w, h, radius, config.eps)
        }
    };

    let metrics = summarize_metrics(
        width,
        height,
        config,
        config.guidance_mode,
        coarse_alpha,
        &refined_alpha,
    );
    Ok(GuidedMatteResult {
        refined_alpha,
        metrics,
    })
}

/// Writes a refined `[0.0, 1.0]` alpha matte into the alpha channel of an `RGBA8` frame in place.
pub fn apply_refined_alpha_to_rgba8(rgba8: &mut [u8], refined_alpha: &[f32]) -> VfxResult<()> {
    let expected_bytes = refined_alpha
        .len()
        .checked_mul(4)
        .ok_or(VfxError::InvalidConfig {
            reason: "RGBA8 target byte count overflow",
        })?;
    if rgba8.len() != expected_bytes {
        return Err(VfxError::InvalidConfig {
            reason: "RGBA8 buffer length must equal refined_alpha.len() * 4",
        });
    }
    if !refined_alpha.iter().all(|v| v.is_finite()) {
        return Err(VfxError::InvalidConfig {
            reason: "refined alpha contains non-finite values",
        });
    }
    let (rgba_chunks, _) = rgba8.as_chunks_mut::<4>();
    for (px, &a) in rgba_chunks.iter_mut().zip(refined_alpha.iter()) {
        px[3] = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    Ok(())
}
