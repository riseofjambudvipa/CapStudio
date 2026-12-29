// SPDX-License-Identifier: Apache-2.0

//! Bidirectional CMX 3600 EDL parser/emitter with ASC CDL (`ASC_SOP`/`ASC_SAT`),
//! variable speed (`M2`), and FCPXML 1.14 metadata bridge.

use quick_xml::Writer;
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};
use serde::{Deserialize, Serialize};
use std::io::Cursor;

use crate::error::{InterchangeError, Result};
use crate::timecode::{Timebase, Timecode};

/// Maximum valid CMX 3600 event number.
const MAX_EDL_EVENT_NUMBER: u16 = 999;

/// ASC Color Decision List (CDL) parameters attached to an EDL event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EdlAscCdl {
    /// Per-channel RGB slope values (`>= 0.0`, finite).
    pub slope: [f64; 3],
    /// Per-channel RGB offset values (finite).
    pub offset: [f64; 3],
    /// Per-channel RGB power values (`> 0.0`, finite).
    pub power: [f64; 3],
    /// Optional saturation value (`>= 0.0`, finite).
    pub saturation: Option<f64>,
}

impl Default for EdlAscCdl {
    fn default() -> Self {
        Self { slope: [1.0, 1.0, 1.0], offset: [0.0, 0.0, 0.0], power: [1.0, 1.0, 1.0], saturation: None }
    }
}

/// Edit transition type for a CMX 3600 EDL event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdlTransition {
    /// Hard cut (`C`).
    Cut,
    /// Cross dissolve (`D <frames>`).
    Dissolve {
        /// Dissolve duration in frames (must be `> 0`).
        duration_frames: u32,
    },
}

/// CMX 3600 `M2` dynamic speed / motion-memory directive.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EdlM2Speed {
    /// Reel identifier associated with the speed effect.
    pub reel: String,
    /// Playback speed in frames per second (finite, non-zero).
    pub fps: f64,
    /// Source timecode at the start of the speed change.
    pub source_in_tc: String,
}

/// Single edit event in a CMX 3600 Edit Decision List.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EdlEvent {
    /// One-based event number (`1..=999`).
    pub event_number: u16,
    /// Source reel/tape identifier.
    pub reel: String,
    /// Track channel selector (e.g., `V`, `A`, `AA`, `AA/V`).
    pub track: String,
    /// Edit transition (`C` or `D <frames>`).
    pub transition: EdlTransition,
    /// Source in-point SMPTE timecode.
    pub src_in: String,
    /// Source out-point SMPTE timecode.
    pub src_out: String,
    /// Record (timeline) in-point SMPTE timecode.
    pub rec_in: String,
    /// Record (timeline) out-point SMPTE timecode.
    pub rec_out: String,
    /// Optional clip name from `* FROM CLIP NAME:`.
    pub clip_name: Option<String>,
    /// Optional ASC CDL grade from `* ASC_SOP` / `* ASC_SAT`.
    pub asc_cdl: Option<EdlAscCdl>,
    /// Optional variable speed directive from `M2`.
    pub m2_speed: Option<EdlM2Speed>,
}

/// Parsed CMX 3600 Edit Decision List document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cmx3600Edl {
    /// Title from the `TITLE:` header line.
    pub title: String,
    /// Whether the list uses drop-frame counting (`FCM: DROP FRAME`).
    pub drop_frame: bool,
    /// Exact rational timebase used to validate event timecodes.
    pub timebase: Timebase,
    /// Ordered list of edit events.
    pub events: Vec<EdlEvent>,
}

