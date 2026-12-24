// SPDX-License-Identifier: Apache-2.0

//! Primary 3-way Lift/Gamma/Gain/Offset and Log Shadows/Midtones/Highlights color wheels
//! with Bradford/CAT16 chromatic adaptation white balance and pivot-centered contrast.

use serde::{Deserialize, Serialize};

pub use crate::color_wheels_math::AdaptationMethod;
use crate::color_wheels_math::{
    D65_KELVIN, apply_color_wheels_pixel_f32, compute_white_balance_matrix_f64,
    linear_to_srgb_f32, srgb_to_linear_f32,
};
use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Embedded WGSL compute shader for M26.1 primary color wheels grading.
pub const COLOR_WHEELS_GRADE_WGSL: &str = include_str!("wgsl/color_wheels_grade.wgsl");

/// Maximum supported frame dimension (8K ceiling) for CPU/GPU color wheels grading.
pub const MAX_COLOR_WHEELS_DIM: u32 = 8192;

/// Minimum supported white balance temperature in Kelvin.
pub const MIN_KELVIN: f64 = 1700.0;

/// Maximum supported white balance temperature in Kelvin.
pub const MAX_KELVIN: f64 = 25_000.0;

/// Minimum supported white balance tint offset in CIE 1960 UCS `δ_uv`.
pub const MIN_TINT_DUV: f64 = -0.05;

/// Maximum supported white balance tint offset in CIE 1960 UCS `δ_uv`.
pub const MAX_TINT_DUV: f64 = 0.05;

/// Minimum allowed contrast pivot point.
pub const MIN_PIVOT: f32 = 0.05;

/// Maximum allowed contrast pivot point.
pub const MAX_PIVOT: f32 = 0.95;

/// Minimum separation required between `low_range` and `high_range` for log wheels.
pub const MIN_LOG_RANGE_GAP: f32 = 0.05;

/// RGB triplet representing a single primary or log color wheel offset/multiplier.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ColorWheelTriplet {
    /// Red channel value.
    pub r: f32,
    /// Green channel value.
    pub g: f32,
    /// Blue channel value.
    pub b: f32,
}

impl ColorWheelTriplet {
    /// Creates a neutral additive triplet `(0.0, 0.0, 0.0)`.
    #[must_use]
    pub const fn zero() -> Self {
        Self { r: 0.0, g: 0.0, b: 0.0 }
    }
    /// Creates a neutral multiplicative triplet `(1.0, 1.0, 1.0)`.
    #[must_use]
    pub const fn one() -> Self {
        Self { r: 1.0, g: 1.0, b: 1.0 }
    }
    /// Creates a triplet from explicit `(r, g, b)` components.
    #[must_use]
    pub const fn new(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b }
    }
    /// Returns `[r, g, b]`.
    #[must_use]
    pub const fn as_array(self) -> [f32; 3] {
        [self.r, self.g, self.b]
    }
    /// Returns `[r, g, b, 0.0]` for `std140` GPU uniform packing.
    #[must_use]
    pub const fn as_vec4(self) -> [f32; 4] {
        [self.r, self.g, self.b, 0.0]
    }
    fn is_finite(self) -> bool {
        self.r.is_finite() && self.g.is_finite() && self.b.is_finite()
    }
    fn is_approx(self, target: f32) -> bool {
        (self.r - target).abs() <= 1.0e-6
            && (self.g - target).abs() <= 1.0e-6
            && (self.b - target).abs() <= 1.0e-6
    }
}

/// Chromatic adaptation white balance configuration relative to D65.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WhiteBalanceConfig {
    /// Correlated color temperature in Kelvin (`[1700, 25000]`).
    pub kelvin: f64,
    /// Perpendicular green/magenta tint shift in CIE 1960 UCS `δ_uv` (`[-0.05, 0.05]`).
    pub tint_duv: f64,
    /// Cone response transform matrix (`Bradford` or `CAT16`).
    pub method: AdaptationMethod,
}

impl Default for WhiteBalanceConfig {
    fn default() -> Self {
        Self { kelvin: D65_KELVIN, tint_duv: 0.0, method: AdaptationMethod::Bradford }
    }
}

impl WhiteBalanceConfig {
    fn is_neutral(self) -> bool {
        (self.kelvin - D65_KELVIN).abs() <= 1.0e-6 && self.tint_duv.abs() <= 1.0e-9
    }
}

