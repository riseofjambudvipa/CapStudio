// SPDX-License-Identifier: Apache-2.0

//! Private `iXML` `<BWFXML>` encoder and decoder via `quick-xml` for `bwf_ixml_meta`.

use std::io::Cursor;

use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};
use quick_xml::{Reader, Writer};

use crate::bwf_ixml_meta::{IxmlMetadata, IxmlTrack, bwf_err};
use crate::error::Result;

fn write_xml_elem(writer: &mut Writer<Cursor<Vec<u8>>>, tag: &str, value: &str) -> Result<()> {
    writer.write_event(Event::Start(BytesStart::new(tag)))?;
    writer.write_event(Event::Text(BytesText::new(value)))?;
    writer.write_event(Event::End(BytesEnd::new(tag)))?;
    Ok(())
}

/// Serializes `IxmlMetadata` into a canonical UTF-8 `<BWFXML>` payload via `quick-xml`.
pub fn encode_ixml_impl(meta: &IxmlMetadata) -> Result<Vec<u8>> {
    let mut writer = Writer::new_with_indent(Cursor::new(Vec::new()), ' ', 2);
    writer.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;
    writer.write_event(Event::Start(BytesStart::new("BWFXML")))?;
    write_xml_elem(&mut writer, "IXML_VERSION", "1.52")?;
    if !meta.project.is_empty() {
        write_xml_elem(&mut writer, "PROJECT", &meta.project)?;
    }
    if !meta.scene.is_empty() {
        write_xml_elem(&mut writer, "SCENE", &meta.scene)?;
    }
    if !meta.take.is_empty() {
        write_xml_elem(&mut writer, "TAKE", &meta.take)?;
    }
    if !meta.tape.is_empty() {
        write_xml_elem(&mut writer, "TAPE", &meta.tape)?;
    }
    if !meta.note.is_empty() {
        write_xml_elem(&mut writer, "NOTE", &meta.note)?;
    }
    if !meta.timecode_rate.is_empty() || !meta.timecode_flag.is_empty() {
        writer.write_event(Event::Start(BytesStart::new("SPEED")))?;
        if !meta.timecode_rate.is_empty() {
            write_xml_elem(&mut writer, "TIMECODE_RATE", &meta.timecode_rate)?;
        }
        if !meta.timecode_flag.is_empty() {
            write_xml_elem(&mut writer, "TIMECODE_FLAG", &meta.timecode_flag)?;
        }
        writer.write_event(Event::End(BytesEnd::new("SPEED")))?;
    }
    if !meta.tracks.is_empty() {
        writer.write_event(Event::Start(BytesStart::new("TRACK_LIST")))?;
        write_xml_elem(&mut writer, "TRACK_COUNT", &meta.tracks.len().to_string())?;
        for tr in &meta.tracks {
            writer.write_event(Event::Start(BytesStart::new("TRACK")))?;
            write_xml_elem(&mut writer, "CHANNEL_INDEX", &tr.channel_index.to_string())?;
            write_xml_elem(
                &mut writer,
                "INTERLEAVE_INDEX",
                &tr.interleave_index.to_string(),
            )?;
            write_xml_elem(&mut writer, "NAME", &tr.name)?;
            write_xml_elem(&mut writer, "FUNCTION", &tr.function)?;
            writer.write_event(Event::End(BytesEnd::new("TRACK")))?;
        }
        writer.write_event(Event::End(BytesEnd::new("TRACK_LIST")))?;
    }
    writer.write_event(Event::End(BytesEnd::new("BWFXML")))?;
    Ok(writer.into_inner().into_inner())
}

const MAX_IXML_BYTES: usize = 4 * 1024 * 1024;
const MAX_IXML_DEPTH: usize = 32;
const MAX_IXML_TRACKS: usize = 1024;

fn contains_ascii_ci(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w.eq_ignore_ascii_case(needle))
}

/// Parses an `iXML` `<BWFXML>` chunk payload via `quick-xml` (fail-closed on malformed XML).
pub fn decode_ixml_impl(bytes: &[u8]) -> Result<IxmlMetadata> {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    if end > MAX_IXML_BYTES {
        return Err(bwf_err(format!("iXML payload {end} bytes exceeds {MAX_IXML_BYTES} byte limit")));
    }
    let slice = &bytes[..end];
    if contains_ascii_ci(slice, b"<!DOCTYPE") || contains_ascii_ci(slice, b"<!ENTITY") {
        return Err(bwf_err("iXML payload must not contain DOCTYPE or ENTITY declarations"));
    }
    let xml = std::str::from_utf8(slice)
        .map_err(|e| bwf_err(format!("iXML payload is not valid UTF-8: {e}")))?;
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut meta = IxmlMetadata::default();
    let mut stack: Vec<String> = Vec::new();
    let mut current_track: Option<IxmlTrack> = None;
    let mut saw_root = false;

    loop {
        match reader.read_event()? {
            Event::Start(e) => {
                let tag = e.name().as_ref().to_owned();
                if tag == "BWFXML" {
                    saw_root = true;
                } else if tag == "TRACK" {
                    current_track = Some(IxmlTrack {
                        channel_index: 0,
                        interleave_index: 0,
                        name: String::new(),
                        function: String::new(),
                    });
                }
                if stack.len() >= MAX_IXML_DEPTH {
                    return Err(bwf_err(format!("iXML nesting depth exceeds {MAX_IXML_DEPTH}")));
                }
                stack.push(tag);
            }
            Event::DocType(_) => {
                return Err(bwf_err("iXML DOCTYPE declarations are forbidden"));
            }
            Event::End(e) => {
                let tag = e.name().as_ref().to_owned();
                if tag == "TRACK"
                    && let Some(tr) = current_track.take()
                {
                    if meta.tracks.len() >= MAX_IXML_TRACKS {
                        return Err(bwf_err(format!("iXML track count exceeds {MAX_IXML_TRACKS}")));
                    }
                    meta.tracks.push(tr);
                }
                stack.pop();
            }
            Event::Text(t) => {
                let val = t.xml10_content().into_owned();
                if let Some(tag) = stack.last().map(String::as_str) {
                    if let Some(tr) = current_track.as_mut() {
                        match tag {
                            "CHANNEL_INDEX" => {
                                tr.channel_index = val
                                    .parse()
                                    .map_err(|_| bwf_err(format!("invalid CHANNEL_INDEX '{val}'")))?;
                            }
                            "INTERLEAVE_INDEX" => {
                                tr.interleave_index = val.parse().map_err(|_| {
                                    bwf_err(format!("invalid INTERLEAVE_INDEX '{val}'"))
                                })?;
                            }
                            "NAME" => tr.name = val,
                            "FUNCTION" => tr.function = val,
                            _ => {}
                        }
                    } else {
                        match tag {
                            "PROJECT" => meta.project = val,
                            "SCENE" => meta.scene = val,
                            "TAKE" => meta.take = val,
                            "TAPE" => meta.tape = val,
                            "NOTE" => meta.note = val,
                            "TIMECODE_RATE" => meta.timecode_rate = val,
                            "TIMECODE_FLAG" => meta.timecode_flag = val,
                            _ => {}
                        }
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !saw_root {
        return Err(bwf_err("iXML chunk missing <BWFXML> root element"));
    }
    Ok(meta)
}