/// Parses a CMX 3600 EDL text payload into a validated [`Cmx3600Edl`].
pub fn parse_cmx3600_edl(input: &str, timebase: Timebase) -> Result<Cmx3600Edl> {
    if input.len() > 16 * 1024 * 1024 {
        return Err(edl_err("EDL input exceeds 16 MiB cap".to_owned()));
    }
    let mut title = String::new();
    let mut drop_frame = false;
    let mut events: Vec<EdlEvent> = Vec::new();

    for (line_idx, raw_line) in input.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let line_no = line_idx + 1;

        if let Some(rest) = line.strip_prefix("TITLE:") {
            title = rest.trim().to_owned();
        } else if let Some(rest) = line.strip_prefix("FCM:") {
            match rest.trim() {
                "DROP FRAME" => {
                    if !timebase.supports_drop_frame() {
                        return Err(InterchangeError::UnsupportedDropFrame { timebase: timebase.to_string() });
                    }
                    drop_frame = true;
                }
                "NON-DROP FRAME" => drop_frame = false,
                mode => return Err(edl_err(format!("line {line_no}: unknown FCM mode '{mode}'"))),
            }
        } else if let Some(rest) = line.strip_prefix("M2") {
            let ev = events.last_mut().ok_or_else(|| edl_err(format!("line {line_no}: M2 without event")))?;
            ev.m2_speed = Some(parse_m2_line(rest, timebase, line_no)?);
        } else if let Some(rest) = line.strip_prefix('*') {
            parse_comment_line(rest.trim(), &mut events, line_no)?;
        } else if starts_with_event_number(line) {
            if events.len() >= 100_000 {
                return Err(edl_err("EDL exceeds 100,000 event cap".to_owned()));
            }
            events.push(parse_event_line(line, timebase, line_no)?);
        } else {
            return Err(edl_err(format!("line {line_no}: unrecognized EDL line '{line}'")));
        }
    }

    if events.is_empty() {
        return Err(edl_err("EDL contains no edit events".to_owned()));
    }
    Ok(Cmx3600Edl { title, drop_frame, timebase: timebase.reduced(), events })
}

/// Serializes a [`Cmx3600Edl`] into canonical CMX 3600 EDL text.
pub fn emit_cmx3600_edl(edl: &Cmx3600Edl) -> Result<String> {
    validate_edl(edl)?;
    let mut out = format!("TITLE: {}\n", edl.title);
    out.push_str(if edl.drop_frame { "FCM: DROP FRAME\n\n" } else { "FCM: NON-DROP FRAME\n\n" });

    for ev in &edl.events {
        let trans = match ev.transition {
            EdlTransition::Cut => "C       ".to_owned(),
            EdlTransition::Dissolve { duration_frames } => format!("D    {duration_frames:03}"),
        };
        out.push_str(&format!(
            "{:03}  {:<8} {:<5} {} {} {} {} {}\n",
            ev.event_number, ev.reel, ev.track, trans, ev.src_in, ev.src_out, ev.rec_in, ev.rec_out
        ));
        if let Some(m2) = &ev.m2_speed {
            out.push_str(&format!("M2   {} {} {}\n", m2.reel, m2.fps, m2.source_in_tc));
        }
        if let Some(name) = &ev.clip_name {
            out.push_str(&format!("* FROM CLIP NAME: {name}\n"));
        }
        if let Some(cdl) = &ev.asc_cdl {
            out.push_str(&format!("* ASC_SOP {}\n", format_sop(cdl)));
            if let Some(sat) = cdl.saturation {
                out.push_str(&format!("* ASC_SAT {sat}\n"));
            }
        }
    }
    Ok(out)
}

