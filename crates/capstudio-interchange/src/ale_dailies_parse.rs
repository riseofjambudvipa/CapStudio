// SPDX-License-Identifier: Apache-2.0

//! Low-level parsers, sanitizers, and ASC CDL helpers for Avid Log Exchange (`.ale`) files.

use std::collections::HashMap;

use crate::ale_dailies::{AleAscCdl, AleHeading};
use crate::error::{InterchangeError, Result};
use crate::timecode::Timebase;

/// Maximum accepted ALE payload size in bytes (16 MiB).
pub const MAX_ALE_BYTES: usize = 16 * 1024 * 1024;
/// Maximum accepted ALE column count.
pub const MAX_ALE_COLUMNS: usize = 256;
/// Maximum accepted ALE data row count.
pub const MAX_ALE_ROWS: usize = 50_000;

/// Helper to construct an [`InterchangeError::AleParse`] error.
pub(crate) fn ale_err(msg: impl Into<String>) -> InterchangeError {
    InterchangeError::AleParse(msg.into())
}

/// Parses an ALE `FPS` heading value into an exact rational [`Timebase`].
pub(crate) fn parse_ale_fps(raw: &str) -> Result<Timebase> {
    match raw.trim() {
        "23.976" | "23.98" => Ok(Timebase::FPS_23_976),
        "24" | "24.0" | "24.00" => Ok(Timebase::FPS_24),
        "25" | "25.0" | "25.00" => Ok(Timebase::FPS_25),
        "29.97" => Ok(Timebase::FPS_29_97),
        "30" | "30.0" | "30.00" => Ok(Timebase::FPS_30),
        "50" | "50.0" | "50.00" => Ok(Timebase::FPS_50),
        "59.94" => Ok(Timebase::FPS_59_94),
        "60" | "60.0" | "60.00" => Ok(Timebase::FPS_60),
        other => Err(ale_err(format!("unsupported ALE FPS value: '{other}'"))),
    }
}

/// Parses an ASC CDL `ASC_SOP` string of the form `((sr sg sb)(or og ob)(pr pg pb))`.
///
/// Validates that all nine components are finite, `slope >= 0.0`, and `power > 0.0`.
pub fn parse_asc_sop(raw: &str) -> Result<([f64; 3], [f64; 3], [f64; 3])> {
    let trimmed = raw.trim();
    let inner = trimmed
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .ok_or_else(|| ale_err(format!("invalid ASC_SOP outer parentheses: '{trimmed}'")))?
        .trim();

    let mut groups: Vec<[f64; 3]> = Vec::with_capacity(3);
    let mut rest = inner;
    while !rest.is_empty() {
        rest = rest.trim_start();
        if !rest.starts_with('(') {
            return Err(ale_err(format!(
                "expected '(' starting ASC_SOP triplet in '{trimmed}'"
            )));
        }
        let close_idx = rest
            .find(')')
            .ok_or_else(|| ale_err(format!("unclosed '(' in ASC_SOP: '{trimmed}'")))?;
        let group_str = &rest[1..close_idx];
        let nums: Vec<f64> = group_str
            .split_whitespace()
            .map(|tok| {
                tok.parse::<f64>()
                    .map_err(|_| ale_err(format!("invalid float '{tok}' in ASC_SOP")))
            })
            .collect::<Result<Vec<_>>>()?;
        if nums.len() != 3 {
            return Err(ale_err(format!(
                "ASC_SOP triplet must have 3 floats, found {} in '{trimmed}'",
                nums.len()
            )));
        }
        if !nums.iter().all(|v| v.is_finite()) {
            return Err(ale_err("ASC_SOP contains non-finite value"));
        }
        groups.push([nums[0], nums[1], nums[2]]);
        rest = rest[close_idx + 1..].trim_start();
    }

    if groups.len() != 3 {
        return Err(ale_err(format!(
            "ASC_SOP must contain exactly 3 triplets (slope, offset, power), found {}",
            groups.len()
        )));
    }

    let (slope, offset, power) = (groups[0], groups[1], groups[2]);
    validate_cdl_components(slope, offset, power, None)?;
    Ok((slope, offset, power))
}

/// Formats ASC CDL slope/offset/power triplets as `((sr sg sb)(or og ob)(pr pg pb))`
/// with 6-decimal precision (`<= 1e-6` roundtrip accuracy).
#[must_use]
pub fn format_asc_sop(slope: [f64; 3], offset: [f64; 3], power: [f64; 3]) -> String {
    format!(
        "(({:.6} {:.6} {:.6})({:.6} {:.6} {:.6})({:.6} {:.6} {:.6}))",
        slope[0], slope[1], slope[2], offset[0], offset[1], offset[2], power[0], power[1], power[2]
    )
}

/// Parses an ASC CDL `ASC_SAT` scalar string (must be finite and `>= 0.0`).
pub fn parse_asc_sat(raw: &str) -> Result<f64> {
    let trimmed = raw.trim();
    let val: f64 = trimmed
        .parse()
        .map_err(|_| ale_err(format!("invalid ASC_SAT value: '{trimmed}'")))?;
    if !val.is_finite() || val < 0.0 {
        return Err(ale_err(format!(
            "ASC_SAT must be finite and >= 0.0, found {val}"
        )));
    }
    Ok(val)
}

