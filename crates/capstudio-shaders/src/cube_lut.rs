// SPDX-License-Identifier: Apache-2.0

//! Zero-dependency Adobe `.cube` 1.0 3D LUT parser, VRAM budget helpers,
//! CPU trilinear evaluator, and `naga`-validated WGSL 3D texture grading pass.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Minimum supported 3D LUT edge dimension (`2^3`).
pub const MIN_LUT_3D_SIZE: u32 = 2;

/// Maximum supported 3D LUT edge dimension (`65^3`) for mobile VRAM safety.
pub const MAX_LUT_3D_SIZE: u32 = 65;

/// Bytes per texel for an `Rgba16Float` 3D GPU texture (4 channels × 2 bytes).
pub const RGBA16F_BYTES_PER_TEXEL: usize = 8;

/// Mobile VRAM budget ceiling (`287 KiB` = `293,888` bytes) accommodating `33^3` `Rgba16Float` LUTs (`287,496` bytes).
pub const MOBILE_33_VRAM_BUDGET_BYTES: usize = 287 * 1024;

/// Embedded WGSL compute shader source for 3D LUT color grading (`texture_3d<f32>`).
pub const CUBE_LUT_3D_WGSL: &str = include_str!("wgsl/cube_lut_3d.wgsl");

/// Parses and validates the 3D LUT WGSL grading shader via `naga`.
pub fn validate_cube_lut_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("cube_lut_3d", CUBE_LUT_3D_WGSL)
}

/// Computes exact `Rgba16Float` 3D texture VRAM bytes (`size^3 * 8`).
#[must_use]
pub const fn vram_bytes_rgba16f(size: u32) -> usize {
    let n = size as usize;
    n.saturating_mul(n)
        .saturating_mul(n)
        .saturating_mul(RGBA16F_BYTES_PER_TEXEL)
}

/// GPU uniform layout for `cube_lut_3d.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CubeLutUniforms {
    /// Minimum input RGB domain `[r, g, b]`.
    pub domain_min: [f32; 3],
    /// 3D LUT grid edge size `N` (`2.0..=65.0`).
    pub lut_size: f32,
    /// Maximum input RGB domain `[r, g, b]`.
    pub domain_max: [f32; 3],
    /// Blend intensity between original (`0.0`) and graded (`1.0`).
    pub lut_intensity: f32,
}

impl CubeLutUniforms {
    /// Validates domain ordering, LUT size bounds, and `lut_intensity` in `[0.0, 1.0]`.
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
        if !self.lut_size.is_finite()
            || self.lut_size < (MIN_LUT_3D_SIZE as f32)
            || self.lut_size > (MAX_LUT_3D_SIZE as f32)
        {
            return Err(ShaderError::InvalidUniform {
                field: "lut_size",
                reason: format!(
                    "lut_size {} must be finite and within [{MIN_LUT_3D_SIZE}, {MAX_LUT_3D_SIZE}]",
                    self.lut_size
                ),
            });
        }
        if !self.lut_intensity.is_finite() || !(0.0..=1.0).contains(&self.lut_intensity) {
            return Err(ShaderError::InvalidUniform {
                field: "lut_intensity",
                reason: format!(
                    "lut_intensity {} must be finite and within [0.0, 1.0]",
                    self.lut_intensity
                ),
            });
        }
        Ok(())
    }
}

/// Parsed Adobe `.cube` 1.0 3D Look-Up Table stored in canonical R-fastest order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CubeLut3D {
    title: Option<String>,
    size: u32,
    domain_min: [f32; 3],
    domain_max: [f32; 3],
    table: Vec<[f32; 3]>,
}

