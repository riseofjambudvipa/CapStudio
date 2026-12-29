// SPDX-License-Identifier: Apache-2.0

//! Bidirectional Adobe `.cube` v1.0 parser/serializer (1D & 3D LUTs), 6-tetrahedra
//! simplex 3D interpolation, and FFI `#83`-ready JSON report entrypoint.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

pub use crate::lut_cube_cie_colorimetry::{
    CIE_HIST_DIM, CieHistogramReport, GamutSpace, compute_cie_histogram, is_xyz_out_of_gamut,
    linear_rec709_to_xyz, srgb_to_linear_ch, xyz_to_cie_uv_prime, xyz_to_cie_xy,
    xyz_to_linear_gamut,
};

/// Embedded WGSL compute shader (`8x8` workgroup) for tetrahedral 3D/1D LUT & CIE gamut check.
pub const LUT_TETRAHEDRAL_CIE_WGSL: &str = include_str!("wgsl/lut_tetrahedral_cie.wgsl");

/// Minimum valid `LUT_1D_SIZE`.
pub const MIN_LUT_1D_SIZE: usize = 2;
/// Maximum valid `LUT_1D_SIZE`.
pub const MAX_LUT_1D_SIZE: usize = 4096;
/// Minimum valid `LUT_3D_SIZE` for this module.
pub const MIN_LUT_3D_SIZE_EXT: usize = 2;
/// Maximum valid `LUT_3D_SIZE` for this module.
pub const MAX_LUT_3D_SIZE_EXT: usize = 65;
/// Maximum accepted `.cube` payload size in bytes (32 MiB).
pub const MAX_LUT_CUBE_BYTES: usize = 32 * 1024 * 1024;

/// Discriminant for 1D vs 3D Adobe `.cube` v1.0 LUTs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CubeLutKind {
    /// One-dimensional shaper/curve LUT (`LUT_1D_SIZE`).
    Lut1D,
    /// Three-dimensional color volume LUT (`LUT_3D_SIZE`, red-fastest ordering).
    Lut3D,
}

/// Parsed Adobe `.cube` v1.0 LUT supporting both 1D and 3D tables.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CubeLutDocument {
    /// Optional `TITLE` metadata string.
    pub title: Option<String>,
    /// Whether this document is a 1D or 3D LUT.
    pub kind: CubeLutKind,
    /// Table dimension (`LUT_1D_SIZE` in `2..=4096` or `LUT_3D_SIZE` in `2..=256`).
    pub size: usize,
    /// Input domain lower bound `[r, g, b]`.
    pub domain_min: [f32; 3],
    /// Input domain upper bound `[r, g, b]`.
    pub domain_max: [f32; 3],
    /// Flattened RGB table entries (`size` for 1D, `size^3` red-fastest for 3D).
    pub data: Vec<[f32; 3]>,
}

fn cube_err(reason: impl Into<String>) -> ShaderError {
    ShaderError::InvalidCubeLut { reason: reason.into() }
}

fn parse_rgb_triplet(tokens: &[&str], label: &str, line_no: usize) -> ShaderResult<[f32; 3]> {
    if tokens.len() != 3 {
        return Err(cube_err(format!("line {line_no}: expected 3 floats for {label}, got {}", tokens.len())));
    }
    let mut out = [0.0_f32; 3];
    for (idx, tok) in tokens.iter().enumerate() {
        let v = tok.parse::<f32>().map_err(|_| cube_err(format!("line {line_no}: invalid float '{tok}' in {label}")))?;
        if !v.is_finite() {
            return Err(cube_err(format!("line {line_no}: non-finite value in {label}")));
        }
        out[idx] = v;
    }
    Ok(out)
}

