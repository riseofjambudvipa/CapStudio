// SPDX-License-Identifier: Apache-2.0

//! Telea (2004) Fast-Marching Method (FMM) image inpainting inside feathered alpha
//! and M25.2 [`RotoMaskResult`] rotoscoping masks.

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};
use crate::roto_bezier_mask::RotoMaskResult;
use crate::telea_fmm_ops::{
    build_roi_mask_flags, compute_roi_and_mask_stats, run_telea_fmm_roi, FLAG_KNOWN,
};

/// Maximum supported canvas dimension (8K UHD width ceiling).
pub const MAX_INPAINT_DIM: u32 = 8192;
/// Maximum supported padded ROI pixel count (`4 Mi` pixels) to bound RAM usage.
pub const MAX_INPAINT_ROI_PIXELS: usize = 4_194_304;
/// Maximum allowed Telea neighborhood radius `epsilon_radius`.
pub const MAX_EPSILON_RADIUS: u32 = 15;
/// Maximum allowed mask dilation radius in pixels.
pub const MAX_MASK_DILATE_PX: u32 = 8;

/// Configuration parameters for Telea FMM inpainting.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TeleaInpaintConfig {
    /// Neighborhood radius `ε ∈ [1, 15]` for directional weighted extrapolation.
    pub epsilon_radius: u32,
    /// Alpha threshold in `[0.0, 1.0]` above which pixels belong to the hole `Ω`.
    pub mask_threshold: f32,
    /// Morphological mask dilation radius in pixels (`0..=8`).
    pub mask_dilate_px: u32,
}

impl Default for TeleaInpaintConfig {
    fn default() -> Self {
        Self {
            epsilon_radius: 5,
            mask_threshold: 0.5,
            mask_dilate_px: 0,
        }
    }
}

impl TeleaInpaintConfig {
    /// Validates all Telea inpainting parameters fail-closed.
    pub fn validate(&self) -> VfxResult<()> {
        if self.epsilon_radius == 0 || self.epsilon_radius > MAX_EPSILON_RADIUS {
            return Err(VfxError::InvalidConfig {
                reason: "telea epsilon_radius must be in 1..=15",
            });
        }
        if self.mask_dilate_px > MAX_MASK_DILATE_PX {
            return Err(VfxError::InvalidConfig {
                reason: "telea mask_dilate_px must be in 0..=8",
            });
        }
        if !self.mask_threshold.is_finite() || !(0.0..=1.0).contains(&self.mask_threshold) {
            return Err(VfxError::InvalidConfig {
                reason: "telea mask_threshold must be finite in 0.0..=1.0",
            });
        }
        Ok(())
    }
}

/// Summary telemetry emitted alongside every Telea inpainting pass.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TeleaInpaintMetrics {
    /// ROI top-left X coordinate in canvas pixels.
    pub roi_x: u32,
    /// ROI top-left Y coordinate in canvas pixels.
    pub roi_y: u32,
    /// ROI width in pixels.
    pub roi_width: u32,
    /// ROI height in pixels.
    pub roi_height: u32,
    /// Number of pixels originally exceeding `mask_threshold`.
    pub masked_pixels: usize,
    /// Number of pixels masked after morphological dilation.
    pub dilated_masked_pixels: usize,
    /// Number of pixels reconstructed by the Fast-Marching Method.
    pub inpainted_pixels: usize,
    /// Maximum Eikonal arrival distance `T` reached inside the hole.
    pub max_distance_t: f64,
}

/// Output frame and telemetry from Telea FMM inpainting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeleaInpaintResult {
    /// Canvas width in pixels.
    pub width: u32,
    /// Canvas height in pixels.
    pub height: u32,
    /// Reconstructed interleaved `RGBA8` frame buffer.
    pub rgba: Vec<u8>,
    /// Execution metrics and ROI bounds.
    pub metrics: TeleaInpaintMetrics,
}

