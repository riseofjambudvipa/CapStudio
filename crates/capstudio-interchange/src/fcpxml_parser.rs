// SPDX-License-Identifier: Apache-2.0

//! Internal `quick-xml` parser for FCPXML 1.11 documents.

use std::collections::HashMap;

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::error::{InterchangeError, Result};
use crate::fcpxml::{
    AssetClip, AssetResource, AudioClip, AudioRole, ChapterMarker, FcpxmlDocument, FcpxmlMarker,
    FcpxmlTime, FormatResource, GapClip, MediaResource, RefClip, Resources, Sequence, SpineItem,
    TcFormat, TransitionClip,
};

type XmlReader<'a> = Reader<&'a [u8]>;
type AttrMap = HashMap<String, String>;
type ParsedChildren = (Vec<SpineItem>, Vec<FcpxmlMarker>, Vec<ChapterMarker>);

/// Maximum permitted byte length for an FCPXML document (`16 MiB`).
const MAX_FCPXML_BYTES: usize = 16 * 1024 * 1024;
/// Maximum permitted XML element nesting depth inside `<spine>` / clip trees.
const MAX_FCPXML_DEPTH: usize = 64;

fn precheck_fcpxml(xml: &str) -> Result<()> {
    if xml.len() > MAX_FCPXML_BYTES {
        return Err(InterchangeError::FcpxmlParse(format!(
            "FCPXML size {} exceeds limit of {MAX_FCPXML_BYTES} bytes",
            xml.len()
        )));
    }
    if xml.as_bytes().contains(&0) {
        return Err(InterchangeError::FcpxmlParse(
            "NUL byte forbidden in FCPXML".to_owned(),
        ));
    }
    let up = xml.to_ascii_uppercase();
    if up.contains("<!ENTITY") || (up.contains("<!DOCTYPE") && up.contains('[')) {
        return Err(InterchangeError::FcpxmlParse(
            "DTD internal subset or ENTITY declaration forbidden".to_owned(),
        ));
    }
    Ok(())
}

