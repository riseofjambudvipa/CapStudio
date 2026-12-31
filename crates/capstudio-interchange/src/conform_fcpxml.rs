// SPDX-License-Identifier: Apache-2.0

//! FCPXML 1.11-1.13 `<timeMap>`, `<conform-rate>`, and `role="..."` lane XML
//! serialization and parsing for [`ConformClip`].

use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, Event};
use quick_xml::{Reader, Writer};

use crate::conform_effects::{
    AudioRoleLane, ConformClip, ConformReport, ConformSeverity, SUPPORTED_FCPXML_VERSIONS,
    TimeEffect,
};
use crate::error::{InterchangeError, Result};

/// Serializes a [`ConformClip`] to FCPXML 1.11-1.13 XML with `<timeMap>`, `<conform-rate>`,
/// and `role="..."` / `lane="..."` attributes.
pub fn export_fcpxml_conform(
    clip: &ConformClip,
    version: &str,
) -> Result<(String, ConformReport)> {
    if !SUPPORTED_FCPXML_VERSIONS.contains(&version) {
        return Err(InterchangeError::FcpxmlParse(format!(
            "unsupported FCPXML conform version `{version}` (supported: 1.11, 1.12, 1.13)"
        )));
    }
    clip.validate()?;
    let mut report = ConformReport::default();
    let mut writer = Writer::new_with_indent(Vec::new(), ' ', 2);
    writer.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;

    let mut root = BytesStart::new("fcpxml");
    root.push_attribute(("version", version));
    writer.write_event(Event::Start(root))?;
    write_fcpxml_clip(&mut writer, clip, &mut report)?;
    writer.write_event(Event::End(BytesEnd::new("fcpxml")))?;

    let xml = String::from_utf8(writer.into_inner())?;
    Ok((xml, report))
}

fn write_fcpxml_clip(
    writer: &mut Writer<Vec<u8>>,
    clip: &ConformClip,
    report: &mut ConformReport,
) -> Result<()> {
    let mut elem = BytesStart::new("clip");
    let dur_str = format!("{}f", clip.duration_frames);
    let fps_str = format!("{}", clip.fps);
    elem.push_attribute(("name", clip.name.as_str()));
    elem.push_attribute(("duration", dur_str.as_str()));
    elem.push_attribute(("fps", fps_str.as_str()));
    if let Some(role) = clip.audio_role {
        let lane_str = role.lane().to_string();
        elem.push_attribute(("role", role.role_name()));
        elem.push_attribute(("lane", lane_str.as_str()));
    }
    writer.write_event(Event::Start(elem))?;

    if clip.effects.len() > 1 {
        report.push(
            ConformSeverity::Warning,
            "FCPXML_MULTI_TIME_EFFECT",
            &clip.name,
            "Multiple time effects on a single clip emitted as sequential <timeMap> nodes",
        );
    }

    for effect in &clip.effects {
        write_fcpxml_effect(writer, clip, effect)?;
    }
    for child in &clip.nested_children {
        write_fcpxml_clip(writer, child, report)?;
    }

    writer.write_event(Event::End(BytesEnd::new("clip")))?;
    Ok(())
}

fn write_fcpxml_effect(
    writer: &mut Writer<Vec<u8>>,
    clip: &ConformClip,
    effect: &TimeEffect,
) -> Result<()> {
    match *effect {
        TimeEffect::LinearTimeWarp { time_scalar } => {
            let mut cr = BytesStart::new("conform-rate");
            let rate_str = format!("{}", clip.fps);
            cr.push_attribute(("srcFrameRate", rate_str.as_str()));
            cr.push_attribute(("scaleEnabled", "1"));
            writer.write_event(Event::Empty(cr))?;

            let mut tm = BytesStart::new("timeMap");
            tm.push_attribute(("kind", "linear"));
            writer.write_event(Event::Start(tm))?;

            write_timept(writer, "0s", "0s", "linear")?;
            let out_sec = clip.duration_frames as f64 / clip.fps;
            let src_sec = out_sec * time_scalar;
            write_timept(writer, &format!("{out_sec}s"), &format!("{src_sec}s"), "linear")?;

            writer.write_event(Event::End(BytesEnd::new("timeMap")))?;
        }
        TimeEffect::FreezeFrame { hold_frames } => {
            let mut tm = BytesStart::new("timeMap");
            tm.push_attribute(("kind", "freeze"));
            writer.write_event(Event::Start(tm))?;

            write_timept(writer, "0s", "0s", "linear")?;
            write_timept(writer, &format!("{hold_frames}f"), "0s", "linear")?;

            writer.write_event(Event::End(BytesEnd::new("timeMap")))?;
        }
    }
    Ok(())
}

fn write_timept(
    writer: &mut Writer<Vec<u8>>,
    time: &str,
    value: &str,
    interp: &str,
) -> Result<()> {
    let mut pt = BytesStart::new("timept");
    pt.push_attribute(("time", time));
    pt.push_attribute(("value", value));
    pt.push_attribute(("interp", interp));
    writer.write_event(Event::Empty(pt))?;
    Ok(())
}

