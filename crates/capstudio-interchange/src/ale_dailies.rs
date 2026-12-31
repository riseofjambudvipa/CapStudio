// SPDX-License-Identifier: Apache-2.0

//! Avid Log Exchange (ALE) Dailies Metadata & ASC CDL Sidecar Codec (`M25.5`).
//!
//! Pure-Rust tab-delimited `.ale` parser and writer handling `Heading`, `Column`,
//! and `Data` sections with lossless custom-column preservation, SMPTE ST 12-1
//! timecode validation, embedded `ASC_SOP` / `ASC_SAT` color grading metadata,
//! UTF-8 BOM / CRLF normalization, and fail-closed security validation.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::ale_dailies_parse::{
    ale_err, normalize_and_split, opt_cell, parse_ale_fps, parse_columns, parse_heading,
    parse_row_cdl, require_col, sanitize_ale_field, split_sections, validate_cdl_components,
};
use crate::error::Result;
use crate::timecode::{Timebase, Timecode};

pub use crate::ale_dailies_parse::{
    MAX_ALE_BYTES, MAX_ALE_COLUMNS, MAX_ALE_ROWS, format_asc_sop, parse_asc_sat, parse_asc_sop,
};

/// ASC CDL (Color Decision List) grading values parsed from `ASC_SOP` and `ASC_SAT` columns.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AleAscCdl {
    /// RGB slope (`>= 0.0`, finite).
    pub slope: [f64; 3],
    /// RGB offset (finite).
    pub offset: [f64; 3],
    /// RGB power (`> 0.0`, finite).
    pub power: [f64; 3],
    /// Optional saturation (`>= 0.0`, finite).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saturation: Option<f64>,
}

impl AleAscCdl {
    /// Identity ASC CDL transform (`slope = 1`, `offset = 0`, `power = 1`, `saturation = 1`).
    #[must_use]
    pub const fn identity() -> Self {
        Self {
            slope: [1.0, 1.0, 1.0],
            offset: [0.0, 0.0, 0.0],
            power: [1.0, 1.0, 1.0],
            saturation: Some(1.0),
        }
    }

    /// Validates all ASC CDL components fail-closed.
    pub fn validate(&self) -> Result<()> {
        validate_cdl_components(self.slope, self.offset, self.power, self.saturation)
    }
}

/// Parsed `Heading` section of an Avid Log Exchange (`.ale`) file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AleHeading {
    /// Field delimiter declaration (must be `"TABS"`).
    pub field_delim: String,
    /// Optional video format (e.g. `"1080"`, `"2160"`, `"UHD"`, `"NTSC"`, `"PAL"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_format: Option<String>,
    /// Optional audio sample rate (e.g. `"48khz"`, `"44.1khz"`, `"96khz"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_format: Option<String>,
    /// Raw `FPS` heading string preserved verbatim (e.g. `"23.976"`, `"29.97"`).
    pub fps_raw: String,
    /// Exact rational [`Timebase`] derived from `fps_raw`.
    pub timebase: Timebase,
    /// Optional global `TAPE` heading value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tape: Option<String>,
    /// Any additional custom heading key-value pairs preserved in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_headers: Vec<(String, String)>,
}

/// Single dailies clip row extracted from the `Data` section of an ALE file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AleDailiesRow {
    /// Clip name (`Name` column, required).
    pub name: String,
    /// Track layout string (`Tracks` column, e.g. `"VA1A2A3A4"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracks: Option<String>,
    /// Validated SMPTE ST 12-1 start timecode (`Start` column, required).
    pub start: Timecode,
    /// Validated SMPTE ST 12-1 end timecode (`End` column, required).
    pub end: Timecode,
    /// Clip duration in frames (`end.to_frames() - start.to_frames()`).
    pub duration_frames: u64,
    /// Reel/tape identifier (`Tape` column, or inherited from heading if absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tape: Option<String>,
    /// Scene identifier (`Scene` column).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    /// Take identifier (`Take` column).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub take: Option<String>,
    /// Shoot date (`Shoot Date` column).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shoot_date: Option<String>,
    /// Production sound roll (`Sound Roll` column).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sound_roll: Option<String>,
    /// Sanitized media path (`UNC` column, path-traversal rejected).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unc: Option<String>,
    /// Optional ASC CDL color grade extracted from `ASC_SOP` and `ASC_SAT`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cdl: Option<AleAscCdl>,
    /// Full tab-delimited cell values aligned 1-to-1 with [`AleDocument::columns`].
    pub cells: Vec<String>,
}

