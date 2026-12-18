// SPDX-License-Identifier: Apache-2.0

//! Broadcast single-pass Chroma Key (Green/Blue/Custom screen) with YCbCr
//! chroma-distance matte extraction, luma-preserving spill suppression,
//! gamma-shaped matte feathering, and background light-wrap blending, paired
//! with a bit-consistent CPU parity oracle and static `naga` validation.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Minimum allowed chroma-distance similarity threshold.
pub const MIN_SIMILARITY: f32 = 0.01;
/// Maximum allowed chroma-distance similarity threshold.
pub const MAX_SIMILARITY: f32 = 0.8;
/// Minimum allowed matte feather smoothness width.
pub const MIN_SMOOTHNESS: f32 = 0.001;
/// Maximum allowed matte feather smoothness width.
pub const MAX_SMOOTHNESS: f32 = 0.5;
/// Minimum allowed spill suppression strength.
pub const MIN_DESPILL_STRENGTH: f32 = 0.0;
/// Maximum allowed spill suppression strength.
pub const MAX_DESPILL_STRENGTH: f32 = 1.0;
/// Minimum allowed background light-wrap strength.
pub const MIN_LIGHT_WRAP_STRENGTH: f32 = 0.0;
/// Maximum allowed background light-wrap strength.
pub const MAX_LIGHT_WRAP_STRENGTH: f32 = 1.0;
/// Minimum allowed matte edge gamma exponent.
pub const MIN_EDGE_GAMMA: f32 = 0.2;
/// Maximum allowed matte edge gamma exponent.
pub const MAX_EDGE_GAMMA: f32 = 4.0;

/// Broadcast single-pass WGSL compute shader (`8x8` workgroup) implementing
/// YCbCr chroma keying, luma-preserving spill suppression, and edge light-wrap.
pub const CHROMA_KEY_WGSL: &str = include_str!("wgsl/chroma_key.wgsl");

/// Validated uniform parameters for the broadcast chroma-key WGSL and CPU pass.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ChromaKeyUniforms {
    /// Target key color in normalized sRGB (`[r, g, b]`, each in `0.0..=1.0`).
    pub key_rgb: [f32; 3],
    /// Inner YCbCr chroma distance below which pixels key to transparent (`0.01..=0.8`).
    pub similarity: f32,
    /// Feather ramp width above `similarity` (`0.001..=0.5`).
    pub smoothness: f32,
    /// Luma-preserving green/blue/custom spill suppression strength (`0.0..=1.0`).
    pub despill_strength: f32,
    /// Background light-wrap blend strength along semi-transparent edges (`0.0..=1.0`).
    pub light_wrap_strength: f32,
    /// Matte edge gamma shaping exponent (`0.2..=4.0`, `1.0` linear feather).
    pub edge_gamma: f32,
}

impl Default for ChromaKeyUniforms {
    fn default() -> Self {
        Self::green_screen_default()
    }
}

impl ChromaKeyUniforms {
    /// Returns broadcast-calibrated defaults for a standard green screen.
    #[must_use]
    pub const fn green_screen_default() -> Self {
        Self {
            key_rgb: [0.0, 1.0, 0.0],
            similarity: 0.25,
            smoothness: 0.10,
            despill_strength: 0.85,
            light_wrap_strength: 0.25,
            edge_gamma: 1.0,
        }
    }

    /// Returns broadcast-calibrated defaults for a standard blue screen.
    #[must_use]
    pub const fn blue_screen_default() -> Self {
        Self {
            key_rgb: [0.0, 0.0, 1.0],
            similarity: 0.25,
            smoothness: 0.10,
            despill_strength: 0.85,
            light_wrap_strength: 0.25,
            edge_gamma: 1.0,
        }
    }

    /// Validates all chroma-key uniform parameters fail-closed.
    pub fn validate(&self) -> ShaderResult<()> {
        for c in self.key_rgb {
            if !c.is_finite() || !(0.0..=1.0).contains(&c) {
                return Err(ShaderError::InvalidUniform {
                    field: "key_rgb",
                    reason: "components must be finite and within [0.0, 1.0]".to_string(),
                });
            }
        }
        validate_bound("similarity", self.similarity, MIN_SIMILARITY, MAX_SIMILARITY)?;
        validate_bound("smoothness", self.smoothness, MIN_SMOOTHNESS, MAX_SMOOTHNESS)?;
        validate_bound(
            "despill_strength",
            self.despill_strength,
            MIN_DESPILL_STRENGTH,
            MAX_DESPILL_STRENGTH,
        )?;
        validate_bound(
            "light_wrap_strength",
            self.light_wrap_strength,
            MIN_LIGHT_WRAP_STRENGTH,
            MAX_LIGHT_WRAP_STRENGTH,
        )?;
        validate_bound("edge_gamma", self.edge_gamma, MIN_EDGE_GAMMA, MAX_EDGE_GAMMA)?;
        Ok(())
    }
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

/// Statically parses and validates `CHROMA_KEY_WGSL` using `naga`.
pub fn validate_chroma_key_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("chroma_key", CHROMA_KEY_WGSL)
}

#[inline]
fn rgb_to_cbcr(rgb: [f32; 3]) -> [f32; 2] {
    let cb = -0.168_736 * rgb[0] - 0.331_264 * rgb[1] + 0.5 * rgb[2];
    let cr = 0.5 * rgb[0] - 0.418_688 * rgb[1] - 0.081_312 * rgb[2];
    [cb, cr]
}

