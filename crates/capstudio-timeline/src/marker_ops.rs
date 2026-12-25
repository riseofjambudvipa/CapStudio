// SPDX-License-Identifier: Apache-2.0

//! Ripple-linked marker transformations, atomic `TimelineEngine` Undo/Redo commands,
//! strict YouTube/podcast chapter generation, CSV export, and CMX3600 EDL note export.

use std::fmt::Write as _;

use capstudio_api::{ApiError, ApiResult, CommandReceipt, RationalTime};
use serde::{Deserialize, Serialize};

use crate::TimelineEngine;
use crate::markers::{
    MIN_CHAPTER_SPACING_SECS, MIN_YOUTUBE_CHAPTERS, MarkerCategory, MarkerTrack,
    RippleShiftReport, TimelineMarker,
};

/// Atomic command mutating `TimelineSnapshot::markers`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarkerCommand {
    /// Adds a new validated marker or spanned region.
    Add(TimelineMarker),
    /// Updates an existing marker by ID after validation.
    Update(TimelineMarker),
    /// Removes a marker by ID.
    Remove {
        /// Identifier of the marker to remove.
        id: String,
    },
    /// Shifts/trims/removes markers for a ripple insert (`delta > 0`) or delete (`delta < 0`).
    RippleEdit {
        /// Start position of the ripple edit (`>= 0`).
        edit_start: RationalTime,
        /// Signed rational duration delta (`> 0` insert, `< 0` delete).
        delta: RationalTime,
    },
    /// Removes all markers from the timeline snapshot.
    Clear,
}

/// A single chapter entry derived from a [`MarkerCategory::Chapter`] marker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterEntry {
    /// Source marker identifier.
    pub marker_id: String,
    /// Display title used in YouTube/podcast chapter lists.
    pub title: String,
    /// Exact rational start timestamp.
    pub start: RationalTime,
    /// Floored whole-second start offset (`num / den`).
    pub start_seconds: i64,
    /// Formatted `MM:SS` or `HH:MM:SS` YouTube timestamp.
    pub formatted_timestamp: String,
}

/// Output of [`generate_chapters`] including strict YouTube validation status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterExportReport {
    /// Ordered chapter entries sorted by `(start, marker_id)`.
    pub entries: Vec<ChapterEntry>,
    /// `true` iff all YouTube chapter rules pass (`>= 3`, starts at `00:00`, `>= 10s` spacing).
    pub valid_youtube: bool,
    /// Human-readable validation failures (empty when `valid_youtube == true`).
    pub issues: Vec<String>,
    /// Ready-to-paste YouTube chapter description block.
    pub youtube_text: String,
}

/// Applies a ripple insert (`delta > 0`) or ripple delete (`delta < 0`) to `track`
/// using exact [`RationalTime`] arithmetic (zero NTSC drift).
///
/// Handles all 6 spanned-region overlap cases on ripple delete:
/// 1. Entirely before `[del_start, del_end)`: unchanged.
/// 2. Straddling left edge (`start < del_start < end <= del_end`): trimmed to `[start, del_start)`.
/// 3. Fully contained (`del_start <= start && end <= del_end`): removed.
/// 4. Spanning entire deleted range (`start < del_start && end > del_end`): shortened by `|delta|`.
/// 5. Straddling right edge (`del_start <= start < del_end < end`): moved to `del_start`, trimmed.
/// 6. Entirely after (`start >= del_end`): shifted left by `|delta|`.
pub fn apply_ripple_edit(
    track: &mut MarkerTrack,
    edit_start: RationalTime,
    delta: RationalTime,
) -> ApiResult<RippleShiftReport> {
    if edit_start.is_negative() {
        return Err(ApiError::InvalidTime(
            "ripple edit_start must be non-negative".into(),
        ));
    }

    let mut report = RippleShiftReport {
        shifted_count: 0,
        shortened_count: 0,
        extended_count: 0,
        removed_ids: Vec::new(),
        unchanged_count: 0,
        edit_start,
        delta,
    };

    if delta == RationalTime::ZERO {
        report.unchanged_count = track.len();
        return Ok(report);
    }

    if delta.is_positive() {
        apply_ripple_insert(track, edit_start, delta, &mut report)?;
    } else {
        let del_len = RationalTime::ZERO.checked_sub(delta)?;
        let del_end = edit_start.checked_add(del_len)?;
        apply_ripple_delete(track, edit_start, del_end, del_len, &mut report)?;
    }

    Ok(report)
}

