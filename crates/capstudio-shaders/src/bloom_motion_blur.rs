// SPDX-License-Identifier: Apache-2.0

//! Physical anamorphic bloom, `C^1` soft-knee threshold glow, and directional shutter
//! motion blur (M27.1) for CapStudio.

use serde::{Deserialize, Serialize};

use crate::bloom_motion_blur_math::{
    convolve_anamorphic_gaussian, extract_bright_soft_knee, linear_rgb_to_rgba8_buf,
    rec709_luma_f32, rgba8_to_linear_rgb_buf, sample_shutter_blur,
};
use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Embedded WGSL compute shader for M27.1 anamorphic bloom & directional shutter motion blur.
pub const BLOOM_MOTION_BLUR_WGSL: &str = include_str!("wgsl/bloom_motion_blur.wgsl");

/// Maximum supported frame dimension (8K ceiling).
pub const MAX_BLOOM_BLUR_DIM: u32 = 8192;

/// Minimum allowed bloom extraction threshold in linear luma.
pub const MIN_THRESHOLD: f32 = 0.0;

/// Maximum allowed bloom extraction threshold in linear luma.
pub const MAX_THRESHOLD: f32 = 16.0;

/// Minimum allowed soft-knee transition width.
pub const MIN_KNEE: f32 = 0.0;

/// Maximum allowed soft-knee transition width.
pub const MAX_KNEE: f32 = 4.0;

/// Maximum allowed Gaussian bloom kernel radius in pixels.
pub const MAX_BLOOM_RADIUS_PX: u32 = 64;

/// Minimum allowed anamorphic horizontal stretch ratio.
pub const MIN_ANAMORPHIC_RATIO: f32 = 1.0;

/// Maximum allowed anamorphic horizontal stretch ratio.
pub const MAX_ANAMORPHIC_RATIO: f32 = 16.0;

/// Minimum allowed additive bloom intensity multiplier.
pub const MIN_BLOOM_INTENSITY: f32 = 0.0;

/// Maximum allowed additive bloom intensity multiplier.
pub const MAX_BLOOM_INTENSITY: f32 = 8.0;

/// Maximum allowed per-channel RGB bloom tint multiplier.
pub const MAX_TINT_COMPONENT: f32 = 4.0;

/// Maximum allowed directional shutter blur streak length in pixels.
pub const MAX_SHUTTER_LENGTH_PX: f32 = 128.0;

/// Minimum allowed directional shutter sample count.
pub const MIN_SHUTTER_SAMPLES: u32 = 1;

/// Maximum allowed directional shutter sample count.
pub const MAX_SHUTTER_SAMPLES: u32 = 64;

/// Configuration for physical anamorphic bloom, threshold glow, and directional shutter blur.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BloomMotionBlurConfig {
    /// Linear Rec. 709 luma threshold for bright-pass extraction (`[0.0, 16.0]`).
    pub threshold: f32,
    /// `C^1` quadratic soft-knee half-width around `threshold` (`[0.0, 4.0]`).
    pub knee: f32,
    /// Separable Gaussian blur radius in pixels (`[0, 64]`).
    pub bloom_radius_px: u32,
    /// Horizontal anamorphic streak stretch multiplier (`[1.0, 16.0]`).
    pub anamorphic_ratio: f32,
    /// Additive bloom intensity multiplier (`[0.0, 8.0]`).
    pub bloom_intensity: f32,
    /// Linear RGB tint multiplied onto extracted bloom energy (each in `[0.0, 4.0]`).
    pub tint_rgb: [f32; 3],
    /// Directional shutter blur total travel length in pixels (`[0.0, 128.0]`).
    pub shutter_length_px: f32,
    /// Directional shutter angle in radians (0 = +X horizontal, π/2 = +Y vertical).
    pub shutter_angle_rad: f32,
    /// Number of uniform taps along the shutter vector (`[1, 64]`).
    pub shutter_samples: u32,
}

impl Default for BloomMotionBlurConfig {
    fn default() -> Self {
        Self {
            threshold: 1.0,
            knee: 0.25,
            bloom_radius_px: 8,
            anamorphic_ratio: 1.0,
            bloom_intensity: 0.0,
            tint_rgb: [1.0, 1.0, 1.0],
            shutter_length_px: 0.0,
            shutter_angle_rad: 0.0,
            shutter_samples: 1,
        }
    }
}

/// Packed `std140`-compatible uniform block matching `bloom_motion_blur.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BloomMotionBlurUniforms {
    /// `[threshold, knee, bloom_radius_px, anamorphic_ratio]`.
    pub bloom_shape: [f32; 4],
    /// `[tint_r, tint_g, tint_b, bloom_intensity]`.
    pub bloom_tint_intensity: [f32; 4],
    /// `[shutter_length_px, shutter_angle_rad, shutter_samples, identity_flag]`.
    pub shutter_params: [f32; 4],
}

