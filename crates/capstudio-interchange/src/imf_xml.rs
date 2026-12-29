// SPDX-License-Identifier: Apache-2.0

//! SMPTE ST 2067 IMF XML parsers, emitters, security guards, SHA-1/SHA-256 digests, and Base64 (`M26.5`).

use std::io::Cursor;

use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};
use quick_xml::{Reader, Writer};

use crate::error::{InterchangeError, Result};
pub use crate::imf_crypto::{
    base64_decode, base64_encode, constant_time_eq, sha1_digest, sha256_digest,
    validate_imf_relative_path,
};
use crate::imf_package::{
    ImfAssetEntry, ImfAssetMap, ImfCompositionPlaylist, ImfEditRate, ImfHashAlgorithm, ImfMarker,
    ImfPackingList, ImfPklAsset, ImfResource, ImfSegment, ImfSequence, ImfSequenceKind,
};

/// Maximum permitted byte length for a single IMF XML document (`16 MiB`).
pub const MAX_IMF_XML_BYTES: usize = 16 * 1024 * 1024;
/// Maximum permitted XML element nesting depth.
pub const MAX_XML_DEPTH: usize = 32;
/// Maximum permitted number of assets in an `ASSETMAP` or `PKL`.
pub const MAX_IMF_ASSETS: usize = 10_000;
/// Maximum permitted number of resources across a `CPL`.
pub const MAX_IMF_RESOURCES: usize = 50_000;

fn precheck_xml(xml: &str) -> Result<Reader<&[u8]>> {
    if xml.len() > MAX_IMF_XML_BYTES {
        return Err(InterchangeError::ImfSecurity(format!("IMF XML size {} exceeds {MAX_IMF_XML_BYTES}", xml.len())));
    }
    if xml.as_bytes().contains(&0) { return Err(InterchangeError::ImfSecurity("NUL byte in IMF XML".to_owned())); }
    let up = xml.to_ascii_uppercase();
    if up.contains("<!DOCTYPE") || up.contains("<!ENTITY") {
        return Err(InterchangeError::ImfSecurity("DTD/ENTITY declaration forbidden (XXE protection)".to_owned()));
    }
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    Ok(reader)
}

fn local_name(raw: &str) -> String {
    raw.rsplit(':').next().unwrap_or(raw).to_owned()
}

fn push_depth(depth: &mut usize) -> Result<()> {
    *depth += 1;
    if *depth > MAX_XML_DEPTH {
        return Err(InterchangeError::ImfSecurity(format!("XML nesting depth exceeds {MAX_XML_DEPTH}")));
    }
    Ok(())
}

fn parse_u64(tag: &str, val: &str) -> Result<u64> {
    val.trim().parse::<u64>().map_err(|_| InterchangeError::ImfParse(format!("invalid integer for {tag}: '{val}'")))
}

fn new_writer() -> Result<Writer<Cursor<Vec<u8>>>> {
    let mut w = Writer::new_with_indent(Cursor::new(Vec::new()), ' ', 2);
    w.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;
    Ok(w)
}

fn elem(w: &mut Writer<Cursor<Vec<u8>>>, tag: &str, text: &str) -> Result<()> {
    w.write_event(Event::Start(BytesStart::new(tag)))?;
    w.write_event(Event::Text(BytesText::new(text)))?;
    w.write_event(Event::End(BytesEnd::new(tag)))?;
    Ok(())
}

fn finish_xml(w: Writer<Cursor<Vec<u8>>>) -> Result<String> {
    Ok(String::from_utf8(w.into_inner().into_inner())?)
}

