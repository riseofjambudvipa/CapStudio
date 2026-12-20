// SPDX-License-Identifier: Apache-2.0

//! Exposure and focus assist overlays (`FalseColor`, `Zebra`, `FocusPeaking`) for `RGBA8` frames.

use serde::{Deserialize, Serialize};

use crate::error::{RenderError, RenderResult};

/// Maximum supported frame dimension in pixels for assist overlay rendering.
const MAX_OVERLAY_DIMENSION: u32 = 8_192;

/// Minimum allowed IRE value for zebra thresholds.
const MIN_IRE: f32 = 0.0;

/// Maximum allowed IRE value for zebra thresholds (supports broadcast superwhite up to 109 IRE).
const MAX_IRE: f32 = 109.0;

/// Exposure or focus assist visualization mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssistOverlayMode {
    /// Cinematography false-color exposure zone map derived from Rec. 709 luma IRE.
    #[default]
    FalseColor,
    /// Animated diagonal zebra stripes over highlight-clipped and shadow-crushed pixels.
    Zebra,
    /// Sobel edge-detection focus peaking highlight blended over the source frame.
    FocusPeaking,
}

/// Configuration for diagonal zebra exposure warning stripes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ZebraConfig {
    /// Upper IRE threshold at or above which highlight clipping stripes are drawn.
    pub high_threshold_ire: f32,
    /// Lower IRE threshold at or below which shadow crush stripes are drawn.
    pub low_threshold_ire: f32,
    /// Repeating stripe period in pixels (must be greater than zero).
    pub stripe_period_px: u32,
    /// Phase offset in pixels for animating stripes across frames.
    pub frame_phase: u32,
}

impl Default for ZebraConfig {
    fn default() -> Self {
        Self {
            high_threshold_ire: 95.0,
            low_threshold_ire: 5.0,
            stripe_period_px: 8,
            frame_phase: 0,
        }
    }
}

/// Configuration for Sobel focus peaking edge highlights.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FocusPeakingConfig {
    /// Normalized Sobel gradient magnitude threshold (`>= 0.0`) to classify an edge pixel.
    pub sobel_threshold: f32,
    /// `RGBA8` highlight color blended over detected in-focus edges.
    pub highlight_rgba: [u8; 4],
    /// Alpha blend factor in `0.0..=1.0` applied on top of `highlight_rgba[3]`.
    pub blend_alpha: f32,
}

impl Default for FocusPeakingConfig {
    fn default() -> Self {
        Self {
            sobel_threshold: 0.25,
            highlight_rgba: [0, 255, 128, 255],
            blend_alpha: 0.85,
        }
    }
}

/// Summary exposure and focus telemetry computed alongside an assist overlay pass.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct AssistOverlayStats {
    /// Percentage of pixels (`0.0..=100.0`) at or above `high_threshold_ire`.
    pub clipped_high_pct: f32,
    /// Percentage of pixels (`0.0..=100.0`) at or below `low_threshold_ire`.
    pub crushed_low_pct: f32,
    /// Percentage of pixels (`0.0..=100.0`) with Sobel magnitude at or above `sobel_threshold`.
    pub focus_edge_pct: f32,
    /// Mean Rec. 709 luma across the frame in IRE (`0.0..=100.0` for SDR `RGBA8`).
    pub mean_ire: f32,
}