fn apply_ripple_insert(
    track: &mut MarkerTrack,
    edit_start: RationalTime,
    delta: RationalTime,
    report: &mut RippleShiftReport,
) -> ApiResult<()> {
    // Stage updated markers first so any arithmetic overflow leaves `track` untouched.
    let mut staged = Vec::with_capacity(track.len());
    for (id, marker) in track.markers_mut().iter() {
        let mut updated = marker.clone();
        match updated.end()? {
            None => {
                if updated.position >= edit_start {
                    updated.position = updated.position.checked_add(delta)?;
                    report.shifted_count += 1;
                } else {
                    report.unchanged_count += 1;
                }
            }
            Some(end) => {
                if end <= edit_start {
                    report.unchanged_count += 1;
                } else if updated.position < edit_start {
                    let dur = updated.duration.unwrap_or(RationalTime::ZERO);
                    updated.duration = Some(dur.checked_add(delta)?);
                    report.extended_count += 1;
                } else {
                    updated.position = updated.position.checked_add(delta)?;
                    report.shifted_count += 1;
                }
            }
        }
        staged.push((id.clone(), updated));
    }

    let map = track.markers_mut();
    for (id, updated) in staged {
        map.insert(id, updated);
    }
    Ok(())
}

fn apply_ripple_delete(
    track: &mut MarkerTrack,
    del_start: RationalTime,
    del_end: RationalTime,
    del_len: RationalTime,
    report: &mut RippleShiftReport,
) -> ApiResult<()> {
    let mut updates: Vec<(String, TimelineMarker)> = Vec::new();
    let mut removals: Vec<String> = Vec::new();

    for (id, marker) in track.markers_mut().iter() {
        let mut updated = marker.clone();
        match updated.end()? {
            None => {
                if updated.position < del_start {
                    report.unchanged_count += 1;
                } else if updated.position < del_end {
                    removals.push(id.clone());
                } else {
                    updated.position = updated.position.checked_sub(del_len)?;
                    report.shifted_count += 1;
                    updates.push((id.clone(), updated));
                }
            }
            Some(end) => {
                let start = updated.position;
                if end <= del_start {
                    // Case 1: entirely before deleted range.
                    report.unchanged_count += 1;
                } else if start < del_start && end <= del_end {
                    // Case 2: straddling left edge — shorten tail.
                    updated.duration = Some(del_start.checked_sub(start)?);
                    report.shortened_count += 1;
                    updates.push((id.clone(), updated));
                } else if start >= del_start && end <= del_end {
                    // Case 3: fully contained — remove.
                    removals.push(id.clone());
                } else if start < del_start && end > del_end {
                    // Case 4: spanning entire deleted range — shorten by del_len.
                    let orig_dur = end.checked_sub(start)?;
                    updated.duration = Some(orig_dur.checked_sub(del_len)?);
                    report.shortened_count += 1;
                    updates.push((id.clone(), updated));
                } else if start < del_end && end > del_end {
                    // Case 5: straddling right edge — pull start to del_start and shorten.
                    updated.position = del_start;
                    updated.duration = Some(end.checked_sub(del_end)?);
                    report.shortened_count += 1;
                    updates.push((id.clone(), updated));
                } else {
                    // Case 6: entirely after deleted range — shift left by del_len.
                    updated.position = start.checked_sub(del_len)?;
                    report.shifted_count += 1;
                    updates.push((id.clone(), updated));
                }
            }
        }
    }

    removals.sort();
    let map = track.markers_mut();
    for id in &removals {
        map.remove(id);
    }
    for (id, updated) in updates {
        map.insert(id, updated);
    }
    report.removed_ids = removals;
    Ok(())
}

/// Executes an atomic [`MarkerCommand`] on `engine`, participating in grouped Undo/Redo.
pub fn execute_marker_command(
    engine: &mut TimelineEngine,
    cmd: MarkerCommand,
) -> ApiResult<CommandReceipt> {
    match cmd {
        MarkerCommand::Add(marker) => {
            engine.apply_mutation("add_marker", |s| s.markers.add(marker))
        }
        MarkerCommand::Update(marker) => {
            engine.apply_mutation("update_marker", |s| s.markers.update(marker))
        }
        MarkerCommand::Remove { id } => engine.apply_mutation("remove_marker", |s| {
            let _ = s.markers.remove(&id)?;
            Ok(())
        }),
        MarkerCommand::RippleEdit { edit_start, delta } => {
            engine.apply_mutation("ripple_edit_markers", |s| {
                let _ = apply_ripple_edit(&mut s.markers, edit_start, delta)?;
                Ok(())
            })
        }
        MarkerCommand::Clear => engine.apply_mutation("clear_markers", |s| {
            s.markers.clear();
            Ok(())
        }),
    }
}

/// Floors a non-negative [`RationalTime`] to integer seconds without float rounding.
#[inline]
fn floor_seconds(t: RationalTime) -> i64 {
    let q = i128::from(t.num()) / i128::from(t.den());
    i64::try_from(q).unwrap_or(0).max(0)
}

