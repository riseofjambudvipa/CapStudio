// SPDX-License-Identifier: Apache-2.0

//! HSL secondary color qualifier and elliptical/linear/rounded-rectangle
//! power-window masking, paired with a deterministic CPU parity oracle and
//! static `naga` validation of [`HSL_POWER_WINDOW_WGSL`].

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Maximum supported frame width or height for the CPU parity oracle.
pub const MAX_HSL_WINDOW_DIM: u32 = 16_384;

/// Embedded WGSL compute shader (`8x8` workgroup) implementing HSL secondary
/// color qualification, power-window SDF masking, matte preview, and grading.
pub const HSL_POWER_WINDOW_WGSL: &str = include_str!("wgsl/hsl_power_window.wgsl");

/// Power-window mask shape evaluated in rotated, normalized UV space.
#[repr(u32)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PowerWindowShape {
    /// No geometric mask (all pixels pass the window at `1.0`).
    #[default]
    None = 0,
    /// Elliptical SDF window centered at `center_uv` with semi-axes `radii_uv`.
    Ellipse = 1,
    /// Linear gradient half-plane SDF along the rotated local X axis.
    LinearGradient = 2,
    /// Rounded-rectangle SDF window with normalized `corner_radius`.
    RoundedRect = 3,
}

/// Parameters for the HSL secondary color qualifier.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HslQualifierUniforms {
    /// Enables or bypasses the HSL qualifier (`false` yields mask `1.0`).
    pub enabled: bool,
    /// Target hue angle in degrees (`[0.0, 360.0)` wrapped circularly).
    pub hue_center_deg: f32,
    /// Half-width of the qualified hue band in degrees (`0.0..=180.0`).
    pub hue_width_deg: f32,
    /// Soft falloff width beyond `hue_width_deg` in degrees (`>= 0.0`).
    pub hue_softness_deg: f32,
    /// Minimum qualified HSL saturation (`0.0..=1.0`).
    pub sat_min: f32,
    /// Maximum qualified HSL saturation (`0.0..=1.0`, `>= sat_min`).
    pub sat_max: f32,
    /// Soft falloff width for saturation boundaries (`>= 0.0`).
    pub sat_softness: f32,
    /// Minimum qualified Rec.709 luminance (`0.0..=1.0`).
    pub luma_min: f32,
    /// Maximum qualified Rec.709 luminance (`0.0..=1.0`, `>= luma_min`).
    pub luma_max: f32,
    /// Soft falloff width for luminance boundaries (`>= 0.0`).
    pub luma_softness: f32,
}

impl Default for HslQualifierUniforms {
    fn default() -> Self {
        Self {
            enabled: true,
            hue_center_deg: 0.0,
            hue_width_deg: 30.0,
            hue_softness_deg: 10.0,
            sat_min: 0.15,
            sat_max: 1.0,
            sat_softness: 0.05,
            luma_min: 0.05,
            luma_max: 0.95,
            luma_softness: 0.05,
        }
    }
}

impl HslQualifierUniforms {
    /// Validates all HSL qualifier parameters fail-closed.
    pub fn validate(&self) -> ShaderResult<()> {
        validate_finite("hue_center_deg", self.hue_center_deg)?;
        validate_range("hue_width_deg", self.hue_width_deg, 0.0, 180.0)?;
        validate_non_negative("hue_softness_deg", self.hue_softness_deg)?;
        validate_range("sat_min", self.sat_min, 0.0, 1.0)?;
        validate_range("sat_max", self.sat_max, 0.0, 1.0)?;
        if self.sat_min > self.sat_max {
            return Err(ShaderError::InvalidUniform {
                field: "sat_min",
                reason: format!(
                    "sat_min ({}) must not exceed sat_max ({})",
                    self.sat_min, self.sat_max
                ),
            });
        }
        validate_non_negative("sat_softness", self.sat_softness)?;
        validate_range("luma_min", self.luma_min, 0.0, 1.0)?;
        validate_range("luma_max", self.luma_max, 0.0, 1.0)?;
        if self.luma_min > self.luma_max {
            return Err(ShaderError::InvalidUniform {
                field: "luma_min",
                reason: format!(
                    "luma_min ({}) must not exceed luma_max ({})",
                    self.luma_min, self.luma_max
                ),
            });
        }
        validate_non_negative("luma_softness", self.luma_softness)?;
        Ok(())
    }
}

