// SPDX-License-Identifier: Apache-2.0

//! 6-simplex tetrahedral 3D Film-Print Emulation (FPE) LUT engine with optional
//! 1D shaper, Oklab highlight shoulder roll-off, and fail-closed `.cube` / `.clf`
//! parsers (`M40.1`).

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Embedded WebGPU WGSL source for the 6-simplex tetrahedral 3D LUT shader.
pub const TETRAHEDRAL_LUT_WGSL: &str = include_str!("wgsl/tetrahedral_lut.wgsl");

/// Hard byte cap for `.cube` and `.clf` LUT files (`32 MiB` DoS guard).
pub const MAX_LUT_FILE_BYTES: usize = 32 * 1024 * 1024;
/// Maximum `.cube` line length per Adobe Cube LUT Spec v1.0.
pub const MAX_CUBE_LINE_BYTES: usize = 250;
/// Maximum 3D LUT grid edge (`65^3` prevents `256^3` `268 MiB` OOM DoS).
pub const MAX_LUT_3D_SIZE: usize = 65;
/// Maximum 1D shaper LUT length.
pub const MAX_SHAPER_1D_SIZE: usize = 65_536;
/// Maximum `.clf` XML nesting depth.
pub const MAX_CLF_XML_DEPTH: usize = 16;
/// Maximum `.clf` `ProcessNode` count.
pub const MAX_CLF_PROCESS_NODES: usize = 64;

/// Parsed 3D tetrahedral LUT with optional 1D shaper table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TetrahedralLut3D {
    /// Optional human-readable title from `.cube` or `.clf`.
    pub title: String,
    /// Grid edge dimension `N` in `2..=65` (total entries `N^3`, R-fastest order).
    pub size: usize,
    /// Input domain lower bound `[r, g, b]`.
    pub domain_min: [f32; 3],
    /// Input domain upper bound `[r, g, b]`.
    pub domain_max: [f32; 3],
    /// Flat R-fastest RGB lattice values (`size^3` entries).
    pub table: Vec<[f32; 3]>,
    /// Optional 1D pre-shaper LUT (`0` or `2..=65536` entries).
    pub shaper_1d: Vec<[f32; 3]>,
}

/// Runtime evaluation options for [`apply_tetrahedral_lut_rgba8`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TetrahedralLutConfig {
    /// Blend mix amount in `[0.0, 1.0]` (`0.0` triggers `0-LSB` bypass).
    pub mix_amount: f32,
    /// Enable Oklab gamut-safe highlight shoulder roll-off.
    pub enable_oklab_rolloff: bool,
    /// Oklab shoulder knee `L_0` in `[0.5, 0.99]`.
    pub shoulder_knee: f32,
    /// Explicit `0-LSB` bit-exact bypass flag.
    pub bypass: bool,
}

impl Default for TetrahedralLutConfig {
    fn default() -> Self {
        Self {
            mix_amount: 1.0,
            enable_oklab_rolloff: true,
            shoulder_knee: 0.85,
            bypass: false,
        }
    }
}

/// Validates the embedded `tetrahedral_lut.wgsl` shader with `naga`.
pub fn validate_tetrahedral_lut_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("tetrahedral_lut", TETRAHEDRAL_LUT_WGSL)
}

impl TetrahedralLut3D {
    /// Builds an identity 3D LUT of size `N` in `2..=65`.
    pub fn identity(size: usize) -> ShaderResult<Self> {
        if !(2..=MAX_LUT_3D_SIZE).contains(&size) {
            return Err(ShaderError::InvalidCubeLut {
                reason: format!("LUT_3D_SIZE {size} outside 2..={MAX_LUT_3D_SIZE}"),
            });
        }
        let denom = (size - 1) as f32;
        let mut table = Vec::with_capacity(size * size * size);
        for b in 0..size {
            for g in 0..size {
                for r in 0..size {
                    table.push([r as f32 / denom, g as f32 / denom, b as f32 / denom]);
                }
            }
        }
        Ok(Self {
            title: "Identity".to_owned(),
            size,
            domain_min: [0.0, 0.0, 0.0],
            domain_max: [1.0, 1.0, 1.0],
            table,
            shaper_1d: Vec::new(),
        })
    }

    /// Computes exact GPU VRAM footprint in bytes (`rgba32float` 3D LUT + 1D shaper).
    #[must_use]
    pub fn vram_bytes(&self) -> u64 {
        let lut_bytes = (self.table.len() as u64).saturating_mul(16);
        let shaper_bytes = (self.shaper_1d.len() as u64).saturating_mul(16);
        lut_bytes.saturating_add(shaper_bytes)
    }