impl CubeLutDocument {
    /// Parses an Adobe `.cube` v1.0 document (1D or 3D) with strict validation.
    pub fn parse_cube(text: &str) -> ShaderResult<Self> {
        if text.len() > MAX_LUT_CUBE_BYTES {
            return Err(cube_err(format!("LUT payload {} bytes exceeds {MAX_LUT_CUBE_BYTES} byte limit", text.len())));
        }
        let mut title: Option<String> = None;
        let mut kind_size: Option<(CubeLutKind, usize)> = None;
        let (mut domain_min, mut domain_max) = ([0.0_f32; 3], [1.0_f32; 3]);
        let mut data: Vec<[f32; 3]> = Vec::new();
        let mut seen_data = false;

        for (i, raw_line) in text.lines().enumerate() {
            let line_no = i + 1;
            let trimmed = raw_line.split('#').next().unwrap_or("").trim();
            if trimmed.is_empty() {
                continue;
            }
            let tokens: Vec<&str> = trimmed.split_whitespace().collect();
            match tokens[0] {
                "TITLE" => {
                    if seen_data {
                        return Err(cube_err(format!("line {line_no}: TITLE after LUT data is invalid")));
                    }
                    let rest = trimmed["TITLE".len()..].trim();
                    let unquoted = rest.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(rest);
                    title = Some(unquoted.to_string());
                }
                "LUT_1D_SIZE" | "LUT_3D_SIZE" => {
                    if kind_size.is_some() {
                        return Err(cube_err(format!("line {line_no}: duplicate or conflicting LUT size directive")));
                    }
                    if tokens.len() != 2 {
                        return Err(cube_err(format!("line {line_no}: {} requires 1 integer", tokens[0])));
                    }
                    let n = tokens[1].parse::<usize>().map_err(|_| cube_err(format!("line {line_no}: invalid size integer")))?;
                    let (kind, lo, hi) = if tokens[0] == "LUT_1D_SIZE" {
                        (CubeLutKind::Lut1D, MIN_LUT_1D_SIZE, MAX_LUT_1D_SIZE)
                    } else {
                        (CubeLutKind::Lut3D, MIN_LUT_3D_SIZE_EXT, MAX_LUT_3D_SIZE_EXT)
                    };
                    if !(lo..=hi).contains(&n) {
                        return Err(cube_err(format!("line {line_no}: {} {n} outside {lo}..={hi}", tokens[0])));
                    }
                    kind_size = Some((kind, n));
                }
                "DOMAIN_MIN" | "DOMAIN_MAX" => {
                    if seen_data {
                        return Err(cube_err(format!("line {line_no}: {} after LUT data is invalid", tokens[0])));
                    }
                    let parsed = parse_rgb_triplet(&tokens[1..], tokens[0], line_no)?;
                    if tokens[0] == "DOMAIN_MIN" { domain_min = parsed; } else { domain_max = parsed; }
                }
                _ => {
                    seen_data = true;
                    let max_entries = match kind_size {
                        Some((CubeLutKind::Lut1D, n)) => n,
                        Some((CubeLutKind::Lut3D, n)) => n.saturating_mul(n).saturating_mul(n),
                        None => MAX_LUT_3D_SIZE_EXT * MAX_LUT_3D_SIZE_EXT * MAX_LUT_3D_SIZE_EXT,
                    };
                    if data.len() >= max_entries {
                        return Err(cube_err(format!("line {line_no}: LUT entry count exceeds declared maximum {max_entries}")));
                    }
                    data.push(parse_rgb_triplet(&tokens, "RGB entry", line_no)?);
                }
            }
        }

        let (kind, size) = kind_size.ok_or_else(|| cube_err("missing LUT_1D_SIZE or LUT_3D_SIZE header"))?;
        for c in 0..3 {
            if domain_min[c] >= domain_max[c] {
                return Err(cube_err(format!("DOMAIN_MIN[{c}] must be < DOMAIN_MAX[{c}]")));
            }
        }
        let expected = match kind {
            CubeLutKind::Lut1D => size,
            CubeLutKind::Lut3D => size.checked_mul(size).and_then(|v| v.checked_mul(size)).ok_or_else(|| cube_err("LUT_3D_SIZE^3 overflow"))?,
        };
        if data.len() != expected {
            return Err(cube_err(format!("sample count mismatch: expected {expected}, found {}", data.len())));
        }
        Ok(Self { title, kind, size, domain_min, domain_max, data })
    }

