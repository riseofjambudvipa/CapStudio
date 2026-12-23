// SPDX-License-Identifier: Apache-2.0

//! Periodic `C^2` cubic spline Hue/Sat/Lum secondary grading curves with
//! 256-sample GPU LUT baking, `naga`-validated WGSL compute shader, and
//! deterministic CPU oracle (`HueVsHue`, `HueVsSat`, `HueVsLum`, `LumVsSat`,
//! `SatVsSat`, `SatVsLum`).

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::hue_curves_spline::{
    CubicCurveSpline, CurveDomain, sample_lut_clamped, sample_lut_periodic,
};
use crate::registry::validate_wgsl_source;

pub use crate::hue_curves_spline::{
    CurveKnot, HUE_CURVES_LUT_SIZE, MAX_CURVE_KNOTS, MIN_CURVE_KNOTS,
};

/// Embedded WGSL compute shader for 6-curve Hue/Sat/Lum grading.
pub const HUE_CURVES_GRADE_WGSL: &str = include_str!("wgsl/hue_curves_grade.wgsl");

/// Maximum supported frame width (8K UHD) for CPU/GPU Hue Curves grading.
pub const MAX_HUE_CURVES_WIDTH: u32 = 7680;

/// Maximum supported frame height (8K UHD) for CPU/GPU Hue Curves grading.
pub const MAX_HUE_CURVES_HEIGHT: u32 = 4320;

/// Saturation threshold below which pixels bypass `HueVs*` curves as achromatic.
pub const ACHROMATIC_SAT_EPS: f32 = 1.0e-5;

/// Minimum allowed `HueVsHue` shift delta in turns (`-180` degrees).
pub const MIN_HUE_SHIFT_TURNS: f32 = -0.5;

/// Maximum allowed `HueVsHue` shift delta in turns (`+180` degrees).
pub const MAX_HUE_SHIFT_TURNS: f32 = 0.5;

/// Minimum allowed saturation multiplier for `*VsSat` curves.
pub const MIN_SAT_MULTIPLIER: f32 = 0.0;

/// Maximum allowed saturation multiplier for `*VsSat` curves.
pub const MAX_SAT_MULTIPLIER: f32 = 4.0;

/// Minimum allowed lightness offset for `*VsLum` curves.
pub const MIN_LUM_OFFSET: f32 = -1.0;

/// Maximum allowed lightness offset for `*VsLum` curves.
pub const MAX_LUM_OFFSET: f32 = 1.0;

/// Number of packed `vec4<f32>` entries per 256-sample curve in WGSL uniforms.
pub const HUE_CURVES_LUT_VEC4_COUNT: usize = HUE_CURVES_LUT_SIZE / 4;

/// Configuration for the 6-curve Hue/Sat/Lum secondary grading pass.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HueCurvesGradeConfig {
    /// Periodic `HueVsHue` curve (`x in [0, 1)`, `y in [-0.5, 0.5]`, neutral `0.0`).
    pub hue_vs_hue: Vec<CurveKnot>,
    /// Periodic `HueVsSat` curve (`x in [0, 1)`, `y in [0.0, 4.0]`, neutral `1.0`).
    pub hue_vs_sat: Vec<CurveKnot>,
    /// Periodic `HueVsLum` curve (`x in [0, 1)`, `y in [-1.0, 1.0]`, neutral `0.0`).
    pub hue_vs_lum: Vec<CurveKnot>,
    /// Clamped `LumVsSat` curve (`x in [0, 1]`, `y in [0.0, 4.0]`, neutral `1.0`).
    pub lum_vs_sat: Vec<CurveKnot>,
    /// Clamped `SatVsSat` curve (`x in [0, 1]`, `y in [0.0, 4.0]`, neutral `1.0`).
    pub sat_vs_sat: Vec<CurveKnot>,
    /// Clamped `SatVsLum` curve (`x in [0, 1]`, `y in [-1.0, 1.0]`, neutral `0.0`).
    pub sat_vs_lum: Vec<CurveKnot>,
    /// Global wet/dry blend factor in `[0.0, 1.0]` (`1.0` = full grade).
    pub mix: f32,
}

