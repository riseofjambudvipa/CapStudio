// SPDX-License-Identifier: Apache-2.0

//! ITU-R BS.2076 ADM `axml` codec, referential validator, and RIFF/WAVE embed/extract helpers.

use std::io::Cursor;
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};
use quick_xml::{Reader, Writer};
use crate::adm_types::{
    AdmBlockFormat, AdmCartesianPosition, AdmChannelFormat, AdmContent, AdmDocument, AdmObject,
    AdmPackFormat, AdmPolarPosition, AdmPosition, AdmProgramme, AdmTrackUid, AdmTypeDefinition,
    MAX_ADM_XML_BYTES, MAX_ADM_XML_DEPTH,
};
use crate::error::InterchangeError;
pub use crate::adm_validate::{embed_adm_in_wav_bytes, extract_adm_from_wav_bytes, validate_adm};
fn adm_err(msg: impl Into<String>) -> InterchangeError {
    InterchangeError::FcpxmlParse(format!("ADM axml: {}", msg.into()))
}
fn adm_sec_err(msg: impl Into<String>) -> InterchangeError {
    InterchangeError::ImfSecurity(format!("ADM security: {}", msg.into()))
}
fn write_text_elem(
    writer: &mut Writer<Cursor<Vec<u8>>>,
    tag: &str,
    value: &str,
) -> Result<(), InterchangeError> {
    writer.write_event(Event::Start(BytesStart::new(tag)))?;
    writer.write_event(Event::Text(BytesText::new(value)))?;
    writer.write_event(Event::End(BytesEnd::new(tag)))?;
    Ok(())
}
fn write_coord_elem(
    writer: &mut Writer<Cursor<Vec<u8>>>,
    coordinate: &str,
    val: f64,
) -> Result<(), InterchangeError> {
    let mut pos = BytesStart::new("position");
    pos.push_attribute(("coordinate", coordinate));
    writer.write_event(Event::Start(pos))?;
    writer.write_event(Event::Text(BytesText::new(&val.to_string())))?;
    writer.write_event(Event::End(BytesEnd::new("position")))?;
    Ok(())
}
/// Encodes an [`AdmDocument`]'s metadata graph into ITU-R BS.2076 `axml` UTF-8 XML.
pub fn encode_axml(doc: &AdmDocument) -> Result<String, InterchangeError> {
    let mut w = Writer::new_with_indent(Cursor::new(Vec::new()), ' ', 2);
    w.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;
    let mut root = BytesStart::new("ebuCoreMain");
    root.push_attribute(("xmlns", "urn:ebu:metadata-schema:ebuCore_2016"));
    w.write_event(Event::Start(root))?;
    w.write_event(Event::Start(BytesStart::new("coreMetadata")))?;
    w.write_event(Event::Start(BytesStart::new("format")))?;
    let mut afe = BytesStart::new("audioFormatExtended");
    afe.push_attribute(("version", "ITU-R_BS.2076-2"));
    w.write_event(Event::Start(afe))?;
    for p in &doc.programmes {
        let mut s = BytesStart::new("audioProgramme");
        s.push_attribute(("audioProgrammeID", p.id.as_str()));
        s.push_attribute(("audioProgrammeName", p.name.as_str()));
        s.push_attribute(("audioProgrammeLanguage", p.language.as_str()));
        s.push_attribute(("start", p.start.as_str()));
        s.push_attribute(("end", p.end.as_str()));
        w.write_event(Event::Start(s))?;
        for r in &p.content_refs {
            write_text_elem(&mut w, "audioContentIDRef", r)?;
        }
        w.write_event(Event::End(BytesEnd::new("audioProgramme")))?;
    }
    for c in &doc.contents {
        let mut s = BytesStart::new("audioContent");
        s.push_attribute(("audioContentID", c.id.as_str()));
        s.push_attribute(("audioContentName", c.name.as_str()));
        w.write_event(Event::Start(s))?;
        for r in &c.object_refs {
            write_text_elem(&mut w, "audioObjectIDRef", r)?;
        }
        w.write_event(Event::End(BytesEnd::new("audioContent")))?;
    }
    for o in &doc.objects {
        let mut s = BytesStart::new("audioObject");
        s.push_attribute(("audioObjectID", o.id.as_str()));
        s.push_attribute(("audioObjectName", o.name.as_str()));
        s.push_attribute(("start", o.start.as_str()));
        s.push_attribute(("duration", o.duration.as_str()));
        w.write_event(Event::Start(s))?;
        for r in &o.pack_format_refs {
            write_text_elem(&mut w, "audioPackFormatIDRef", r)?;
        }
        for r in &o.track_uid_refs {
            write_text_elem(&mut w, "audioTrackUIDRef", r)?;
        }
        w.write_event(Event::End(BytesEnd::new("audioObject")))?;
    }
    for pk in &doc.pack_formats {
        let mut s = BytesStart::new("audioPackFormat");
        s.push_attribute(("audioPackFormatID", pk.id.as_str()));
        s.push_attribute(("audioPackFormatName", pk.name.as_str()));
        s.push_attribute(("typeLabel", pk.type_definition.type_label()));
        s.push_attribute(("typeDefinition", pk.type_definition.as_str()));
        w.write_event(Event::Start(s))?;
        for r in &pk.channel_format_refs {
            write_text_elem(&mut w, "audioChannelFormatIDRef", r)?;
        }
        w.write_event(Event::End(BytesEnd::new("audioPackFormat")))?;
    }
    for cf in &doc.channel_formats {
        let mut s = BytesStart::new("audioChannelFormat");
        s.push_attribute(("audioChannelFormatID", cf.id.as_str()));
        s.push_attribute(("audioChannelFormatName", cf.name.as_str()));
        s.push_attribute(("typeLabel", cf.type_definition.type_label()));
        s.push_attribute(("typeDefinition", cf.type_definition.as_str()));
        w.write_event(Event::Start(s))?;
        for bf in &cf.blocks {
            let mut bs = BytesStart::new("audioBlockFormat");
            bs.push_attribute(("audioBlockFormatID", bf.id.as_str()));
            if let Some(rt) = &bf.rtime {
                bs.push_attribute(("rtime", rt.as_str()));
            }
            if let Some(du) = &bf.duration {
                bs.push_attribute(("duration", du.as_str()));
            }
            w.write_event(Event::Start(bs))?;
            write_text_elem(&mut w, "gain", &bf.gain.to_string())?;
            match bf.position {
                AdmPosition::Polar(pol) => {
                    write_coord_elem(&mut w, "azimuth", pol.azimuth)?;
                    write_coord_elem(&mut w, "elevation", pol.elevation)?;
                    write_coord_elem(&mut w, "distance", pol.distance)?;
                }
                AdmPosition::Cartesian(cart) => {
                    write_coord_elem(&mut w, "X", cart.x)?;
                    write_coord_elem(&mut w, "Y", cart.y)?;
                    write_coord_elem(&mut w, "Z", cart.z)?;
                }
            }
            w.write_event(Event::End(BytesEnd::new("audioBlockFormat")))?;
        }
        w.write_event(Event::End(BytesEnd::new("audioChannelFormat")))?;
    }
    for uid in &doc.track_uids {
        let mut s = BytesStart::new("audioTrackUID");
        s.push_attribute(("UID", uid.id.as_str()));
        s.push_attribute(("sampleRate", uid.sample_rate.to_string().as_str()));
        s.push_attribute(("bitDepth", uid.bit_depth.to_string().as_str()));
        w.write_event(Event::Start(s))?;
        write_text_elem(&mut w, "audioTrackFormatIDRef", &uid.track_format_ref)?;
        write_text_elem(&mut w, "audioPackFormatIDRef", &uid.pack_format_ref)?;
        w.write_event(Event::End(BytesEnd::new("audioTrackUID")))?;
    }
    w.write_event(Event::End(BytesEnd::new("audioFormatExtended")))?;
    w.write_event(Event::End(BytesEnd::new("format")))?;
    w.write_event(Event::End(BytesEnd::new("coreMetadata")))?;
    w.write_event(Event::End(BytesEnd::new("ebuCoreMain")))?;
    Ok(String::from_utf8(w.into_inner().into_inner())?)
}

