// SPDX-License-Identifier: Apache-2.0

//! Camera Log-to-Linear IDT (Linear, Sony S-Log3, ARRI LogC4, Panasonic V-Log),
//! 1D shaper LUT (`CubeLut1D`), 6-simplex tetrahedral 3D LUT sampling, and
//! `naga`-validated WGSL compute shader pipeline.

use serde::{Deserialize, Serialize};

use crate::cube_lut::{CubeLut3D, MAX_LUT_3D_SIZE, MIN_LUT_3D_SIZE};
use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Minimum allowed 1D shaper LUT entry count.
pub const MIN_LUT_1D_SIZE: usize = 2;
/// Maximum allowed 1D shaper LUT entry count.
pub const MAX_LUT_1D_SIZE: usize = 4_096;
/// Minimum supported exposure trim in stops (EV).
pub const MIN_IDT_EXPOSURE_EV: f32 = -12.0;
/// Maximum supported exposure trim in stops (EV).
pub const MAX_IDT_EXPOSURE_EV: f32 = 12.0;
/// Embedded WGSL compute shader source for camera IDT and tetrahedral 3D LUT lookup.
pub const CAMERA_IDT_TETRAHEDRAL_LUT_WGSL: &str =
    include_str!("wgsl/camera_idt_tetrahedral_lut.wgsl");

/// Supported primary-spec camera log transfer profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CameraLogProfile {
    /// Already scene-linear pass-through.
    #[default]
    Linear,
    /// Sony S-Log3 piecewise camera log curve.
    SonySLog3,
    /// ARRI LogC4 piecewise camera log curve (ARRI Specification Rev. 1).
    ArriLogC4,
    /// Panasonic V-Log piecewise camera log curve.
    PanasonicVLog,
}

impl CameraLogProfile {
    /// Returns the numeric discriminant used by `camera_idt_tetrahedral_lut.wgsl`.
    #[must_use]
    pub const fn shader_code(self) -> u32 {
        match self {
            Self::Linear => 0,
            Self::SonySLog3 => 1,
            Self::ArriLogC4 => 2,
            Self::PanasonicVLog => 3,
        }
    }
}

/// Configuration for the camera IDT + optional 1D shaper + tetrahedral 3D LUT pass.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CameraIdtLutConfig {
    /// Input camera log transfer profile.
    pub log_profile: CameraLogProfile,
    /// Linear exposure adjustment in stops (`-12.0..=12.0`).
    pub exposure_ev: f32,
    /// Blend factor between source (`0.0`) and graded (`1.0`).
    pub intensity: f32,
}

impl Default for CameraIdtLutConfig {
    fn default() -> Self {
        Self { log_profile: CameraLogProfile::Linear, exposure_ev: 0.0, intensity: 1.0 }
    }
}

impl CameraIdtLutConfig {
    /// Validates that exposure and blend intensity are finite and within safe bounds.
    pub fn validate(&self) -> ShaderResult<()> {
        check_range("exposure_ev", self.exposure_ev, MIN_IDT_EXPOSURE_EV, MAX_IDT_EXPOSURE_EV)?;
        check_range("intensity", self.intensity, 0.0, 1.0)
    }
}

/// GPU uniform layout matching `camera_idt_tetrahedral_lut.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CameraIdtLutUniforms {
    /// Minimum input RGB domain `[r, g, b]` for the 3D LUT.
    pub domain_min: [f32; 3],
    /// 3D LUT edge dimension (`2.0..=65.0`).
    pub lut_size: f32,
    /// Maximum input RGB domain `[r, g, b]` for the 3D LUT.
    pub domain_max: [f32; 3],
    /// Exposure adjustment in EV stops.
    pub exposure_ev: f32,
    /// Camera log profile discriminant (`0..=3`).
    pub log_profile: u32,
    /// Non-zero when a 3D LUT texture is bound.
    pub has_lut: u32,
    /// Blend intensity between original (`0.0`) and graded (`1.0`).
    pub intensity: f32,
    /// Padding for 16-byte WGSL uniform alignment.
    pub _pad: f32,
}