/// Validates ASC CDL slope, offset, power, and optional saturation ranges.
pub(crate) fn validate_cdl_components(
    slope: [f64; 3],
    offset: [f64; 3],
    power: [f64; 3],
    saturation: Option<f64>,
) -> Result<()> {
    for (idx, &v) in slope.iter().enumerate() {
        if !v.is_finite() || v < 0.0 {
            return Err(ale_err(format!(
                "ASC CDL slope[{idx}] must be finite and >= 0.0, found {v}"
            )));
        }
    }
    for (idx, &v) in offset.iter().enumerate() {
        if !v.is_finite() {
            return Err(ale_err(format!(
                "ASC CDL offset[{idx}] must be finite, found {v}"
            )));
        }
    }
    for (idx, &v) in power.iter().enumerate() {
        if !v.is_finite() || v <= 0.0 {
            return Err(ale_err(format!(
                "ASC CDL power[{idx}] must be finite and > 0.0, found {v}"
            )));
        }
    }
    if let Some(sat) = saturation
        && (!sat.is_finite() || sat < 0.0)
    {
        return Err(ale_err(format!(
            "ASC CDL saturation must be finite and >= 0.0, found {sat}"
        )));
    }
    Ok(())
}

/// Rejects ASCII control characters in any ALE cell/header and rejects path traversal (`..`)
/// when `check_path_traversal` is enabled (e.g. for `UNC`, `Tape`, `Sound Roll`).
pub(crate) fn sanitize_ale_field(
    label: &str,
    value: &str,
    check_path_traversal: bool,
) -> Result<()> {
    if value.bytes().any(|b| b < 0x20 || b == 0x7F) {
        return Err(ale_err(format!(
            "ALE field '{label}' contains forbidden ASCII control character"
        )));
    }
    if check_path_traversal && value.split(['/', '\\']).any(|seg| seg == "..") {
        return Err(ale_err(format!(
            "ALE field '{label}' contains forbidden path traversal sequence: '{value}'"
        )));
    }
    Ok(())
}

/// Raw split sections extracted from a normalized ALE text stream.
pub(crate) struct RawAleSections<'a> {
    pub heading_lines: Vec<&'a str>,
    pub column_line: &'a str,
    pub data_lines: Vec<&'a str>,
}

/// Normalizes UTF-8 BOM and CRLF/CR line endings after enforcing [`MAX_ALE_BYTES`].
pub(crate) fn normalize_and_split(input: &str) -> Result<String> {
    if input.len() > MAX_ALE_BYTES {
        return Err(ale_err(format!(
            "ALE payload size {} bytes exceeds maximum {MAX_ALE_BYTES} bytes",
            input.len()
        )));
    }
    let stripped = input.strip_prefix('\u{FEFF}').unwrap_or(input);
    Ok(stripped.replace("\r\n", "\n").replace('\r', "\n"))
}

/// Splits normalized LF-delimited ALE text into `Heading`, `Column`, and `Data` sections.
pub(crate) fn split_sections(normalized: &str) -> Result<RawAleSections<'_>> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Section {
        Start,
        Heading,
        Column,
        Data,
    }

    let mut section = Section::Start;
    let (mut saw_heading, mut saw_column, mut saw_data) = (false, false, false);
    let mut heading_lines = Vec::new();
    let mut column_line: Option<&str> = None;
    let mut data_lines = Vec::new();

    for line in normalized.split('\n') {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        match trimmed {
            "Heading" => {
                if saw_heading || saw_column || saw_data {
                    return Err(ale_err("duplicate or out-of-order 'Heading' section"));
                }
                saw_heading = true;
                section = Section::Heading;
                continue;
            }
            "Column" => {
                if !saw_heading || saw_column || saw_data {
                    return Err(ale_err("missing 'Heading' or out-of-order 'Column' section"));
                }
                saw_column = true;
                section = Section::Column;
                continue;
            }
            "Data" => {
                if !saw_column || saw_data {
                    return Err(ale_err("missing 'Column' or duplicate 'Data' section"));
                }
                saw_data = true;
                section = Section::Data;
                continue;
            }
            _ => {}
        }

        match section {
            Section::Start => {
                return Err(ale_err(format!(
                    "unexpected content before 'Heading' section: '{trimmed}'"
                )));
            }
            Section::Heading => heading_lines.push(line),
            Section::Column => {
                if column_line.is_some() {
                    return Err(ale_err("multiple header lines found inside 'Column' section"));
                }
                column_line = Some(line);
            }
            Section::Data => {
                if data_lines.len() >= MAX_ALE_ROWS {
                    return Err(ale_err(format!(
                        "ALE data row count exceeds maximum {MAX_ALE_ROWS}"
                    )));
                }
                data_lines.push(line);
            }
        }
    }

    if !saw_heading {
        return Err(ale_err("missing required 'Heading' section"));
    }
    if !saw_column {
        return Err(ale_err("missing required 'Column' section"));
    }
    if !saw_data {
        return Err(ale_err("missing required 'Data' section"));
    }
    let col_line =
        column_line.ok_or_else(|| ale_err("'Column' section contains no column header line"))?;

    Ok(RawAleSections {
        heading_lines,
        column_line: col_line,
        data_lines,
    })
}