    /// Strictly parses an Adobe `.cube` 1.0 3D LUT file (fail-closed DoS/NaN guards).
    pub fn parse_cube_strict(input: &str) -> ShaderResult<Self> {
        if input.len() > MAX_LUT_FILE_BYTES {
            return Err(ShaderError::InvalidCubeLut {
                reason: format!("file size {} exceeds {MAX_LUT_FILE_BYTES} bytes", input.len()),
            });
        }
        let mut title = String::new();
        let mut size: Option<usize> = None;
        let mut domain_min = [0.0_f32; 3];
        let mut domain_max = [1.0_f32; 3];
        let mut table: Vec<[f32; 3]> = Vec::new();

        for (line_no, raw_line) in input.lines().enumerate() {
            if raw_line.len() > MAX_CUBE_LINE_BYTES {
                return Err(ShaderError::InvalidCubeLut {
                    reason: format!("line {} exceeds {MAX_CUBE_LINE_BYTES} bytes", line_no + 1),
                });
            }
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(rest) = line.strip_prefix("TITLE") {
                title = rest.trim().trim_matches('"').to_owned();
                continue;
            }
            if let Some(rest) = line.strip_prefix("LUT_3D_SIZE") {
                let n: usize = rest.trim().parse().map_err(|_| ShaderError::InvalidCubeLut {
                    reason: format!("invalid LUT_3D_SIZE on line {}", line_no + 1),
                })?;
                if !(2..=MAX_LUT_3D_SIZE).contains(&n) {
                    return Err(ShaderError::InvalidCubeLut {
                        reason: format!("LUT_3D_SIZE {n} outside 2..={MAX_LUT_3D_SIZE}"),
                    });
                }
                size = Some(n);
                table.reserve(n * n * n);
                continue;
            }
            if let Some(rest) = line.strip_prefix("DOMAIN_MIN") {
                domain_min = parse_rgb_triplet(rest, line_no + 1)?;
                continue;
            }
            if let Some(rest) = line.strip_prefix("DOMAIN_MAX") {
                domain_max = parse_rgb_triplet(rest, line_no + 1)?;
                continue;
            }
            table.push(parse_rgb_triplet(line, line_no + 1)?);
        }

        let n = size.ok_or_else(|| ShaderError::InvalidCubeLut {
            reason: "missing LUT_3D_SIZE header".to_owned(),
        })?;
        for ch in 0..3 {
            if domain_min[ch] >= domain_max[ch] {
                return Err(ShaderError::InvalidCubeLut {
                    reason: format!("DOMAIN_MIN[{ch}] >= DOMAIN_MAX[{ch}]"),
                });
            }
        }
        let expected = n * n * n;
        if table.len() != expected {
            return Err(ShaderError::InvalidCubeLut {
                reason: format!("expected {expected} RGB entries for {n}^3 LUT, got {}", table.len()),
            });
        }
        Ok(Self {
            title,
            size: n,
            domain_min,
            domain_max,
            table,
            shaper_1d: Vec::new(),
        })
    }

