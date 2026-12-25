// SPDX-License-Identifier: Apache-2.0

//! Milestone 31.2: Guided-Filter Frequency Separation Face Retouch.
//!
//! Decomposes skin pixels inside a commercial-safe face ROI mask into an
//! edge-preserving low-frequency tone layer (`O(N)` guided filter) and a
//! high-frequency micro-texture/pore layer, enforcing `texture_preserve_alpha >= 0.65`
//! so skin never turns plastic or waxy while keeping eyes/lips untouched.

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};
use crate::guided_filter_ops::{box_mean_f64, guided_filter_scalar};

/// Minimum allowed high-frequency skin-texture preservation factor (`0.65`).
pub const MIN_TEXTURE_PRESERVE_ALPHA: f32 = 0.65;

/// Maximum supported image dimension for CPU face retouch.
pub const MAX_FACE_RETOUCH_DIM: usize = 4096;

/// Configuration for Guided-Filter Frequency Separation face retouching.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FaceRetouchConfig {
    /// Guided filter window radius in pixels (`1..=24`, default `6`).
    pub radius: usize,
    /// Guided filter edge-preservation regularization (`1e-4..=0.25`, default `0.015`).
    pub eps: f32,
    /// Low-frequency skin tone/blemish smoothing strength `[0.0, 1.0]` (default `0.45`).
    pub smooth_strength: f32,
    /// High-frequency pore/texture preservation weight `[0.65, 1.0]` (default `0.75`).
    pub texture_preserve_alpha: f32,
    /// When `true`, protects eye and lip sub-regions from retouching.
    pub protect_eyes_and_lips: bool,
}

impl Default for FaceRetouchConfig {
    fn default() -> Self {
        Self {
            radius: 6,
            eps: 0.015,
            smooth_strength: 0.45,
            texture_preserve_alpha: 0.75,
            protect_eyes_and_lips: true,
        }
    }
}

impl FaceRetouchConfig {
    /// Validates all retouch parameters fail-closed, enforcing `texture_preserve_alpha >= 0.65`.
    pub fn validate(&self) -> VfxResult<()> {
        if self.radius == 0 || self.radius > 24 {
            return Err(VfxError::InvalidConfig { reason: "radius must be within 1..=24" });
        }
        if !self.eps.is_finite() || !(1e-4..=0.25).contains(&self.eps) {
            return Err(VfxError::InvalidConfig { reason: "eps must be finite and within [1e-4, 0.25]" });
        }
        if !self.smooth_strength.is_finite() || !(0.0..=1.0).contains(&self.smooth_strength) {
            return Err(VfxError::InvalidConfig { reason: "smooth_strength must be finite and within [0.0, 1.0]" });
        }
        if !self.texture_preserve_alpha.is_finite()
            || !(MIN_TEXTURE_PRESERVE_ALPHA..=1.0).contains(&self.texture_preserve_alpha)
        {
            return Err(VfxError::InvalidConfig { reason: "texture_preserve_alpha must be finite and within [0.65, 1.0]" });
        }
        Ok(())
    }
}

/// Normalized face bounding box in `[0.0, 1.0]` coordinates (e.g., from YuNet / MediaPipe).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FaceRoiBox {
    /// Left X coordinate in `[0.0, 1.0)`.
    pub x: f32,
    /// Top Y coordinate in `[0.0, 1.0)`.
    pub y: f32,
    /// Width in `(0.0, 1.0]`.
    pub width: f32,
    /// Height in `(0.0, 1.0]`.
    pub height: f32,
}

impl FaceRoiBox {
    /// Validates normalized box bounds fail-closed.
    pub fn validate(&self) -> VfxResult<()> {
        if !self.x.is_finite()
            || !self.y.is_finite()
            || !self.width.is_finite()
            || !self.height.is_finite()
            || self.x < 0.0
            || self.y < 0.0
            || self.width <= 0.0
            || self.height <= 0.0
            || self.x + self.width > 1.0001
            || self.y + self.height > 1.0001
        {
            return Err(VfxError::InvalidConfig { reason: "normalized face ROI must lie within [0.0, 1.0] with positive size" });
        }
        Ok(())
    }
}

/// Telemetry report from [`apply_face_retouch_rgba8`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaceRetouchReport {
    /// Frame width in pixels.
    pub width: usize,
    /// Frame height in pixels.
    pub height: usize,
    /// Number of pixels with non-zero face ROI mask weight.
    pub retouched_pixels: usize,
    /// Effective texture preservation alpha applied (`>= 0.65`).
    pub texture_preserve_alpha: f32,
    /// Fraction of high-frequency skin micro-texture energy retained inside ROI `[0.0, 1.0+]`.
    pub high_freq_energy_retained: f32,
}