/// Pivot-centered contrast curve operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContrastMode {
    /// Multiplicative power curve centered on `pivot`: `(x / pivot)^c * pivot`.
    #[default]
    Power,
    /// Linear slope centered on `pivot`: `(x - pivot) * c + pivot`.
    Linear,
}

/// Complete primary color wheels grading configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColorWheelsConfig {
    /// Chromatic adaptation white balance relative to D65.
    pub white_balance: WhiteBalanceConfig,
    /// Primary Lift (shadows bias, neutral `0.0`).
    pub lift: ColorWheelTriplet,
    /// Primary Gamma (midtones exponent, strictly `> 0.0`, neutral `1.0`).
    pub gamma: ColorWheelTriplet,
    /// Primary Gain (highlights scale, `>= 0.0`, neutral `1.0`).
    pub gain: ColorWheelTriplet,
    /// Primary Offset (global additive shift, neutral `0.0`).
    pub offset: ColorWheelTriplet,
    /// Log Shadows additive wheel (neutral `0.0`).
    pub log_shadow: ColorWheelTriplet,
    /// Log Midtones additive wheel (neutral `0.0`).
    pub log_midtone: ColorWheelTriplet,
    /// Log Highlights additive wheel (neutral `0.0`).
    pub log_highlight: ColorWheelTriplet,
    /// Contrast factor (`>= 0.0`, neutral `1.0`).
    pub contrast: f32,
    /// Contrast pivot point (`[0.05, 0.95]`, default `0.18`).
    pub pivot: f32,
    /// Contrast operator (`Power` or `Linear`).
    pub contrast_mode: ContrastMode,
    /// Luma-preserving saturation multiplier (`[0.0, 4.0]`, neutral `1.0`).
    pub saturation: f32,
    /// Log shadow/midtone crossover (`[0.05, 0.90]`, default `0.35`).
    pub low_range: f32,
    /// Log midtone/highlight crossover (`[0.10, 0.95]`, default `0.65`).
    pub high_range: f32,
    /// Global wet/dry mix factor (`[0.0, 1.0]`, default `1.0`).
    pub mix: f32,
}

impl Default for ColorWheelsConfig {
    fn default() -> Self {
        Self {
            white_balance: WhiteBalanceConfig::default(),
            lift: ColorWheelTriplet::zero(),
            gamma: ColorWheelTriplet::one(),
            gain: ColorWheelTriplet::one(),
            offset: ColorWheelTriplet::zero(),
            log_shadow: ColorWheelTriplet::zero(),
            log_midtone: ColorWheelTriplet::zero(),
            log_highlight: ColorWheelTriplet::zero(),
            contrast: 1.0,
            pivot: 0.18,
            contrast_mode: ContrastMode::Power,
            saturation: 1.0,
            low_range: 0.35,
            high_range: 0.65,
            mix: 1.0,
        }
    }
}

impl ColorWheelsConfig {
    /// Returns `true` when all parameters are neutral or `mix` is effectively zero.
    #[must_use]
    pub fn is_identity(&self) -> bool {
        self.mix <= 1.0e-7
            || (self.white_balance.is_neutral()
                && self.lift.is_approx(0.0)
                && self.gamma.is_approx(1.0)
                && self.gain.is_approx(1.0)
                && self.offset.is_approx(0.0)
                && self.log_shadow.is_approx(0.0)
                && self.log_midtone.is_approx(0.0)
                && self.log_highlight.is_approx(0.0)
                && (self.contrast - 1.0).abs() <= 1.0e-6
                && (self.saturation - 1.0).abs() <= 1.0e-6)
    }