    /// Fail-closed parser for Academy CLF (S-2014-006) XML containing a `<LUT3D>` node.
    pub fn parse_clf_xml_strict(xml: &str) -> ShaderResult<Self> {
        if xml.len() > MAX_LUT_FILE_BYTES {
            return Err(ShaderError::InvalidCubeLut {
                reason: "CLF XML exceeds 32 MiB cap".to_owned(),
            });
        }
        let upper = xml.to_ascii_uppercase();
        if upper.contains("<!DOCTYPE") || upper.contains("<!ENTITY") {
            return Err(ShaderError::InvalidCubeLut {
                reason: "CLF XML forbids DTD/ENTITY declarations (XXE guard)".to_owned(),
            });
        }
        // Verify XML nesting depth and ProcessNode count.
        let mut depth: usize = 0;
        let mut node_count: usize = 0;
        for chunk in xml.split('<').skip(1) {
            let tag = chunk.split('>').next().unwrap_or("").trim();
            if tag.starts_with('/') {
                depth = depth.saturating_sub(1);
            } else if !tag.starts_with('?') && !tag.starts_with('!') && !tag.ends_with('/') {
                depth += 1;
                if depth > MAX_CLF_XML_DEPTH {
                    return Err(ShaderError::InvalidCubeLut {
                        reason: format!("CLF XML depth exceeds {MAX_CLF_XML_DEPTH}"),
                    });
                }
                if tag.starts_with("LUT3D") || tag.starts_with("LUT1D") || tag.starts_with("Matrix") {
                    node_count += 1;
                    if node_count > MAX_CLF_PROCESS_NODES {
                        return Err(ShaderError::InvalidCubeLut {
                            reason: format!("CLF ProcessNode count exceeds {MAX_CLF_PROCESS_NODES}"),
                        });
                    }
                }
            }
        }
        let dim_attr = xml
            .split("dim=\"")
            .nth(1)
            .and_then(|s| s.split('"').next())
            .ok_or_else(|| ShaderError::InvalidCubeLut {
                reason: "missing CLF <Array dim=\"N N N 3\"> attribute".to_owned(),
            })?;
        let dims: Vec<usize> = dim_attr
            .split_whitespace()
            .map(|t| t.parse::<usize>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| ShaderError::InvalidCubeLut {
                reason: "non-numeric CLF dim attribute".to_owned(),
            })?;
        if dims.len() != 4 || dims[0] != dims[1] || dims[1] != dims[2] || dims[3] != 3 {
            return Err(ShaderError::InvalidCubeLut {
                reason: "CLF <Array> must be cubic N N N 3".to_owned(),
            });
        }
        let n = dims[0];
        if !(2..=MAX_LUT_3D_SIZE).contains(&n) {
            return Err(ShaderError::InvalidCubeLut {
                reason: format!("CLF LUT3D size {n} outside 2..={MAX_LUT_3D_SIZE}"),
            });
        }
        let body = xml
            .split("<Array")
            .nth(1)
            .and_then(|s| s.split_once('>'))
            .map(|(_, after)| after)
            .and_then(|s| s.split("</Array>").next())
            .ok_or_else(|| ShaderError::InvalidCubeLut {
                reason: "missing CLF <Array>...</Array> payload".to_owned(),
            })?;
        let nums: Vec<f32> = body
            .split_whitespace()
            .map(|t| t.parse::<f32>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| ShaderError::InvalidCubeLut {
                reason: "invalid float in CLF <Array>".to_owned(),
            })?;
        let expected_floats = n * n * n * 3;
        if nums.len() != expected_floats || nums.iter().any(|v| !v.is_finite()) {
            return Err(ShaderError::InvalidCubeLut {
                reason: format!("CLF <Array> count/finiteness mismatch (expected {expected_floats})"),
            });
        }
        let table = nums.as_chunks::<3>().0.to_vec();
        Ok(Self {
            title: "CLF-LUT3D".to_owned(),
            size: n,
            domain_min: [0.0, 0.0, 0.0],
            domain_max: [1.0, 1.0, 1.0],
            table,
            shaper_1d: Vec::new(),
        })
    }

    #[inline]
    fn fetch(&self, r: usize, g: usize, b: usize) -> [f32; 3] {
        self.table[r + self.size * g + self.size * self.size * b]
    }

