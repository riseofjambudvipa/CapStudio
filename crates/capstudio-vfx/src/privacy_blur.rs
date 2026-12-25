// SPDX-License-Identifier: Apache-2.0

//! Strictly contained privacy blur (`Pixelate` / `BoxBlur`) with inner feathering for M27.2.

use serde::{Deserialize, Serialize};

use super::{BBox2D, MAX_PRIVACY_BLOCK_PX, MAX_PRIVACY_FEATHER_PX, MAX_TRACKER_DIM};
use crate::error::{VfxError, VfxResult};

/// Privacy redaction filter mode applied inside tracked bounding boxes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrivacyBlurMode {
    /// Mosaic pixelation averaging over `block_size_px x block_size_px` tiles.
    Pixelate {
        /// Tile size in pixels (`[1, 128]`).
        block_size_px: u32,
    },
    /// Box blur averaging over `radius_px` neighborhood.
    BoxBlur {
        /// Neighborhood radius in pixels (`[1, 128]`).
        radius_px: u32,
    },
}

/// Configuration for [`apply_privacy_blur_to_rgba8`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrivacyBlurConfig {
    /// Redaction filter mode (`Pixelate` or `BoxBlur`).
    pub mode: PrivacyBlurMode,
    /// Inner feather ramp width in pixels strictly inside the box boundary (`[0, 64]`).
    pub feather_px: u32,
    /// Blend strength in `[0.0, 1.0]`.
    pub strength: f64,
}

impl Default for PrivacyBlurConfig {
    fn default() -> Self {
        Self { mode: PrivacyBlurMode::Pixelate { block_size_px: 12 }, feather_px: 0, strength: 1.0 }
    }
}


pub(super) fn validate_rgba8(buf: &[u8], width: u32, height: u32) -> VfxResult<()> {
    if width == 0 || height == 0 || width > MAX_TRACKER_DIM || height > MAX_TRACKER_DIM {
        return Err(VfxError::InvalidConfig { reason: "frame dims must be in [1, MAX_TRACKER_DIM]" });
    }
    let expected = (width as usize).checked_mul(height as usize).and_then(|px| px.checked_mul(4))
        .ok_or(VfxError::InvalidConfig { reason: "buffer length overflow" })?;
    if buf.len() != expected {
        return Err(VfxError::InvalidConfig { reason: "RGBA8 buffer length mismatch" });
    }
    Ok(())
}

/// Applies strictly contained privacy blur (`Pixelate` or `BoxBlur`) with optional inner
/// feathering inside each bounding box. Pixels outside all boxes are left 100% untouched.
pub fn apply_privacy_blur_to_rgba8(
    rgba8: &mut [u8], width: u32, height: u32, boxes: &[BBox2D], config: &PrivacyBlurConfig,
) -> Result<usize, VfxError> {
    validate_rgba8(rgba8, width, height)?;
    if !config.strength.is_finite() || !(0.0..=1.0).contains(&config.strength) {
        return Err(VfxError::InvalidConfig { reason: "strength must be in [0.0, 1.0]" });
    }
    if config.feather_px > MAX_PRIVACY_FEATHER_PX {
        return Err(VfxError::InvalidConfig { reason: "feather_px exceeds MAX_PRIVACY_FEATHER_PX" });
    }
    match config.mode {
        PrivacyBlurMode::Pixelate { block_size_px } if block_size_px == 0 || block_size_px > MAX_PRIVACY_BLOCK_PX => {
            return Err(VfxError::InvalidConfig { reason: "block_size_px must be in [1, MAX_PRIVACY_BLOCK_PX]" });
        }
        PrivacyBlurMode::BoxBlur { radius_px } if radius_px == 0 || radius_px > MAX_PRIVACY_BLOCK_PX => {
            return Err(VfxError::InvalidConfig { reason: "radius_px must be in [1, MAX_PRIVACY_BLOCK_PX]" });
        }
        _ => {}
    }
    if config.strength == 0.0 || boxes.is_empty() { return Ok(0); }
    let (snapshot, w, mut touched) = (rgba8.to_vec(), width as usize, 0_usize);
    for b in boxes {
        b.validate("privacy blur box must be finite with positive size")?;
        let (x0, y0, x1, y1) = b.clamp_bounds(width, height);
        if x0 >= x1 || y0 >= y1 { continue; }
        let feather = config.feather_px as f64;
        for y in y0..y1 {
            for x in x0..x1 {
                let weight = if feather > 0.0 {
                    let d = (x - x0).min(x1 - 1 - x).min((y - y0).min(y1 - 1 - y)) as f64;
                    ((d + 1.0) / feather).clamp(0.0, 1.0) * config.strength
                } else { config.strength };
                let avg = match config.mode {
                    PrivacyBlurMode::Pixelate { block_size_px } => {
                        let (bx0, by0) = (x0 + ((x - x0) / block_size_px) * block_size_px, y0 + ((y - y0) / block_size_px) * block_size_px);
                        sample_box_mean(&snapshot, w, bx0, by0, (bx0 + block_size_px).min(x1), (by0 + block_size_px).min(y1))
                    }
                    PrivacyBlurMode::BoxBlur { radius_px } => sample_box_mean(
                        &snapshot, w, x.saturating_sub(radius_px).max(x0), y.saturating_sub(radius_px).max(y0),
                        (x + radius_px + 1).min(x1), (y + radius_px + 1).min(y1),
                    ),
                };
                let idx = (y as usize * w + x as usize) * 4;
                for c in 0..3 {
                    let orig = f64::from(snapshot[idx + c]);
                    rgba8[idx + c] = (orig + (avg[c] - orig) * weight).round().clamp(0.0, 255.0) as u8;
                }
                touched += 1;
            }
        }
    }
    Ok(touched)
}

fn sample_box_mean(buf: &[u8], w: usize, x0: u32, y0: u32, x1: u32, y1: u32) -> [f64; 3] {
    let (mut sum, mut count) = ([0.0_f64; 3], 0.0_f64);
    for sy in y0..y1 {
        let base = sy as usize * w;
        for sx in x0..x1 {
            let idx = (base + sx as usize) * 4;
            for c in 0..3 { sum[c] += f64::from(buf[idx + c]); }
            count += 1.0;
        }
    }
    if count > 0.0 { [sum[0] / count, sum[1] / count, sum[2] / count] } else { [0.0; 3] }
}