    /// Validates all parameters fail-closed against NaN/±Inf and physical ranges.
    pub fn validate(&self) -> ShaderResult<()> {
        let invalid = |field: &'static str, reason: String| ShaderError::InvalidUniform { field, reason };
        let wb = self.white_balance;
        if !wb.kelvin.is_finite() || !(MIN_KELVIN..=MAX_KELVIN).contains(&wb.kelvin) {
            return Err(invalid("kelvin", format!("kelvin={} must be in [{MIN_KELVIN}, {MAX_KELVIN}]", wb.kelvin)));
        }
        if !wb.tint_duv.is_finite() || !(MIN_TINT_DUV..=MAX_TINT_DUV).contains(&wb.tint_duv) {
            return Err(invalid("tint_duv", format!("tint_duv={} must be in [{MIN_TINT_DUV}, {MAX_TINT_DUV}]", wb.tint_duv)));
        }
        for (field, t) in [
            ("lift", self.lift),
            ("offset", self.offset),
            ("log_shadow", self.log_shadow),
            ("log_midtone", self.log_midtone),
            ("log_highlight", self.log_highlight),
        ] {
            if !t.is_finite() {
                return Err(invalid(field, format!("{field} contains non-finite value")));
            }
        }
        if !self.gamma.is_finite() || self.gamma.r <= 0.0 || self.gamma.g <= 0.0 || self.gamma.b <= 0.0 {
            return Err(invalid("gamma", "gamma components must be finite and strictly > 0.0".into()));
        }
        if !self.gain.is_finite() || self.gain.r < 0.0 || self.gain.g < 0.0 || self.gain.b < 0.0 {
            return Err(invalid("gain", "gain components must be finite and >= 0.0".into()));
        }
        if !self.contrast.is_finite() || !(0.0..=8.0).contains(&self.contrast) {
            return Err(invalid("contrast", format!("contrast={} must be finite in [0.0, 8.0]", self.contrast)));
        }
        if !self.pivot.is_finite() || !(MIN_PIVOT..=MAX_PIVOT).contains(&self.pivot) {
            return Err(invalid("pivot", format!("pivot={} must be finite in [{MIN_PIVOT}, {MAX_PIVOT}]", self.pivot)));
        }
        if !self.saturation.is_finite() || !(0.0..=4.0).contains(&self.saturation) {
            return Err(invalid("saturation", format!("saturation={} must be finite in [0.0, 4.0]", self.saturation)));
        }
        if !self.low_range.is_finite()
            || !self.high_range.is_finite()
            || !(0.05..=0.95).contains(&self.low_range)
            || !(0.05..=0.95).contains(&self.high_range)
            || self.low_range >= self.high_range - MIN_LOG_RANGE_GAP
        {
            return Err(invalid("low_range", format!("expected low_range ({}) < high_range ({}) - {MIN_LOG_RANGE_GAP}", self.low_range, self.high_range)));
        }
        if !self.mix.is_finite() || !(0.0..=1.0).contains(&self.mix) {
            return Err(invalid("mix", format!("mix={} must be finite in [0.0, 1.0]", self.mix)));
        }
        Ok(())
    }

    /// Packs the validated configuration into `std140`-compatible WGSL uniforms.
    pub fn to_uniforms(&self) -> ShaderResult<ColorWheelsUniforms> {
        self.validate()?;
        let wb = compute_white_balance_matrix_f64(
            self.white_balance.kelvin,
            self.white_balance.tint_duv,
            self.white_balance.method,
        );
        Ok(ColorWheelsUniforms {
            wb_col0: [wb[0][0] as f32, wb[1][0] as f32, wb[2][0] as f32, 0.0],
            wb_col1: [wb[0][1] as f32, wb[1][1] as f32, wb[2][1] as f32, 0.0],
            wb_col2: [wb[0][2] as f32, wb[1][2] as f32, wb[2][2] as f32, 0.0],
            lift: self.lift.as_vec4(),
            gamma: self.gamma.as_vec4(),
            gain: self.gain.as_vec4(),
            offset: self.offset.as_vec4(),
            log_shadow: self.log_shadow.as_vec4(),
            log_midtone: self.log_midtone.as_vec4(),
            log_highlight: self.log_highlight.as_vec4(),
            contrast_params: [self.contrast, self.pivot, self.saturation, self.mix],
            log_ranges: [
                self.low_range,
                self.high_range,
                match self.contrast_mode {
                    ContrastMode::Power => 0.0,
                    ContrastMode::Linear => 1.0,
                },
                if self.is_identity() { 1.0 } else { 0.0 },
            ],
        })
    }
}

/// Packed `std140`-compatible uniform block matching `color_wheels_grade.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorWheelsUniforms {
    /// Column 0 of the precomputed 3×3 white balance matrix (`w` unused).
    pub wb_col0: [f32; 4],
    /// Column 1 of the precomputed 3×3 white balance matrix (`w` unused).
    pub wb_col1: [f32; 4],
    /// Column 2 of the precomputed 3×3 white balance matrix (`w` unused).
    pub wb_col2: [f32; 4],
    /// Primary Lift triplet (`w` unused).
    pub lift: [f32; 4],
    /// Primary Gamma triplet (`w` unused).
    pub gamma: [f32; 4],
    /// Primary Gain triplet (`w` unused).
    pub gain: [f32; 4],
    /// Primary Offset triplet (`w` unused).
    pub offset: [f32; 4],
    /// Log Shadows triplet (`w` unused).
    pub log_shadow: [f32; 4],
    /// Log Midtones triplet (`w` unused).
    pub log_midtone: [f32; 4],
    /// Log Highlights triplet (`w` unused).
    pub log_highlight: [f32; 4],
    /// `[contrast, pivot, saturation, mix]`.
    pub contrast_params: [f32; 4],
    /// `[low_range, high_range, contrast_mode, is_identity]`.
    pub log_ranges: [f32; 4],
}