/// Emits an FCPXML `version="1.14"` metadata summary XML document bridging
/// CMX 3600 EDL events, ASC CDL grades, and `M2` speed metadata.
pub fn edl_to_fcpxml_114_metadata_note(edl: &Cmx3600Edl) -> Result<String> {
    validate_edl(edl)?;
    let mut writer = Writer::new_with_indent(Cursor::new(Vec::new()), ' ', 2);
    writer.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;
    writer.write_event(Event::DocType(BytesText::new("fcpxml")))?;

    let mut root = BytesStart::new("fcpxml");
    root.push_attribute(("version", "1.14"));
    writer.write_event(Event::Start(root))?;

    writer.write_event(Event::Start(BytesStart::new("resources")))?;
    let mut format = BytesStart::new("format");
    format.push_attribute(("id", "r1"));
    format.push_attribute(("frameDuration", edl.timebase.fcpxml_frame_duration().as_str()));
    writer.write_event(Event::Empty(format))?;
    writer.write_event(Event::End(BytesEnd::new("resources")))?;

    writer.write_event(Event::Start(BytesStart::new("library")))?;
    let mut event_el = BytesStart::new("event");
    event_el.push_attribute(("name", edl.title.as_str()));
    writer.write_event(Event::Start(event_el))?;

    for ev in &edl.events {
        let mut clip_el = BytesStart::new("clip");
        clip_el.push_attribute(("name", ev.clip_name.as_deref().unwrap_or(ev.reel.as_str())));
        clip_el.push_attribute(("format", "r1"));
        clip_el.push_attribute(("start", ev.src_in.as_str()));
        clip_el.push_attribute(("offset", ev.rec_in.as_str()));
        writer.write_event(Event::Start(clip_el))?;

        writer.write_event(Event::Start(BytesStart::new("metadata")))?;
        write_md(&mut writer, "cmx3600.event_number", &format!("{:03}", ev.event_number))?;
        write_md(&mut writer, "cmx3600.reel", &ev.reel)?;
        write_md(&mut writer, "cmx3600.track", &ev.track)?;
        let trans = match ev.transition {
            EdlTransition::Cut => "cut".to_owned(),
            EdlTransition::Dissolve { duration_frames } => format!("dissolve:{duration_frames}"),
        };
        write_md(&mut writer, "cmx3600.transition", &trans)?;
        if let Some(cdl) = &ev.asc_cdl {
            write_md(&mut writer, "asc.sop", &format_sop(cdl))?;
            if let Some(sat) = cdl.saturation {
                write_md(&mut writer, "asc.sat", &sat.to_string())?;
            }
        }
        if let Some(m2) = &ev.m2_speed {
            write_md(&mut writer, "m2.reel", &m2.reel)?;
            write_md(&mut writer, "m2.fps", &m2.fps.to_string())?;
            write_md(&mut writer, "m2.source_in_tc", &m2.source_in_tc)?;
        }
        writer.write_event(Event::End(BytesEnd::new("metadata")))?;
        writer.write_event(Event::End(BytesEnd::new("clip")))?;
    }

    writer.write_event(Event::End(BytesEnd::new("event")))?;
    writer.write_event(Event::End(BytesEnd::new("library")))?;
    writer.write_event(Event::End(BytesEnd::new("fcpxml")))?;
    Ok(String::from_utf8(writer.into_inner().into_inner())?)
}

fn parse_comment_line(comment: &str, events: &mut [EdlEvent], line_no: usize) -> Result<()> {
    if let Some(clip) = comment.strip_prefix("FROM CLIP NAME:") {
        let ev = events.last_mut().ok_or_else(|| edl_err(format!("line {line_no}: FROM CLIP NAME without event")))?;
        ev.clip_name = Some(clip.trim().to_owned());
    } else if let Some(sop_str) = comment.strip_prefix("ASC_SOP") {
        let (slope, offset, power) = parse_asc_sop(sop_str.trim(), line_no)?;
        validate_sop(slope, offset, power, line_no)?;
        let ev = events.last_mut().ok_or_else(|| edl_err(format!("line {line_no}: ASC_SOP without event")))?;
        let cdl = ev.asc_cdl.get_or_insert_with(EdlAscCdl::default);
        (cdl.slope, cdl.offset, cdl.power) = (slope, offset, power);
    } else if let Some(sat_str) = comment.strip_prefix("ASC_SAT") {
        let sat = parse_finite_f64(sat_str.trim(), "ASC_SAT", line_no)?;
        if sat < 0.0 {
            return Err(edl_err(format!("line {line_no}: ASC_SAT must be non-negative, got {sat}")));
        }
        let ev = events.last_mut().ok_or_else(|| edl_err(format!("line {line_no}: ASC_SAT without event")))?;
        ev.asc_cdl.get_or_insert_with(EdlAscCdl::default).saturation = Some(sat);
    }
    Ok(())
}

fn format_sop(cdl: &EdlAscCdl) -> String {
    format!(
        "({} {} {})({} {} {})({} {} {})",
        cdl.slope[0], cdl.slope[1], cdl.slope[2],
        cdl.offset[0], cdl.offset[1], cdl.offset[2],
        cdl.power[0], cdl.power[1], cdl.power[2],
    )
}