impl CameraIdtLutUniforms {
    /// Builds validated GPU uniforms from a config and optional 3D LUT.
    pub fn from_config(config: &CameraIdtLutConfig, lut: Option<&CubeLut3D>) -> ShaderResult<Self> {
        config.validate()?;
        let (domain_min, domain_max, lut_size, has_lut) = match lut {
            Some(t) => (t.domain_min(), t.domain_max(), t.size() as f32, 1),
            None => ([0.0; 3], [1.0; 3], MIN_LUT_3D_SIZE as f32, 0),
        };
        let u = Self {
            domain_min,
            lut_size,
            domain_max,
            exposure_ev: config.exposure_ev,
            log_profile: config.log_profile.shader_code(),
            has_lut,
            intensity: config.intensity,
            _pad: 0.0,
        };
        u.validate()?;
        Ok(u)
    }

    /// Validates domain ordering, LUT size bounds, exposure, intensity, and profile code.
    pub fn validate(&self) -> ShaderResult<()> {
        for c in 0..3 {
            if !self.domain_min[c].is_finite() || !self.domain_max[c].is_finite() {
                return Err(ShaderError::InvalidUniform {
                    field: "domain_min",
                    reason: "domain bounds must be finite".to_string(),
                });
            }
            if self.domain_min[c] >= self.domain_max[c] {
                return Err(ShaderError::InvalidUniform {
                    field: "domain_max",
                    reason: "domain_max must be strictly greater than domain_min".to_string(),
                });
            }
        }
        check_range("lut_size", self.lut_size, MIN_LUT_3D_SIZE as f32, MAX_LUT_3D_SIZE as f32)?;
        if self.log_profile > 3 {
            return Err(ShaderError::InvalidUniform {
                field: "log_profile",
                reason: format!("log_profile {} out of range 0..=3", self.log_profile),
            });
        }
        check_range("exposure_ev", self.exposure_ev, MIN_IDT_EXPOSURE_EV, MAX_IDT_EXPOSURE_EV)?;
        check_range("intensity", self.intensity, 0.0, 1.0)
    }
}

/// 1D shaper Look-Up Table with strict size (`2..=4096`) and domain validation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CubeLut1D {
    domain_min: [f32; 3],
    domain_max: [f32; 3],
    table: Vec<[f32; 3]>,
}

impl CubeLut1D {
    /// Constructs a validated 1D shaper LUT from explicit domain bounds and RGB entries.
    pub fn new(domain_min: [f32; 3], domain_max: [f32; 3], table: Vec<[f32; 3]>) -> ShaderResult<Self> {
        if !(MIN_LUT_1D_SIZE..=MAX_LUT_1D_SIZE).contains(&table.len()) {
            return Err(ShaderError::InvalidCubeLut {
                reason: format!("1D LUT size {} out of [{MIN_LUT_1D_SIZE}, {MAX_LUT_1D_SIZE}]", table.len()),
            });
        }
        for c in 0..3 {
            if !domain_min[c].is_finite() || !domain_max[c].is_finite() || domain_min[c] >= domain_max[c] {
                return Err(ShaderError::InvalidCubeLut {
                    reason: format!("invalid 1D LUT domain bounds on channel {c}"),
                });
            }
        }
        for (i, rgb) in table.iter().enumerate() {
            if !rgb[0].is_finite() || !rgb[1].is_finite() || !rgb[2].is_finite() {
                return Err(ShaderError::InvalidCubeLut {
                    reason: format!("1D LUT entry {i} contains non-finite float"),
                });
            }
        }
        Ok(Self { domain_min, domain_max, table })
    }