pub(crate) fn parse_heading(lines: &[&str]) -> Result<AleHeading> {
    let mut field_delim: Option<String> = None;
    let mut video_format: Option<String> = None;
    let mut audio_format: Option<String> = None;
    let mut fps_raw: Option<String> = None;
    let mut tape: Option<String> = None;
    let mut extra_headers = Vec::new();

    for line in lines {
        let (key_raw, val_raw) = line.split_once('\t').ok_or_else(|| {
            ale_err(format!("malformed Heading line (expected key<TAB>value): '{line}'"))
        })?;
        let (key, val) = (key_raw.trim(), val_raw.trim());
        sanitize_ale_field("HeadingKey", key, false)?;
        sanitize_ale_field(key, val, key.eq_ignore_ascii_case("TAPE"))?;

        match key.to_ascii_uppercase().as_str() {
            "FIELD_DELIM" => {
                if !val.eq_ignore_ascii_case("TABS") {
                    return Err(ale_err(format!(
                        "unsupported FIELD_DELIM '{val}': only 'TABS' is supported"
                    )));
                }
                field_delim = Some("TABS".to_owned());
            }
            "VIDEO_FORMAT" => video_format = Some(val.to_owned()),
            "AUDIO_FORMAT" => audio_format = Some(val.to_owned()),
            "FPS" => fps_raw = Some(val.to_owned()),
            "TAPE" => tape = Some(val.to_owned()),
            _ => extra_headers.push((key.to_owned(), val.to_owned())),
        }
    }

    let delim = field_delim.ok_or_else(|| ale_err("missing required 'FIELD_DELIM' in Heading"))?;
    let fps_str = fps_raw.ok_or_else(|| ale_err("missing required 'FPS' in Heading"))?;
    let timebase = parse_ale_fps(&fps_str)?;

    Ok(AleHeading {
        field_delim: delim,
        video_format,
        audio_format,
        fps_raw: fps_str,
        timebase,
        tape,
        extra_headers,
    })
}

pub(crate) fn parse_columns(line: &str) -> Result<(Vec<String>, HashMap<String, usize>)> {
    let cols: Vec<String> = line.split('\t').map(ToOwned::to_owned).collect();
    if cols.is_empty() {
        return Err(ale_err("ALE 'Column' section is empty"));
    }
    if cols.len() > MAX_ALE_COLUMNS {
        return Err(ale_err(format!(
            "ALE column count {} exceeds maximum {MAX_ALE_COLUMNS}",
            cols.len()
        )));
    }
    let mut index = HashMap::with_capacity(cols.len());
    for (i, col) in cols.iter().enumerate() {
        sanitize_ale_field("Column", col, false)?;
        let key = col.trim().to_ascii_lowercase();
        if key.is_empty() {
            return Err(ale_err(format!("empty column name at index {i}")));
        }
        if index.insert(key, i).is_some() {
            return Err(ale_err(format!("duplicate ALE column name: '{col}'")));
        }
    }
    Ok((cols, index))
}

pub(crate) fn require_col(index: &HashMap<String, usize>, lower_name: &str) -> Result<usize> {
    index
        .get(lower_name)
        .copied()
        .ok_or_else(|| ale_err(format!("missing required ALE column '{lower_name}'")))
}

pub(crate) fn opt_cell(
    cells: &[String],
    index: &HashMap<String, usize>,
    lower_name: &str,
) -> Option<String> {
    let idx = *index.get(lower_name)?;
    let trimmed = cells[idx].trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

pub(crate) fn parse_row_cdl(
    cells: &[String],
    index: &HashMap<String, usize>,
) -> Result<Option<AleAscCdl>> {
    let sop_opt = opt_cell(cells, index, "asc_sop");
    let sat_opt = opt_cell(cells, index, "asc_sat");
    match (sop_opt, sat_opt) {
        (None, None) => Ok(None),
        (Some(sop_raw), sat_raw) => {
            let (slope, offset, power) = parse_asc_sop(&sop_raw)?;
            let saturation = match sat_raw {
                Some(s) => Some(parse_asc_sat(&s)?),
                None => None,
            };
            let cdl = AleAscCdl {
                slope,
                offset,
                power,
                saturation,
            };
            cdl.validate()?;
            Ok(Some(cdl))
        }
        (None, Some(sat_raw)) => {
            let sat = parse_asc_sat(&sat_raw)?;
            let mut cdl = AleAscCdl::identity();
            cdl.saturation = Some(sat);
            cdl.validate()?;
            Ok(Some(cdl))
        }
    }
}
