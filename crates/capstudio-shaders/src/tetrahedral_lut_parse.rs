// SPDX-License-Identifier: Apache-2.0

//! Strict fail-closed `.cube` (Adobe 1.0) and Academy CLF (S-2014-006) XML
//! parsers for [`TetrahedralLut3D`].

use crate::error::{ShaderError, ShaderResult};
use crate::tetrahedral_lut::{
    MAX_CLF_PROCESS_NODES, MAX_CLF_XML_DEPTH, MAX_CUBE_LINE_BYTES, MAX_LUT_3D_SIZE,
    MAX_LUT_FILE_BYTES, TetrahedralLut3D,
};

impl TetrahedralLut3D {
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
            let max_entries = size.map_or(MAX_LUT_3D_SIZE * MAX_LUT_3D_SIZE * MAX_LUT_3D_SIZE, |n| n * n * n);
            if table.len() >= max_entries {
                return Err(ShaderError::InvalidCubeLut {
                    reason: format!("LUT entry count exceeds maximum {max_entries}"),
                });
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
        let expected_floats = n * n * n * 3;
        let mut nums = Vec::with_capacity(expected_floats);
        for tok in body.split_whitespace() {
            if nums.len() >= expected_floats {
                return Err(ShaderError::InvalidCubeLut {
                    reason: format!("CLF <Array> exceeds expected {expected_floats} floats"),
                });
            }
            let v = tok.parse::<f32>().map_err(|_| ShaderError::InvalidCubeLut {
                reason: "invalid float in CLF <Array>".to_owned(),
            })?;
            if !v.is_finite() {
                return Err(ShaderError::InvalidCubeLut {
                    reason: "non-finite float in CLF <Array>".to_owned(),
                });
            }
            nums.push(v);
        }
        if nums.len() != expected_floats {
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