    /// Parses an Adobe `.cube` 1.0 1D LUT text payload (`LUT_1D_SIZE` in `2..=4096`).
    pub fn parse_cube_str(input: &str) -> ShaderResult<Self> {
        const MAX_1D_LUT_BYTES: usize = 4 * 1024 * 1024;
        if input.len() > MAX_1D_LUT_BYTES {
            return Err(ShaderError::InvalidCubeLut {
                reason: format!("1D LUT payload {} bytes exceeds {MAX_1D_LUT_BYTES} byte limit", input.len()),
            });
        }
        let (mut size, mut dmin, mut dmax) = (None, [0.0_f32; 3], [1.0_f32; 3]);
        let (mut table, mut started) = (Vec::new(), false);
        for (idx, raw) in input.lines().enumerate() {
            let line_no = idx + 1;
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.split_whitespace();
            let first = parts.next().unwrap_or_default();
            if first.eq_ignore_ascii_case("TITLE") {
                if started {
                    return Err(lut_err(line_no, "TITLE after 1D LUT data"));
                }
            } else if first.eq_ignore_ascii_case("LUT_3D_SIZE") {
                return Err(lut_err(line_no, "expected LUT_1D_SIZE, found LUT_3D_SIZE"));
            } else if first.eq_ignore_ascii_case("LUT_1D_SIZE") {
                if started || size.is_some() {
                    return Err(lut_err(line_no, "invalid or duplicate LUT_1D_SIZE"));
                }
                let val = parts.next().ok_or_else(|| lut_err(line_no, "missing LUT_1D_SIZE"))?;
                if parts.next().is_some() {
                    return Err(lut_err(line_no, "extra tokens on LUT_1D_SIZE line"));
                }
                let parsed: usize = val.parse().map_err(|_| lut_err(line_no, format!("bad size `{val}`")))?;
                if !(MIN_LUT_1D_SIZE..=MAX_LUT_1D_SIZE).contains(&parsed) {
                    return Err(lut_err(line_no, format!("LUT_1D_SIZE {parsed} out of range")));
                }
                size = Some(parsed);
                table.reserve(parsed);
            } else if first.eq_ignore_ascii_case("DOMAIN_MIN") {
                if started {
                    return Err(lut_err(line_no, "DOMAIN_MIN after data"));
                }
                dmin = parse_triplet(parts, line_no, "DOMAIN_MIN")?;
            } else if first.eq_ignore_ascii_case("DOMAIN_MAX") {
                if started {
                    return Err(lut_err(line_no, "DOMAIN_MAX after data"));
                }
                dmax = parse_triplet(parts, line_no, "DOMAIN_MAX")?;
            } else {
                let cap = size.unwrap_or(MAX_LUT_1D_SIZE);
                if table.len() >= cap {
                    return Err(lut_err(line_no, format!("1D LUT entry count exceeds {cap}")));
                }
                table.push(parse_triplet(std::iter::once(first).chain(parts), line_no, "1D entry")?);
                started = true;
            }
        }
        let expected = size.ok_or_else(|| ShaderError::InvalidCubeLut {
            reason: "missing required LUT_1D_SIZE header".to_string(),
        })?;
        if table.len() != expected {
            return Err(ShaderError::InvalidCubeLut {
                reason: format!("1D LUT count mismatch: expected {expected}, found {}", table.len()),
            });
        }
        Self::new(dmin, dmax, table)
    }

    /// Number of entries in the 1D shaper table.
    #[must_use]
    pub fn size(&self) -> usize {
        self.table.len()
    }

    /// Samples this 1D shaper LUT using per-channel linear interpolation.
    #[must_use]
    pub fn sample(&self, rgb: [f32; 3]) -> [f32; 3] {
        let last = self.table.len() - 1;
        let max_idx = last as f32;
        let mut out = [0.0_f32; 3];
        for c in 0..3 {
            let span = (self.domain_max[c] - self.domain_min[c]).max(1e-6);
            let pos = ((rgb[c] - self.domain_min[c]) / span).clamp(0.0, 1.0) * max_idx;
            let i0 = (pos.floor() as usize).min(last);
            let i1 = (i0 + 1).min(last);
            out[c] = lerp(self.table[i0][c], self.table[i1][c], pos - i0 as f32);
        }
        out
    }
}