/// Parses an FCPXML 1.11-1.13 conform XML snippet (`<fcpxml>` -> `<clip>` with `<timeMap>`,
/// `<conform-rate>`, `role`, `lane`, and nested `<clip>` compounds).
pub fn import_fcpxml_conform(xml_text: &str) -> Result<(ConformClip, ConformReport)> {
    const MAX_FCPXML_BYTES: usize = 16 * 1024 * 1024;
    const MAX_CONFORM_DEPTH: usize = 32;
    if xml_text.len() > MAX_FCPXML_BYTES {
        return Err(InterchangeError::FcpxmlParse("FCPXML input exceeds 16 MiB cap".into()));
    }
    let xml_bytes = xml_text.as_bytes();
    let has_icase = |pat: &[u8]| xml_bytes.windows(pat.len()).any(|w| w.eq_ignore_ascii_case(pat));
    if xml_text.contains('\0') || has_icase(b"<!ENTITY") || has_icase(b"<!DOCTYPE") {
        return Err(InterchangeError::FcpxmlParse("forbidden NUL or DTD/ENTITY declaration in FCPXML".into()));
    }
    let mut reader = Reader::from_str(xml_text);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut report = ConformReport::default();
    let mut saw_root = false;
    let mut stack: Vec<ConformClip> = Vec::new();
    let mut root_clip: Option<ConformClip> = None;
    let mut in_timemap = false;
    let mut timemap_points: Vec<(String, String, String)> = Vec::new();

    loop {
        match reader.read_event_into(&mut buf)? {
            Event::Start(e) => {
                let tag = e.name().as_ref().to_owned();
                match tag.as_str() {
                    "fcpxml" => {
                        let ver = attr_value(&e, "version")?.ok_or_else(|| {
                            InterchangeError::FcpxmlParse("missing <fcpxml version>".into())
                        })?;
                        if !SUPPORTED_FCPXML_VERSIONS.contains(&ver.as_str()) {
                            return Err(InterchangeError::FcpxmlParse(format!(
                                "unsupported FCPXML version `{ver}`"
                            )));
                        }
                        saw_root = true;
                    }
                    "clip" => {
                        if !saw_root {
                            return Err(InterchangeError::FcpxmlParse(
                                "<clip> appeared outside <fcpxml>".into(),
                            ));
                        }
                        if stack.len() >= MAX_CONFORM_DEPTH {
                            return Err(InterchangeError::FcpxmlParse("FCPXML clip nesting exceeds max depth".into()));
                        }
                        stack.push(parse_clip_start(&e, &mut report)?);
                    }
                    "timeMap" => {
                        if in_timemap {
                            return Err(InterchangeError::FcpxmlParse(
                                "nested <timeMap> is not allowed".into(),
                            ));
                        }
                        in_timemap = true;
                        timemap_points.clear();
                    }
                    other => {
                        if let Some(current) = stack.last() {
                            report.push(
                                ConformSeverity::LossyDrop,
                                "FCPXML_UNSUPPORTED_ELEMENT",
                                &current.name,
                                format!("Unsupported FCPXML element `<{other}>` was skipped"),
                            );
                        }
                    }
                }
            }
            Event::Empty(e) => {
                let tag = e.name().as_ref().to_owned();
                match tag.as_str() {
                    "timept" if in_timemap => {
                        const MAX_TIMEMAP_POINTS: usize = 4_096;
                        if timemap_points.len() >= MAX_TIMEMAP_POINTS {
                            return Err(InterchangeError::FcpxmlParse("FCPXML <timeMap> exceeds 4096 timept cap".into()));
                        }
                        let time = attr_value(&e, "time")?.unwrap_or_default();
                        let value = attr_value(&e, "value")?.unwrap_or_default();
                        let interp = attr_value(&e, "interp")?.unwrap_or_else(|| "linear".into());
                        timemap_points.push((time, value, interp));
                    }
                    "conform-rate" => {}
                    other => {
                        if let Some(current) = stack.last() {
                            report.push(
                                ConformSeverity::LossyDrop,
                                "FCPXML_UNSUPPORTED_ELEMENT",
                                &current.name,
                                format!("Unsupported FCPXML element `<{other}/>` was skipped"),
                            );
                        }
                    }
                }
            }
            Event::End(e) => {
                let tag = e.name().as_ref().to_owned();
                match tag.as_str() {
                    "timeMap" => {
                        if !in_timemap {
                            return Err(InterchangeError::FcpxmlParse(
                                "unmatched </timeMap>".into(),
                            ));
                        }
                        in_timemap = false;
                        let current = stack.last_mut().ok_or_else(|| {
                            InterchangeError::FcpxmlParse("<timeMap> outside <clip>".into())
                        })?;
                        let effect =
                            decode_timemap_points(&timemap_points, &current.name, &mut report)?;
                        timemap_points.clear();
                        current.effects.push(effect);
                    }
                    "clip" => {
                        let finished = stack.pop().ok_or_else(|| {
                            InterchangeError::FcpxmlParse("unmatched </clip>".into())
                        })?;
                        if let Some(parent) = stack.last_mut() {
                            parent.nested_children.push(finished);
                        } else {
                            root_clip = Some(finished);
                        }
                    }
                    _ => {}
                }
            }
            Event::DocType(_) => {
                return Err(InterchangeError::FcpxmlParse("DOCTYPE is forbidden in FCPXML".into()));
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }

    if !saw_root || !stack.is_empty() {
        return Err(InterchangeError::FcpxmlParse(
            "corrupt or incomplete FCPXML conform document".into(),
        ));
    }
    let clip = root_clip.ok_or_else(|| {
        InterchangeError::FcpxmlParse("FCPXML document contained no <clip>".into())
    })?;
    clip.validate()?;
    Ok((clip, report))
}

fn attr_value(e: &BytesStart<'_>, key: &str) -> Result<Option<String>> {
    for attr in e.attributes() {
        let a = attr?;
        if a.key.as_ref() == key {
            return Ok(Some(a.normalized_value(quick_xml::XmlVersion::default())?.into_owned()));
        }
    }
    Ok(None)
}

fn parse_clip_start(e: &BytesStart<'_>, report: &mut ConformReport) -> Result<ConformClip> {
    let name = attr_value(e, "name")?.unwrap_or_default();
    let dur_raw = attr_value(e, "duration")?
        .ok_or_else(|| InterchangeError::FcpxmlParse("missing <clip duration>".into()))?;
    let duration_frames: u64 = dur_raw
        .strip_suffix('f')
        .ok_or_else(|| InterchangeError::InvalidRationalTime(format!("invalid duration {dur_raw}")))?
        .parse()
        .map_err(|_| InterchangeError::InvalidRationalTime(format!("invalid duration {dur_raw}")))?;
    let fps: f64 = attr_value(e, "fps")?
        .ok_or_else(|| InterchangeError::FcpxmlParse("missing <clip fps>".into()))?
        .parse()
        .map_err(|_| InterchangeError::InvalidRationalTime("invalid <clip fps>".into()))?;

    let audio_role = match attr_value(e, "role")? {
        Some(role_str) => {
            let lane: i32 = match attr_value(e, "lane")? {
                Some(l) => l.parse().map_err(|_| {
                    InterchangeError::FcpxmlParse(format!("invalid lane attribute `{l}`"))
                })?,
                None => 0,
            };
            match AudioRoleLane::from_role_and_lane(&role_str, lane) {
                Some(parsed) => Some(parsed),
                None => {
                    report.push(
                        ConformSeverity::Warning,
                        "FCPXML_UNKNOWN_AUDIO_ROLE",
                        &name,
                        format!("Unrecognized FCPXML role `{role_str}` was omitted"),
                    );
                    None
                }
            }
        }
        None => None,
    };

    Ok(ConformClip {
        name,
        duration_frames,
        fps,
        effects: Vec::new(),
        audio_role,
        nested_children: Vec::new(),
    })
}

fn decode_timemap_points(
    points: &[(String, String, String)],
    clip_name: &str,
    report: &mut ConformReport,
) -> Result<TimeEffect> {
    if points.len() < 2 {
        return Err(InterchangeError::FcpxmlParse(
            "<timeMap> requires at least 2 <timept> entries".into(),
        ));
    }
    if points.iter().any(|(_, _, interp)| interp != "linear") {
        report.push(
            ConformSeverity::Warning,
            "FCPXML_NONLINEAR_TIMEMAP",
            clip_name,
            "Non-linear <timept interp> curve was conformed to linear approximation",
        );
    }

    let (t1, v1, _) = &points[1];
    if v1 == "0s" && t1.ends_with('f') {
        let hold_frames: u64 = t1
            .strip_suffix('f')
            .unwrap_or("")
            .parse()
            .map_err(|_| InterchangeError::InvalidRationalTime(format!("invalid hold {t1}")))?;
        return TimeEffect::freeze_frame(hold_frames);
    }

    let out_sec = parse_seconds_attr(t1)?;
    let src_sec = parse_seconds_attr(v1)?;
    if !out_sec.is_finite() || out_sec <= 0.0 {
        return Err(InterchangeError::InvalidRationalTime(format!(
            "invalid <timept time> `{t1}`"
        )));
    }
    TimeEffect::linear_time_warp(src_sec / out_sec)
}

fn parse_seconds_attr(raw: &str) -> Result<f64> {
    let s = raw
        .trim()
        .strip_suffix('s')
        .ok_or_else(|| InterchangeError::InvalidRationalTime(format!("expected seconds: {raw}")))?;
    if let Some((n, d)) = s.split_once('/') {
        let num: f64 = n
            .parse()
            .map_err(|_| InterchangeError::InvalidRationalTime(raw.to_owned()))?;
        let den: f64 = d
            .parse()
            .map_err(|_| InterchangeError::InvalidRationalTime(raw.to_owned()))?;
        if !den.is_finite() || den <= 0.0 {
            return Err(InterchangeError::InvalidRationalTime(raw.to_owned()));
        }
        Ok(num / den)
    } else {
        s.parse::<f64>()
            .map_err(|_| InterchangeError::InvalidRationalTime(raw.to_owned()))
    }
}