impl CubeLut3D {
    /// Parses an Adobe `.cube` 1.0 text payload with strict validation.
    ///
    /// Enforces `LUT_3D_SIZE` in `2..=65`, finite domain and table floats,
    /// `domain_min < domain_max`, and exact `size^3` RGB entry count.
    pub fn parse_cube_str(input: &str) -> ShaderResult<Self> {
        let mut title: Option<String> = None;
        let mut size: Option<u32> = None;
        let mut domain_min = [0.0_f32, 0.0, 0.0];
        let mut domain_max = [1.0_f32, 1.0, 1.0];
        let mut table: Vec<[f32; 3]> = Vec::new();
        let mut started_data = false;
        for (idx, raw_line) in input.lines().enumerate() {
            let line_no = idx + 1;
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.split_whitespace();
            let first = parts.next().unwrap_or_default();
            if first.eq_ignore_ascii_case("TITLE") {
                if started_data {
                    return Err(lut_err(line_no, "header keyword TITLE appeared after LUT data"));
                }
                let rest = line[first.len()..].trim();
                let cleaned = rest
                    .strip_prefix('"')
                    .and_then(|s| s.strip_suffix('"'))
                    .unwrap_or(rest);
                title = Some(cleaned.to_string());
                continue;
            }
            if first.eq_ignore_ascii_case("LUT_1D_SIZE") {
                return Err(lut_err(line_no, "1D LUTs (LUT_1D_SIZE) are not supported; expected LUT_3D_SIZE"));
            }
            if first.eq_ignore_ascii_case("LUT_3D_SIZE") {
                if started_data {
                    return Err(lut_err(line_no, "LUT_3D_SIZE appeared after LUT data"));
                }
                if size.is_some() {
                    return Err(lut_err(line_no, "duplicate LUT_3D_SIZE directive"));
                }
                let val_str = parts
                    .next()
                    .ok_or_else(|| lut_err(line_no, "missing integer after LUT_3D_SIZE"))?;
                if parts.next().is_some() {
                    return Err(lut_err(line_no, "unexpected trailing tokens on LUT_3D_SIZE line"));
                }
                let parsed: u32 = val_str
                    .parse()
                    .map_err(|_| lut_err(line_no, format!("invalid LUT_3D_SIZE `{val_str}`")))?;
                if !(MIN_LUT_3D_SIZE..=MAX_LUT_3D_SIZE).contains(&parsed) {
                    return Err(lut_err(
                        line_no,
                        format!(
                            "LUT_3D_SIZE {parsed} out of mobile-safe range [{MIN_LUT_3D_SIZE}, {MAX_LUT_3D_SIZE}]"
                        ),
                    ));
                }
                size = Some(parsed);
                table.reserve((parsed as usize).pow(3));
                continue;
            }
            if first.eq_ignore_ascii_case("DOMAIN_MIN") {
                if started_data {
                    return Err(lut_err(line_no, "DOMAIN_MIN appeared after LUT data"));
                }
                domain_min = parse_rgb_triplet(parts, line_no, "DOMAIN_MIN")?;
                continue;
            }
            if first.eq_ignore_ascii_case("DOMAIN_MAX") {
                if started_data {
                    return Err(lut_err(line_no, "DOMAIN_MAX appeared after LUT data"));
                }
                domain_max = parse_rgb_triplet(parts, line_no, "DOMAIN_MAX")?;
                continue;
            }
            // Otherwise, must be an RGB data triplet (bounded before allocation).
            let max_entries = size.map_or((MAX_LUT_3D_SIZE as usize).pow(3), |s| (s as usize).pow(3));
            if table.len() >= max_entries {
                return Err(lut_err(line_no, "LUT entry count exceeds maximum allowed size"));
            }
            let rgb = parse_rgb_triplet(std::iter::once(first).chain(parts), line_no, "RGB entry")?;
            started_data = true;
            table.push(rgb);
        }
        let size = size.ok_or_else(|| ShaderError::InvalidCubeLut {
            reason: "missing required LUT_3D_SIZE header".to_string(),
        })?;
        for c in 0..3 {
            if domain_min[c] >= domain_max[c] {
                return Err(ShaderError::InvalidCubeLut {
                    reason: format!(
                        "DOMAIN_MIN[{c}] ({}) must be strictly less than DOMAIN_MAX[{c}] ({})",
                        domain_min[c], domain_max[c]
                    ),
                });
            }
        }

        let expected = (size as usize).pow(3);
        if table.len() != expected {
            return Err(ShaderError::InvalidCubeLut {
                reason: format!(
                    "entry count mismatch for LUT_3D_SIZE {size}: expected {expected}, found {}",
                    table.len()
                ),
            });
        }

        Ok(Self {
            title,
            size,
            domain_min,
            domain_max,
            table,
        })
    }