/// Validates [`CAMERA_IDT_TETRAHEDRAL_LUT_WGSL`] via `naga`.
pub fn validate_camera_idt_lut_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("camera_idt_tetrahedral_lut", CAMERA_IDT_TETRAHEDRAL_LUT_WGSL)
}

/// Decodes a single normalized camera log RGB triplet into scene-linear light.
#[must_use]
pub fn decode_camera_log_to_linear(profile: CameraLogProfile, rgb: [f32; 3]) -> [f32; 3] {
    match profile {
        CameraLogProfile::Linear => rgb,
        CameraLogProfile::SonySLog3 => rgb.map(decode_slog3),
        CameraLogProfile::ArriLogC4 => rgb.map(decode_logc4),
        CameraLogProfile::PanasonicVLog => rgb.map(decode_vlog),
    }
}

/// Samples a [`CubeLut3D`] using exact 6-simplex tetrahedral interpolation.
#[must_use]
pub fn sample_tetrahedral_3d(lut: &CubeLut3D, rgb: [f32; 3]) -> [f32; 3] {
    let (n, max_idx) = (lut.size() as usize, (lut.size() - 1) as f32);
    let (dmin, dmax, table) = (lut.domain_min(), lut.domain_max(), lut.table());
    let mut u = [0.0_f32; 3];
    for c in 0..3 {
        let span = (dmax[c] - dmin[c]).max(1e-6);
        u[c] = ((rgb[c] - dmin[c]) / span).clamp(0.0, 1.0) * max_idx;
    }
    let (r0, g0, b0) = (
        (u[0].floor() as usize).min(n - 1),
        (u[1].floor() as usize).min(n - 1),
        (u[2].floor() as usize).min(n - 1),
    );
    let (r1, g1, b1) = ((r0 + 1).min(n - 1), (g0 + 1).min(n - 1), (b0 + 1).min(n - 1));
    let (fr, fg, fb) = (u[0] - r0 as f32, u[1] - g0 as f32, u[2] - b0 as f32);
    let at = |r: usize, g: usize, b: usize| table[(b * n + g) * n + r];
    let (c000, c111) = (at(r0, g0, b0), at(r1, g1, b1));

    let (d1, d2, d3, w1, w2, w3) = if fr > fg {
        let c100 = at(r1, g0, b0);
        if fg > fb {
            let c110 = at(r1, g1, b0);
            (sub3(c100, c000), sub3(c110, c100), sub3(c111, c110), fr, fg, fb)
        } else if fr > fb {
            let c101 = at(r1, g0, b1);
            (sub3(c100, c000), sub3(c101, c100), sub3(c111, c101), fr, fb, fg)
        } else {
            let (c001, c101) = (at(r0, g0, b1), at(r1, g0, b1));
            (sub3(c001, c000), sub3(c101, c001), sub3(c111, c101), fb, fr, fg)
        }
    } else {
        let c010 = at(r0, g1, b0);
        if fr > fb {
            let c110 = at(r1, g1, b0);
            (sub3(c010, c000), sub3(c110, c010), sub3(c111, c110), fg, fr, fb)
        } else if fg > fb {
            let c011 = at(r0, g1, b1);
            (sub3(c010, c000), sub3(c011, c010), sub3(c111, c011), fg, fb, fr)
        } else {
            let (c001, c011) = (at(r0, g0, b1), at(r0, g1, b1));
            (sub3(c001, c000), sub3(c011, c001), sub3(c111, c011), fb, fg, fr)
        }
    };
    [
        c000[0] + w1 * d1[0] + w2 * d2[0] + w3 * d3[0],
        c000[1] + w1 * d1[1] + w2 * d2[1] + w3 * d3[1],
        c000[2] + w1 * d1[2] + w2 * d2[2] + w3 * d3[2],
    ]
}

