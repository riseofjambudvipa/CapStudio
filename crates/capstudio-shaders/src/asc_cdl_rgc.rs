// SPDX-License-Identifier: Apache-2.0

//! ASC CDL v1.2 primary grading and ACES Reference Gamut Compression (S-2021-002)
//! WGSL compute shader and deterministic CPU reference oracle.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Embedded WGSL compute shader (`8x8` workgroup) implementing ASC CDL v1.2 and
/// ACES Reference Gamut Compression (forward and analytical inverse).
pub const ASC_CDL_RGC_WGSL: &str = include_str!("wgsl/asc_cdl_rgc.wgsl");

/// Maximum supported frame dimension (width or height) for RGBA8 CPU evaluation.
pub const MAX_ASC_CDL_RGC_DIM: u32 = 8192;

const ACHROMATIC_EPS: f32 = 1e-6;
const RGC_DIFF_EPS: f32 = 1e-6;
const REC709_LUMA: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// Direction of the ACES Reference Gamut Compression operator.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RgcDirection {
    /// Compresses out-of-gamut normalized distances above threshold toward limit.
    #[default]
    Forward,
    /// Analytical inverse restoring compressed distances back toward the original gamut.
    Inverse,
}

/// ASC CDL v1.2 Slope/Offset/Power/Saturation parameters.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AscCdlParams {
    /// Per-channel linear gain multiplier (`>= 0.0`).
    pub slope: [f32; 3],
    /// Per-channel linear bias term (must be finite).
    pub offset: [f32; 3],
    /// Per-channel exponent applied after clamping to `>= 0.0` (`> 0.0`).
    pub power: [f32; 3],
    /// Rec.709 luma-preserving saturation multiplier (`>= 0.0`).
    pub saturation: f32,
}

impl Default for AscCdlParams {
    fn default() -> Self {
        Self {
            slope: [1.0, 1.0, 1.0],
            offset: [0.0, 0.0, 0.0],
            power: [1.0, 1.0, 1.0],
            saturation: 1.0,
        }
    }
}

impl AscCdlParams {
    /// Validates all ASC CDL parameters fail-closed.
    pub fn validate(&self) -> ShaderResult<()> {
        for c in self.slope {
            if !c.is_finite() || c < 0.0 {
                return Err(ShaderError::InvalidUniform {
                    field: "slope",
                    reason: "all channels must be finite and >= 0.0".to_string(),
                });
            }
        }
        for c in self.offset {
            if !c.is_finite() {
                return Err(ShaderError::InvalidUniform {
                    field: "offset",
                    reason: "all channels must be finite".to_string(),
                });
            }
        }
        for c in self.power {
            if !c.is_finite() || c <= 0.0 {
                return Err(ShaderError::InvalidUniform {
                    field: "power",
                    reason: "all channels must be finite and > 0.0".to_string(),
                });
            }
        }
        if !self.saturation.is_finite() || self.saturation < 0.0 {
            return Err(ShaderError::InvalidUniform {
                field: "saturation",
                reason: "must be finite and >= 0.0".to_string(),
            });
        }
        Ok(())
    }
}

/// ACES Reference Gamut Compression (S-2021-002) parameters.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AcesRgcParams {
    /// Whether gamut compression is active.
    pub enabled: bool,
    /// Compression direction (`Forward` or analytical `Inverse`).
    pub direction: RgcDirection,
    /// Per-channel normalized distance threshold (`0.0 < t < 1.0`).
    pub threshold: [f32; 3],
    /// Per-channel asymptotic distance limit (`> 1.0`).
    pub limit: [f32; 3],
    /// Curve roll-off power (`> 0.0`).
    pub power: f32,
}

impl Default for AcesRgcParams {
    fn default() -> Self {
        Self {
            enabled: true,
            direction: RgcDirection::Forward,
            threshold: [0.815, 0.803, 0.880],
            limit: [1.147, 1.264, 1.312],
            power: 1.2,
        }
    }
}