/// Parameters for the geometric power-window mask.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PowerWindowUniforms {
    /// Geometric window shape.
    pub shape: PowerWindowShape,
    /// Center position in normalized UV coordinates.
    pub center_uv: [f32; 2],
    /// Semi-axes / gradient scale in normalized UV coordinates (each `> 0.0`).
    pub radii_uv: [f32; 2],
    /// Clockwise rotation angle in radians around `center_uv`.
    pub rotation_rad: f32,
    /// Symmetric `smoothstep` edge feather width (`>= 0.0`).
    pub feather: f32,
    /// Normalized corner radius for [`PowerWindowShape::RoundedRect`] (`0.0..=1.0`).
    pub corner_radius: f32,
}

impl Default for PowerWindowUniforms {
    fn default() -> Self {
        Self {
            shape: PowerWindowShape::None,
            center_uv: [0.5, 0.5],
            radii_uv: [0.35, 0.35],
            rotation_rad: 0.0,
            feather: 0.08,
            corner_radius: 0.2,
        }
    }
}

impl PowerWindowUniforms {
    /// Validates all power-window parameters fail-closed.
    pub fn validate(&self) -> ShaderResult<()> {
        for c in self.center_uv {
            validate_finite("center_uv", c)?;
        }
        for r in self.radii_uv {
            if !r.is_finite() || r <= 0.0 {
                return Err(ShaderError::InvalidUniform {
                    field: "radii_uv",
                    reason: format!("radius {r} must be finite and strictly greater than 0.0"),
                });
            }
        }
        validate_finite("rotation_rad", self.rotation_rad)?;
        validate_non_negative("feather", self.feather)?;
        validate_range("corner_radius", self.corner_radius, 0.0, 1.0)?;
        Ok(())
    }
}

/// Complete HSL qualifier + power-window mask + secondary grading configuration.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HslPowerWindowGrade {
    /// HSL secondary color qualifier settings.
    pub qualifier: HslQualifierUniforms,
    /// Geometric power-window mask settings.
    pub window: PowerWindowUniforms,
    /// Per-channel RGB gain multiplier applied to qualified pixels (`>= 0.0`).
    pub gain_rgb: [f32; 3],
    /// Saturation multiplier applied after gain and contrast (`>= 0.0`).
    pub saturation: f32,
    /// Contrast multiplier around mid-gray `0.5` (`>= 0.0`).
    pub contrast: f32,
    /// Overall wet/dry mix factor (`0.0..=1.0`).
    pub mix: f32,
    /// Inverts the combined qualifier × window matte (`1.0 - matte`).
    pub invert_matte: bool,
    /// When `true`, outputs the grayscale matte instead of the graded image.
    pub matte_view: bool,
}

impl Default for HslPowerWindowGrade {
    fn default() -> Self {
        Self {
            qualifier: HslQualifierUniforms::default(),
            window: PowerWindowUniforms::default(),
            gain_rgb: [1.0, 1.0, 1.0],
            saturation: 1.0,
            contrast: 1.0,
            mix: 1.0,
            invert_matte: false,
            matte_view: false,
        }
    }
}

impl HslPowerWindowGrade {
    /// Validates qualifier, power window, and secondary grading parameters.
    pub fn validate(&self) -> ShaderResult<()> {
        self.qualifier.validate()?;
        self.window.validate()?;
        for g in self.gain_rgb {
            validate_non_negative("gain_rgb", g)?;
        }
        validate_non_negative("saturation", self.saturation)?;
        validate_non_negative("contrast", self.contrast)?;
        validate_range("mix", self.mix, 0.0, 1.0)?;
        Ok(())
    }
}

/// Result and telemetry returned by [`apply_hsl_power_window_rgba8`].
#[derive(Debug, Clone, PartialEq)]
pub struct HslWindowReport {
    /// Processed frame width in pixels.
    pub width: u32,
    /// Processed frame height in pixels.
    pub height: u32,
    /// Fraction of pixels whose final matte value exceeds `0.5`.
    pub qualified_pixel_ratio: f32,
    /// Arithmetic mean of the final matte across all pixels in `[0.0, 1.0]`.
    pub mean_matte: f32,
    /// `true` when [`HSL_POWER_WINDOW_WGSL`] passed static `naga` validation.
    pub wgsl_validated: bool,
    /// Processed tightly packed `RGBA8` output buffer.
    pub output_rgba8: Vec<u8>,
}