/// Applies camera log-to-linear IDT, exposure EV, optional 1D shaper, and optional
/// tetrahedral 3D LUT in-place on an `RGBA8` buffer.
pub fn apply_camera_idt_lut_rgba8(
    pixels: &mut [u8],
    profile: CameraLogProfile,
    shaper: Option<&CubeLut1D>,
    lut: Option<&CubeLut3D>,
    exposure_ev: f32,
    intensity: f32,
) -> ShaderResult<()> {
    CameraIdtLutConfig { log_profile: profile, exposure_ev, intensity }.validate()?;
    if !pixels.len().is_multiple_of(4) {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("RGBA8 length {} must be a multiple of 4", pixels.len()),
        });
    }
    if intensity == 0.0 {
        return Ok(());
    }
    let gain = 2.0_f32.powf(exposure_ev);
    for px in pixels.as_chunks_mut::<4>().0 {
        let orig = [f32::from(px[0]) / 255.0, f32::from(px[1]) / 255.0, f32::from(px[2]) / 255.0];
        let mut rgb = decode_camera_log_to_linear(profile, orig).map(|v| v * gain);
        if let Some(s) = shaper {
            rgb = s.sample(rgb);
        }
        if let Some(l) = lut {
            rgb = sample_tetrahedral_3d(l, rgb);
        }
        for c in 0..3 {
            px[c] = (lerp(orig[c], rgb[c].clamp(0.0, 1.0), intensity).clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
    Ok(())
}

#[inline]
fn decode_slog3(x: f32) -> f32 {
    const BP: f32 = 171.210_3 / 1023.0;
    if x >= BP {
        10.0_f32.powf((x * 1023.0 - 420.0) / 261.5) * 0.19 - 0.01
    } else {
        (x * 1023.0 - 95.0) * 0.01125 / (171.210_3 - 95.0)
    }
}

#[inline]
fn decode_logc4(x: f32) -> f32 {
    const A: f32 = (262_144.0 - 16.0) / 117.45;
    const B: f32 = (1023.0 - 95.0) / 1023.0;
    const C: f32 = 95.0 / 1023.0;
    if x >= 0.0 {
        (2.0_f32.powf(14.0 * ((x - C) / B) + 6.0) - 64.0) / A
    } else {
        let s = (7.0 * std::f32::consts::LN_2 * 2.0_f32.powf(7.0 - 14.0 * C / B)) / (A * B);
        let t = (2.0_f32.powf(14.0 * (-C / B) + 6.0) - 64.0) / A;
        x * s + t
    }
}

#[inline]
fn decode_vlog(x: f32) -> f32 {
    if x >= 0.181 { 10.0_f32.powf((x - 0.598_206) / 0.241_514) - 0.008_73 } else { (x - 0.125) / 5.6 }
}

#[inline]
fn sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn check_range(field: &'static str, v: f32, min: f32, max: f32) -> ShaderResult<()> {
    if !v.is_finite() || !(min..=max).contains(&v) {
        return Err(ShaderError::InvalidUniform {
            field,
            reason: format!("{field} {v} must be finite and within [{min}, {max}]"),
        });
    }
    Ok(())
}

fn lut_err(line_no: usize, msg: impl Into<String>) -> ShaderError {
    ShaderError::InvalidCubeLut { reason: format!("line {line_no}: {}", msg.into()) }
}

fn parse_triplet<'a>(mut it: impl Iterator<Item = &'a str>, line_no: usize, ctx: &str) -> ShaderResult<[f32; 3]> {
    let mut vals = [0.0_f32; 3];
    for (i, slot) in vals.iter_mut().enumerate() {
        let tok = it.next().ok_or_else(|| lut_err(line_no, format!("expected 3 floats for {ctx}, got {i}")))?;
        let v: f32 = tok.parse().map_err(|_| lut_err(line_no, format!("invalid float `{tok}` in {ctx}")))?;
        if !v.is_finite() {
            return Err(lut_err(line_no, format!("non-finite `{tok}` in {ctx}")));
        }
        *slot = v;
    }
    if it.next().is_some() {
        return Err(lut_err(line_no, format!("extra tokens on {ctx} line")));
    }
    Ok(vals)
}