fn write_md(writer: &mut Writer<Cursor<Vec<u8>>>, key: &str, value: &str) -> Result<()> {
    let mut md = BytesStart::new("md");
    md.push_attribute(("key", key));
    md.push_attribute(("value", value));
    writer.write_event(Event::Empty(md))?;
    Ok(())
}

fn validate_edl(edl: &Cmx3600Edl) -> Result<()> {
    if edl.drop_frame && !edl.timebase.supports_drop_frame() {
        return Err(InterchangeError::UnsupportedDropFrame { timebase: edl.timebase.to_string() });
    }
    if edl.events.is_empty() {
        return Err(edl_err("cannot emit EDL with zero events".to_owned()));
    }
    for (idx, ev) in edl.events.iter().enumerate() {
        let pos = idx + 1;
        if ev.event_number == 0 || ev.event_number > MAX_EDL_EVENT_NUMBER {
            return Err(edl_err(format!("event #{pos}: event_number must be 1..=999, got {}", ev.event_number)));
        }
        if ev.reel.trim().is_empty() || ev.track.trim().is_empty() {
            return Err(edl_err(format!("event #{pos}: reel and track must be non-empty")));
        }
        if let EdlTransition::Dissolve { duration_frames: 0 } = ev.transition {
            return Err(edl_err(format!("event #{pos}: dissolve duration must be > 0")));
        }
        validate_tc_range(&ev.src_in, &ev.src_out, edl.timebase, "source", pos)?;
        validate_tc_range(&ev.rec_in, &ev.rec_out, edl.timebase, "record", pos)?;
        if let Some(cdl) = &ev.asc_cdl {
            validate_sop(cdl.slope, cdl.offset, cdl.power, pos)?;
            if let Some(sat) = cdl.saturation
                && (!sat.is_finite() || sat < 0.0)
            {
                return Err(edl_err(format!("event #{pos}: invalid ASC_SAT value {sat}")));
            }
        }
        if let Some(m2) = &ev.m2_speed {
            if m2.reel.trim().is_empty() || !m2.fps.is_finite() || m2.fps == 0.0 {
                return Err(edl_err(format!("event #{pos}: invalid M2 speed directive")));
            }
            Timecode::parse(&m2.source_in_tc, edl.timebase)?;
        }
    }
    Ok(())
}

fn parse_event_line(line: &str, timebase: Timebase, line_no: usize) -> Result<EdlEvent> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    if tokens.len() < 8 {
        return Err(edl_err(format!("line {line_no}: expected at least 8 tokens in event line")));
    }
    let event_number: u16 = tokens[0]
        .parse()
        .map_err(|_| edl_err(format!("line {line_no}: invalid event number '{}'", tokens[0])))?;
    if event_number == 0 || event_number > MAX_EDL_EVENT_NUMBER {
        return Err(edl_err(format!("line {line_no}: event number {event_number} out of range 1..=999")));
    }
    let (transition, tc_start) = match tokens[3] {
        "C" => (EdlTransition::Cut, 4),
        "D" if tokens.len() >= 9 => {
            let dur: u32 = tokens[4]
                .parse()
                .map_err(|_| edl_err(format!("line {line_no}: invalid dissolve duration '{}'", tokens[4])))?;
            if dur == 0 {
                return Err(edl_err(format!("line {line_no}: dissolve duration must be > 0")));
            }
            (EdlTransition::Dissolve { duration_frames: dur }, 5)
        }
        "D" => return Err(edl_err(format!("line {line_no}: dissolve event missing duration or timecodes"))),
        other => return Err(edl_err(format!("line {line_no}: unsupported transition '{other}'"))),
    };
    if tokens.len() < tc_start + 4 {
        return Err(edl_err(format!("line {line_no}: missing timecodes in event line")));
    }
    let (src_in, src_out) = (tokens[tc_start].to_owned(), tokens[tc_start + 1].to_owned());
    let (rec_in, rec_out) = (tokens[tc_start + 2].to_owned(), tokens[tc_start + 3].to_owned());
    validate_tc_range(&src_in, &src_out, timebase, "source", line_no)?;
    validate_tc_range(&rec_in, &rec_out, timebase, "record", line_no)?;

    Ok(EdlEvent {
        event_number,
        reel: tokens[1].to_owned(),
        track: tokens[2].to_owned(),
        transition,
        src_in, src_out, rec_in, rec_out,
        clip_name: None, asc_cdl: None, m2_speed: None,
    })
}