/// Formats integer seconds as `MM:SS` (`< 1h`) or `HH:MM:SS` (`>= 1h`).
#[must_use]
fn format_youtube_timestamp(total_secs: i64) -> String {
    let s = total_secs.max(0);
    let hours = s / 3_600;
    let mins = (s % 3_600) / 60;
    let secs = s % 60;
    if hours > 0 {
        format!("{hours:02}:{mins:02}:{secs:02}")
    } else {
        format!("{mins:02}:{secs:02}")
    }
}

/// Generates YouTube/podcast chapters from [`MarkerCategory::Chapter`] markers and
/// validates strict YouTube rules (`>= 3` chapters, `00:00` start, `>= 10s` spacing).
#[must_use]
pub fn generate_chapters(track: &MarkerTrack) -> ChapterExportReport {
    let entries: Vec<ChapterEntry> = track
        .list_sorted()
        .into_iter()
        .filter(|m| m.category == MarkerCategory::Chapter)
        .map(|m| {
            let start_seconds = floor_seconds(m.position);
            ChapterEntry {
                marker_id: m.id.clone(),
                title: m.label.clone(),
                start: m.position,
                start_seconds,
                formatted_timestamp: format_youtube_timestamp(start_seconds),
            }
        })
        .collect();

    let mut issues = Vec::new();
    if entries.len() < MIN_YOUTUBE_CHAPTERS {
        issues.push(format!(
            "found {} chapters; YouTube requires at least {MIN_YOUTUBE_CHAPTERS}",
            entries.len()
        ));
    }
    if let Some(first) = entries.first()
        && first.start_seconds != 0
    {
        issues.push(format!(
            "first chapter '{}' starts at {} instead of 00:00",
            first.title, first.formatted_timestamp
        ));
    }
    for pair in entries.windows(2) {
        let gap = pair[1].start_seconds - pair[0].start_seconds;
        if gap < MIN_CHAPTER_SPACING_SECS {
            issues.push(format!(
                "spacing between '{}' ({}) and '{}' ({}) is {gap}s (< {MIN_CHAPTER_SPACING_SECS}s)",
                pair[0].title,
                pair[0].formatted_timestamp,
                pair[1].title,
                pair[1].formatted_timestamp
            ));
        }
    }

    let mut youtube_text = String::new();
    for entry in &entries {
        let _ = writeln!(youtube_text, "{} {}", entry.formatted_timestamp, entry.title);
    }

    ChapterExportReport {
        entries,
        valid_youtube: issues.is_empty(),
        issues,
        youtube_text,
    }
}

/// Escapes a CSV field per RFC 4180 when containing commas, quotes, or newlines.
fn csv_escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_owned()
    }
}

/// Exports a [`ChapterExportReport`] as an RFC 4180 CSV document.
#[must_use]
pub fn export_chapters_csv(report: &ChapterExportReport) -> String {
    let mut out = String::from("timestamp,seconds,title,marker_id\n");
    for entry in &report.entries {
        let _ = writeln!(
            out,
            "{},{},{},{}",
            entry.formatted_timestamp,
            entry.start_seconds,
            csv_escape(&entry.title),
            csv_escape(&entry.marker_id),
        );
    }
    out
}

/// Formats a [`RationalTime`] into non-drop-frame `HH:MM:SS:FF` EDL timecode using
/// exact integer rational arithmetic.
fn format_edl_timecode(pos: RationalTime, fps_num: i64, fps_den: i64) -> String {
    let safe_num = fps_num.max(1);
    let safe_den = fps_den.max(1);
    let nom_fps = ((i128::from(safe_num) + i128::from(safe_den) / 2) / i128::from(safe_den))
        .max(1);
    let total_frames = ((i128::from(pos.num()) * i128::from(safe_num))
        / (i128::from(pos.den()) * i128::from(safe_den)))
    .max(0);
    let ff = total_frames % nom_fps;
    let total_secs = total_frames / nom_fps;
    let ss = total_secs % 60;
    let total_mins = total_secs / 60;
    let mm = total_mins % 60;
    let hh = total_mins / 60;
    format!("{hh:02}:{mm:02}:{ss:02}:{ff:02}")
}

/// Exports all markers sorted by position as CMX3600-compatible `* LOC:` EDL note lines.
#[must_use]
pub fn export_markers_edl_notes(track: &MarkerTrack, fps_num: i64, fps_den: i64) -> String {
    let mut out = String::new();
    for m in track.list_sorted() {
        let tc = format_edl_timecode(m.position, fps_num, fps_den);
        let note_part = if m.note.is_empty() {
            String::new()
        } else {
            format!(" | {}", m.note.replace('\n', " "))
        };
        let _ = writeln!(
            out,
            "* LOC: {tc} {} {}{note_part}",
            m.color.edl_name(),
            m.label.replace('\n', " "),
        );
    }
    out
}