fn validate_finite(field: &'static str, value: f32) -> ShaderResult<()> {
    if !value.is_finite() {
        return Err(ShaderError::InvalidUniform {
            field,
            reason: format!("value {value} must be finite"),
        });
    }
    Ok(())
}

fn validate_non_negative(field: &'static str, value: f32) -> ShaderResult<()> {
    if !value.is_finite() || value < 0.0 {
        return Err(ShaderError::InvalidUniform {
            field,
            reason: format!("value {value} must be finite and >= 0.0"),
        });
    }
    Ok(())
}

fn validate_range(field: &'static str, value: f32, min: f32, max: f32) -> ShaderResult<()> {
    if !value.is_finite() || value < min || value > max {
        return Err(ShaderError::InvalidUniform {
            field,
            reason: format!("value {value} must be finite and within [{min}, {max}]"),
        });
    }
    Ok(())
}

/// Statically parses and validates [`HSL_POWER_WINDOW_WGSL`] using `naga`.
pub fn validate_hsl_power_window_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("hsl_power_window", HSL_POWER_WINDOW_WGSL)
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
fn rgb_to_hsl(rgb: [f32; 3]) -> [f32; 3] {
    let max_c = rgb[0].max(rgb[1].max(rgb[2]));
    let min_c = rgb[0].min(rgb[1].min(rgb[2]));
    let delta = max_c - min_c;
    let l = 0.5 * (max_c + min_c);

    let mut h = 0.0_f32;
    let mut s = 0.0_f32;

    if delta > 1e-6 {
        let denom = (1.0 - (2.0 * l - 1.0).abs()).max(1e-6);
        s = (delta / denom).clamp(0.0, 1.0);

        if max_c == rgb[0] {
            let raw = (rgb[1] - rgb[2]) / delta;
            h = 60.0 * (raw - 6.0 * (raw / 6.0).floor());
        } else if max_c == rgb[1] {
            h = 60.0 * (((rgb[2] - rgb[0]) / delta) + 2.0);
        } else {
            h = 60.0 * (((rgb[0] - rgb[1]) / delta) + 4.0);
        }
        h -= 360.0 * (h / 360.0).floor();
    }

    [h, s, l]
}

#[inline]
fn circular_hue_distance_deg(a: f32, b: f32) -> f32 {
    let diff = (a - b).abs();
    let wrapped = diff - 360.0 * (diff / 360.0).floor();
    wrapped.min(360.0 - wrapped)
}

#[inline]
fn band_mask(value: f32, lo: f32, hi: f32, softness: f32) -> f32 {
    let s = softness.max(1e-4);
    let lo_edge = smoothstep(lo - s, lo, value);
    let hi_edge = 1.0 - smoothstep(hi, hi + s, value);
    (lo_edge * hi_edge).clamp(0.0, 1.0)
}

#[inline]
fn eval_qualifier(rgb: [f32; 3], q: &HslQualifierUniforms) -> f32 {
    if !q.enabled {
        return 1.0;
    }

    let hsl = rgb_to_hsl(rgb);
    let luma = bt709_luma(rgb);
    let hue_dist = circular_hue_distance_deg(hsl[0], q.hue_center_deg);
    let hue_soft = q.hue_softness_deg.max(1e-4);
    let hue_mask = 1.0 - smoothstep(q.hue_width_deg, q.hue_width_deg + hue_soft, hue_dist);
    let sat_mask = band_mask(hsl[1], q.sat_min, q.sat_max, q.sat_softness);
    let luma_mask = band_mask(luma, q.luma_min, q.luma_max, q.luma_softness);

    (hue_mask * sat_mask * luma_mask).clamp(0.0, 1.0)
}