    /// Constructs an exact identity 3D LUT of the requested edge `size` (`2..=65`).
    pub fn identity(size: u32) -> ShaderResult<Self> {
        if !(MIN_LUT_3D_SIZE..=MAX_LUT_3D_SIZE).contains(&size) {
            return Err(ShaderError::InvalidCubeLut {
                reason: format!(
                    "identity LUT size {size} out of range [{MIN_LUT_3D_SIZE}, {MAX_LUT_3D_SIZE}]"
                ),
            });
        }
        let n = size as usize;
        let denom = (size - 1) as f32;
        let mut table = Vec::with_capacity(n * n * n);
        for b in 0..n {
            for g in 0..n {
                for r in 0..n {
                    table.push([(r as f32) / denom, (g as f32) / denom, (b as f32) / denom]);
                }
            }
        }
        Ok(Self {
            title: Some(format!("Identity {size}")),
            size,
            domain_min: [0.0, 0.0, 0.0],
            domain_max: [1.0, 1.0, 1.0],
            table,
        })
    }

    /// Optional `TITLE` metadata from the `.cube` header.
    #[must_use]
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    /// 3D LUT grid edge dimension `N` (`2..=65`).
    #[must_use]
    pub const fn size(&self) -> u32 {
        self.size
    }

    /// Minimum input RGB domain `[r, g, b]`.
    #[must_use]
    pub const fn domain_min(&self) -> [f32; 3] {
        self.domain_min
    }

    /// Maximum input RGB domain `[r, g, b]`.
    #[must_use]
    pub const fn domain_max(&self) -> [f32; 3] {
        self.domain_max
    }

    /// Raw RGB entries in Adobe `.cube` 1.0 R-fastest order (`len == size^3`).
    #[must_use]
    pub fn table(&self) -> &[[f32; 3]] {
        &self.table
    }

    /// Exact `Rgba16Float` 3D texture VRAM bytes (`size^3 * 8`).
    #[must_use]
    pub const fn vram_bytes_rgba16f(&self) -> usize {
        vram_bytes_rgba16f(self.size)
    }

    /// Returns `true` if this LUT fits within the mobile `<= 287 KiB` VRAM budget (`33^3` `Rgba16Float`).
    #[must_use]
    pub const fn fits_mobile_vram_budget(&self) -> bool {
        self.vram_bytes_rgba16f() <= MOBILE_33_VRAM_BUDGET_BYTES
    }

    /// Enforces the mobile `<= 287 KiB` `Rgba16Float` VRAM budget, returning the exact byte count on success.
    pub fn check_mobile_vram_budget(&self) -> ShaderResult<usize> {
        let bytes = self.vram_bytes_rgba16f();
        if bytes > MOBILE_33_VRAM_BUDGET_BYTES {
            return Err(ShaderError::InvalidCubeLut {
                reason: format!(
                    "LUT {}^3 requires {bytes} bytes of Rgba16Float VRAM, exceeding mobile budget {MOBILE_33_VRAM_BUDGET_BYTES} bytes (287 KiB)",
                    self.size
                ),
            });
        }
        Ok(bytes)
    }

    /// Builds validated [`CubeLutUniforms`] for uploading to `cube_lut_3d.wgsl`.
    pub fn uniforms(&self, lut_intensity: f32) -> ShaderResult<CubeLutUniforms> {
        let u = CubeLutUniforms {
            domain_min: self.domain_min,
            lut_size: self.size as f32,
            domain_max: self.domain_max,
            lut_intensity,
        };
        u.validate()?;
        Ok(u)
    }