impl Default for HueCurvesGradeConfig {
    fn default() -> Self {
        Self {
            hue_vs_hue: vec![CurveKnot::new(0.0, 0.0), CurveKnot::new(0.5, 0.0)],
            hue_vs_sat: vec![CurveKnot::new(0.0, 1.0), CurveKnot::new(0.5, 1.0)],
            hue_vs_lum: vec![CurveKnot::new(0.0, 0.0), CurveKnot::new(0.5, 0.0)],
            lum_vs_sat: vec![CurveKnot::new(0.0, 1.0), CurveKnot::new(1.0, 1.0)],
            sat_vs_sat: vec![CurveKnot::new(0.0, 1.0), CurveKnot::new(1.0, 1.0)],
            sat_vs_lum: vec![CurveKnot::new(0.0, 0.0), CurveKnot::new(1.0, 0.0)],
            mix: 1.0,
        }
    }
}

impl HueCurvesGradeConfig {
    /// Validates all 6 curves and global `mix` parameter fail-closed.
    pub fn validate(&self) -> ShaderResult<()> {
        let _ = FittedHueCurves::from_config(self)?;
        Ok(())
    }

    /// Bakes all 6 validated curves into 256-sample uniform LUTs for GPU or fast CPU execution.
    pub fn bake_luts(&self) -> ShaderResult<HueCurvesLutTable> {
        Ok(FittedHueCurves::from_config(self)?.bake_luts())
    }
}

/// Baked 256-sample 1D LUTs for all 6 Hue/Sat/Lum grading curves.
#[derive(Debug, Clone, PartialEq)]
pub struct HueCurvesLutTable {
    /// Periodic `HueVsHue` 256-sample LUT (hue delta in turns).
    pub hue_vs_hue: [f32; HUE_CURVES_LUT_SIZE],
    /// Periodic `HueVsSat` 256-sample LUT (saturation multiplier).
    pub hue_vs_sat: [f32; HUE_CURVES_LUT_SIZE],
    /// Periodic `HueVsLum` 256-sample LUT (lightness offset).
    pub hue_vs_lum: [f32; HUE_CURVES_LUT_SIZE],
    /// Clamped `LumVsSat` 256-sample LUT (saturation multiplier).
    pub lum_vs_sat: [f32; HUE_CURVES_LUT_SIZE],
    /// Clamped `SatVsSat` 256-sample LUT (saturation multiplier).
    pub sat_vs_sat: [f32; HUE_CURVES_LUT_SIZE],
    /// Clamped `SatVsLum` 256-sample LUT (lightness offset).
    pub sat_vs_lum: [f32; HUE_CURVES_LUT_SIZE],
    /// Global wet/dry blend factor in `[0.0, 1.0]`.
    pub mix: f32,
    /// True when the grade is mathematically neutral (exact bit-preserving identity).
    pub is_identity: bool,
}

/// Packed `std140`-compatible uniform layout matching `hue_curves_grade.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HueCurvesWgslUniforms {
    /// `params = [mix, is_identity (1.0 or 0.0), achromatic_eps, 0.0]`.
    pub params: [f32; 4],
    /// Packed `HueVsHue` LUT (`64 x vec4<f32>` = 256 samples).
    pub hue_vs_hue: [[f32; 4]; HUE_CURVES_LUT_VEC4_COUNT],
    /// Packed `HueVsSat` LUT (`64 x vec4<f32>` = 256 samples).
    pub hue_vs_sat: [[f32; 4]; HUE_CURVES_LUT_VEC4_COUNT],
    /// Packed `HueVsLum` LUT (`64 x vec4<f32>` = 256 samples).
    pub hue_vs_lum: [[f32; 4]; HUE_CURVES_LUT_VEC4_COUNT],
    /// Packed `LumVsSat` LUT (`64 x vec4<f32>` = 256 samples).
    pub lum_vs_sat: [[f32; 4]; HUE_CURVES_LUT_VEC4_COUNT],
    /// Packed `SatVsSat` LUT (`64 x vec4<f32>` = 256 samples).
    pub sat_vs_sat: [[f32; 4]; HUE_CURVES_LUT_VEC4_COUNT],
    /// Packed `SatVsLum` LUT (`64 x vec4<f32>` = 256 samples).
    pub sat_vs_lum: [[f32; 4]; HUE_CURVES_LUT_VEC4_COUNT],
}