/// Diagnostics report returned by [`apply_bloom_motion_blur_rgba8`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BloomMotionBlurReport {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// True when exact 0-LSB identity fast-path was taken.
    pub identity_bypass: bool,
    /// True when bloom glow was evaluated and composited.
    pub bloom_applied: bool,
    /// True when directional shutter motion blur was evaluated.
    pub motion_blur_applied: bool,
    /// Number of pixels with non-zero soft-knee bloom extraction energy.
    pub bright_pixel_count: usize,
    /// Peak Rec. 709 luma of the convolved bloom buffer before tint/intensity scaling.
    pub peak_bloom_luma: f32,
}

fn invalid_uniform(field: &'static str, reason: String) -> ShaderError {
    ShaderError::InvalidUniform { field, reason }
}

impl BloomMotionBlurConfig {
    /// Validates all fields against safe finite bounds, failing closed on NaN/Inf/out-of-range.
    pub fn validate(&self) -> ShaderResult<()> {
        if !self.threshold.is_finite() || !(MIN_THRESHOLD..=MAX_THRESHOLD).contains(&self.threshold) {
            return Err(invalid_uniform(
                "threshold",
                format!("threshold={} must be finite in [{MIN_THRESHOLD}, {MAX_THRESHOLD}]", self.threshold),
            ));
        }
        if !self.knee.is_finite() || !(MIN_KNEE..=MAX_KNEE).contains(&self.knee) {
            return Err(invalid_uniform(
                "knee",
                format!("knee={} must be finite in [{MIN_KNEE}, {MAX_KNEE}]", self.knee),
            ));
        }
        if self.bloom_radius_px > MAX_BLOOM_RADIUS_PX {
            return Err(invalid_uniform(
                "bloom_radius_px",
                format!("bloom_radius_px={} exceeds max {MAX_BLOOM_RADIUS_PX}", self.bloom_radius_px),
            ));
        }
        if !self.anamorphic_ratio.is_finite()
            || !(MIN_ANAMORPHIC_RATIO..=MAX_ANAMORPHIC_RATIO).contains(&self.anamorphic_ratio)
        {
            return Err(invalid_uniform(
                "anamorphic_ratio",
                format!(
                    "anamorphic_ratio={} must be finite in [{MIN_ANAMORPHIC_RATIO}, {MAX_ANAMORPHIC_RATIO}]",
                    self.anamorphic_ratio
                ),
            ));
        }
        if !self.bloom_intensity.is_finite()
            || !(MIN_BLOOM_INTENSITY..=MAX_BLOOM_INTENSITY).contains(&self.bloom_intensity)
        {
            return Err(invalid_uniform(
                "bloom_intensity",
                format!(
                    "bloom_intensity={} must be finite in [{MIN_BLOOM_INTENSITY}, {MAX_BLOOM_INTENSITY}]",
                    self.bloom_intensity
                ),
            ));
        }
        for (i, &c) in self.tint_rgb.iter().enumerate() {
            if !c.is_finite() || !(0.0..=MAX_TINT_COMPONENT).contains(&c) {
                return Err(invalid_uniform(
                    "tint_rgb",
                    format!("tint_rgb[{i}]={c} must be finite in [0.0, {MAX_TINT_COMPONENT}]"),
                ));
            }
        }
        if !self.shutter_length_px.is_finite()
            || !(0.0..=MAX_SHUTTER_LENGTH_PX).contains(&self.shutter_length_px)
        {
            return Err(invalid_uniform(
                "shutter_length_px",
                format!(
                    "shutter_length_px={} must be finite in [0.0, {MAX_SHUTTER_LENGTH_PX}]",
                    self.shutter_length_px
                ),
            ));
        }
        if !self.shutter_angle_rad.is_finite() {
            return Err(invalid_uniform(
                "shutter_angle_rad",
                "shutter_angle_rad must be finite".to_string(),
            ));
        }
        if !(MIN_SHUTTER_SAMPLES..=MAX_SHUTTER_SAMPLES).contains(&self.shutter_samples) {
            return Err(invalid_uniform(
                "shutter_samples",
                format!(
                    "shutter_samples={} must be in [{MIN_SHUTTER_SAMPLES}, {MAX_SHUTTER_SAMPLES}]",
                    self.shutter_samples
                ),
            ));
        }
        Ok(())
    }

    /// Returns true when both bloom and directional shutter blur are inactive.
    #[inline]
    #[must_use]
    pub fn is_identity(&self) -> bool {
        self.bloom_intensity == 0.0 && self.shutter_length_px == 0.0
    }