fn check_xml_security(xml: &str) -> Result<(), InterchangeError> {
    if xml.len() > MAX_ADM_XML_BYTES {
        return Err(adm_sec_err(format!(
            "XML size {} exceeds MAX_ADM_XML_BYTES ({MAX_ADM_XML_BYTES})",
            xml.len()
        )));
    }
    if xml.as_bytes().contains(&0) {
        return Err(adm_sec_err("XML payload contains forbidden NUL byte"));
    }
    let upper = xml.to_ascii_uppercase();
    for forbidden in ["<!DOCTYPE", "<!ENTITY", "SYSTEM", "PUBLIC"] {
        if upper.contains(forbidden) {
            return Err(adm_sec_err(format!(
                "XML payload contains forbidden XXE/DTD construct '{forbidden}'"
            )));
        }
    }
    Ok(())
}

fn attr_str(e: &BytesStart<'_>, name: &str) -> Option<String> {
    for attr in e.attributes().flatten() {
        if attr.key.as_ref() == name {
            return Some(attr.value.into_owned());
        }
    }
    None
}

/// Decodes an ITU-R BS.2076 `axml` string into an [`AdmDocument`] with strict XXE/depth guards.
pub fn decode_axml(xml: &str) -> Result<AdmDocument, InterchangeError> {
    check_xml_security(xml)?;
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut doc = AdmDocument::default();
    let mut stack: Vec<String> = Vec::new();
    let mut cur_prog: Option<AdmProgramme> = None;
    let mut cur_cont: Option<AdmContent> = None;
    let mut cur_obj: Option<AdmObject> = None;
    let mut cur_pack: Option<AdmPackFormat> = None;
    let mut cur_chan: Option<AdmChannelFormat> = None;
    let mut cur_block: Option<AdmBlockFormat> = None;
    let mut cur_uid: Option<AdmTrackUid> = None;
    let mut cur_coord: Option<String> = None;
    let mut saw_cartesian = false;
    loop {
        match reader.read_event()? {
            Event::Start(e) => {
                let tag = e.name().as_ref().to_owned();
                stack.push(tag.clone());
                if stack.len() > MAX_ADM_XML_DEPTH {
                    return Err(adm_sec_err(format!(
                        "XML nesting depth {} exceeds MAX_ADM_XML_DEPTH ({MAX_ADM_XML_DEPTH})",
                        stack.len()
                    )));
                }
                match tag.as_str() {
                    "audioProgramme" => {
                        cur_prog = Some(AdmProgramme {
                            id: attr_str(&e, "audioProgrammeID").unwrap_or_default(),
                            name: attr_str(&e, "audioProgrammeName").unwrap_or_default(),
                            language: attr_str(&e, "audioProgrammeLanguage").unwrap_or_default(),
                            start: attr_str(&e, "start").unwrap_or_default(),
                            end: attr_str(&e, "end").unwrap_or_default(),
                            content_refs: Vec::new(),
                        });
                    }
                    "audioContent" => {
                        cur_cont = Some(AdmContent {
                            id: attr_str(&e, "audioContentID").unwrap_or_default(),
                            name: attr_str(&e, "audioContentName").unwrap_or_default(),
                            object_refs: Vec::new(),
                        });
                    }
                    "audioObject" => {
                        cur_obj = Some(AdmObject {
                            id: attr_str(&e, "audioObjectID").unwrap_or_default(),
                            name: attr_str(&e, "audioObjectName").unwrap_or_default(),
                            start: attr_str(&e, "start").unwrap_or_default(),
                            duration: attr_str(&e, "duration").unwrap_or_default(),
                            pack_format_refs: Vec::new(),
                            track_uid_refs: Vec::new(),
                        });
                    }
                    "audioPackFormat" => {
                        let td = attr_str(&e, "typeDefinition")
                            .or_else(|| attr_str(&e, "typeLabel"))
                            .and_then(|s| AdmTypeDefinition::from_label(&s))
                            .unwrap_or(AdmTypeDefinition::DirectSpeakers);
                        cur_pack = Some(AdmPackFormat {
                            id: attr_str(&e, "audioPackFormatID").unwrap_or_default(),
                            name: attr_str(&e, "audioPackFormatName").unwrap_or_default(),
                            type_definition: td,
                            channel_format_refs: Vec::new(),
                        });
                    }
                    "audioChannelFormat" => {
                        let td = attr_str(&e, "typeDefinition")
                            .or_else(|| attr_str(&e, "typeLabel"))
                            .and_then(|s| AdmTypeDefinition::from_label(&s))
                            .unwrap_or(AdmTypeDefinition::DirectSpeakers);
                        cur_chan = Some(AdmChannelFormat {
                            id: attr_str(&e, "audioChannelFormatID").unwrap_or_default(),
                            name: attr_str(&e, "audioChannelFormatName").unwrap_or_default(),
                            type_definition: td,
                            blocks: Vec::new(),
                        });
                    }
                    "audioBlockFormat" => {
                        saw_cartesian = false;
                        cur_block = Some(AdmBlockFormat {
                            id: attr_str(&e, "audioBlockFormatID").unwrap_or_default(),
                            rtime: attr_str(&e, "rtime"),
                            duration: attr_str(&e, "duration"),
                            gain: 1.0,
                            position: AdmPosition::Polar(AdmPolarPosition {
                                azimuth: 0.0,
                                elevation: 0.0,
                                distance: 1.0,
                            }),
                        });
                    }
                    "audioTrackUID" => {
                        let sr = attr_str(&e, "sampleRate")
                            .and_then(|s| s.parse().ok())
                            .unwrap_or(48_000);
                        let bd = attr_str(&e, "bitDepth")
                            .and_then(|s| s.parse().ok())
                            .unwrap_or(24);
                        cur_uid = Some(AdmTrackUid {
                            id: attr_str(&e, "UID").unwrap_or_default(),
                            sample_rate: sr,
                            bit_depth: bd,
                            track_format_ref: String::new(),
                            pack_format_ref: String::new(),
                        });
                    }
                    "position" => cur_coord = attr_str(&e, "coordinate"),
                    _ => {}
                }
            }
            Event::Text(t) => {
                let val = t.xml10_content().into_owned();
                if let Some(tag) = stack.last().map(String::as_str) {
                    match tag {
                        "audioContentIDRef" => {
                            if let Some(p) = cur_prog.as_mut() {
                                p.content_refs.push(val);
                            }
                        }
                        "audioObjectIDRef" => {
                            if let Some(c) = cur_cont.as_mut() {
                                c.object_refs.push(val);
                            }
                        }
                        "audioPackFormatIDRef" => {
                            if let Some(u) = cur_uid.as_mut() {
                                u.pack_format_ref = val;
                            } else if let Some(o) = cur_obj.as_mut() {
                                o.pack_format_refs.push(val);
                            }
                        }
                        "audioTrackUIDRef" => {
                            if let Some(o) = cur_obj.as_mut() {
                                o.track_uid_refs.push(val);
                            }
                        }
                        "audioChannelFormatIDRef" => {
                            if let Some(pk) = cur_pack.as_mut() {
                                pk.channel_format_refs.push(val);
                            }
                        }
                        "audioTrackFormatIDRef" => {
                            if let Some(u) = cur_uid.as_mut() {
                                u.track_format_ref = val;
                            }
                        }
                        "gain" => {
                            if let Some(b) = cur_block.as_mut() {
                                let g = val.parse::<f64>().map_err(|_| adm_err(format!("invalid gain '{val}'")))?;
                                if !g.is_finite() { return Err(adm_err(format!("non-finite gain '{val}'"))); }
                                b.gain = g;
                            }
                        }
                        "position" => {
                            if let (Some(b), Some(coord)) = (cur_block.as_mut(), cur_coord.as_deref()) {
                                let num = val.parse::<f64>().map_err(|_| {
                                    adm_err(format!("invalid {coord} coordinate '{val}'"))
                                })?;
                                if !num.is_finite() { return Err(adm_err(format!("non-finite {coord} '{val}'"))); }
                                match coord {
                                    "azimuth" | "elevation" | "distance" => {
                                        let mut pol = match b.position {
                                            AdmPosition::Polar(p) => p,
                                            AdmPosition::Cartesian(_) => AdmPolarPosition {
                                                azimuth: 0.0,
                                                elevation: 0.0,
                                                distance: 1.0,
                                            },
                                        };
                                        match coord {
                                            "azimuth" => pol.azimuth = num,
                                            "elevation" => pol.elevation = num,
                                            _ => pol.distance = num,
                                        }
                                        b.position = AdmPosition::Polar(pol);
                                    }
                                    "X" | "Y" | "Z" => {
                                        let mut cart = if saw_cartesian {
                                            match b.position {
                                                AdmPosition::Cartesian(c) => c,
                                                AdmPosition::Polar(_) => AdmCartesianPosition {
                                                    x: 0.0,
                                                    y: 0.0,
                                                    z: 0.0,
                                                },
                                            }
                                        } else {
                                            saw_cartesian = true;
                                            AdmCartesianPosition {
                                                x: 0.0,
                                                y: 0.0,
                                                z: 0.0,
                                            }
                                        };
                                        match coord {
                                            "X" => cart.x = num,
                                            "Y" => cart.y = num,
                                            _ => cart.z = num,
                                        }
                                        b.position = AdmPosition::Cartesian(cart);
                                    }
                                    _ => {}
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            Event::End(e) => {
                let tag = e.name().as_ref().to_owned();
                match tag.as_str() {
                    "audioProgramme" => {
                        if let Some(p) = cur_prog.take() {
                            doc.programmes.push(p);
                        }
                    }
                    "audioContent" => {
                        if let Some(c) = cur_cont.take() {
                            doc.contents.push(c);
                        }
                    }
                    "audioObject" => {
                        if let Some(o) = cur_obj.take() {
                            doc.objects.push(o);
                        }
                    }
                    "audioPackFormat" => {
                        if let Some(pk) = cur_pack.take() {
                            doc.pack_formats.push(pk);
                        }
                    }
                    "audioChannelFormat" => {
                        if let Some(cf) = cur_chan.take() {
                            doc.channel_formats.push(cf);
                        }
                    }
                    "audioBlockFormat" => {
                        if let (Some(cf), Some(bf)) = (cur_chan.as_mut(), cur_block.take()) {
                            cf.blocks.push(bf);
                        }
                    }
                    "audioTrackUID" => {
                        if let Some(u) = cur_uid.take() {
                            doc.track_uids.push(u);
                        }
                    }
                    "position" => cur_coord = None,
                    _ => {}
                }
                stack.pop();
            }
            Event::DocType(_) => {
                return Err(adm_sec_err("DOCTYPE declarations are forbidden"));
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(doc)
}