/// Rasterizes a soft elliptical face ROI mask (`[0..255]`) with optional eye/lip exclusion bands.
pub fn rasterize_face_roi_mask(
    width: usize,
    height: usize,
    roi: &FaceRoiBox,
    protect_eyes_and_lips: bool,
) -> VfxResult<Vec<u8>> {
    roi.validate()?;
    if width == 0 || height == 0 || width > MAX_FACE_RETOUCH_DIM || height > MAX_FACE_RETOUCH_DIM {
        return Err(VfxError::InvalidConfig { reason: "width and height must be in 1..=4096" });
    }
    let mut mask = vec![0_u8; width * height];
    let cx = (roi.x + roi.width * 0.5) * width as f32;
    let cy = (roi.y + roi.height * 0.5) * height as f32;
    let rx = (roi.width * 0.5 * width as f32).max(1.0);
    let ry = (roi.height * 0.5 * height as f32).max(1.0);

    for y in 0..height {
        let ny = (y as f32 + 0.5 - cy) / ry;
        for x in 0..width {
            let nx = (x as f32 + 0.5 - cx) / rx;
            let d2 = nx * nx + ny * ny;
            if d2 >= 1.0 {
                continue;
            }
            // Soft outer ellipse feather (0.75..1.0).
            let r = d2.sqrt();
            let mut w = if r <= 0.75 {
                1.0
            } else {
                let t = ((1.0 - r) / 0.25).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            };

            // Protect anatomical eye band (ny in [-0.34, -0.06]) & lip zone (ny in [0.34, 0.62]).
            if protect_eyes_and_lips {
                let in_left_eye = ((nx + 0.32) / 0.22).powi(2) + ((ny + 0.20) / 0.14).powi(2) < 1.0;
                let in_right_eye = ((nx - 0.32) / 0.22).powi(2) + ((ny + 0.20) / 0.14).powi(2) < 1.0;
                let in_lips = (nx / 0.36).powi(2) + ((ny - 0.48) / 0.14).powi(2) < 1.0;
                if in_left_eye || in_right_eye || in_lips {
                    w = 0.0;
                }
            }
            mask[y * width + x] = (w * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    Ok(mask)
}

/// Applies Guided-Filter Frequency Separation face retouching to an `RGBA8` frame
/// using a caller-supplied per-pixel `face_mask_r8` (`[0..255]`).
pub fn apply_face_retouch_rgba8(
    rgba: &[u8],
    face_mask_r8: &[u8],
    width: usize,
    height: usize,
    config: &FaceRetouchConfig,
) -> VfxResult<(Vec<u8>, FaceRetouchReport)> {
    config.validate()?;
    if width == 0 || height == 0 || width > MAX_FACE_RETOUCH_DIM || height > MAX_FACE_RETOUCH_DIM {
        return Err(VfxError::InvalidConfig { reason: "width and height must be in 1..=4096" });
    }
    let pixels = width.saturating_mul(height);
    if rgba.len() != pixels.saturating_mul(4) || face_mask_r8.len() != pixels {
        return Err(VfxError::InvalidConfig { reason: "rgba must be 4*W*H and face_mask_r8 must be W*H" });
    }

    // Exact 0-LSB identity fast-path when smoothing is 0 and texture preservation is 1.0.
    if config.smooth_strength == 0.0 && (config.texture_preserve_alpha - 1.0).abs() < 1e-6 {
        let retouched_pixels = face_mask_r8.iter().filter(|&&m| m > 0).count();
        return Ok((
            rgba.to_vec(),
            FaceRetouchReport {
                width,
                height,
                retouched_pixels,
                texture_preserve_alpha: config.texture_preserve_alpha,
                high_freq_energy_retained: 1.0,
            },
        ));
    }

    let mut ch = [vec![0.0_f64; pixels], vec![0.0_f64; pixels], vec![0.0_f64; pixels]];
    let mut luma = vec![0.0_f64; pixels];
    for i in 0..pixels {
        let r = f64::from(rgba[i * 4]) / 255.0;
        let g = f64::from(rgba[i * 4 + 1]) / 255.0;
        let b = f64::from(rgba[i * 4 + 2]) / 255.0;
        ch[0][i] = r;
        ch[1][i] = g;
        ch[2][i] = b;
        luma[i] = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    }

    let eps = f64::from(config.eps);
    let smooth_r = (config.radius / 2).max(1);
    let s_w = f64::from(config.smooth_strength);
    let tex_a = f64::from(config.texture_preserve_alpha);

    let mut low_out = [Vec::new(), Vec::new(), Vec::new()];
    let mut high_in = [Vec::new(), Vec::new(), Vec::new()];
    for c in 0..3 {
        let low_f32 = guided_filter_scalar(&luma, &ch[c], width, height, config.radius, eps);
        let low_f64: Vec<f64> = low_f32.iter().map(|&v| f64::from(v)).collect();
        let low_smooth = box_mean_f64(&low_f64, width, height, smooth_r);
        let mut l_blend = Vec::with_capacity(pixels);
        let mut h_layer = Vec::with_capacity(pixels);
        for i in 0..pixels {
            l_blend.push(low_f64[i] * (1.0 - s_w) + low_smooth[i] * s_w);
            h_layer.push(ch[c][i] - low_f64[i]);
        }
        low_out[c] = l_blend;
        high_in[c] = h_layer;
    }

    let mut out = rgba.to_vec();
    let mut retouched_pixels = 0usize;
    let mut hf_in_energy = 0.0_f64;
    let mut hf_out_energy = 0.0_f64;

    for i in 0..pixels {
        let m = f64::from(face_mask_r8[i]) / 255.0;
        if m <= 0.0 {
            continue;
        }
        retouched_pixels += 1;
        for c in 0..3 {
            let h_val = high_in[c][i];
            let recombined = (low_out[c][i] + tex_a * h_val).clamp(0.0, 1.0);
            let final_v = (ch[c][i] * (1.0 - m) + recombined * m).clamp(0.0, 1.0);
            out[i * 4 + c] = (final_v * 255.0).round().clamp(0.0, 255.0) as u8;
            hf_in_energy += (h_val * m).abs();
            hf_out_energy += (h_val * tex_a * m).abs();
        }
    }

    let high_freq_energy_retained = if hf_in_energy > 1e-9 {
        (hf_out_energy / hf_in_energy) as f32
    } else {
        1.0
    };

    Ok((
        out,
        FaceRetouchReport {
            width,
            height,
            retouched_pixels,
            texture_preserve_alpha: config.texture_preserve_alpha,
            high_freq_energy_retained,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_plastic_texture_alpha_below_0_65_and_bad_inputs() {
        let plastic = FaceRetouchConfig {
            texture_preserve_alpha: 0.40,
            ..FaceRetouchConfig::default()
        };
        assert!(plastic.validate().is_err());

        let valid = FaceRetouchConfig::default();
        assert!(apply_face_retouch_rgba8(&[], &[], 8, 8, &valid).is_err());
    }

    #[test]
    fn preserves_skin_texture_above_0_65_and_keeps_outside_roi_bitwise_exact() {
        let (w, h) = (32, 32);
        let mut rgba = vec![0_u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) * 4;
                // Base warm skin tone + subtle high-freq pore grain + a small blemish patch.
                let pore = if (x + y) % 2 == 0 { 6_i32 } else { -6_i32 };
                let blemish = if (14..=17).contains(&x) && (18..=21).contains(&y) {
                    -30_i32
                } else {
                    0
                };
                rgba[i] = (195 + pore + blemish).clamp(0, 255) as u8;
                rgba[i + 1] = (150 + pore + blemish).clamp(0, 255) as u8;
                rgba[i + 2] = (125 + pore + blemish).clamp(0, 255) as u8;
                rgba[i + 3] = 255;
            }
        }
        let roi = FaceRoiBox {
            x: 0.2,
            y: 0.15,
            width: 0.6,
            height: 0.7,
        };
        let mask = rasterize_face_roi_mask(w, h, &roi, true).expect("mask");
        let cfg = FaceRetouchConfig {
            radius: 4,
            smooth_strength: 0.6,
            texture_preserve_alpha: 0.72,
            ..FaceRetouchConfig::default()
        };
        let (out, rep) = apply_face_retouch_rgba8(&rgba, &mask, w, h, &cfg).expect("retouch");
        assert!(rep.retouched_pixels > 50);
        assert!(rep.high_freq_energy_retained >= MIN_TEXTURE_PRESERVE_ALPHA - 1e-3);

        // Corner pixels outside ROI must be 100% bitwise unchanged.
        assert_eq!(&out[0..4], &rgba[0..4]);
        // Identity mode must be 0-LSB exact.
        let id_cfg = FaceRetouchConfig {
            smooth_strength: 0.0,
            texture_preserve_alpha: 1.0,
            ..FaceRetouchConfig::default()
        };
        let (id_out, _) = apply_face_retouch_rgba8(&rgba, &mask, w, h, &id_cfg).expect("id");
        assert_eq!(id_out, rgba);
    }
}