    /// Packs the validated configuration into `std140`-compatible WGSL uniforms.
    pub fn to_uniforms(&self) -> ShaderResult<BloomMotionBlurUniforms> {
        self.validate()?;
        Ok(BloomMotionBlurUniforms {
            bloom_shape: [
                self.threshold,
                self.knee,
                self.bloom_radius_px as f32,
                self.anamorphic_ratio,
            ],
            bloom_tint_intensity: [
                self.tint_rgb[0],
                self.tint_rgb[1],
                self.tint_rgb[2],
                self.bloom_intensity,
            ],
            shutter_params: [
                self.shutter_length_px,
                self.shutter_angle_rad,
                self.shutter_samples as f32,
                if self.is_identity() { 1.0 } else { 0.0 },
            ],
        })
    }
}

/// Validates the embedded M27.1 WGSL compute shader with `naga` using
/// `ValidationFlags::all()` and `Capabilities::empty()`.
pub fn validate_bloom_motion_blur_wgsl() -> Result<(), ShaderError> {
    validate_wgsl_source("bloom_motion_blur", BLOOM_MOTION_BLUR_WGSL)
}

fn validate_rgba8_buffer(rgba8: &[u8], width: u32, height: u32) -> ShaderResult<()> {
    if width == 0 || height == 0 {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("dimensions must be non-zero, got {width}x{height}"),
        });
    }
    if width > MAX_BLOOM_BLUR_DIM || height > MAX_BLOOM_BLUR_DIM {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("dimensions {width}x{height} exceed max {MAX_BLOOM_BLUR_DIM}"),
        });
    }
    let expected_len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| ShaderError::InvalidBuffer {
            reason: "pixel buffer byte length overflow".to_string(),
        })?;
    if rgba8.len() != expected_len {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("expected {expected_len} bytes for {width}x{height} RGBA8, got {}", rgba8.len()),
        });
    }
    Ok(())
}

/// Applies physical anamorphic bloom, `C^1` soft-knee threshold glow, and directional
/// shutter motion blur to an RGBA8 buffer in linear light while preserving alpha.
///
/// Takes a 0-LSB exact identity fast-path when `bloom_intensity == 0.0 && shutter_length_px == 0.0`.
pub fn apply_bloom_motion_blur_rgba8(
    rgba8: &[u8],
    width: u32,
    height: u32,
    config: &BloomMotionBlurConfig,
) -> Result<(Vec<u8>, BloomMotionBlurReport), ShaderError> {
    validate_rgba8_buffer(rgba8, width, height)?;
    config.validate()?;

    if config.is_identity() {
        return Ok((
            rgba8.to_vec(),
            BloomMotionBlurReport {
                width,
                height,
                identity_bypass: true,
                bloom_applied: false,
                motion_blur_applied: false,
                bright_pixel_count: 0,
                peak_bloom_luma: 0.0,
            },
        ));
    }

    let linear_src = rgba8_to_linear_rgb_buf(rgba8);
    let bloom_active = config.bloom_intensity > 0.0;
    let blur_active = config.shutter_length_px > 0.0 && config.shutter_samples > 1;

    let mut working = linear_src;
    let mut bright_pixel_count = 0_usize;
    let mut peak_bloom_luma = 0.0_f32;

    if bloom_active {
        let mut bright = Vec::with_capacity(working.len());
        for &px in &working {
            let b = extract_bright_soft_knee(px, config.threshold, config.knee);
            if rec709_luma_f32(b) > 1.0e-6 {
                bright_pixel_count += 1;
            }
            bright.push(b);
        }

        let convolved = convolve_anamorphic_gaussian(
            &bright,
            width,
            height,
            config.bloom_radius_px,
            config.anamorphic_ratio,
        );

        let scale = [
            config.tint_rgb[0] * config.bloom_intensity,
            config.tint_rgb[1] * config.bloom_intensity,
            config.tint_rgb[2] * config.bloom_intensity,
        ];
        for (dst, &glow) in working.iter_mut().zip(convolved.iter()) {
            let luma = rec709_luma_f32(glow);
            if luma > peak_bloom_luma {
                peak_bloom_luma = luma;
            }
            dst[0] = (dst[0] + glow[0] * scale[0]).max(0.0);
            dst[1] = (dst[1] + glow[1] * scale[1]).max(0.0);
            dst[2] = (dst[2] + glow[2] * scale[2]).max(0.0);
        }
    }

    if blur_active {
        let mut blurred = Vec::with_capacity(working.len());
        for y in 0..height {
            for x in 0..width {
                blurred.push(sample_shutter_blur(
                    &working,
                    width,
                    height,
                    x,
                    y,
                    config.shutter_length_px,
                    config.shutter_angle_rad,
                    config.shutter_samples,
                ));
            }
        }
        working = blurred;
    }

    let out_rgba8 = linear_rgb_to_rgba8_buf(&working, rgba8);
    Ok((
        out_rgba8,
        BloomMotionBlurReport {
            width,
            height,
            identity_bypass: false,
            bloom_applied: bloom_active,
            motion_blur_applied: blur_active,
            bright_pixel_count,
            peak_bloom_luma,
        },
    ))
}