pub(crate) fn parse_fcpxml(xml: &str) -> Result<FcpxmlDocument> {
    precheck_fcpxml(xml)?;
    let mut r = Reader::from_str(xml);
    r.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut version = String::new();
    let mut resources = Resources::default();
    let mut event_name = String::new();
    let mut project_name = String::new();
    let mut sequence: Option<Sequence> = None;

    loop {
        match r.read_event_into(&mut buf)? {
            Event::Start(e) => match e.name().as_ref() {
                "fcpxml" => version = req_attr(&read_attrs(&e, &r)?, "version", "fcpxml")?,
                "resources" => resources = parse_resources(&mut r)?,
                "event" => event_name = read_attrs(&e, &r)?.remove("name").unwrap_or_default(),
                "project" => {
                    project_name = read_attrs(&e, &r)?.remove("name").unwrap_or_default();
                }
                "sequence" => {
                    let a = read_attrs(&e, &r)?;
                    sequence = Some(parse_sequence(&mut r, &a, 0)?);
                }
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }

    if version.is_empty() {
        return Err(InterchangeError::FcpxmlParse(
            "missing <fcpxml> root element".to_owned(),
        ));
    }
    let sequence = sequence
        .ok_or_else(|| InterchangeError::FcpxmlParse("missing <sequence> in project".to_owned()))?;
    Ok(FcpxmlDocument {
        version,
        resources,
        event_name,
        project_name,
        sequence,
    })
}

fn read_attrs(e: &BytesStart<'_>, _r: &XmlReader<'_>) -> Result<AttrMap> {
    let mut map = HashMap::new();
    for attr in e.attributes() {
        let attr = attr?;
        let key = attr.key.as_ref().to_owned();
        let val = attr.normalized_value(quick_xml::XmlVersion::default())?.into_owned();
        map.insert(key, val);
    }
    Ok(map)
}

fn req_attr(a: &AttrMap, key: &str, tag: &str) -> Result<String> {
    a.get(key)
        .cloned()
        .ok_or_else(|| InterchangeError::FcpxmlParse(format!("missing '{key}' on <{tag}>")))
}

fn opt_lane(a: &AttrMap) -> Result<Option<i32>> {
    match a.get("lane") {
        Some(v) => v
            .parse::<i32>()
            .map(Some)
            .map_err(|_| InterchangeError::FcpxmlParse(format!("invalid lane: {v}"))),
        None => Ok(None),
    }
}

fn opt_time(a: &AttrMap, key: &str) -> Result<FcpxmlTime> {
    match a.get(key) {
        Some(v) => FcpxmlTime::parse(v),
        None => Ok(FcpxmlTime::zero()),
    }
}

fn parse_resources(r: &mut XmlReader<'_>) -> Result<Resources> {
    let mut res = Resources::default();
    let mut buf = Vec::new();
    loop {
        match r.read_event_into(&mut buf)? {
            Event::Empty(e) if e.name().as_ref() == "format" => {
                let a = read_attrs(&e, r)?;
                res.formats.push(FormatResource {
                    id: req_attr(&a, "id", "format")?,
                    name: a.get("name").cloned().unwrap_or_default(),
                    frame_duration: FcpxmlTime::parse(&req_attr(&a, "frameDuration", "format")?)?,
                    width: req_attr(&a, "width", "format")?
                        .parse()
                        .map_err(|_| InterchangeError::FcpxmlParse("invalid width".to_owned()))?,
                    height: req_attr(&a, "height", "format")?
                        .parse()
                        .map_err(|_| InterchangeError::FcpxmlParse("invalid height".to_owned()))?,
                });
            }
            Event::Start(e) if e.name().as_ref() == "asset" => {
                let a = read_attrs(&e, r)?;
                res.assets.push(parse_asset(r, &a)?);
            }
            Event::Start(e) if e.name().as_ref() == "media" => {
                let a = read_attrs(&e, r)?;
                res.media.push(parse_media(r, &a)?);
            }
            Event::End(e) if e.name().as_ref() == "resources" => break,
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(res)
}

fn parse_asset(r: &mut XmlReader<'_>, a: &AttrMap) -> Result<AssetResource> {
    let mut src = a.get("src").cloned().unwrap_or_default();
    let mut buf = Vec::new();
    loop {
        match r.read_event_into(&mut buf)? {
            Event::Empty(e) | Event::Start(e) if e.name().as_ref() == "media-rep" => {
                if let Some(s) = read_attrs(&e, r)?.remove("src") {
                    src = s;
                }
            }
            Event::End(e) if e.name().as_ref() == "asset" => break,
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(AssetResource {
        id: req_attr(a, "id", "asset")?,
        name: a.get("name").cloned().unwrap_or_default(),
        start: opt_time(a, "start")?,
        duration: FcpxmlTime::parse(&req_attr(a, "duration", "asset")?)?,
        has_video: a.get("hasVideo").is_some_and(|v| v == "1"),
        has_audio: a.get("hasAudio").is_some_and(|v| v == "1"),
        format_ref: a.get("format").cloned(),
        src,
    })
}

fn parse_media(r: &mut XmlReader<'_>, a: &AttrMap) -> Result<MediaResource> {
    let mut seq: Option<Sequence> = None;
    let mut buf = Vec::new();
    loop {
        match r.read_event_into(&mut buf)? {
            Event::Start(e) if e.name().as_ref() == "sequence" => {
                let sa = read_attrs(&e, r)?;
                seq = Some(parse_sequence(r, &sa, 1)?);
            }
            Event::End(e) if e.name().as_ref() == "media" => break,
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(MediaResource {
        id: req_attr(a, "id", "media")?,
        name: a.get("name").cloned().unwrap_or_default(),
        sequence: seq.ok_or_else(|| {
            InterchangeError::FcpxmlParse("missing <sequence> inside <media>".to_owned())
        })?,
    })
}

fn parse_sequence(r: &mut XmlReader<'_>, a: &AttrMap, depth: usize) -> Result<Sequence> {
    if depth > MAX_FCPXML_DEPTH {
        return Err(InterchangeError::FcpxmlParse(format!(
            "FCPXML nesting depth exceeds limit of {MAX_FCPXML_DEPTH}"
        )));
    }
    let mut spine = Vec::new();
    let mut buf = Vec::new();
    loop {
        match r.read_event_into(&mut buf)? {
            Event::Start(e) if e.name().as_ref() == "spine" => {
                spine = parse_spine_items(r, "spine", depth + 1)?.0;
            }
            Event::End(e) if e.name().as_ref() == "sequence" => break,
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(Sequence {
        format_ref: req_attr(a, "format", "sequence")?,
        duration: FcpxmlTime::parse(&req_attr(a, "duration", "sequence")?)?,
        tc_start: opt_time(a, "tcStart")?,
        tc_format: a
            .get("tcFormat")
            .map_or(Ok(TcFormat::Ndf), |v| TcFormat::parse(v))?,
        audio_layout: a.get("audioLayout").cloned(),
        audio_rate: a.get("audioRate").cloned(),
        spine,
    })
}

fn parse_spine_items(
    r: &mut XmlReader<'_>,
    end_tag: &str,
    depth: usize,
) -> Result<ParsedChildren> {
    if depth > MAX_FCPXML_DEPTH {
        return Err(InterchangeError::FcpxmlParse(format!(
            "FCPXML nesting depth exceeds limit of {MAX_FCPXML_DEPTH}"
        )));
    }
    let mut items = Vec::new();
    let mut markers = Vec::new();
    let mut chapters = Vec::new();
    let mut buf = Vec::new();
    loop {
        match r.read_event_into(&mut buf)? {
            Event::Start(e) => {
                let tag = e.name().as_ref().to_owned();
                let a = read_attrs(&e, r)?;
                let (children, m, cm) = parse_spine_items(r, &tag, depth + 1)?;
                if let Some(item) = build_item(&tag, &a, children, m, cm)? {
                    items.push(item);
                }
            }
            Event::Empty(e) => {
                let tag = e.name().as_ref().to_owned();
                let a = read_attrs(&e, r)?;
                match tag.as_str() {
                    "marker" => markers.push(FcpxmlMarker {
                        start: FcpxmlTime::parse(&req_attr(&a, "start", "marker")?)?,
                        duration: FcpxmlTime::parse(&req_attr(&a, "duration", "marker")?)?,
                        value: a.get("value").cloned().unwrap_or_default(),
                        note: a.get("note").cloned(),
                    }),
                    "chapter-marker" => chapters.push(ChapterMarker {
                        start: FcpxmlTime::parse(&req_attr(&a, "start", "chapter-marker")?)?,
                        duration: FcpxmlTime::parse(&req_attr(&a, "duration", "chapter-marker")?)?,
                        value: a.get("value").cloned().unwrap_or_default(),
                        poster_offset: opt_time(&a, "posterOffset")?,
                        note: a.get("note").cloned(),
                    }),
                    _ => {
                        if let Some(item) =
                            build_item(&tag, &a, Vec::new(), Vec::new(), Vec::new())?
                        {
                            items.push(item);
                        }
                    }
                }
            }
            Event::End(e) if e.name().as_ref() == end_tag => break,
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok((items, markers, chapters))
}

fn build_item(
    tag: &str,
    a: &AttrMap,
    lane_items: Vec<SpineItem>,
    markers: Vec<FcpxmlMarker>,
    chapter_markers: Vec<ChapterMarker>,
) -> Result<Option<SpineItem>> {
    let item = match tag {
        "asset-clip" => SpineItem::AssetClip(AssetClip {
            asset_ref: req_attr(a, "ref", "asset-clip")?,
            name: a.get("name").cloned().unwrap_or_default(),
            offset: opt_time(a, "offset")?,
            start: opt_time(a, "start")?,
            duration: FcpxmlTime::parse(&req_attr(a, "duration", "asset-clip")?)?,
            lane: opt_lane(a)?,
            tc_format: a.get("tcFormat").map(|v| TcFormat::parse(v)).transpose()?,
            lane_items,
            markers,
            chapter_markers,
        }),
        "gap" => SpineItem::Gap(GapClip {
            name: a.get("name").cloned().unwrap_or_default(),
            offset: opt_time(a, "offset")?,
            start: opt_time(a, "start")?,
            duration: FcpxmlTime::parse(&req_attr(a, "duration", "gap")?)?,
            lane_items,
            markers,
            chapter_markers,
        }),
        "ref-clip" => SpineItem::RefClip(RefClip {
            media_ref: req_attr(a, "ref", "ref-clip")?,
            name: a.get("name").cloned().unwrap_or_default(),
            offset: opt_time(a, "offset")?,
            start: opt_time(a, "start")?,
            duration: FcpxmlTime::parse(&req_attr(a, "duration", "ref-clip")?)?,
            lane: opt_lane(a)?,
            lane_items,
            markers,
            chapter_markers,
        }),
        "audio" => SpineItem::Audio(AudioClip {
            asset_ref: req_attr(a, "ref", "audio")?,
            name: a.get("name").cloned().unwrap_or_default(),
            offset: opt_time(a, "offset")?,
            start: opt_time(a, "start")?,
            duration: FcpxmlTime::parse(&req_attr(a, "duration", "audio")?)?,
            lane: opt_lane(a)?,
            role: AudioRole::parse(a.get("role").map_or("dialogue", String::as_str)),
            markers,
            chapter_markers,
        }),
        "transition" => SpineItem::Transition(TransitionClip {
            name: a.get("name").cloned().unwrap_or_default(),
            offset: opt_time(a, "offset")?,
            duration: FcpxmlTime::parse(&req_attr(a, "duration", "transition")?)?,
        }),
        _ => return Ok(None),
    };
    Ok(Some(item))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_excessive_nesting_depth_nul_and_entity_declarations() {
        let mut deep = String::from(
            r#"<fcpxml version="1.11"><resources/><library><event name="e"><project name="p"><sequence format="r1" duration="1s"><spine>"#,
        );
        for _ in 0..80 {
            deep.push_str("<gap duration=\"1s\">");
        }
        for _ in 0..80 {
            deep.push_str("</gap>");
        }
        deep.push_str("</spine></sequence></project></event></library></fcpxml>");
        let err = parse_fcpxml(&deep).unwrap_err();
        assert!(
            err.to_string().contains("nesting depth"),
            "unexpected error: {err}"
        );

        let nul_xml = "<fcpxml version=\"1.11\">\0</fcpxml>";
        assert!(parse_fcpxml(nul_xml).unwrap_err().to_string().contains("NUL"));

        let xxe_xml = r#"<!DOCTYPE fcpxml [<!ENTITY xxe "boom">]><fcpxml version="1.11"/>"#;
        assert!(
            parse_fcpxml(xxe_xml)
                .unwrap_err()
                .to_string()
                .contains("ENTITY")
        );
    }

    #[test]
    fn accepts_valid_bare_doctype_and_shallow_fcpxml() {
        let ok = r#"<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE fcpxml><fcpxml version="1.11"><resources/><library><event name="e"><project name="p"><sequence format="r1" duration="2s"><spine><gap duration="2s"/></spine></sequence></project></event></library></fcpxml>"#;
        let doc = parse_fcpxml(ok).expect("valid FCPXML with bare doctype should parse");
        assert_eq!(doc.version, "1.11");
        assert_eq!(doc.sequence.spine.len(), 1);
    }
}