fn parse_m2_line(rest: &str, timebase: Timebase, line_no: usize) -> Result<EdlM2Speed> {
    let tokens: Vec<&str> = rest.split_whitespace().collect();
    if tokens.len() < 3 {
        return Err(edl_err(format!("line {line_no}: expected 'M2 <reel> <fps> <tc>'")));
    }
    let fps = parse_finite_f64(tokens[1], "M2 fps", line_no)?;
    if fps == 0.0 {
        return Err(edl_err(format!("line {line_no}: M2 fps must be non-zero")));
    }
    Timecode::parse(tokens[2], timebase)?;
    Ok(EdlM2Speed { reel: tokens[0].to_owned(), fps, source_in_tc: tokens[2].to_owned() })
}

fn parse_asc_sop(raw: &str, line_no: usize) -> Result<([f64; 3], [f64; 3], [f64; 3])> {
    let mut triplets = Vec::with_capacity(3);
    let mut rest = raw;
    for _ in 0..3 {
        let start = rest.find('(').ok_or_else(|| edl_err(format!("line {line_no}: malformed ASC_SOP '{raw}'")))?;
        let end = rest[start + 1..].find(')').ok_or_else(|| edl_err(format!("line {line_no}: unclosed '(' in ASC_SOP")))?;
        let nums: Vec<&str> = rest[start + 1..start + 1 + end].split_whitespace().collect();
        if nums.len() != 3 {
            return Err(edl_err(format!("line {line_no}: ASC_SOP group must have 3 floats")));
        }
        triplets.push([
            parse_finite_f64(nums[0], "ASC_SOP", line_no)?,
            parse_finite_f64(nums[1], "ASC_SOP", line_no)?,
            parse_finite_f64(nums[2], "ASC_SOP", line_no)?,
        ]);
        rest = &rest[start + 1 + end + 1..];
    }
    Ok((triplets[0], triplets[1], triplets[2]))
}

fn validate_sop(slope: [f64; 3], offset: [f64; 3], power: [f64; 3], ctx: usize) -> Result<()> {
    for (name, arr) in [("slope", slope), ("offset", offset), ("power", power)] {
        if arr.iter().any(|v| !v.is_finite()) {
            return Err(edl_err(format!("entry {ctx}: ASC_SOP {name} contains non-finite value")));
        }
    }
    if slope.iter().any(|&v| v < 0.0) {
        return Err(edl_err(format!("entry {ctx}: ASC_SOP slope must be >= 0.0")));
    }
    if power.iter().any(|&v| v <= 0.0) {
        return Err(edl_err(format!("entry {ctx}: ASC_SOP power must be > 0.0")));
    }
    Ok(())
}

fn validate_tc_range(tc_in: &str, tc_out: &str, timebase: Timebase, label: &str, ctx: usize) -> Result<()> {
    let start = Timecode::parse(tc_in, timebase)?;
    let end = Timecode::parse(tc_out, timebase)?;
    if end.to_frames() <= start.to_frames() {
        return Err(edl_err(format!("entry {ctx}: inverted {label} timecode range ({tc_in} -> {tc_out})")));
    }
    Ok(())
}

fn parse_finite_f64(raw: &str, field: &str, line_no: usize) -> Result<f64> {
    let val: f64 = raw.parse().map_err(|_| edl_err(format!("line {line_no}: invalid {field} float '{raw}'")))?;
    if !val.is_finite() {
        return Err(edl_err(format!("line {line_no}: non-finite {field} float '{raw}'")));
    }
    Ok(val)
}

fn starts_with_event_number(line: &str) -> bool {
    let bytes = line.as_bytes();
    bytes.len() >= 3 && bytes[0..3].iter().all(|b| b.is_ascii_digit())
}

fn edl_err(msg: String) -> InterchangeError {
    InterchangeError::FcpxmlParse(msg)
}