impl HueCurvesLutTable {
    /// Packs the 6 baked 256-sample LUTs into the exact `hue_curves_grade.wgsl` uniform block.
    #[must_use]
    pub fn to_wgsl_uniforms(&self) -> HueCurvesWgslUniforms {
        HueCurvesWgslUniforms {
            params: [self.mix, if self.is_identity { 1.0 } else { 0.0 }, ACHROMATIC_SAT_EPS, 0.0],
            hue_vs_hue: pack_lut_vec4(&self.hue_vs_hue),
            hue_vs_sat: pack_lut_vec4(&self.hue_vs_sat),
            hue_vs_lum: pack_lut_vec4(&self.hue_vs_lum),
            lum_vs_sat: pack_lut_vec4(&self.lum_vs_sat),
            sat_vs_sat: pack_lut_vec4(&self.sat_vs_sat),
            sat_vs_lum: pack_lut_vec4(&self.sat_vs_lum),
        }
    }
}

/// Summary telemetry returned by CPU and LUT-parity Hue/Sat/Lum grading passes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HueCurvesGradeReport {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Total pixel count processed.
    pub pixel_count: usize,
    /// Whether the pass executed as a bit-preserving identity bypass.
    pub is_identity: bool,
    /// Number of achromatic pixels (`S < ACHROMATIC_SAT_EPS`) that bypassed `HueVs*` curves.
    pub achromatic_pixels: usize,
    /// Maximum per-channel absolute difference in SDR `u8` LSBs.
    pub max_channel_delta_lsb: u8,
    /// Mean absolute RGB channel difference in SDR `u8` LSBs.
    pub mean_abs_delta_lsb: f32,
    /// Applied global wet/dry mix factor.
    pub mix: f32,
}

/// Periodic wrap continuity diagnostics for the 3 periodic `HueVs*` splines.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PeriodicWrapContinuity {
    /// Maximum `|S(0.0) - S(1.0 - eps)|` across `HueVsHue`, `HueVsSat`, `HueVsLum`.
    pub max_value_gap: f64,
    /// Maximum `|S'(0.0) - S'(1.0 - eps)|` across `HueVsHue`, `HueVsSat`, `HueVsLum`.
    pub max_derivative_gap: f64,
}

struct FittedHueCurves {
    hue_vs_hue: CubicCurveSpline,
    hue_vs_sat: CubicCurveSpline,
    hue_vs_lum: CubicCurveSpline,
    lum_vs_sat: CubicCurveSpline,
    sat_vs_sat: CubicCurveSpline,
    sat_vs_lum: CubicCurveSpline,
    mix: f32,
}

impl FittedHueCurves {
    fn from_config(c: &HueCurvesGradeConfig) -> ShaderResult<Self> {
        if !c.mix.is_finite() || !(0.0..=1.0).contains(&c.mix) {
            return Err(ShaderError::InvalidUniform {
                field: "mix",
                reason: format!("mix={} must be finite and within [0.0, 1.0]", c.mix),
            });
        }
        Ok(Self {
            hue_vs_hue: CubicCurveSpline::fit("hue_vs_hue", &c.hue_vs_hue, CurveDomain::Periodic, MIN_HUE_SHIFT_TURNS, MAX_HUE_SHIFT_TURNS)?,
            hue_vs_sat: CubicCurveSpline::fit("hue_vs_sat", &c.hue_vs_sat, CurveDomain::Periodic, MIN_SAT_MULTIPLIER, MAX_SAT_MULTIPLIER)?,
            hue_vs_lum: CubicCurveSpline::fit("hue_vs_lum", &c.hue_vs_lum, CurveDomain::Periodic, MIN_LUM_OFFSET, MAX_LUM_OFFSET)?,
            lum_vs_sat: CubicCurveSpline::fit("lum_vs_sat", &c.lum_vs_sat, CurveDomain::Clamped, MIN_SAT_MULTIPLIER, MAX_SAT_MULTIPLIER)?,
            sat_vs_sat: CubicCurveSpline::fit("sat_vs_sat", &c.sat_vs_sat, CurveDomain::Clamped, MIN_SAT_MULTIPLIER, MAX_SAT_MULTIPLIER)?,
            sat_vs_lum: CubicCurveSpline::fit("sat_vs_lum", &c.sat_vs_lum, CurveDomain::Clamped, MIN_LUM_OFFSET, MAX_LUM_OFFSET)?,
            mix: c.mix,
        })
    }