fn validate_inputs(
    width: u32,
    height: u32,
    rgba_len: usize,
    zebra: &ZebraConfig,
    peaking: &FocusPeakingConfig,
) -> RenderResult<usize> {
    if width == 0 || height == 0 {
        return Err(RenderError::InvalidDimensions {
            width,
            height,
            reason: "assist overlay dimensions must be non-zero".to_string(),
        });
    }
    if width > MAX_OVERLAY_DIMENSION || height > MAX_OVERLAY_DIMENSION {
        return Err(RenderError::InvalidDimensions {
            width,
            height,
            reason: format!("dimensions exceed {MAX_OVERLAY_DIMENSION}x{MAX_OVERLAY_DIMENSION}"),
        });
    }
    let pixel_count = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| RenderError::InvalidDimensions {
            width,
            height,
            reason: "pixel count overflowed usize".to_string(),
        })?;
    let expected_len = pixel_count
        .checked_mul(4)
        .ok_or_else(|| RenderError::InvalidDimensions {
            width,
            height,
            reason: "RGBA8 buffer length overflowed usize".to_string(),
        })?;
    if rgba_len != expected_len {
        return Err(RenderError::InvalidArgument(format!(
            "RGBA8 buffer length mismatch: got {rgba_len}, expected {expected_len}"
        )));
    }
    if !zebra.high_threshold_ire.is_finite() || !zebra.low_threshold_ire.is_finite() {
        return Err(RenderError::InvalidArgument(
            "zebra IRE thresholds must be finite".to_string(),
        ));
    }
    if zebra.low_threshold_ire < MIN_IRE || zebra.high_threshold_ire > MAX_IRE {
        return Err(RenderError::InvalidArgument(format!(
            "zebra IRE thresholds must lie within {MIN_IRE}..={MAX_IRE}"
        )));
    }
    if zebra.high_threshold_ire <= zebra.low_threshold_ire {
        return Err(RenderError::InvalidArgument(
            "zebra high_threshold_ire must be strictly greater than low_threshold_ire".to_string(),
        ));
    }
    if zebra.stripe_period_px == 0 {
        return Err(RenderError::InvalidArgument(
            "zebra stripe_period_px must be greater than zero".to_string(),
        ));
    }
    if !peaking.sobel_threshold.is_finite() || peaking.sobel_threshold < 0.0 {
        return Err(RenderError::InvalidArgument(
            "focus peaking sobel_threshold must be finite and non-negative".to_string(),
        ));
    }
    if !peaking.blend_alpha.is_finite() || !(0.0..=1.0).contains(&peaking.blend_alpha) {
        return Err(RenderError::InvalidArgument(
            "focus peaking blend_alpha must be finite and within 0.0..=1.0".to_string(),
        ));
    }
    Ok(pixel_count)
}

#[inline]
fn luma_rec709(r: u8, g: u8, b: u8) -> f32 {
    (0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)) / 255.0
}

#[inline]
fn false_color_for_ire(ire: f32) -> [u8; 4] {
    if ire < 5.0 {
        [112, 0, 180, 255]
    } else if ire < 15.0 {
        [0, 64, 220, 255]
    } else if ire < 38.0 {
        [0, 190, 210, 255]
    } else if ire < 48.0 {
        [128, 128, 128, 255]
    } else if ire < 58.0 {
        [32, 185, 64, 255]
    } else if ire < 72.0 {
        [240, 128, 190, 255]
    } else if ire < 85.0 {
        [245, 220, 32, 255]
    } else if ire < 95.0 {
        [255, 130, 0, 255]
    } else {
        [240, 20, 20, 255]
    }
}

#[inline]
fn sample_clamped(luma: &[f32], width: usize, height: usize, x: isize, y: isize) -> f32 {
    let cx = x.clamp(0, width.saturating_sub(1) as isize) as usize;
    let cy = y.clamp(0, height.saturating_sub(1) as isize) as usize;
    luma[cy * width + cx]
}

#[inline]
fn sobel_magnitude(luma: &[f32], width: usize, height: usize, x: usize, y: usize) -> f32 {
    let ix = x as isize;
    let iy = y as isize;
    let tl = sample_clamped(luma, width, height, ix - 1, iy - 1);
    let tc = sample_clamped(luma, width, height, ix, iy - 1);
    let tr = sample_clamped(luma, width, height, ix + 1, iy - 1);
    let ml = sample_clamped(luma, width, height, ix - 1, iy);
    let mr = sample_clamped(luma, width, height, ix + 1, iy);
    let bl = sample_clamped(luma, width, height, ix - 1, iy + 1);
    let bc = sample_clamped(luma, width, height, ix, iy + 1);
    let br = sample_clamped(luma, width, height, ix + 1, iy + 1);

    let gx = -tl - 2.0 * ml - bl + tr + 2.0 * mr + br;
    let gy = -tl - 2.0 * tc - tr + bl + 2.0 * bc + br;
    (gx * gx + gy * gy).sqrt() * 0.25
}