/// Parses an `ASSETMAP.xml` (SMPTE ST 429-9) document with fail-closed security guards.
pub fn parse_asset_map_xml(xml: &str) -> Result<ImfAssetMap> {
    let mut reader = precheck_xml(xml)?;
    let (mut map, mut cur): (ImfAssetMap, Option<ImfAssetEntry>) = (ImfAssetMap::default(), None);
    let (mut stack, mut depth, mut saw_root) = (Vec::<String>::new(), 0usize, false);
    loop {
        match reader.read_event()? {
            Event::DocType(_) => return Err(InterchangeError::ImfSecurity("DOCTYPE forbidden".to_owned())),
            Event::Start(e) => {
                push_depth(&mut depth)?;
                let tag = local_name(e.name().as_ref());
                if tag == "AssetMap" { saw_root = true; }
                if tag == "Asset" { cur = Some(ImfAssetEntry::default()); }
                stack.push(tag);
            }
            Event::End(e) => {
                if local_name(e.name().as_ref()) == "Asset" && let Some(a) = cur.take() {
                    if map.assets.len() >= MAX_IMF_ASSETS { return Err(InterchangeError::ImfSecurity("ASSETMAP asset cap exceeded".to_owned())); }
                    validate_imf_relative_path(&a.path)?;
                    map.assets.push(a);
                }
                stack.pop();
                depth = depth.saturating_sub(1);
            }
            Event::Text(t) => {
                let val = t.xml10_content().into_owned();
                let tag = stack.last().map(String::as_str).unwrap_or("");
                if let Some(a) = cur.as_mut() {
                    match tag {
                        "Id" => a.id = val,
                        "PackingList" => a.packing_list = val.eq_ignore_ascii_case("true") || val == "1",
                        "Path" => a.path = val,
                        "Offset" => a.offset = parse_u64("Offset", &val)?,
                        "Length" => a.length = Some(parse_u64("Length", &val)?),
                        _ => {}
                    }
                } else {
                    match tag {
                        "Id" => map.id = val,
                        "Creator" => map.creator = val,
                        "VolumeCount" => {
                            let v = parse_u64("VolumeCount", &val)?;
                            map.volume_count = u32::try_from(v).map_err(|_| {
                                InterchangeError::ImfParse(format!(
                                    "VolumeCount {v} exceeds u32::MAX"
                                ))
                            })?;
                        }
                        "IssueDate" => map.issue_date = val,
                        "Issuer" => map.issuer = val,
                        _ => {}
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !saw_root { return Err(InterchangeError::ImfParse("missing AssetMap root element".to_owned())); }
    Ok(map)
}

/// Emits an `ASSETMAP.xml` (SMPTE ST 429-9) document.
pub fn emit_asset_map_xml(map: &ImfAssetMap) -> Result<String> {
    let mut w = new_writer()?;
    let mut root = BytesStart::new("AssetMap");
    root.push_attribute(("xmlns", "http://www.smpte-ra.org/schemas/429-9/2007/AM"));
    w.write_event(Event::Start(root))?;
    elem(&mut w, "Id", &map.id)?;
    elem(&mut w, "Creator", &map.creator)?;
    elem(&mut w, "VolumeCount", &map.volume_count.to_string())?;
    elem(&mut w, "IssueDate", &map.issue_date)?;
    elem(&mut w, "Issuer", &map.issuer)?;
    w.write_event(Event::Start(BytesStart::new("AssetList")))?;
    for a in &map.assets {
        validate_imf_relative_path(&a.path)?;
        w.write_event(Event::Start(BytesStart::new("Asset")))?;
        elem(&mut w, "Id", &a.id)?;
        if a.packing_list { elem(&mut w, "PackingList", "true")?; }
        w.write_event(Event::Start(BytesStart::new("ChunkList")))?;
        w.write_event(Event::Start(BytesStart::new("Chunk")))?;
        elem(&mut w, "Path", &a.path)?;
        elem(&mut w, "Offset", &a.offset.to_string())?;
        if let Some(len) = a.length { elem(&mut w, "Length", &len.to_string())?; }
        for tag in ["Chunk", "ChunkList", "Asset"] { w.write_event(Event::End(BytesEnd::new(tag)))?; }
    }
    for tag in ["AssetList", "AssetMap"] { w.write_event(Event::End(BytesEnd::new(tag)))?; }
    finish_xml(w)
}

fn read_hash_alg(e: &BytesStart<'_>, a: &mut ImfPklAsset) -> Result<()> {
    for attr in e.attributes() {
        let attr = attr?;
        if local_name(attr.key.as_ref()) == "Algorithm" {
            a.hash_algorithm = ImfHashAlgorithm::from_xml_uri(attr.value.as_ref())?;
        }
    }
    Ok(())
}

/// Parses a `PKL.xml` (SMPTE ST 429-8) document with fail-closed security guards.
pub fn parse_pkl_xml(xml: &str) -> Result<ImfPackingList> {
    let mut reader = precheck_xml(xml)?;
    let (mut pkl, mut cur): (ImfPackingList, Option<ImfPklAsset>) = (ImfPackingList::default(), None);
    let (mut stack, mut depth, mut saw_root) = (Vec::<String>::new(), 0usize, false);
    loop {
        match reader.read_event()? {
            Event::DocType(_) => return Err(InterchangeError::ImfSecurity("DOCTYPE forbidden".to_owned())),
            Event::Start(e) => {
                push_depth(&mut depth)?;
                let tag = local_name(e.name().as_ref());
                if tag == "PackingList" { saw_root = true; }
                if tag == "Asset" { cur = Some(ImfPklAsset::default()); }
                if tag == "HashAlgorithm" && let Some(a) = cur.as_mut() { read_hash_alg(&e, a)?; }
                stack.push(tag);
            }
            Event::Empty(e) => {
                if local_name(e.name().as_ref()) == "HashAlgorithm" && let Some(a) = cur.as_mut() { read_hash_alg(&e, a)?; }
            }
            Event::End(e) => {
                if local_name(e.name().as_ref()) == "Asset" && let Some(a) = cur.take() {
                    if pkl.assets.len() >= MAX_IMF_ASSETS { return Err(InterchangeError::ImfSecurity("PKL asset cap exceeded".to_owned())); }
                    pkl.assets.push(a);
                }
                stack.pop();
                depth = depth.saturating_sub(1);
            }
            Event::Text(t) => {
                let val = t.xml10_content().into_owned();
                let tag = stack.last().map(String::as_str).unwrap_or("");
                if let Some(a) = cur.as_mut() {
                    match tag {
                        "Id" => a.id = val,
                        "AnnotationText" => a.annotation = Some(val),
                        "Hash" => a.hash_base64 = val,
                        "Size" => a.size = parse_u64("Size", &val)?,
                        "Type" => a.mime_type = val,
                        "OriginalFileName" => a.original_file_name = Some(val),
                        _ => {}
                    }
                } else {
                    match tag {
                        "Id" => pkl.id = val,
                        "AnnotationText" => pkl.annotation = Some(val),
                        "IssueDate" => pkl.issue_date = val,
                        "Issuer" => pkl.issuer = val,
                        "Creator" => pkl.creator = val,
                        _ => {}
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !saw_root { return Err(InterchangeError::ImfParse("missing PackingList root element".to_owned())); }
    Ok(pkl)
}

/// Emits a `PKL.xml` (SMPTE ST 429-8) document.
pub fn emit_pkl_xml(pkl: &ImfPackingList) -> Result<String> {
    let mut w = new_writer()?;
    let mut root = BytesStart::new("PackingList");
    root.push_attribute(("xmlns", "http://www.smpte-ra.org/schemas/429-8/2007/PKL"));
    w.write_event(Event::Start(root))?;
    elem(&mut w, "Id", &pkl.id)?;
    if let Some(ref ann) = pkl.annotation { elem(&mut w, "AnnotationText", ann)?; }
    elem(&mut w, "IssueDate", &pkl.issue_date)?;
    elem(&mut w, "Issuer", &pkl.issuer)?;
    elem(&mut w, "Creator", &pkl.creator)?;
    w.write_event(Event::Start(BytesStart::new("AssetList")))?;
    for a in &pkl.assets {
        w.write_event(Event::Start(BytesStart::new("Asset")))?;
        elem(&mut w, "Id", &a.id)?;
        if let Some(ref ann) = a.annotation { elem(&mut w, "AnnotationText", ann)?; }
        elem(&mut w, "Hash", &a.hash_base64)?;
        let mut ha = BytesStart::new("HashAlgorithm");
        ha.push_attribute(("Algorithm", a.hash_algorithm.xml_uri()));
        w.write_event(Event::Empty(ha))?;
        elem(&mut w, "Size", &a.size.to_string())?;
        elem(&mut w, "Type", &a.mime_type)?;
        if let Some(ref name) = a.original_file_name { elem(&mut w, "OriginalFileName", name)?; }
        w.write_event(Event::End(BytesEnd::new("Asset")))?;
    }
    for tag in ["AssetList", "PackingList"] { w.write_event(Event::End(BytesEnd::new(tag)))?; }
    finish_xml(w)
}

/// Parses a `CPL.xml` (SMPTE ST 2067-3 / App #2E) document with fail-closed security guards.
pub fn parse_cpl_xml(xml: &str) -> Result<ImfCompositionPlaylist> {
    let mut reader = precheck_xml(xml)?;
    let mut cpl = ImfCompositionPlaylist::default();
    let (mut cur_seg, mut cur_seq): (Option<ImfSegment>, Option<ImfSequence>) = (None, None);
    let (mut cur_res, mut cur_mkr): (Option<ImfResource>, Option<ImfMarker>) = (None, None);
    let (mut stack, mut depth, mut res_count, mut saw_root) = (Vec::<String>::new(), 0usize, 0usize, false);
    loop {
        match reader.read_event()? {
            Event::DocType(_) => return Err(InterchangeError::ImfSecurity("DOCTYPE forbidden".to_owned())),
            Event::Start(e) => {
                push_depth(&mut depth)?;
                let tag = local_name(e.name().as_ref());
                match tag.as_str() {
                    "CompositionPlaylist" => saw_root = true,
                    "Segment" => cur_seg = Some(ImfSegment::default()),
                    "MainImageSequence" => cur_seq = Some(ImfSequence::new_kind(ImfSequenceKind::MainImage)),
                    "MainAudioSequence" => cur_seq = Some(ImfSequence::new_kind(ImfSequenceKind::MainAudio)),
                    "SubtitlesSequence" => cur_seq = Some(ImfSequence::new_kind(ImfSequenceKind::Subtitles)),
                    "MarkerSequence" => cur_seq = Some(ImfSequence::new_kind(ImfSequenceKind::Marker)),
                    "Resource" => cur_res = Some(ImfResource::default()),
                    "Marker" => cur_mkr = Some(ImfMarker::default()),
                    _ => {}
                }
                stack.push(tag);
            }
            Event::End(e) => {
                match local_name(e.name().as_ref()).as_str() {
                    "Resource" => if let (Some(seq), Some(r)) = (cur_seq.as_mut(), cur_res.take()) {
                        res_count += 1;
                        if res_count > MAX_IMF_RESOURCES { return Err(InterchangeError::ImfSecurity("CPL resource cap exceeded".to_owned())); }
                        seq.resources.push(r);
                    },
                    "Marker" => if let (Some(seq), Some(m)) = (cur_seq.as_mut(), cur_mkr.take()) { seq.markers.push(m); },
                    "MainImageSequence" | "MainAudioSequence" | "SubtitlesSequence" | "MarkerSequence" => {
                        if let (Some(seg), Some(seq)) = (cur_seg.as_mut(), cur_seq.take()) { seg.sequences.push(seq); }
                    }
                    "Segment" => if let Some(seg) = cur_seg.take() { cpl.segments.push(seg); },
                    _ => {}
                }
                stack.pop();
                depth = depth.saturating_sub(1);
            }
            Event::Text(t) => {
                let val = t.xml10_content().into_owned();
                let tag = stack.last().map(String::as_str).unwrap_or("");
                if let Some(m) = cur_mkr.as_mut() {
                    match tag { "Label" => m.label = val, "Offset" => m.offset = parse_u64("Offset", &val)?, "Annotation" => m.annotation = Some(val), _ => {} }
                } else if let Some(r) = cur_res.as_mut() {
                    match tag {
                        "Id" => r.id = val, "TrackFileId" => r.track_file_id = Some(val),
                        "EditRate" => r.edit_rate = ImfEditRate::parse_xml_str(&val)?,
                        "IntrinsicDuration" => r.intrinsic_duration = parse_u64("IntrinsicDuration", &val)?,
                        "EntryPoint" => r.entry_point = parse_u64("EntryPoint", &val)?,
                        "SourceDuration" => r.source_duration = parse_u64("SourceDuration", &val)?,
                        "RepeatCount" => r.repeat_count = parse_u64("RepeatCount", &val)?,
                        "SourceEncoding" => r.source_encoding = Some(val),
                        _ => {}
                    }
                } else if let Some(seq) = cur_seq.as_mut() {
                    match tag { "Id" => seq.id = val, "TrackId" => seq.track_id = val, _ => {} }
                } else if let Some(seg) = cur_seg.as_mut() {
                    if tag == "Id" { seg.id = val; }
                } else {
                    match tag {
                        "Id" => cpl.id = val, "Annotation" => cpl.annotation = Some(val), "IssueDate" => cpl.issue_date = val,
                        "Issuer" => cpl.issuer = val, "Creator" => cpl.creator = val, "ContentTitle" => cpl.content_title = val,
                        "EditRate" => cpl.edit_rate = ImfEditRate::parse_xml_str(&val)?,
                        _ => {}
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !saw_root { return Err(InterchangeError::ImfParse("missing CompositionPlaylist root element".to_owned())); }
    Ok(cpl)
}

/// Emits a `CPL.xml` (SMPTE ST 2067-3 / App #2E) document.
pub fn emit_cpl_xml(cpl: &ImfCompositionPlaylist) -> Result<String> {
    let mut w = new_writer()?;
    let mut root = BytesStart::new("CompositionPlaylist");
    root.push_attribute(("xmlns", "http://www.smpte-ra.org/schemas/2067-3/2016"));
    w.write_event(Event::Start(root))?;
    elem(&mut w, "Id", &cpl.id)?;
    if let Some(ref ann) = cpl.annotation { elem(&mut w, "Annotation", ann)?; }
    elem(&mut w, "IssueDate", &cpl.issue_date)?;
    elem(&mut w, "Issuer", &cpl.issuer)?;
    elem(&mut w, "Creator", &cpl.creator)?;
    elem(&mut w, "ContentTitle", &cpl.content_title)?;
    elem(&mut w, "EditRate", &cpl.edit_rate.to_xml_string())?;
    w.write_event(Event::Start(BytesStart::new("SegmentList")))?;
    for seg in &cpl.segments {
        w.write_event(Event::Start(BytesStart::new("Segment")))?;
        elem(&mut w, "Id", &seg.id)?;
        w.write_event(Event::Start(BytesStart::new("SequenceList")))?;
        for seq in &seg.sequences {
            let stag = seq.kind.xml_tag();
            w.write_event(Event::Start(BytesStart::new(stag)))?;
            elem(&mut w, "Id", &seq.id)?;
            elem(&mut w, "TrackId", &seq.track_id)?;
            w.write_event(Event::Start(BytesStart::new("ResourceList")))?;
            for r in &seq.resources {
                w.write_event(Event::Start(BytesStart::new("Resource")))?;
                elem(&mut w, "Id", &r.id)?;
                if let Some(ref tfid) = r.track_file_id { elem(&mut w, "TrackFileId", tfid)?; }
                elem(&mut w, "EditRate", &r.edit_rate.to_xml_string())?;
                elem(&mut w, "IntrinsicDuration", &r.intrinsic_duration.to_string())?;
                elem(&mut w, "EntryPoint", &r.entry_point.to_string())?;
                elem(&mut w, "SourceDuration", &r.source_duration.to_string())?;
                elem(&mut w, "RepeatCount", &r.repeat_count.to_string())?;
                if let Some(ref se) = r.source_encoding { elem(&mut w, "SourceEncoding", se)?; }
                w.write_event(Event::End(BytesEnd::new("Resource")))?;
            }
            for m in &seq.markers {
                w.write_event(Event::Start(BytesStart::new("Marker")))?;
                elem(&mut w, "Label", &m.label)?;
                elem(&mut w, "Offset", &m.offset.to_string())?;
                if let Some(ref ann) = m.annotation { elem(&mut w, "Annotation", ann)?; }
                w.write_event(Event::End(BytesEnd::new("Marker")))?;
            }
            w.write_event(Event::End(BytesEnd::new("ResourceList")))?;
            w.write_event(Event::End(BytesEnd::new(stag)))?;
        }
        for tag in ["SequenceList", "Segment"] { w.write_event(Event::End(BytesEnd::new(tag)))?; }
    }
    for tag in ["SegmentList", "CompositionPlaylist"] { w.write_event(Event::End(BytesEnd::new(tag)))?; }
    finish_xml(w)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asset_map_rejects_volume_count_u32_overflow() {
        let xml = r#"<AssetMap><Id>urn:uuid:1</Id><Creator>c</Creator><VolumeCount>4294967296</VolumeCount><IssueDate>2026-01-01T00:00:00Z</IssueDate><Issuer>i</Issuer><AssetList/></AssetMap>"#;
        let err = parse_asset_map_xml(xml).unwrap_err();
        assert!(
            err.to_string().contains("u32::MAX"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn asset_map_accepts_valid_volume_count() {
        let xml = r#"<AssetMap><Id>urn:uuid:1</Id><Creator>c</Creator><VolumeCount>1</VolumeCount><IssueDate>2026-01-01T00:00:00Z</IssueDate><Issuer>i</Issuer><AssetList/></AssetMap>"#;
        let map = parse_asset_map_xml(xml).expect("valid AssetMap should parse");
        assert_eq!(map.volume_count, 1);
    }
}