#[inline]
fn eval_power_window(uv: [f32; 2], w: &PowerWindowUniforms) -> f32 {
    if w.shape == PowerWindowShape::None {
        return 1.0;
    }

    let dx = uv[0] - w.center_uv[0];
    let dy = uv[1] - w.center_uv[1];
    let c = (-w.rotation_rad).cos();
    let s = (-w.rotation_rad).sin();
    let nx = (dx * c - dy * s) / w.radii_uv[0];
    let ny = (dx * s + dy * c) / w.radii_uv[1];

    let sdf = match w.shape {
        PowerWindowShape::None => -1.0,
        PowerWindowShape::Ellipse => (nx * nx + ny * ny).sqrt() - 1.0,
        PowerWindowShape::LinearGradient => nx,
        PowerWindowShape::RoundedRect => {
            let r = w.corner_radius.clamp(0.0, 1.0);
            let qx = nx.abs() - (1.0 - r);
            let qy = ny.abs() - (1.0 - r);
            let outside_x = qx.max(0.0);
            let outside_y = qy.max(0.0);
            (outside_x * outside_x + outside_y * outside_y).sqrt() + qx.max(qy).min(0.0) - r
        }
    };

    let half_f = w.feather.max(1e-4) * 0.5;
    (1.0 - smoothstep(-half_f, half_f, sdf)).clamp(0.0, 1.0)
}

#[inline]
fn apply_secondary_grade(rgb: [f32; 3], grade: &HslPowerWindowGrade) -> [f32; 3] {
    let mut graded = [
        (rgb[0] * grade.gain_rgb[0] - 0.5) * grade.contrast + 0.5,
        (rgb[1] * grade.gain_rgb[1] - 0.5) * grade.contrast + 0.5,
        (rgb[2] * grade.gain_rgb[2] - 0.5) * grade.contrast + 0.5,
    ];
    let y = bt709_luma(graded);
    for c in &mut graded {
        *c = (y + (*c - y) * grade.saturation).clamp(0.0, 1.0);
    }
    graded
}

/// Deterministic CPU parity oracle matching [`HSL_POWER_WINDOW_WGSL`].
pub fn apply_hsl_power_window_rgba8(
    src_rgba: &[u8],
    width: u32,
    height: u32,
    grade: &HslPowerWindowGrade,
) -> ShaderResult<HslWindowReport> {
    grade.validate()?;
    validate_hsl_power_window_wgsl()?;

    if width == 0 || height == 0 || width > MAX_HSL_WINDOW_DIM || height > MAX_HSL_WINDOW_DIM {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "frame dimensions {width}x{height} must be within 1..={MAX_HSL_WINDOW_DIM}"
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
    if src_rgba.len() != expected_bytes {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "expected {expected_bytes} RGBA8 bytes for {width}x{height}, got {}",
                src_rgba.len()
            ),
        });
    }

    let mut out = vec![0_u8; expected_bytes];
    let mut matte_sum = 0.0_f64;
    let mut qualified_count = 0_u64;
    let inv_w = 1.0 / width as f32;
    let inv_h = 1.0 / height as f32;

    for y in 0..height {
        let v = (y as f32 + 0.5) * inv_h;
        for x in 0..width {
            let u = (x as f32 + 0.5) * inv_w;
            let idx = (y as usize * width as usize + x as usize) * 4;
            let src_rgb = [
                f32::from(src_rgba[idx]) / 255.0,
                f32::from(src_rgba[idx + 1]) / 255.0,
                f32::from(src_rgba[idx + 2]) / 255.0,
            ];

            let qual_mask = eval_qualifier(src_rgb, &grade.qualifier);
            let win_mask = eval_power_window([u, v], &grade.window);
            let mut matte = (qual_mask * win_mask).clamp(0.0, 1.0);
            if grade.invert_matte {
                matte = 1.0 - matte;
            }

            matte_sum += f64::from(matte);
            if matte > 0.5 {
                qualified_count += 1;
            }

            if grade.matte_view {
                let m = (matte * 255.0).round() as u8;
                out[idx] = m;
                out[idx + 1] = m;
                out[idx + 2] = m;
            } else {
                let graded = apply_secondary_grade(src_rgb, grade);
                let blend = (matte * grade.mix).clamp(0.0, 1.0);
                for c in 0..3 {
                    let mixed = (src_rgb[c] + (graded[c] - src_rgb[c]) * blend).clamp(0.0, 1.0);
                    out[idx + c] = (mixed * 255.0).round() as u8;
                }
            }
            out[idx + 3] = src_rgba[idx + 3];
        }
    }

    let denom = pixel_count as f64;
    Ok(HslWindowReport {
        width,
        height,
        qualified_pixel_ratio: (qualified_count as f64 / denom) as f32,
        mean_matte: (matte_sum / denom) as f32,
        wgsl_validated: true,
        output_rgba8: out,
    })
}