/// Complete parsed Avid Log Exchange (`.ale`) document with lossless custom columns.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AleDocument {
    /// Parsed `Heading` metadata.
    pub heading: AleHeading,
    /// Exact ordered column headers from the `Column` section.
    pub columns: Vec<String>,
    /// Parsed and validated dailies rows from the `Data` section.
    pub rows: Vec<AleDailiesRow>,
}

impl AleDocument {
    /// Returns the raw cell value for `row_idx` and case-insensitive `col_name`.
    #[must_use]
    pub fn column_value(&self, row_idx: usize, col_name: &str) -> Option<&str> {
        let row = self.rows.get(row_idx)?;
        let col_idx = self
            .columns
            .iter()
            .position(|c| c.eq_ignore_ascii_case(col_name))?;
        row.cells.get(col_idx).map(String::as_str)
    }
}

/// JSON request envelope for inspecting or roundtripping an ALE dailies file
/// (used by FFI bridge `capstudio_ale_dailies_json` and CLI commands).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AleDailiesRequest {
    /// Raw `.ale` text content (UTF-8, optional BOM, LF or CRLF).
    pub ale_text: String,
    /// When `true`, re-emits the canonical `.ale` text in [`AleDailiesReport::emitted_ale`].
    #[serde(default)]
    pub emit_roundtrip: bool,
}

/// JSON response summary returned by [`inspect_ale`] and [`capstudio_ale_dailies_json`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AleDailiesReport {
    /// Total number of dailies clip rows parsed.
    pub row_count: usize,
    /// Total number of columns preserved.
    pub column_count: usize,
    /// Exact ordered column headers.
    pub columns: Vec<String>,
    /// Raw `FPS` heading value.
    pub fps: String,
    /// Exact rational [`Timebase`].
    pub timebase: Timebase,
    /// Number of rows carrying valid ASC CDL grading metadata.
    pub cdl_row_count: usize,
    /// Sum of clip durations in frames across all rows.
    pub total_duration_frames: u64,
    /// Full typed dailies rows.
    pub rows: Vec<AleDailiesRow>,
    /// Canonical re-emitted `.ale` string when `emit_roundtrip` was requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emitted_ale: Option<String>,
}