    /// Samples this 3D LUT using exact CPU trilinear interpolation.
    #[must_use]
    pub fn sample_trilinear(&self, rgb: [f32; 3]) -> [f32; 3] {
        let n = self.size as usize;
        let max_idx = (self.size - 1) as f32;

        let mut u = [0.0_f32; 3];
        for c in 0..3 {
            let span = (self.domain_max[c] - self.domain_min[c]).max(1e-6);
            let norm = ((rgb[c] - self.domain_min[c]) / span).clamp(0.0, 1.0);
            u[c] = norm * max_idx;
        }

        let r0 = (u[0].floor() as usize).min(n - 1);
        let g0 = (u[1].floor() as usize).min(n - 1);
        let b0 = (u[2].floor() as usize).min(n - 1);
        let r1 = (r0 + 1).min(n - 1);
        let g1 = (g0 + 1).min(n - 1);
        let b1 = (b0 + 1).min(n - 1);

        let fr = u[0] - (r0 as f32);
        let fg = u[1] - (g0 as f32);
        let fb = u[2] - (b0 as f32);

        let c000 = self.at(r0, g0, b0);
        let c100 = self.at(r1, g0, b0);
        let c010 = self.at(r0, g1, b0);
        let c110 = self.at(r1, g1, b0);
        let c001 = self.at(r0, g0, b1);
        let c101 = self.at(r1, g0, b1);
        let c011 = self.at(r0, g1, b1);
        let c111 = self.at(r1, g1, b1);

        let mut out = [0.0_f32; 3];
        for ch in 0..3 {
            let c00 = lerp(c000[ch], c100[ch], fr);
            let c10 = lerp(c010[ch], c110[ch], fr);
            let c01 = lerp(c001[ch], c101[ch], fr);
            let c11 = lerp(c011[ch], c111[ch], fr);
            let c0 = lerp(c00, c10, fg);
            let c1 = lerp(c01, c11, fg);
            out[ch] = lerp(c0, c1, fb);
        }
        out
    }

    /// Applies this 3D LUT in-place to an RGBA8 pixel buffer with blend `intensity` in `[0.0, 1.0]`.
    pub fn apply_rgba8(&self, pixels: &mut [u8], intensity: f32) -> ShaderResult<()> {
        if !intensity.is_finite() || !(0.0..=1.0).contains(&intensity) {
            return Err(ShaderError::InvalidUniform {
                field: "lut_intensity",
                reason: format!("intensity {intensity} must be finite and within [0.0, 1.0]"),
            });
        }
        if !pixels.len().is_multiple_of(4) {
            return Err(ShaderError::InvalidBuffer {
                reason: format!(
                    "RGBA8 pixel slice length {} must be a multiple of 4",
                    pixels.len()
                ),
            });
        }
        if intensity == 0.0 {
            return Ok(());
        }

        for px in pixels.as_chunks_mut::<4>().0 {
            let orig = [
                f32::from(px[0]) / 255.0,
                f32::from(px[1]) / 255.0,
                f32::from(px[2]) / 255.0,
            ];
            let graded = self.sample_trilinear(orig);
            for c in 0..3 {
                let mixed = lerp(orig[c], graded[c].clamp(0.0, 1.0), intensity);
                px[c] = (mixed.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
        Ok(())
    }

    #[inline]
    fn at(&self, r: usize, g: usize, b: usize) -> [f32; 3] {
        let n = self.size as usize;
        self.table[(b * n + g) * n + r]
    }
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lut_err(line_no: usize, msg: impl Into<String>) -> ShaderError {
    ShaderError::InvalidCubeLut {
        reason: format!("line {line_no}: {}", msg.into()),
    }
}

fn parse_rgb_triplet<'a>(
    mut iter: impl Iterator<Item = &'a str>,
    line_no: usize,
    context: &str,
) -> ShaderResult<[f32; 3]> {
    let mut vals = [0.0_f32; 3];
    for (idx, slot) in vals.iter_mut().enumerate() {
        let tok = iter.next().ok_or_else(|| {
            lut_err(
                line_no,
                format!("expected 3 floats for {context}, found only {idx}"),
            )
        })?;
        let v: f32 = tok
            .parse()
            .map_err(|_| lut_err(line_no, format!("invalid float `{tok}` in {context}")))?;
        if !v.is_finite() {
            return Err(lut_err(
                line_no,
                format!("non-finite float `{tok}` in {context}"),
            ));
        }
        *slot = v;
    }
    if iter.next().is_some() {
        return Err(lut_err(
            line_no,
            format!("unexpected extra tokens on {context} line"),
        ));
    }
    Ok(vals)
}