impl AcesRgcParams {
    /// Validates all ACES RGC parameters fail-closed.
    pub fn validate(&self) -> ShaderResult<()> {
        for c in self.threshold {
            if !c.is_finite() || c <= 0.0 || c >= 1.0 {
                return Err(ShaderError::InvalidUniform {
                    field: "threshold",
                    reason: "all channels must be finite and strictly within (0.0, 1.0)"
                        .to_string(),
                });
            }
        }
        for c in self.limit {
            if !c.is_finite() || c <= 1.0 {
                return Err(ShaderError::InvalidUniform {
                    field: "limit",
                    reason: "all channels must be finite and > 1.0".to_string(),
                });
            }
        }
        if !self.power.is_finite() || self.power <= 0.0 {
            return Err(ShaderError::InvalidUniform {
                field: "power",
                reason: "must be finite and > 0.0".to_string(),
            });
        }
        Ok(())
    }
}

/// Combined ASC CDL v1.2 and ACES Reference Gamut Compression configuration.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct AscCdlRgcConfig {
    /// Primary ASC CDL v1.2 grade parameters.
    pub cdl: AscCdlParams,
    /// Secondary ACES RGC parameters.
    pub rgc: AcesRgcParams,
}

impl AscCdlRgcConfig {
    /// Validates both CDL and RGC parameter blocks fail-closed.
    pub fn validate(&self) -> ShaderResult<()> {
        self.cdl.validate()?;
        self.rgc.validate()?;
        Ok(())
    }
}

/// Summary report produced by [`apply_asc_cdl_rgc_rgba8`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AscCdlRgcReport {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Number of pixels whose RGB channels were modified by ACES RGC.
    pub compressed_pixels: usize,
    /// Total number of RGB channel samples clamped outside `[0.0, 1.0]`.
    pub clipped_channels: usize,
    /// Maximum unclamped floating-point RGB channel value observed after grading/RGC.
    pub max_channel_out: f32,
}

/// Statically parses and validates [`ASC_CDL_RGC_WGSL`] using `naga`.
pub fn validate_asc_cdl_rgc_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("asc_cdl_rgc", ASC_CDL_RGC_WGSL)
}

fn ensure_finite_rgb(rgb: [f32; 3]) -> ShaderResult<()> {
    if !rgb[0].is_finite() || !rgb[1].is_finite() || !rgb[2].is_finite() {
        return Err(ShaderError::InvalidBuffer {
            reason: "RGB input channels must all be finite".to_string(),
        });
    }
    Ok(())
}

fn rgc_scale(limit: f32, threshold: f32, power: f32) -> f32 {
    let ratio = (1.0 - threshold) / (limit - threshold);
    let denom = (ratio.powf(-power) - 1.0).max(1e-6).powf(1.0 / power);
    (limit - threshold) / denom.max(1e-6)
}

fn rgc_compress_scalar(dist: f32, limit: f32, threshold: f32, power: f32) -> f32 {
    if dist < threshold {
        return dist;
    }
    let s = rgc_scale(limit, threshold, power);
    let u = (dist - threshold) / s;
    let denom = (1.0 + u.max(0.0).powf(power)).powf(1.0 / power);
    threshold + s * (u / denom)
}

fn rgc_uncompress_scalar(dist: f32, limit: f32, threshold: f32, power: f32) -> ShaderResult<f32> {
    if dist < threshold {
        return Ok(dist);
    }
    let s = rgc_scale(limit, threshold, power);
    let y = (dist - threshold) / s;
    if !y.is_finite() || y >= 1.0 - 1e-6 {
        return Err(ShaderError::InvalidBuffer {
            reason: "RGC inverse input exceeds asymptotic compression domain".to_string(),
        });
    }
    let yp = y.max(0.0).powf(power);
    let denom = (1.0 - yp).max(1e-6).powf(1.0 / power);
    Ok(threshold + s * (y / denom))
}

/// Applies ASC CDL v1.2 (SOP + Rec.709 luma saturation) to a linear RGB triple.
pub fn apply_asc_cdl_rgb_f32(rgb: [f32; 3], cdl: &AscCdlParams) -> ShaderResult<[f32; 3]> {
    cdl.validate()?;
    ensure_finite_rgb(rgb)?;

    let mut sop = [0.0_f32; 3];
    for c in 0..3 {
        let base = (rgb[c] * cdl.slope[c] + cdl.offset[c]).max(0.0);
        sop[c] = if base <= 0.0 {
            0.0
        } else {
            base.powf(cdl.power[c])
        };
    }

    let luma = sop[0] * REC709_LUMA[0] + sop[1] * REC709_LUMA[1] + sop[2] * REC709_LUMA[2];
    let out = [
        luma + cdl.saturation * (sop[0] - luma),
        luma + cdl.saturation * (sop[1] - luma),
        luma + cdl.saturation * (sop[2] - luma),
    ];
    ensure_finite_rgb(out)?;
    Ok(out)
}