/// Parses an Avid Log Exchange (`.ale`) document with strict fail-closed validation.
pub fn parse_ale(input: &str) -> Result<AleDocument> {
    let normalized = normalize_and_split(input)?;
    let sections = split_sections(&normalized)?;

    let heading = parse_heading(&sections.heading_lines)?;
    let (columns, col_index) = parse_columns(sections.column_line)?;

    let name_idx = require_col(&col_index, "name")?;
    let start_idx = require_col(&col_index, "start")?;
    let end_idx = require_col(&col_index, "end")?;

    let mut rows = Vec::with_capacity(sections.data_lines.len());
    for (row_num, line) in sections.data_lines.iter().enumerate() {
        let cells: Vec<String> = line.split('\t').map(ToOwned::to_owned).collect();
        if cells.len() != columns.len() {
            return Err(ale_err(format!(
                "row {} has {} fields, expected {} columns",
                row_num + 1,
                cells.len(),
                columns.len()
            )));
        }
        for (col_name, cell) in columns.iter().zip(cells.iter()) {
            let check_path = col_name.eq_ignore_ascii_case("UNC")
                || col_name.eq_ignore_ascii_case("Tape")
                || col_name.eq_ignore_ascii_case("Sound Roll");
            sanitize_ale_field(col_name, cell, check_path)?;
        }

        let name = cells[name_idx].trim().to_owned();
        if name.is_empty() {
            return Err(ale_err(format!(
                "row {} has empty required 'Name'",
                row_num + 1
            )));
        }
        let start_raw = cells[start_idx].trim();
        let end_raw = cells[end_idx].trim();
        let start = Timecode::parse(start_raw, heading.timebase)?;
        let end = Timecode::parse(end_raw, heading.timebase)?;
        if start.drop_frame != end.drop_frame {
            return Err(ale_err(format!(
                "row {} mixes Drop-Frame and Non-Drop-Frame timecodes ({start_raw} vs {end_raw})",
                row_num + 1
            )));
        }
        let (start_f, end_f) = (start.to_frames(), end.to_frames());
        if end_f < start_f {
            return Err(ale_err(format!(
                "row {} has End ({end_raw}) before Start ({start_raw})",
                row_num + 1
            )));
        }

        let cdl = parse_row_cdl(&cells, &col_index)?;
        let tape = opt_cell(&cells, &col_index, "tape").or_else(|| heading.tape.clone());

        rows.push(AleDailiesRow {
            name,
            tracks: opt_cell(&cells, &col_index, "tracks"),
            start,
            end,
            duration_frames: end_f - start_f,
            tape,
            scene: opt_cell(&cells, &col_index, "scene"),
            take: opt_cell(&cells, &col_index, "take"),
            shoot_date: opt_cell(&cells, &col_index, "shoot date"),
            sound_roll: opt_cell(&cells, &col_index, "sound roll"),
            unc: opt_cell(&cells, &col_index, "unc"),
            cdl,
            cells,
        });
    }

    Ok(AleDocument {
        heading,
        columns,
        rows,
    })
}