    /// Serializes this LUT back into valid Adobe `.cube` v1.0 format.
    pub fn to_cube_string(&self) -> ShaderResult<String> {
        let mut out = String::new();
        if let Some(t) = &self.title {
            let safe_title: String = t.chars().filter(|&c| !c.is_control()).map(|c| if c == '"' { '\'' } else { c }).collect();
            out.push_str(&format!("TITLE \"{safe_title}\"\n"));
        }
        let expected = match self.kind {
            CubeLutKind::Lut1D => {
                if !(MIN_LUT_1D_SIZE..=MAX_LUT_1D_SIZE).contains(&self.size) {
                    return Err(cube_err("invalid LUT_1D_SIZE for serialization"));
                }
                out.push_str(&format!("LUT_1D_SIZE {}\n", self.size));
                self.size
            }
            CubeLutKind::Lut3D => {
                if !(MIN_LUT_3D_SIZE_EXT..=MAX_LUT_3D_SIZE_EXT).contains(&self.size) {
                    return Err(cube_err("invalid LUT_3D_SIZE for serialization"));
                }
                out.push_str(&format!("LUT_3D_SIZE {}\n", self.size));
                self.size.checked_mul(self.size).and_then(|v| v.checked_mul(self.size)).ok_or_else(|| cube_err("LUT_3D_SIZE^3 overflow"))?
            }
        };
        if self.data.len() != expected {
            return Err(cube_err("LUT data length does not match declared size"));
        }
        for c in 0..3 {
            if !self.domain_min[c].is_finite() || !self.domain_max[c].is_finite() || self.domain_min[c] >= self.domain_max[c] {
                return Err(cube_err("invalid DOMAIN_MIN / DOMAIN_MAX bounds"));
            }
        }
        out.push_str(&format!("DOMAIN_MIN {:.6} {:.6} {:.6}\n", self.domain_min[0], self.domain_min[1], self.domain_min[2]));
        out.push_str(&format!("DOMAIN_MAX {:.6} {:.6} {:.6}\n", self.domain_max[0], self.domain_max[1], self.domain_max[2]));
        for rgb in &self.data {
            if !rgb[0].is_finite() || !rgb[1].is_finite() || !rgb[2].is_finite() {
                return Err(cube_err("non-finite RGB entry in LUT data"));
            }
            out.push_str(&format!("{:.6} {:.6} {:.6}\n", rgb[0], rgb[1], rgb[2]));
        }
        Ok(out)
    }

    #[inline]
    fn normalize_rgb(&self, rgb: [f32; 3]) -> [f32; 3] {
        let mut norm = [0.0_f32; 3];
        for c in 0..3 {
            let span = (self.domain_max[c] - self.domain_min[c]).max(1e-6);
            norm[c] = ((rgb[c] - self.domain_min[c]) / span).clamp(0.0, 1.0);
        }
        norm
    }

    #[inline]
    fn load_3d(&self, r: usize, g: usize, b: usize) -> [f32; 3] {
        self.data[(b * self.size + g) * self.size + r]
    }

    /// Evaluates a 1D LUT using per-channel linear interpolation.
    pub fn sample_1d(&self, rgb: [f32; 3]) -> [f32; 3] {
        let norm = self.normalize_rgb(rgb);
        let max_idx = (self.size - 1) as f32;
        let mut out = [0.0_f32; 3];
        for c in 0..3 {
            let u = norm[c] * max_idx;
            let i0 = (u.floor() as usize).min(self.size - 1);
            let i1 = (i0 + 1).min(self.size - 1);
            let f = u - i0 as f32;
            out[c] = self.data[i0][c] * (1.0 - f) + self.data[i1][c] * f;
        }
        out
    }

    /// Evaluates a 3D LUT using exact 6-tetrahedra simplex subdivision interpolation.
    pub fn sample_tetrahedral_3d(&self, rgb: [f32; 3]) -> [f32; 3] {
        let norm = self.normalize_rgb(rgb);
        let max_i = self.size - 1;
        let max_f = max_i as f32;
        let (ur, ug, ub) = (norm[0] * max_f, norm[1] * max_f, norm[2] * max_f);
        let (r0, g0, b0) = ((ur.floor() as usize).min(max_i), (ug.floor() as usize).min(max_i), (ub.floor() as usize).min(max_i));
        let (r1, g1, b1) = ((r0 + 1).min(max_i), (g0 + 1).min(max_i), (b0 + 1).min(max_i));
        let (fr, fg, fb) = (ur - r0 as f32, ug - g0 as f32, ub - b0 as f32);
        let c000 = self.load_3d(r0, g0, b0);
        let c111 = self.load_3d(r1, g1, b1);
        let tetra = |a: [f32; 3], b: [f32; 3], c: [f32; 3], wa: f32, wb: f32, wc: f32| -> [f32; 3] {
            [
                c000[0] + wa * (a[0] - c000[0]) + wb * (b[0] - a[0]) + wc * (c[0] - b[0]),
                c000[1] + wa * (a[1] - c000[1]) + wb * (b[1] - a[1]) + wc * (c[1] - b[1]),
                c000[2] + wa * (a[2] - c000[2]) + wb * (b[2] - a[2]) + wc * (c[2] - b[2]),
            ]
        };
        if fr > fg {
            let c100 = self.load_3d(r1, g0, b0);
            if fg > fb {
                tetra(c100, self.load_3d(r1, g1, b0), c111, fr, fg, fb)
            } else if fr > fb {
                tetra(c100, self.load_3d(r1, g0, b1), c111, fr, fb, fg)
            } else {
                tetra(self.load_3d(r0, g0, b1), self.load_3d(r1, g0, b1), c111, fb, fr, fg)
            }
        } else {
            let c010 = self.load_3d(r0, g1, b0);
            if fr > fb {
                tetra(c010, self.load_3d(r1, g1, b0), c111, fg, fr, fb)
            } else if fg > fb {
                tetra(c010, self.load_3d(r0, g1, b1), c111, fg, fb, fr)
            } else {
                tetra(self.load_3d(r0, g0, b1), self.load_3d(r0, g1, b1), c111, fb, fg, fr)
            }
        }
    }