    /// Evaluates a single linear RGB triplet through the 1D shaper + 6-simplex tetrahedral LUT.
    #[must_use]
    pub fn evaluate_rgb(&self, rgb: [f32; 3]) -> [f32; 3] {
        let shaped = if self.shaper_1d.len() >= 2 {
            let last = (self.shaper_1d.len() - 1) as f32;
            let mut out = [0.0_f32; 3];
            for ch in 0..3 {
                let s = rgb[ch].clamp(0.0, 1.0) * last;
                let i0 = (s.floor() as usize).min(self.shaper_1d.len() - 1);
                let i1 = (i0 + 1).min(self.shaper_1d.len() - 1);
                let t = s - i0 as f32;
                out[ch] = self.shaper_1d[i0][ch] * (1.0 - t) + self.shaper_1d[i1][ch] * t;
            }
            out
        } else {
            rgb
        };

        let n = self.size;
        let mut u = [0.0_f32; 3];
        for ch in 0..3 {
            let span = (self.domain_max[ch] - self.domain_min[ch]).max(1e-6);
            u[ch] = ((shaped[ch] - self.domain_min[ch]) / span).clamp(0.0, 1.0) * (n - 1) as f32;
        }
        let r0 = (u[0].floor() as usize).min(n - 1);
        let g0 = (u[1].floor() as usize).min(n - 1);
        let b0 = (u[2].floor() as usize).min(n - 1);
        let r1 = (r0 + 1).min(n - 1);
        let g1 = (g0 + 1).min(n - 1);
        let b1 = (b0 + 1).min(n - 1);
        let (dr, dg, db) = (u[0] - r0 as f32, u[1] - g0 as f32, u[2] - b0 as f32);

        let c000 = self.fetch(r0, g0, b0);
        let c111 = self.fetch(r1, g1, b1);
        let (w0, w1, c1, w2, c2, w3) = if dr >= dg {
            if dg >= db {
                (1.0 - dr, dr - dg, self.fetch(r1, g0, b0), dg - db, self.fetch(r1, g1, b0), db)
            } else if dr >= db {
                (1.0 - dr, dr - db, self.fetch(r1, g0, b0), db - dg, self.fetch(r1, g0, b1), dg)
            } else {
                (1.0 - db, db - dr, self.fetch(r0, g0, b1), dr - dg, self.fetch(r1, g0, b1), dg)
            }
        } else if db >= dg {
            (1.0 - db, db - dg, self.fetch(r0, g0, b1), dg - dr, self.fetch(r0, g1, b1), dr)
        } else if db >= dr {
            (1.0 - dg, dg - db, self.fetch(r0, g1, b0), db - dr, self.fetch(r0, g1, b1), dr)
        } else {
            (1.0 - dg, dg - dr, self.fetch(r0, g1, b0), dr - db, self.fetch(r1, g1, b0), db)
        };

        [
            w0 * c000[0] + w1 * c1[0] + w2 * c2[0] + w3 * c111[0],
            w0 * c000[1] + w1 * c1[1] + w2 * c2[1] + w3 * c111[1],
            w0 * c000[2] + w1 * c1[2] + w2 * c2[2] + w3 * c111[2],
        ]
    }
}

/// Applies Oklab gamut-safe rational highlight shoulder roll-off above `knee`.
#[must_use]
pub fn oklab_highlight_rolloff(rgb: [f32; 3], knee: f32) -> [f32; 3] {
    let c = [rgb[0].max(0.0), rgb[1].max(0.0), rgb[2].max(0.0)];
    let l = (0.41222147 * c[0] + 0.53633254 * c[1] + 0.05144599 * c[2]).max(0.0).cbrt();
    let m = (0.211_903_5 * c[0] + 0.680_699_5 * c[1] + 0.10739696 * c[2]).max(0.0).cbrt();
    let s = (0.08830246 * c[0] + 0.28171884 * c[1] + 0.629_978_7 * c[2]).max(0.0).cbrt();

    let mut l_ok = 0.21045426 * l + 0.793_617_8 * m - 0.00407205 * s;
    let mut a_ok = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
    let mut b_ok = 0.02590404 * l + 0.78277177 * m - 0.80867577 * s;

    if l_ok > knee && knee < 0.999 {
        let span = 1.0 - knee;
        let excess = l_ok - knee;
        let l_new = knee + (span * excess) / (span + excess);
        let chroma_scale = ((1.0 - l_new) / (1.0 - knee).max(1e-4)).clamp(0.15, 1.0);
        l_ok = l_new;
        a_ok *= chroma_scale;
        b_ok *= chroma_scale;
    }

    let l2 = l_ok + 0.39633778 * a_ok + 0.21580376 * b_ok;
    let m2 = l_ok - 0.10556135 * a_ok - 0.06385417 * b_ok;
    let s2 = l_ok - 0.08948418 * a_ok - 1.291_485_5 * b_ok;
    let (l3, m3, s3) = (l2 * l2 * l2, m2 * m2 * m2, s2 * s2 * s2);

    [
        (4.076_741_7 * l3 - 3.307_711_6 * m3 + 0.23096993 * s3).clamp(0.0, 1.0),
        (-1.268_438 * l3 + 2.609_757_4 * m3 - 0.341_319_4 * s3).clamp(0.0, 1.0),
        (-0.00419609 * l3 - 0.703_418_6 * m3 + 1.707_614_7 * s3).clamp(0.0, 1.0),
    ]
}