/// Emits a validated [`AleDocument`] back to canonical tab-delimited Avid Log Exchange text.
pub fn emit_ale(doc: &AleDocument) -> Result<String> {
    if !doc.heading.field_delim.eq_ignore_ascii_case("TABS") {
        return Err(ale_err(format!(
            "unsupported FIELD_DELIM '{}': only 'TABS' is supported",
            doc.heading.field_delim
        )));
    }
    let _ = parse_ale_fps(&doc.heading.fps_raw)?;
    if doc.columns.is_empty() || doc.columns.len() > MAX_ALE_COLUMNS {
        return Err(ale_err(format!(
            "invalid ALE column count: {}",
            doc.columns.len()
        )));
    }
    if doc.rows.len() > MAX_ALE_ROWS {
        return Err(ale_err(format!(
            "ALE row count {} exceeds maximum {MAX_ALE_ROWS}",
            doc.rows.len()
        )));
    }

    let mut seen_cols = HashSet::with_capacity(doc.columns.len());
    for col in &doc.columns {
        sanitize_ale_field("Column", col, false)?;
        let trimmed = col.trim();
        if trimmed.is_empty() || !seen_cols.insert(trimmed.to_ascii_lowercase()) {
            return Err(ale_err(format!("empty or duplicate ALE column: '{col}'")));
        }
    }

    let mut out = String::with_capacity(512 + doc.rows.len() * 128);
    out.push_str("Heading\nFIELD_DELIM\tTABS\n");
    if let Some(ref vf) = doc.heading.video_format {
        sanitize_ale_field("VIDEO_FORMAT", vf, false)?;
        out.push_str("VIDEO_FORMAT\t");
        out.push_str(vf);
        out.push('\n');
    }
    if let Some(ref af) = doc.heading.audio_format {
        sanitize_ale_field("AUDIO_FORMAT", af, false)?;
        out.push_str("AUDIO_FORMAT\t");
        out.push_str(af);
        out.push('\n');
    }
    sanitize_ale_field("FPS", &doc.heading.fps_raw, false)?;
    out.push_str("FPS\t");
    out.push_str(&doc.heading.fps_raw);
    out.push('\n');
    if let Some(ref tape) = doc.heading.tape {
        sanitize_ale_field("TAPE", tape, true)?;
        out.push_str("TAPE\t");
        out.push_str(tape);
        out.push('\n');
    }
    for (k, v) in &doc.heading.extra_headers {
        sanitize_ale_field("HeadingKey", k, false)?;
        sanitize_ale_field(k, v, false)?;
        out.push_str(k);
        out.push('\t');
        out.push_str(v);
        out.push('\n');
    }

    out.push_str("\nColumn\n");
    out.push_str(&doc.columns.join("\t"));
    out.push_str("\n\nData\n");

    let sop_idx = doc
        .columns
        .iter()
        .position(|c| c.eq_ignore_ascii_case("ASC_SOP"));
    let sat_idx = doc
        .columns
        .iter()
        .position(|c| c.eq_ignore_ascii_case("ASC_SAT"));

    for (idx, row) in doc.rows.iter().enumerate() {
        if row.cells.len() != doc.columns.len() {
            return Err(ale_err(format!(
                "row {} cell count {} does not match column count {}",
                idx + 1,
                row.cells.len(),
                doc.columns.len()
            )));
        }
        if let Some(cdl) = row.cdl {
            cdl.validate()?;
        }
        let mut cells = row.cells.clone();
        if let Some(cdl) = row.cdl {
            if let Some(i) = sop_idx
                && cells[i].trim().is_empty()
            {
                cells[i] = format_asc_sop(cdl.slope, cdl.offset, cdl.power);
            }
            if let (Some(i), Some(sat)) = (sat_idx, cdl.saturation)
                && cells[i].trim().is_empty()
            {
                cells[i] = format!("{sat:.6}");
            }
        }
        for (col_name, cell) in doc.columns.iter().zip(cells.iter()) {
            let check_path = col_name.eq_ignore_ascii_case("UNC")
                || col_name.eq_ignore_ascii_case("Tape")
                || col_name.eq_ignore_ascii_case("Sound Roll");
            sanitize_ale_field(col_name, cell, check_path)?;
        }
        out.push_str(&cells.join("\t"));
        out.push('\n');
    }

    Ok(out)
}

/// Parses an ALE request and returns a structured [`AleDailiesReport`] (with optional roundtrip).
pub fn inspect_ale(req: &AleDailiesRequest) -> Result<AleDailiesReport> {
    let doc = parse_ale(&req.ale_text)?;
    let emitted_ale = if req.emit_roundtrip {
        Some(emit_ale(&doc)?)
    } else {
        None
    };
    let cdl_row_count = doc.rows.iter().filter(|r| r.cdl.is_some()).count();
    let total_duration_frames = doc.rows.iter().map(|r| r.duration_frames).sum();
    Ok(AleDailiesReport {
        row_count: doc.rows.len(),
        column_count: doc.columns.len(),
        columns: doc.columns,
        fps: doc.heading.fps_raw,
        timebase: doc.heading.timebase,
        cdl_row_count,
        total_duration_frames,
        rows: doc.rows,
        emitted_ale,
    })
}

/// Maximum JSON envelope size accepted by [`capstudio_ale_dailies_json`].
pub const MAX_ALE_JSON_BYTES: usize = MAX_ALE_BYTES + 65_536;

/// JSON-in / JSON-out entry point for FFI bridge and CLI inspection.
pub fn capstudio_ale_dailies_json(request_json: &str) -> Result<String> {
    if request_json.len() > MAX_ALE_JSON_BYTES {
        return Err(ale_err(format!(
            "ALE request JSON exceeds {} byte limit",
            MAX_ALE_JSON_BYTES
        )));
    }
    let req: AleDailiesRequest = serde_json::from_str(request_json)?;
    let report = inspect_ale(&req)?;
    Ok(serde_json::to_string(&report)?)
}