/// Inpaints masked regions of an interleaved `RGBA8` frame using Telea (2004) FMM.
///
/// Pixels outside the dilated mask are guaranteed to remain bit-for-bit identical.
pub fn inpaint_telea_rgba8(
    rgba: &[u8],
    width: u32,
    height: u32,
    mask_alpha: &[f32],
    config: &TeleaInpaintConfig,
) -> VfxResult<TeleaInpaintResult> {
    config.validate()?;
    if width == 0 || height == 0 || width > MAX_INPAINT_DIM || height > MAX_INPAINT_DIM {
        return Err(VfxError::InvalidConfig {
            reason: "telea canvas dimensions must be in 1..=8192",
        });
    }
    let total_pixels = (width as usize)
        .checked_mul(height as usize)
        .ok_or(VfxError::InvalidConfig {
            reason: "telea canvas pixel count overflow",
        })?;
    let expected_rgba = total_pixels.checked_mul(4).ok_or(VfxError::InvalidConfig {
        reason: "telea RGBA buffer size overflow",
    })?;
    if rgba.len() != expected_rgba {
        return Err(VfxError::InvalidConfig {
            reason: "telea RGBA buffer length does not match dimensions",
        });
    }
    if mask_alpha.len() != total_pixels {
        return Err(VfxError::InvalidConfig {
            reason: "telea mask buffer length does not match dimensions",
        });
    }
    if mask_alpha.iter().any(|v| !v.is_finite()) {
        return Err(VfxError::InvalidConfig {
            reason: "telea mask contains non-finite alpha values",
        });
    }

    let (masked_pixels, roi_opt) = compute_roi_and_mask_stats(
        width,
        height,
        mask_alpha,
        config.mask_threshold,
        config.mask_dilate_px,
        config.epsilon_radius,
    );
    let Some(roi) = roi_opt else {
        return Ok(TeleaInpaintResult {
            width,
            height,
            rgba: rgba.to_vec(),
            metrics: TeleaInpaintMetrics {
                roi_x: 0,
                roi_y: 0,
                roi_width: 0,
                roi_height: 0,
                masked_pixels: 0,
                dilated_masked_pixels: 0,
                inpainted_pixels: 0,
                max_distance_t: 0.0,
            },
        });
    };

    if masked_pixels >= total_pixels {
        return Err(VfxError::InvalidConfig {
            reason: "telea cannot inpaint a 100% masked canvas",
        });
    }
    if roi.pixel_count() > MAX_INPAINT_ROI_PIXELS {
        return Err(VfxError::InvalidConfig {
            reason: "telea padded ROI exceeds 4,194,304 pixel limit",
        });
    }

    let canvas_w = width as usize;
    let rw = roi.width as usize;
    let rh = roi.height as usize;
    let rx = roi.x as usize;
    let ry = roi.y as usize;

    let (mut flags, dilated_masked_pixels) = build_roi_mask_flags(
        canvas_w,
        mask_alpha,
        config.mask_threshold,
        config.mask_dilate_px as usize,
        roi,
    );
    if flags.iter().all(|&f| f != FLAG_KNOWN) {
        return Err(VfxError::InvalidConfig {
            reason: "telea dilated mask covers entire ROI with no known boundary",
        });
    }
    let original_flags = flags.clone();

    // Extract ROI RGB values into working f32 buffer.
    let mut rgb = vec![[0.0_f32; 3]; rw * rh];
    for y in 0..rh {
        let src_row = (ry + y) * canvas_w + rx;
        let dst_row = y * rw;
        for x in 0..rw {
            let p = (src_row + x) * 4;
            rgb[dst_row + x] = [
                f32::from(rgba[p]),
                f32::from(rgba[p + 1]),
                f32::from(rgba[p + 2]),
            ];
        }
    }

    let (inpainted_pixels, max_distance_t) =
        run_telea_fmm_roi(rw, rh, config.epsilon_radius, &mut flags, &mut rgb);

    // Write back ONLY originally masked (post-dilation) pixels; unmasked remain bit-identical.
    let mut out_rgba = rgba.to_vec();
    for y in 0..rh {
        let dst_row = (ry + y) * canvas_w + rx;
        let src_row = y * rw;
        for x in 0..rw {
            let idx = src_row + x;
            if original_flags[idx] != FLAG_KNOWN {
                let p = (dst_row + x) * 4;
                let c = rgb[idx];
                out_rgba[p] = (c[0].round() as i32).clamp(0, 255) as u8;
                out_rgba[p + 1] = (c[1].round() as i32).clamp(0, 255) as u8;
                out_rgba[p + 2] = (c[2].round() as i32).clamp(0, 255) as u8;
            }
        }
    }

    Ok(TeleaInpaintResult {
        width,
        height,
        rgba: out_rgba,
        metrics: TeleaInpaintMetrics {
            roi_x: roi.x,
            roi_y: roi.y,
            roi_width: roi.width,
            roi_height: roi.height,
            masked_pixels,
            dilated_masked_pixels,
            inpainted_pixels,
            max_distance_t,
        },
    })
}

/// Convenience bridge that inpaints inside a rasterized M25.2 [`RotoMaskResult`].
pub fn inpaint_inside_roto_mask_rgba8(
    rgba: &[u8],
    mask: &RotoMaskResult,
    config: &TeleaInpaintConfig,
) -> VfxResult<TeleaInpaintResult> {
    inpaint_telea_rgba8(rgba, mask.width, mask.height, &mask.alpha, config)
}
