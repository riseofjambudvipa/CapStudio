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

pub(crate) fn parse_fcpxml(xml: &str) -> Result<FcpxmlDocument> {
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
                b"fcpxml" => version = req_attr(&read_attrs(&e, &r)?, "version", "fcpxml")?,
                b"resources" => resources = parse_resources(&mut r)?,
                b"event" => event_name = read_attrs(&e, &r)?.remove("name").unwrap_or_default(),
                b"project" => {
                    project_name = read_attrs(&e, &r)?.remove("name").unwrap_or_default();
                }
                b"sequence" => {
                    let a = read_attrs(&e, &r)?;
                    sequence = Some(parse_sequence(&mut r, &a)?);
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

fn read_attrs(e: &BytesStart<'_>, r: &XmlReader<'_>) -> Result<AttrMap> {
    let mut map = HashMap::new();
    for attr in e.attributes() {
        let attr = attr?;
        let key = std::str::from_utf8(attr.key.as_ref())
            .map_err(|err| InterchangeError::FcpxmlParse(err.to_string()))?
            .to_owned();
        let val = attr.decode_and_unescape_value(r.decoder())?.into_owned();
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
            Event::Empty(e) if e.name().as_ref() == b"format" => {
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
            Event::Start(e) if e.name().as_ref() == b"asset" => {
                let a = read_attrs(&e, r)?;
                res.assets.push(parse_asset(r, &a)?);
            }
            Event::Start(e) if e.name().as_ref() == b"media" => {
                let a = read_attrs(&e, r)?;
                res.media.push(parse_media(r, &a)?);
            }
            Event::End(e) if e.name().as_ref() == b"resources" => break,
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
            Event::Empty(e) | Event::Start(e) if e.name().as_ref() == b"media-rep" => {
                if let Some(s) = read_attrs(&e, r)?.remove("src") {
                    src = s;
                }
            }
            Event::End(e) if e.name().as_ref() == b"asset" => break,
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
            Event::Start(e) if e.name().as_ref() == b"sequence" => {
                let sa = read_attrs(&e, r)?;
                seq = Some(parse_sequence(r, &sa)?);
            }
            Event::End(e) if e.name().as_ref() == b"media" => break,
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

fn parse_sequence(r: &mut XmlReader<'_>, a: &AttrMap) -> Result<Sequence> {
    let mut spine = Vec::new();
    let mut buf = Vec::new();
    loop {
        match r.read_event_into(&mut buf)? {
            Event::Start(e) if e.name().as_ref() == b"spine" => {
                spine = parse_spine_items(r, b"spine")?.0;
            }
            Event::End(e) if e.name().as_ref() == b"sequence" => break,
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

fn parse_spine_items(r: &mut XmlReader<'_>, end_tag: &[u8]) -> Result<ParsedChildren> {
    let mut items = Vec::new();
    let mut markers = Vec::new();
    let mut chapters = Vec::new();
    let mut buf = Vec::new();
    loop {
        match r.read_event_into(&mut buf)? {
            Event::Start(e) => {
                let tag = e.name().as_ref().to_vec();
                let a = read_attrs(&e, r)?;
                let (children, m, cm) = parse_spine_items(r, &tag)?;
                if let Some(item) = build_item(&tag, &a, children, m, cm)? {
                    items.push(item);
                }
            }
            Event::Empty(e) => {
                let tag = e.name().as_ref().to_vec();
                let a = read_attrs(&e, r)?;
                match tag.as_slice() {
                    b"marker" => markers.push(FcpxmlMarker {
                        start: FcpxmlTime::parse(&req_attr(&a, "start", "marker")?)?,
                        duration: FcpxmlTime::parse(&req_attr(&a, "duration", "marker")?)?,
                        value: a.get("value").cloned().unwrap_or_default(),
                        note: a.get("note").cloned(),
                    }),
                    b"chapter-marker" => chapters.push(ChapterMarker {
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
    tag: &[u8],
    a: &AttrMap,
    lane_items: Vec<SpineItem>,
    markers: Vec<FcpxmlMarker>,
    chapter_markers: Vec<ChapterMarker>,
) -> Result<Option<SpineItem>> {
    let item = match tag {
        b"asset-clip" => SpineItem::AssetClip(AssetClip {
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
        b"gap" => SpineItem::Gap(GapClip {
            name: a.get("name").cloned().unwrap_or_default(),
            offset: opt_time(a, "offset")?,
            start: opt_time(a, "start")?,
            duration: FcpxmlTime::parse(&req_attr(a, "duration", "gap")?)?,
            lane_items,
            markers,
            chapter_markers,
        }),
        b"ref-clip" => SpineItem::RefClip(RefClip {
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
        b"audio" => SpineItem::Audio(AudioClip {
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
        b"transition" => SpineItem::Transition(TransitionClip {
            name: a.get("name").cloned().unwrap_or_default(),
            offset: opt_time(a, "offset")?,
            duration: FcpxmlTime::parse(&req_attr(a, "duration", "transition")?)?,
        }),
        _ => return Ok(None),
    };
    Ok(Some(item))
}