    fn bake_luts(&self) -> HueCurvesLutTable {
        let hue_vs_hue = self.hue_vs_hue.bake_lut();
        let hue_vs_sat = self.hue_vs_sat.bake_lut();
        let hue_vs_lum = self.hue_vs_lum.bake_lut();
        let lum_vs_sat = self.lum_vs_sat.bake_lut();
        let sat_vs_sat = self.sat_vs_sat.bake_lut();
        let sat_vs_lum = self.sat_vs_lum.bake_lut();
        let is_identity = self.mix <= 1.0e-7
            || (is_lut_constant(&hue_vs_hue, 0.0)
                && is_lut_constant(&hue_vs_sat, 1.0)
                && is_lut_constant(&hue_vs_lum, 0.0)
                && is_lut_constant(&lum_vs_sat, 1.0)
                && is_lut_constant(&sat_vs_sat, 1.0)
                && is_lut_constant(&sat_vs_lum, 0.0));
        HueCurvesLutTable {
            hue_vs_hue,
            hue_vs_sat,
            hue_vs_lum,
            lum_vs_sat,
            sat_vs_sat,
            sat_vs_lum,
            mix: self.mix,
            is_identity,
        }
    }
}

/// Validates `HUE_CURVES_GRADE_WGSL` using `naga` (syntax + WebGPU type/control-flow checks).
pub fn validate_hue_curves_grade_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("hue_curves_grade", HUE_CURVES_GRADE_WGSL)
}

/// Measures `C^0` and `C^1` wrap continuity at the `0.0 / 1.0` seam for the 3 periodic curves.
pub fn measure_periodic_wrap_continuity(config: &HueCurvesGradeConfig) -> ShaderResult<PeriodicWrapContinuity> {
    let fitted = FittedHueCurves::from_config(config)?;
    let eps = 1.0e-9_f64;
    let (mut max_value_gap, mut max_derivative_gap) = (0.0_f64, 0.0_f64);
    for spline in [&fitted.hue_vs_hue, &fitted.hue_vs_sat, &fitted.hue_vs_lum] {
        max_value_gap = max_value_gap.max((spline.eval_raw(0.0) - spline.eval_raw(1.0 - eps)).abs());
        max_derivative_gap = max_derivative_gap.max((spline.eval_derivative(0.0) - spline.eval_derivative(1.0 - eps)).abs());
    }
    Ok(PeriodicWrapContinuity { max_value_gap, max_derivative_gap })
}

/// Converts normalized RGB `[0, 1]^3` to cylindrical HSL `[0, 1)^1 x [0, 1]^2`.
#[inline]
#[must_use]
pub fn rgb_to_hsl(rgb: [f32; 3]) -> [f32; 3] {
    let (r, g, b) = (rgb[0].clamp(0.0, 1.0), rgb[1].clamp(0.0, 1.0), rgb[2].clamp(0.0, 1.0));
    let (c_max, c_min) = (r.max(g).max(b), r.min(g).min(b));
    let delta = c_max - c_min;
    let l = 0.5 * (c_max + c_min);
    if delta <= 1.0e-6 {
        return [0.0, 0.0, l];
    }
    let s = (delta / (1.0 - (2.0 * l - 1.0).abs()).max(1.0e-6)).clamp(0.0, 1.0);
    let mut h = if (c_max - r).abs() <= 1.0e-7 {
        ((g - b) / delta) / 6.0
    } else if (c_max - g).abs() <= 1.0e-7 {
        (((b - r) / delta) + 2.0) / 6.0
    } else {
        (((r - g) / delta) + 4.0) / 6.0
    };
    h -= h.floor();
    [h, s, l]
}

