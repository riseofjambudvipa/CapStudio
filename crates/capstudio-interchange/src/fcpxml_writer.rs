// SPDX-License-Identifier: Apache-2.0

//! Internal `quick-xml` serializer for FCPXML 1.11 documents.

use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, Event};
use quick_xml::Writer;

use crate::error::Result;
use crate::fcpxml::{
    ChapterMarker, FcpxmlDocument, FcpxmlMarker, Resources, Sequence, SpineItem,
};

pub(crate) fn write_fcpxml(doc: &FcpxmlDocument) -> Result<String> {
    let mut w = Writer::new_with_indent(Vec::new(), b' ', 2);
    w.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;
    let mut root = BytesStart::new("fcpxml");
    root.push_attribute(("version", doc.version.as_str()));
    w.write_event(Event::Start(root))?;

    write_resources(&mut w, &doc.resources)?;

    w.write_event(Event::Start(BytesStart::new("library")))?;
    let mut ev = BytesStart::new("event");
    ev.push_attribute(("name", doc.event_name.as_str()));
    w.write_event(Event::Start(ev))?;
    let mut proj = BytesStart::new("project");
    proj.push_attribute(("name", doc.project_name.as_str()));
    w.write_event(Event::Start(proj))?;

    write_sequence(&mut w, &doc.sequence)?;

    w.write_event(Event::End(BytesEnd::new("project")))?;
    w.write_event(Event::End(BytesEnd::new("event")))?;
    w.write_event(Event::End(BytesEnd::new("library")))?;
    w.write_event(Event::End(BytesEnd::new("fcpxml")))?;
    Ok(String::from_utf8(w.into_inner())?)
}

fn write_resources(w: &mut Writer<Vec<u8>>, res: &Resources) -> Result<()> {
    w.write_event(Event::Start(BytesStart::new("resources")))?;
    for fmt in &res.formats {
        let mut el = BytesStart::new("format");
        let (fd, width, height) = (
            fmt.frame_duration.to_string(),
            fmt.width.to_string(),
            fmt.height.to_string(),
        );
        el.push_attribute(("id", fmt.id.as_str()));
        el.push_attribute(("name", fmt.name.as_str()));
        el.push_attribute(("frameDuration", fd.as_str()));
        el.push_attribute(("width", width.as_str()));
        el.push_attribute(("height", height.as_str()));
        w.write_event(Event::Empty(el))?;
    }
    for asset in &res.assets {
        let mut el = BytesStart::new("asset");
        let (start, dur) = (asset.start.to_string(), asset.duration.to_string());
        el.push_attribute(("id", asset.id.as_str()));
        el.push_attribute(("name", asset.name.as_str()));
        el.push_attribute(("start", start.as_str()));
        el.push_attribute(("duration", dur.as_str()));
        if asset.has_video {
            el.push_attribute(("hasVideo", "1"));
        }
        if asset.has_audio {
            el.push_attribute(("hasAudio", "1"));
        }
        if let Some(fref) = &asset.format_ref {
            el.push_attribute(("format", fref.as_str()));
        }
        w.write_event(Event::Start(el))?;
        let mut rep = BytesStart::new("media-rep");
        rep.push_attribute(("kind", "original-media"));
        rep.push_attribute(("src", asset.src.as_str()));
        w.write_event(Event::Empty(rep))?;
        w.write_event(Event::End(BytesEnd::new("asset")))?;
    }
    for media in &res.media {
        let mut el = BytesStart::new("media");
        el.push_attribute(("id", media.id.as_str()));
        el.push_attribute(("name", media.name.as_str()));
        w.write_event(Event::Start(el))?;
        write_sequence(w, &media.sequence)?;
        w.write_event(Event::End(BytesEnd::new("media")))?;
    }
    w.write_event(Event::End(BytesEnd::new("resources")))?;
    Ok(())
}

fn write_sequence(w: &mut Writer<Vec<u8>>, seq: &Sequence) -> Result<()> {
    let mut el = BytesStart::new("sequence");
    let (dur, tc_start) = (seq.duration.to_string(), seq.tc_start.to_string());
    el.push_attribute(("format", seq.format_ref.as_str()));
    el.push_attribute(("duration", dur.as_str()));
    el.push_attribute(("tcStart", tc_start.as_str()));
    el.push_attribute(("tcFormat", seq.tc_format.as_str()));
    if let Some(layout) = &seq.audio_layout {
        el.push_attribute(("audioLayout", layout.as_str()));
    }
    if let Some(rate) = &seq.audio_rate {
        el.push_attribute(("audioRate", rate.as_str()));
    }
    w.write_event(Event::Start(el))?;
    w.write_event(Event::Start(BytesStart::new("spine")))?;
    for item in &seq.spine {
        write_spine_item(w, item)?;
    }
    w.write_event(Event::End(BytesEnd::new("spine")))?;
    w.write_event(Event::End(BytesEnd::new("sequence")))?;
    Ok(())
}