#[inline]
fn bt709_luma(rgb: [f32; 3]) -> f32 {
    rgb[0] * 0.2126 + rgb[1] * 0.7152 + rgb[2] * 0.0722
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn despill_preserve_luma(fg_rgb: [f32; 3], key_rgb: [f32; 3], strength: f32) -> [f32; 3] {
    if strength <= 0.0 {
        return fg_rgb;
    }
    let luma_orig = bt709_luma(fg_rgb);
    let mut despilled = fg_rgb;

    if key_rgb[1] >= key_rgb[2] && key_rgb[1] >= key_rgb[0] {
        let rb_avg = 0.5 * (fg_rgb[0] + fg_rgb[2]);
        let spill = (fg_rgb[1] - rb_avg).max(0.0);
        despilled[1] = fg_rgb[1] - spill * strength;
    } else if key_rgb[2] > key_rgb[1] && key_rgb[2] >= key_rgb[0] {
        let rg_avg = 0.5 * (fg_rgb[0] + fg_rgb[1]);
        let spill = (fg_rgb[2] - rg_avg).max(0.0);
        despilled[2] = fg_rgb[2] - spill * strength;
    } else {
        let gb_avg = 0.5 * (fg_rgb[1] + fg_rgb[2]);
        let spill = (fg_rgb[0] - gb_avg).max(0.0);
        despilled[0] = fg_rgb[0] - spill * strength;
    }

    let luma_new = bt709_luma(despilled);
    let luma_delta = luma_orig - luma_new;
    [
        (despilled[0] + luma_delta).clamp(0.0, 1.0),
        (despilled[1] + luma_delta).clamp(0.0, 1.0),
        (despilled[2] + luma_delta).clamp(0.0, 1.0),
    ]
}

/// Deterministic CPU parity oracle matching `CHROMA_KEY_WGSL`.
///
/// Keys `fg_rgba` over `bg_rgba` (both tightly packed `width * height * 4`
/// `RGBA8` buffers) using YCbCr chroma-distance matting, luma-preserving spill
/// suppression, gamma-shaped edge feathering, and background light-wrap.
pub fn apply_chroma_key_rgba8(
    fg_rgba: &[u8],
    bg_rgba: &[u8],
    width: u32,
    height: u32,
    uniforms: &ChromaKeyUniforms,
) -> ShaderResult<Vec<u8>> {
    uniforms.validate()?;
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
    let expected_bytes =
        pixel_count
            .checked_mul(4)
            .ok_or_else(|| ShaderError::InvalidBuffer {
                reason: "RGBA8 buffer length overflowed usize".to_string(),
            })?;
    if fg_rgba.len() != expected_bytes {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "expected {} foreground RGBA8 bytes for {}x{}, got {}",
                expected_bytes,
                width,
                height,
                fg_rgba.len()
            ),
        });
    }
    if bg_rgba.len() != expected_bytes {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "expected {} background RGBA8 bytes for {}x{}, got {}",
                expected_bytes,
                width,
                height,
                bg_rgba.len()
            ),
        });
    }

    let key_cbcr = rgb_to_cbcr(uniforms.key_rgb);
    let edge1 = uniforms.similarity + uniforms.smoothness.max(0.001);
    let mut out = vec![0_u8; expected_bytes];

    for idx in 0..pixel_count {
        let base = idx * 4;
        let fg_rgb = [
            f32::from(fg_rgba[base]) / 255.0,
            f32::from(fg_rgba[base + 1]) / 255.0,
            f32::from(fg_rgba[base + 2]) / 255.0,
        ];
        let fg_a = f32::from(fg_rgba[base + 3]) / 255.0;

        let bg_rgb = [
            f32::from(bg_rgba[base]) / 255.0,
            f32::from(bg_rgba[base + 1]) / 255.0,
            f32::from(bg_rgba[base + 2]) / 255.0,
        ];
        let bg_a = f32::from(bg_rgba[base + 3]) / 255.0;

        // 1. YCbCr chroma-distance matte extraction with gamma-shaped feathering
        let fg_cbcr = rgb_to_cbcr(fg_rgb);
        let d_cb = fg_cbcr[0] - key_cbcr[0];
        let d_cr = fg_cbcr[1] - key_cbcr[1];
        let dist = (d_cb * d_cb + d_cr * d_cr).sqrt();

        let raw_alpha = smoothstep(uniforms.similarity, edge1, dist);
        let shaped_alpha = if raw_alpha >= 1.0 {
            1.0
        } else if raw_alpha > 0.0 {
            raw_alpha.powf(uniforms.edge_gamma)
        } else {
            0.0
        };
        let alpha = (shaped_alpha * fg_a).clamp(0.0, 1.0);

        // 2. Green/Blue/Custom spill suppression preserving BT.709 foreground luma
        let despilled = despill_preserve_luma(fg_rgb, uniforms.key_rgb, uniforms.despill_strength);

        // 3. Background light-wrap blending along semi-transparent edges
        let edge_band = 4.0 * alpha * (1.0 - alpha);
        let wrap_factor = (edge_band * uniforms.light_wrap_strength * 0.5).clamp(0.0, 1.0);

        // 4. Composite over background
        for c in 0..3 {
            let wrapped = despilled[c] * (1.0 - wrap_factor) + bg_rgb[c] * wrap_factor;
            let composited = (bg_rgb[c] * (1.0 - alpha) + wrapped * alpha).clamp(0.0, 1.0);
            out[base + c] = (composited * 255.0).round() as u8;
        }
        let out_alpha = alpha.max(bg_a).clamp(0.0, 1.0);
        out[base + 3] = (out_alpha * 255.0).round() as u8;
    }

    Ok(out)
}