/// Converts cylindrical HSL `[0, 1)^1 x [0, 1]^2` back to normalized RGB `[0, 1]^3`.
#[inline]
#[must_use]
pub fn hsl_to_rgb(hsl: [f32; 3]) -> [f32; 3] {
    let (h, s, l) = (hsl[0] - hsl[0].floor(), hsl[1].clamp(0.0, 1.0), hsl[2].clamp(0.0, 1.0));
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let h6 = h * 6.0;
    let x = c * (1.0 - ((h6 % 2.0) - 1.0).abs());
    let m = l - 0.5 * c;
    let (r1, g1, b1) = if h6 < 1.0 {
        (c, x, 0.0)
    } else if h6 < 2.0 {
        (x, c, 0.0)
    } else if h6 < 3.0 {
        (0.0, c, x)
    } else if h6 < 4.0 {
        (0.0, x, c)
    } else if h6 < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    [(r1 + m).clamp(0.0, 1.0), (g1 + m).clamp(0.0, 1.0), (b1 + m).clamp(0.0, 1.0)]
}

/// Applies the 6-curve Hue/Sat/Lum grade on CPU using exact continuous cubic splines.
pub fn apply_hue_curves_grade_rgba8(
    rgba8: &[u8],
    width: u32,
    height: u32,
    config: &HueCurvesGradeConfig,
) -> ShaderResult<(Vec<u8>, HueCurvesGradeReport)> {
    validate_buffer(rgba8, width, height)?;
    let fitted = FittedHueCurves::from_config(config)?;
    if fitted.bake_luts().is_identity {
        return Ok(identity_pass(rgba8, width, height, config.mix));
    }
    Ok(grade_pixels(rgba8, width, height, config.mix, |h, s, l| {
        let chroma = s >= ACHROMATIC_SAT_EPS;
        let dh = if chroma { fitted.hue_vs_hue.eval_clamped(h) } else { 0.0 };
        let h_sat = if chroma { fitted.hue_vs_sat.eval_clamped(h) } else { 1.0 };
        let h_lum = if chroma { fitted.hue_vs_lum.eval_clamped(h) } else { 0.0 };
        let sat_mult = h_sat * fitted.lum_vs_sat.eval_clamped(l) * fitted.sat_vs_sat.eval_clamped(s);
        let lum_add = h_lum + fitted.sat_vs_lum.eval_clamped(s);
        (dh, sat_mult, lum_add)
    }))
}

/// Applies the 6-curve Hue/Sat/Lum grade using the baked 256-sample LUTs (WGSL-parity oracle).
pub fn apply_hue_curves_grade_lut_rgba8(
    rgba8: &[u8],
    width: u32,
    height: u32,
    config: &HueCurvesGradeConfig,
) -> ShaderResult<(Vec<u8>, HueCurvesGradeReport)> {
    validate_buffer(rgba8, width, height)?;
    let luts = config.bake_luts()?;
    if luts.is_identity {
        return Ok(identity_pass(rgba8, width, height, config.mix));
    }
    Ok(grade_pixels(rgba8, width, height, luts.mix, |h, s, l| {
        let chroma = s >= ACHROMATIC_SAT_EPS;
        let dh = if chroma { sample_lut_periodic(&luts.hue_vs_hue, h) } else { 0.0 };
        let h_sat = if chroma { sample_lut_periodic(&luts.hue_vs_sat, h) } else { 1.0 };
        let h_lum = if chroma { sample_lut_periodic(&luts.hue_vs_lum, h) } else { 0.0 };
        let sat_mult = h_sat * sample_lut_clamped(&luts.lum_vs_sat, l) * sample_lut_clamped(&luts.sat_vs_sat, s);
        let lum_add = h_lum + sample_lut_clamped(&luts.sat_vs_lum, s);
        (dh, sat_mult, lum_add)
    }))
}