#[inline]
fn blend_pixel(base: [u8; 4], highlight: [u8; 4], alpha: f32) -> [u8; 4] {
    let a = (alpha * (f32::from(highlight[3]) / 255.0)).clamp(0.0, 1.0);
    let inv = 1.0 - a;
    let r = (f32::from(base[0]) * inv + f32::from(highlight[0]) * a).round().clamp(0.0, 255.0) as u8;
    let g = (f32::from(base[1]) * inv + f32::from(highlight[1]) * a).round().clamp(0.0, 255.0) as u8;
    let b = (f32::from(base[2]) * inv + f32::from(highlight[2]) * a).round().clamp(0.0, 255.0) as u8;
    [r, g, b, base[3]]
}

/// Renders an exposure or focus assist overlay over an `RGBA8` frame and returns overlay pixels
/// paired with frame-wide exposure and focus statistics.
pub fn render_assist_overlay_rgba8(
    width: u32,
    height: u32,
    rgba: &[u8],
    mode: AssistOverlayMode,
    zebra: &ZebraConfig,
    peaking: &FocusPeakingConfig,
) -> RenderResult<(Vec<u8>, AssistOverlayStats)> {
    let pixel_count = validate_inputs(width, height, rgba.len(), zebra, peaking)?;
    let w = width as usize;
    let h = height as usize;

    let mut luma = Vec::with_capacity(pixel_count);
    let mut ire_sum = 0.0_f64;
    let mut clipped_high = 0_usize;
    let mut crushed_low = 0_usize;

    for chunk in rgba.as_chunks::<4>().0 {
        let y = luma_rec709(chunk[0], chunk[1], chunk[2]);
        let ire = y * 100.0;
        luma.push(y);
        ire_sum += f64::from(ire);
        if ire >= zebra.high_threshold_ire {
            clipped_high += 1;
        }
        if ire <= zebra.low_threshold_ire {
            crushed_low += 1;
        }
    }

    let mut out = Vec::with_capacity(rgba.len());
    let mut focus_edges = 0_usize;
    let period = zebra.stripe_period_px;
    let half_period = period.div_ceil(2);

    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            let off = idx * 4;
            let base = [rgba[off], rgba[off + 1], rgba[off + 2], rgba[off + 3]];
            let ire = luma[idx] * 100.0;
            let mag = sobel_magnitude(&luma, w, h, x, y);
            let is_edge = mag >= peaking.sobel_threshold;
            if is_edge {
                focus_edges += 1;
            }

            let px = match mode {
                AssistOverlayMode::FalseColor => false_color_for_ire(ire),
                AssistOverlayMode::Zebra => {
                    let xu = x as u32;
                    let yu = y as u32;
                    if ire >= zebra.high_threshold_ire {
                        let stripe = xu
                            .wrapping_add(yu)
                            .wrapping_add(zebra.frame_phase)
                            % period;
                        if stripe < half_period {
                            [220, 40, 40, base[3]]
                        } else {
                            [255, 255, 255, base[3]]
                        }
                    } else if ire <= zebra.low_threshold_ire {
                        let stripe = xu
                            .wrapping_sub(yu)
                            .wrapping_add(zebra.frame_phase)
                            % period;
                        if stripe < half_period {
                            [0, 180, 255, base[3]]
                        } else {
                            [24, 32, 48, base[3]]
                        }
                    } else {
                        base
                    }
                }
                AssistOverlayMode::FocusPeaking => {
                    if is_edge {
                        blend_pixel(base, peaking.highlight_rgba, peaking.blend_alpha)
                    } else {
                        base
                    }
                }
            };
            out.extend_from_slice(&px);
        }
    }

    let denom = pixel_count as f32;
    let stats = AssistOverlayStats {
        clipped_high_pct: (clipped_high as f32 / denom) * 100.0,
        crushed_low_pct: (crushed_low as f32 / denom) * 100.0,
        focus_edge_pct: (focus_edges as f32 / denom) * 100.0,
        mean_ire: (ire_sum / pixel_count as f64) as f32,
    };

    Ok((out, stats))
}