    /// Evaluates either 1D linear or 3D tetrahedral interpolation according to `kind`.
    pub fn sample(&self, rgb: [f32; 3]) -> [f32; 3] {
        match self.kind {
            CubeLutKind::Lut1D => self.sample_1d(rgb),
            CubeLutKind::Lut3D => self.sample_tetrahedral_3d(rgb),
        }
    }
}

/// Request payload ready for FFI `#83` (`capstudio_lut_cube_cie_json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LutCubeCieRequest {
    /// Adobe `.cube` v1.0 text (1D or 3D).
    pub cube_text: String,
    /// Input RGB samples to grade and analyze.
    pub samples: Vec<[f32; 3]>,
    /// Whether `samples` are sRGB-encoded (`true`) or linear (`false`).
    pub input_is_srgb: bool,
}

/// Response payload ready for FFI `#83` (`capstudio_lut_cube_cie_json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LutCubeCieReport {
    /// Optional parsed LUT title.
    pub title: Option<String>,
    /// Parsed LUT kind (`lut1_d` or `lut3_d`).
    pub kind: CubeLutKind,
    /// Parsed LUT dimension size.
    pub size: usize,
    /// Graded RGB samples after LUT application.
    pub graded_samples: Vec<[f32; 3]>,
    /// CIE `xy` / `u'v'` `64x64` histogram and gamut violations for graded samples.
    pub histogram: CieHistogramReport,
}

/// Executes `.cube` parse, CPU LUT evaluation, and CIE gamut histogram analysis.
pub fn run_lut_cube_cie(request: &LutCubeCieRequest) -> ShaderResult<LutCubeCieReport> {
    let lut = CubeLutDocument::parse_cube(&request.cube_text)?;
    let graded_samples: Vec<[f32; 3]> = request.samples.iter().map(|&rgb| lut.sample(rgb)).collect();
    let histogram = compute_cie_histogram(&graded_samples, request.input_is_srgb);
    Ok(LutCubeCieReport { title: lut.title, kind: lut.kind, size: lut.size, graded_samples, histogram })
}

/// Serializes [`LutCubeCieReport`] to a compact JSON string without external JSON crates.
#[must_use]
pub fn lut_cube_cie_report_to_json(report: &LutCubeCieReport) -> String {
    let title_json = match &report.title {
        Some(t) => {
            let mut esc = String::with_capacity(t.len() + 2);
            esc.push('"');
            for ch in t.chars() {
                match ch {
                    '\\' => esc.push_str("\\\\"),
                    '"' => esc.push_str("\\\""),
                    '\n' => esc.push_str("\\n"),
                    '\r' => esc.push_str("\\r"),
                    '\t' => esc.push_str("\\t"),
                    c if (c as u32) < 0x20 => esc.push_str(&format!("\\u{:04x}", c as u32)),
                    c => esc.push(c),
                }
            }
            esc.push('"');
            esc
        }
        None => "null".to_string(),
    };
    let kind_str = match report.kind { CubeLutKind::Lut1D => "lut1d", CubeLutKind::Lut3D => "lut3d" };
    let graded: Vec<String> = report.graded_samples.iter().map(|c| format!("[{:.6},{:.6},{:.6}]", c[0], c[1], c[2])).collect();
    format!(
        "{{\"title\":{title_json},\"kind\":\"{kind_str}\",\"size\":{},\"total_samples\":{},\"rec709_violations\":{},\"display_p3_violations\":{},\"rec2020_violations\":{},\"graded_samples\":[{}]}}",
        report.size, report.histogram.total_samples, report.histogram.rec709_violations,
        report.histogram.display_p3_violations, report.histogram.rec2020_violations, graded.join(",")
    )
}

/// Validates [`LUT_TETRAHEDRAL_CIE_WGSL`] with `naga` against WebGPU baseline rules.
pub fn validate_lut_tetrahedral_cie_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("lut_tetrahedral_cie", LUT_TETRAHEDRAL_CIE_WGSL)
}