fn write_spine_item(w: &mut Writer<Vec<u8>>, item: &SpineItem) -> Result<()> {
    match item {
        SpineItem::AssetClip(c) => {
            let mut el = BytesStart::new("asset-clip");
            let (off, start, dur) = (
                c.offset.to_string(),
                c.start.to_string(),
                c.duration.to_string(),
            );
            let lane = c.lane.map(|l| l.to_string());
            el.push_attribute(("ref", c.asset_ref.as_str()));
            el.push_attribute(("name", c.name.as_str()));
            el.push_attribute(("offset", off.as_str()));
            el.push_attribute(("start", start.as_str()));
            el.push_attribute(("duration", dur.as_str()));
            if let Some(l) = &lane {
                el.push_attribute(("lane", l.as_str()));
            }
            if let Some(tc) = c.tc_format {
                el.push_attribute(("tcFormat", tc.as_str()));
            }
            write_clip_container(
                w,
                el,
                "asset-clip",
                &c.lane_items,
                &c.markers,
                &c.chapter_markers,
            )
        }
        SpineItem::Gap(g) => {
            let mut el = BytesStart::new("gap");
            let (off, start, dur) = (
                g.offset.to_string(),
                g.start.to_string(),
                g.duration.to_string(),
            );
            el.push_attribute(("name", g.name.as_str()));
            el.push_attribute(("offset", off.as_str()));
            el.push_attribute(("start", start.as_str()));
            el.push_attribute(("duration", dur.as_str()));
            write_clip_container(
                w,
                el,
                "gap",
                &g.lane_items,
                &g.markers,
                &g.chapter_markers,
            )
        }
        SpineItem::RefClip(rc) => {
            let mut el = BytesStart::new("ref-clip");
            let (off, start, dur) = (
                rc.offset.to_string(),
                rc.start.to_string(),
                rc.duration.to_string(),
            );
            let lane = rc.lane.map(|l| l.to_string());
            el.push_attribute(("ref", rc.media_ref.as_str()));
            el.push_attribute(("name", rc.name.as_str()));
            el.push_attribute(("offset", off.as_str()));
            el.push_attribute(("start", start.as_str()));
            el.push_attribute(("duration", dur.as_str()));
            if let Some(l) = &lane {
                el.push_attribute(("lane", l.as_str()));
            }
            write_clip_container(
                w,
                el,
                "ref-clip",
                &rc.lane_items,
                &rc.markers,
                &rc.chapter_markers,
            )
        }
        SpineItem::Audio(a) => {
            let mut el = BytesStart::new("audio");
            let (off, start, dur) = (
                a.offset.to_string(),
                a.start.to_string(),
                a.duration.to_string(),
            );
            let lane = a.lane.map(|l| l.to_string());
            el.push_attribute(("ref", a.asset_ref.as_str()));
            el.push_attribute(("name", a.name.as_str()));
            el.push_attribute(("offset", off.as_str()));
            el.push_attribute(("start", start.as_str()));
            el.push_attribute(("duration", dur.as_str()));
            if let Some(l) = &lane {
                el.push_attribute(("lane", l.as_str()));
            }
            el.push_attribute(("role", a.role.as_str()));
            write_clip_container(w, el, "audio", &[], &a.markers, &a.chapter_markers)
        }
        SpineItem::Transition(t) => {
            let mut el = BytesStart::new("transition");
            let (off, dur) = (t.offset.to_string(), t.duration.to_string());
            el.push_attribute(("name", t.name.as_str()));
            el.push_attribute(("offset", off.as_str()));
            el.push_attribute(("duration", dur.as_str()));
            w.write_event(Event::Empty(el))?;
            Ok(())
        }
    }
}

fn write_clip_container(
    w: &mut Writer<Vec<u8>>,
    el: BytesStart<'_>,
    tag: &str,
    lane_items: &[SpineItem],
    markers: &[FcpxmlMarker],
    chapter_markers: &[ChapterMarker],
) -> Result<()> {
    if lane_items.is_empty() && markers.is_empty() && chapter_markers.is_empty() {
        w.write_event(Event::Empty(el))?;
        return Ok(());
    }
    w.write_event(Event::Start(el))?;
    for child in lane_items {
        write_spine_item(w, child)?;
    }
    for m in markers {
        let mut mel = BytesStart::new("marker");
        let (start, dur) = (m.start.to_string(), m.duration.to_string());
        mel.push_attribute(("start", start.as_str()));
        mel.push_attribute(("duration", dur.as_str()));
        mel.push_attribute(("value", m.value.as_str()));
        if let Some(note) = &m.note {
            mel.push_attribute(("note", note.as_str()));
        }
        w.write_event(Event::Empty(mel))?;
    }
    for cm in chapter_markers {
        let mut cel = BytesStart::new("chapter-marker");
        let (start, dur, poster) = (
            cm.start.to_string(),
            cm.duration.to_string(),
            cm.poster_offset.to_string(),
        );
        cel.push_attribute(("start", start.as_str()));
        cel.push_attribute(("duration", dur.as_str()));
        cel.push_attribute(("value", cm.value.as_str()));
        cel.push_attribute(("posterOffset", poster.as_str()));
        if let Some(note) = &cm.note {
            cel.push_attribute(("note", note.as_str()));
        }
        w.write_event(Event::Empty(cel))?;
    }
    w.write_event(Event::End(BytesEnd::new(tag)))?;
    Ok(())
}