/// Applies the 6-simplex tetrahedral LUT to an RGBA8 frame with `0-LSB` bypass support.
pub fn apply_tetrahedral_lut_rgba8(
    rgba: &[u8],
    lut: &TetrahedralLut3D,
    config: TetrahedralLutConfig,
) -> ShaderResult<Vec<u8>> {
    if !config.mix_amount.is_finite() || !(0.0..=1.0).contains(&config.mix_amount) {
        return Err(ShaderError::InvalidUniform {
            field: "mix_amount",
            reason: format!("expected finite value in [0.0, 1.0], got {}", config.mix_amount),
        });
    }
    if !config.shoulder_knee.is_finite() || !(0.5..=0.99).contains(&config.shoulder_knee) {
        return Err(ShaderError::InvalidUniform {
            field: "shoulder_knee",
            reason: format!("expected finite value in [0.5, 0.99], got {}", config.shoulder_knee),
        });
    }
    if !rgba.len().is_multiple_of(4) {
        return Err(ShaderError::InvalidBuffer {
            reason: "RGBA8 buffer length must be a multiple of 4".to_owned(),
        });
    }
    if config.bypass || config.mix_amount <= 0.0 {
        return Ok(rgba.to_vec());
    }
    let mut out = Vec::with_capacity(rgba.len());
    for px in rgba.as_chunks::<4>().0 {
        let src = [
            f32::from(px[0]) / 255.0,
            f32::from(px[1]) / 255.0,
            f32::from(px[2]) / 255.0,
        ];
        let mut graded = lut.evaluate_rgb(src);
        if config.enable_oklab_rolloff {
            graded = oklab_highlight_rolloff(graded, config.shoulder_knee);
        }
        for ch in 0..3 {
            let v = src[ch] * (1.0 - config.mix_amount) + graded[ch] * config.mix_amount;
            out.push((v.clamp(0.0, 1.0) * 255.0).round() as u8);
        }
        out.push(px[3]);
    }
    Ok(out)
}

fn parse_rgb_triplet(s: &str, line_no: usize) -> ShaderResult<[f32; 3]> {
    let parts: Vec<&str> = s.split_whitespace().collect();
    if parts.len() != 3 {
        return Err(ShaderError::InvalidCubeLut {
            reason: format!("line {line_no}: expected 3 floats, got {}", parts.len()),
        });
    }
    let mut rgb = [0.0_f32; 3];
    for (i, tok) in parts.iter().enumerate() {
        let v: f32 = tok.parse().map_err(|_| ShaderError::InvalidCubeLut {
            reason: format!("line {line_no}: invalid float `{tok}`"),
        })?;
        if !v.is_finite() {
            return Err(ShaderError::InvalidCubeLut {
                reason: format!("line {line_no}: non-finite float `{tok}`"),
            });
        }
        rgb[i] = v;
    }
    Ok(rgb)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wgsl_validates_and_neutral_diagonal_has_zero_bleed() {
        assert!(validate_tetrahedral_lut_wgsl().is_ok());
        let id = TetrahedralLut3D::identity(17).expect("identity");
        for step in 0..=10 {
            let g = step as f32 / 10.0;
            let out = id.evaluate_rgb([g, g, g]);
            assert!((out[0] - g).abs() < 1e-6);
            assert!((out[1] - g).abs() < 1e-6);
            assert!((out[2] - g).abs() < 1e-6);
        }
    }

    #[test]
    fn cube_and_clf_parsers_enforce_dos_and_xxe_guards() {
        let cube = "TITLE \"Tiny\"\nLUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
        let parsed = TetrahedralLut3D::parse_cube_strict(cube).expect("valid 2^3 cube");
        assert_eq!(parsed.size, 2);

        assert!(TetrahedralLut3D::parse_cube_strict("LUT_3D_SIZE 256\n").is_err());
        assert!(TetrahedralLut3D::parse_clf_xml_strict("<!DOCTYPE foo><LUT3D/>").is_err());

        let clf = "<ProcessList><LUT3D><Array dim=\"2 2 2 3\">0 0 0 1 0 0 0 1 0 1 1 0 0 0 1 1 0 1 0 1 1 1 1 1</Array></LUT3D></ProcessList>";
        let clf_lut = TetrahedralLut3D::parse_clf_xml_strict(clf).expect("valid CLF");
        assert_eq!(clf_lut.size, 2);
    }

    #[test]
    fn bypass_is_bit_exact_zero_lsb() {
        let id = TetrahedralLut3D::identity(5).expect("id");
        let rgba = vec![12, 34, 56, 255, 210, 150, 90, 200];
        let cfg = TetrahedralLutConfig {
            mix_amount: 0.0,
            ..TetrahedralLutConfig::default()
        };
        let out = apply_tetrahedral_lut_rgba8(&rgba, &id, cfg).expect("bypass");
        assert_eq!(out, rgba);
    }
}