/// Summary telemetry returned by [`apply_color_wheels_rgba8`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColorWheelsReport {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Total pixel count processed.
    pub pixel_count: usize,
    /// Whether the pass executed as an exact bit-preserving identity bypass.
    pub is_identity: bool,
    /// Maximum per-channel absolute difference in SDR `u8` LSBs.
    pub max_channel_delta_lsb: u8,
    /// Mean absolute RGB channel difference in SDR `u8` LSBs.
    pub mean_abs_delta_lsb: f32,
    /// Applied global wet/dry mix factor.
    pub mix: f32,
}

/// Validates `COLOR_WHEELS_GRADE_WGSL` using `naga` (syntax + WebGPU type/control-flow checks).
pub fn validate_color_wheels_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("color_wheels_grade", COLOR_WHEELS_GRADE_WGSL)
}

/// Applies the M26.1 primary color wheels grade on CPU to an interleaved `RGBA8` frame.
pub fn apply_color_wheels_rgba8(
    rgba8: &[u8],
    width: u32,
    height: u32,
    config: &ColorWheelsConfig,
) -> ShaderResult<(Vec<u8>, ColorWheelsReport)> {
    validate_buffer(rgba8, width, height)?;
    config.validate()?;
    let pixel_count = (width as usize) * (height as usize);
    if config.is_identity() {
        return Ok((
            rgba8.to_vec(),
            ColorWheelsReport {
                width,
                height,
                pixel_count,
                is_identity: true,
                max_channel_delta_lsb: 0,
                mean_abs_delta_lsb: 0.0,
                mix: config.mix,
            },
        ));
    }

    let wb_matrix = compute_white_balance_matrix_f64(
        config.white_balance.kelvin,
        config.white_balance.tint_duv,
        config.white_balance.method,
    );
    let mut out = vec![0_u8; rgba8.len()];
    let (mut max_delta, mut sum_delta) = (0_u8, 0_u64);
    for (src, dst) in rgba8
        .as_chunks::<4>()
        .0
        .iter()
        .zip(out.as_chunks_mut::<4>().0.iter_mut())
    {
        let srgb = [
            f32::from(src[0]) / 255.0,
            f32::from(src[1]) / 255.0,
            f32::from(src[2]) / 255.0,
        ];
        let linear = [
            srgb_to_linear_f32(srgb[0]),
            srgb_to_linear_f32(srgb[1]),
            srgb_to_linear_f32(srgb[2]),
        ];
        let graded_lin = apply_color_wheels_pixel_f32(linear, wb_matrix, config);
        for c in 0..3 {
            let graded = linear_to_srgb_f32(graded_lin[c]);
            let blended = srgb[c] + (graded - srgb[c]) * config.mix;
            let q = (blended.clamp(0.0, 1.0) * 255.0 + 0.5).floor() as u8;
            dst[c] = q;
            let d = src[c].abs_diff(q);
            max_delta = max_delta.max(d);
            sum_delta += u64::from(d);
        }
        dst[3] = src[3];
    }

    let report = ColorWheelsReport {
        width,
        height,
        pixel_count,
        is_identity: false,
        max_channel_delta_lsb: max_delta,
        mean_abs_delta_lsb: (sum_delta as f64 / (pixel_count * 3) as f64) as f32,
        mix: config.mix,
    };
    Ok((out, report))
}

fn validate_buffer(rgba8: &[u8], width: u32, height: u32) -> ShaderResult<()> {
    if width == 0 || height == 0 || width > MAX_COLOR_WHEELS_DIM || height > MAX_COLOR_WHEELS_DIM {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "dimensions {width}x{height} outside 1x1..={MAX_COLOR_WHEELS_DIM}x{MAX_COLOR_WHEELS_DIM}"
            ),
        });
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| ShaderError::InvalidBuffer {
            reason: "pixel buffer byte size overflow".into(),
        })?;
    if rgba8.len() != expected {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "expected {expected} bytes for {width}x{height} RGBA8, got {}",
                rgba8.len()
            ),
        });
    }
    Ok(())
}