/// Applies ACES Reference Gamut Compression (forward or analytical inverse) to a linear RGB triple.
pub fn apply_aces_rgc_rgb_f32(rgb: [f32; 3], rgc: &AcesRgcParams) -> ShaderResult<[f32; 3]> {
    rgc.validate()?;
    ensure_finite_rgb(rgb)?;

    if !rgc.enabled {
        return Ok(rgb);
    }

    let a = rgb[0].max(rgb[1]).max(rgb[2]);
    if a <= ACHROMATIC_EPS {
        return Ok(rgb);
    }

    let abs_a = a.abs();
    let mut out = [0.0_f32; 3];
    for c in 0..3 {
        let dist = (a - rgb[c]) / abs_a;
        let cd = match rgc.direction {
            RgcDirection::Forward => {
                rgc_compress_scalar(dist, rgc.limit[c], rgc.threshold[c], rgc.power)
            }
            RgcDirection::Inverse => {
                rgc_uncompress_scalar(dist, rgc.limit[c], rgc.threshold[c], rgc.power)?
            }
        };
        out[c] = a - cd * abs_a;
    }

    ensure_finite_rgb(out)?;
    Ok(out)
}

/// Applies ASC CDL v1.2 followed by ACES RGC to a tightly packed `RGBA8` frame buffer.
pub fn apply_asc_cdl_rgc_rgba8(
    rgba: &[u8],
    width: u32,
    height: u32,
    config: &AscCdlRgcConfig,
) -> ShaderResult<(Vec<u8>, AscCdlRgcReport)> {
    config.validate()?;
    if width == 0 || height == 0 || width > MAX_ASC_CDL_RGC_DIM || height > MAX_ASC_CDL_RGC_DIM {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "frame dimensions must be within 1..={MAX_ASC_CDL_RGC_DIM}, got {width}x{height}"
            ),
        });
    }
    let pixel_count = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| ShaderError::InvalidBuffer {
            reason: "frame pixel count overflowed usize".to_string(),
        })?;
    let expected_bytes = pixel_count
        .checked_mul(4)
        .ok_or_else(|| ShaderError::InvalidBuffer {
            reason: "RGBA8 buffer length overflowed usize".to_string(),
        })?;
    if rgba.len() != expected_bytes {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "expected {expected_bytes} RGBA8 bytes for {width}x{height}, got {}",
                rgba.len()
            ),
        });
    }

    let mut out = vec![0_u8; expected_bytes];
    let mut compressed_pixels = 0_usize;
    let mut clipped_channels = 0_usize;
    let mut max_channel_out = 0.0_f32;

    for idx in 0..pixel_count {
        let base = idx * 4;
        let rgb_in = [
            f32::from(rgba[base]) / 255.0,
            f32::from(rgba[base + 1]) / 255.0,
            f32::from(rgba[base + 2]) / 255.0,
        ];
        let graded = apply_asc_cdl_rgb_f32(rgb_in, &config.cdl)?;
        let final_rgb = apply_aces_rgc_rgb_f32(graded, &config.rgc)?;

        if config.rgc.enabled
            && ((final_rgb[0] - graded[0]).abs() > RGC_DIFF_EPS
                || (final_rgb[1] - graded[1]).abs() > RGC_DIFF_EPS
                || (final_rgb[2] - graded[2]).abs() > RGC_DIFF_EPS)
        {
            compressed_pixels += 1;
        }

        for c in 0..3 {
            let v = final_rgb[c];
            if v > max_channel_out {
                max_channel_out = v;
            }
            if !(0.0..=1.0).contains(&v) {
                clipped_channels += 1;
            }
            out[base + c] = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
        out[base + 3] = rgba[base + 3];
    }

    Ok((
        out,
        AscCdlRgcReport {
            width,
            height,
            compressed_pixels,
            clipped_channels,
            max_channel_out,
        },
    ))
}