fn validate_buffer(rgba8: &[u8], width: u32, height: u32) -> ShaderResult<()> {
    if width == 0 || height == 0 || width > MAX_HUE_CURVES_WIDTH || height > MAX_HUE_CURVES_HEIGHT {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("dimensions {width}x{height} outside 1x1..={MAX_HUE_CURVES_WIDTH}x{MAX_HUE_CURVES_HEIGHT}"),
        });
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| ShaderError::InvalidBuffer { reason: "pixel buffer byte size overflow".into() })?;
    if rgba8.len() != expected {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("expected {expected} bytes for {width}x{height} RGBA8, got {}", rgba8.len()),
        });
    }
    Ok(())
}

fn identity_pass(rgba8: &[u8], width: u32, height: u32, mix: f32) -> (Vec<u8>, HueCurvesGradeReport) {
    let achromatic_pixels = rgba8
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|px| rgb_to_hsl([f32::from(px[0]) / 255.0, f32::from(px[1]) / 255.0, f32::from(px[2]) / 255.0])[1] < ACHROMATIC_SAT_EPS)
        .count();
    let report = HueCurvesGradeReport {
        width,
        height,
        pixel_count: (width as usize) * (height as usize),
        is_identity: true,
        achromatic_pixels,
        max_channel_delta_lsb: 0,
        mean_abs_delta_lsb: 0.0,
        mix,
    };
    (rgba8.to_vec(), report)
}

fn grade_pixels<F>(rgba8: &[u8], width: u32, height: u32, mix: f32, eval: F) -> (Vec<u8>, HueCurvesGradeReport)
where
    F: Fn(f32, f32, f32) -> (f32, f32, f32),
{
    let mut out = vec![0_u8; rgba8.len()];
    let (mut achromatic_pixels, mut max_delta, mut sum_delta) = (0_usize, 0_u8, 0_u64);
    for (src, dst) in rgba8.as_chunks::<4>().0.iter().zip(out.as_chunks_mut::<4>().0.iter_mut()) {
        let rgb = [f32::from(src[0]) / 255.0, f32::from(src[1]) / 255.0, f32::from(src[2]) / 255.0];
        let [h0, s0, l0] = rgb_to_hsl(rgb);
        if s0 < ACHROMATIC_SAT_EPS {
            achromatic_pixels += 1;
        }
        let (dh, sat_mult, lum_add) = eval(h0, s0, l0);
        let graded = hsl_to_rgb([(h0 + dh) - (h0 + dh).floor(), (s0 * sat_mult).clamp(0.0, 1.0), (l0 + lum_add).clamp(0.0, 1.0)]);
        for c in 0..3 {
            let q = ((rgb[c] + (graded[c] - rgb[c]) * mix).clamp(0.0, 1.0) * 255.0 + 0.5).floor() as u8;
            dst[c] = q;
            let d = src[c].abs_diff(q);
            max_delta = max_delta.max(d);
            sum_delta += u64::from(d);
        }
        dst[3] = src[3];
    }
    let pixel_count = (width as usize) * (height as usize);
    let report = HueCurvesGradeReport {
        width,
        height,
        pixel_count,
        is_identity: false,
        achromatic_pixels,
        max_channel_delta_lsb: max_delta,
        mean_abs_delta_lsb: (sum_delta as f64 / (pixel_count * 3) as f64) as f32,
        mix,
    };
    (out, report)
}

fn is_lut_constant(lut: &[f32; HUE_CURVES_LUT_SIZE], target: f32) -> bool {
    lut.iter().all(|&v| (v - target).abs() <= 1.0e-5)
}

fn pack_lut_vec4(lut: &[f32; HUE_CURVES_LUT_SIZE]) -> [[f32; 4]; HUE_CURVES_LUT_VEC4_COUNT] {
    let mut packed = [[0.0_f32; 4]; HUE_CURVES_LUT_VEC4_COUNT];
    for (i, slot) in packed.iter_mut().enumerate() {
        let base = i * 4;
        *slot = [lut[base], lut[base + 1], lut[base + 2], lut[base + 3]];
    }
    packed
}
