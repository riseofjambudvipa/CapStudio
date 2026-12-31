// SPDX-License-Identifier: Apache-2.0

//! Milestone 33.2 — Broadcast W3C TTML / IMSC 1.1 Subtitle & MP4 Chapter (`chpl`/`tx3g`) Codec.
//!
//! Pure-Rust, Zero-GPL IMSC 1.1 Text Profile XML emitter & fail-closed validator
//! (blocking XXE/DTD/external URIs/control chars/depth bombs) plus exact big-endian
//! MP4 `chpl` (Nero FullBox v1) and QuickTime/3GPP `tx3g` sample-entry codecs.

use serde::{Deserialize, Serialize};

use crate::error::{InterchangeError, Result as InterchangeResult};

/// Maximum TTML XML input size (16 MiB).
pub const MAX_TTML_BYTES: usize = 16 * 1024 * 1024;
/// Maximum XML nesting depth permitted by the fail-closed parser.
pub const MAX_TTML_DEPTH: usize = 32;
/// Maximum MP4 `chpl` chapter count (`u8::MAX`).
pub const MAX_MP4_CHAPTERS: usize = 255;

/// Single timed subtitle cue for W3C TTML / IMSC 1.1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TtmlCue {
    /// Region identifier (e.g. `"bottom"`).
    pub region: String,
    /// Start time in milliseconds.
    pub begin_ms: u64,
    /// End time in milliseconds (`> begin_ms`).
    pub end_ms: u64,
    /// UTF-8 subtitle text.
    pub text: String,
}

/// Minimal IMSC 1.1 Text Profile document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TtmlDocument {
    /// BCP 47 language tag (e.g. `"en"`, `"hi"`, `"ar"`).
    pub language: String,
    /// Ordered timed subtitle cues.
    pub cues: Vec<TtmlCue>,
}

/// MP4 chapter entry (Nero `chpl` v1 / QuickTime `tx3g`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mp4Chapter {
    /// Start timestamp in milliseconds (converted to 100ns ticks in `chpl`).
    pub start_ms: u64,
    /// UTF-8 chapter title (`<= 255` UTF-8 bytes for `chpl` Pascal string).
    pub title: String,
}

/// Validation report for TTML/IMSC 1.1 XML.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TtmlValidationReport {
    /// True when document passed all security and IMSC 1.1 structural checks.
    pub valid: bool,
    /// Parsed cue count.
    pub cue_count: usize,
    /// Detected `xml:lang` attribute.
    pub language: String,
    /// Maximum XML element nesting depth observed.
    pub max_depth: usize,
}

/// Formats milliseconds as `HH:MM:SS.mmm` per W3C TTML clock-time.
pub fn format_ttml_clock_ms(ms: u64) -> String {
    let hours = ms / 3_600_000;
    let rem_h = ms % 3_600_000;
    let mins = rem_h / 60_000;
    let rem_m = rem_h % 60_000;
    let secs = rem_m / 1_000;
    let millis = rem_m % 1_000;
    format!("{hours:02}:{mins:02}:{secs:02}.{millis:03}")
}

/// Parses `HH:MM:SS.mmm` clock-time into milliseconds.
pub fn parse_ttml_clock_ms(s: &str) -> InterchangeResult<u64> {
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 3 {
        return Err(InterchangeError::TtmlParse(format!("invalid TTML clock-time: {s}")));
    }
    let h: u64 = parts[0]
        .parse()
        .map_err(|_| InterchangeError::TtmlParse(format!("invalid TTML hours: {s}")))?;
    let m: u64 = parts[1]
        .parse()
        .map_err(|_| InterchangeError::TtmlParse(format!("invalid TTML minutes: {s}")))?;
    let sec_parts: Vec<&str> = parts[2].split('.').collect();
    if sec_parts.len() != 2 || sec_parts[1].len() != 3 {
        return Err(InterchangeError::TtmlParse(format!("invalid TTML seconds.millis: {s}")));
    }
    let sec: u64 = sec_parts[0]
        .parse()
        .map_err(|_| InterchangeError::TtmlParse(format!("invalid TTML seconds: {s}")))?;
    let ms: u64 = sec_parts[1]
        .parse()
        .map_err(|_| InterchangeError::TtmlParse(format!("invalid TTML millis: {s}")))?;
    if m >= 60 || sec >= 60 {
        return Err(InterchangeError::TtmlParse(format!("TTML minutes/seconds out of range: {s}")));
    }
    Ok(h.saturating_mul(3_600_000)
        .saturating_add(m.saturating_mul(60_000))
        .saturating_add(sec.saturating_mul(1_000))
        .saturating_add(ms))
}

fn escape_xml_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

/// Emits a valid W3C TTML / IMSC 1.1 Text Profile XML document.
pub fn emit_ttml_imsc11(doc: &TtmlDocument) -> InterchangeResult<String> {
    if doc.language.trim().is_empty() || doc.language.len() > 32 {
        return Err(InterchangeError::TtmlValidation("TTML language tag must be 1..=32 chars".to_owned(),));
    }
    if doc.cues.is_empty() {
        return Err(InterchangeError::TtmlValidation("TTML document must contain at least one cue".to_owned(),));
    }
    let mut xml = String::new();
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<tt xmlns=\"http://www.w3.org/ns/ttml\"\n");
    xml.push_str("    xmlns:ttp=\"http://www.w3.org/ns/ttml#parameter\"\n");
    xml.push_str("    xmlns:tts=\"http://www.w3.org/ns/ttml#styling\"\n");
    xml.push_str("    xmlns:ittp=\"http://www.w3.org/ns/ttml/profile/imsc1#parameter\"\n");
    xml.push_str("    ttp:contentProfiles=\"http://www.w3.org/ns/ttml/profile/imsc1.1/text\"\n");
    xml.push_str("    ttp:timeBase=\"media\"\n");
    xml.push_str(&format!(
        "    xml:lang=\"{}\">\n",
        escape_xml_text(doc.language.trim())
    ));
    xml.push_str("  <head>\n    <styling>\n");
    xml.push_str("      <style xml:id=\"s0\" tts:fontFamily=\"proportionalSansSerif\" tts:fontSize=\"100%\" tts:color=\"#FFFFFFFF\" tts:textAlign=\"center\"/>\n");
    xml.push_str("    </styling>\n    <layout>\n");
    xml.push_str("      <region xml:id=\"bottom\" tts:origin=\"10% 80%\" tts:extent=\"80% 15%\" tts:displayAlign=\"after\"/>\n");
    xml.push_str("    </layout>\n  </head>\n  <body>\n    <div style=\"s0\">\n");
    for cue in &doc.cues {
        if cue.end_ms <= cue.begin_ms {
            return Err(InterchangeError::TtmlValidation("TTML cue end_ms must be > begin_ms".to_owned(),));
        }
        if cue.text.trim().is_empty() {
            return Err(InterchangeError::TtmlValidation("TTML cue text must be non-empty".to_owned(),));
        }
        let region = if cue.region.trim().is_empty() {
            "bottom"
        } else {
            cue.region.trim()
        };
        xml.push_str(&format!(
            "      <p region=\"{}\" begin=\"{}\" end=\"{}\">{}</p>\n",
            escape_xml_text(region),
            format_ttml_clock_ms(cue.begin_ms),
            format_ttml_clock_ms(cue.end_ms),
            escape_xml_text(&cue.text),
        ));
    }

    xml.push_str("    </div>\n  </body>\n</tt>\n");
    Ok(xml)
}

/// Validates a W3C TTML / IMSC 1.1 XML string with strict XXE/DTD/control-char/depth guards.
pub fn validate_ttml_imsc11(xml: &str) -> InterchangeResult<TtmlValidationReport> {
    if xml.is_empty() || xml.len() > MAX_TTML_BYTES {
        return Err(InterchangeError::TtmlValidation("TTML payload empty or exceeds 16 MiB cap".to_owned(),));
    }
    let upper = xml.to_ascii_uppercase();
    for forbidden in ["<!DOCTYPE", "<!ENTITY", "<!ELEMENT", "<!ATTLIST", "FILE://"] {
        if upper.contains(forbidden) {
            return Err(InterchangeError::TtmlValidation(format!("TTML security guard rejected forbidden token: {forbidden}")));
        }
    }
    for ch in xml.chars() {
        let code = ch as u32;
        let is_bad_ctrl = (code <= 0x08)
            || code == 0x0B
            || code == 0x0C
            || (0x0E..=0x1F).contains(&code);
        if is_bad_ctrl {
            return Err(InterchangeError::TtmlValidation("TTML contains forbidden XML 1.0 control character".to_owned(),));
        }
    }
    if !xml.contains("http://www.w3.org/ns/ttml")
        || !xml.contains("http://www.w3.org/ns/ttml/profile/imsc1.1/text")
    {
        return Err(InterchangeError::TtmlValidation("TTML missing required IMSC 1.1 namespace or contentProfiles".to_owned(),));
    }
    let mut tag_stack: Vec<&str> = Vec::new();
    let mut max_depth: usize = 0;
    let mut cue_count: usize = 0;
    let mut language = String::new();
    for seg in xml.split('<').skip(1) {
        let Some((tag_body, _)) = seg.split_once('>') else {
            return Err(InterchangeError::TtmlParse("unclosed XML tag".to_owned()));
        };
        let trimmed = tag_body.trim();
        if trimmed.starts_with('?') || trimmed.starts_with("!--") {
            continue;
        }
        if let Some(close_raw) = trimmed.strip_prefix('/') {
            let close_name = close_raw.split_whitespace().next().unwrap_or("");
            match tag_stack.pop() {
                Some(open_name) if open_name == close_name => {}
                _ => {
                    return Err(InterchangeError::TtmlParse(format!(
                        "mismatched or unexpected closing XML tag </{close_name}>"
                    )));
                }
            }
            continue;
        }
        let self_closing = trimmed.ends_with('/');
        let tag_name = trimmed
            .trim_end_matches('/')
            .split_whitespace()
            .next()
            .unwrap_or("");
        if tag_name.is_empty() {
            return Err(InterchangeError::TtmlParse("empty XML tag name".to_owned()));
        }
        if !self_closing {
            tag_stack.push(tag_name);
            if tag_stack.len() > MAX_TTML_DEPTH {
                return Err(InterchangeError::TtmlValidation(format!("TTML nesting depth exceeded {MAX_TTML_DEPTH}")));
            }
            max_depth = max_depth.max(tag_stack.len());
        }
        if trimmed.starts_with("tt ") || trimmed == "tt" {
            if let Some(lang) = extract_attr(trimmed, "xml:lang") {
                language = lang;
            }
        } else if trimmed.starts_with("p ") {
            let begin = extract_attr(trimmed, "begin").ok_or_else(|| {
                InterchangeError::TtmlValidation("TTML <p> missing begin attribute".to_owned())
            })?;
            let end = extract_attr(trimmed, "end").ok_or_else(|| {
                InterchangeError::TtmlValidation("TTML <p> missing end attribute".to_owned())
            })?;
            let b_ms = parse_ttml_clock_ms(&begin)?;
            let e_ms = parse_ttml_clock_ms(&end)?;
            if e_ms <= b_ms {
                return Err(InterchangeError::TtmlValidation("TTML <p> end must be > begin".to_owned(),));
            }
            cue_count += 1;
        }
    }
    if !tag_stack.is_empty() {
        return Err(InterchangeError::TtmlParse("TTML XML has unclosed elements".to_owned(),));
    }
    if language.is_empty() {
        return Err(InterchangeError::TtmlValidation("TTML root missing xml:lang".to_owned(),));
    }
    if cue_count == 0 {
        return Err(InterchangeError::TtmlValidation("TTML document contains zero <p> cues".to_owned(),));
    }

    Ok(TtmlValidationReport {
        valid: true,
        cue_count,
        language,
        max_depth,
    })
}

fn extract_attr(tag: &str, attr_name: &str) -> Option<String> {
    let needle = format!("{attr_name}=\"");
    let start = tag.find(&needle)? + needle.len();
    let rest = tag.get(start..)?;
    let end = rest.find('"')?;
    Some(rest.get(..end)?.to_owned())
}

/// Encodes MP4 Nero `chpl` FullBox (`version = 1`, big-endian 100ns ticks + Pascal UTF-8 title).
pub fn encode_mp4_chpl_box(chapters: &[Mp4Chapter]) -> InterchangeResult<Vec<u8>> {
    if chapters.len() > MAX_MP4_CHAPTERS {
        return Err(InterchangeError::TtmlValidation(format!("chpl supports at most {MAX_MP4_CHAPTERS} chapters")));
    }
    let mut payload = Vec::new();
    payload.push(1u8); // version = 1
    payload.extend_from_slice(&[0u8; 3]); // flags
    payload.extend_from_slice(&0u32.to_be_bytes()); // reserved
    payload.push(chapters.len() as u8); // entry_count
    let mut prev_ms: Option<u64> = None;
    for ch in chapters {
        if let Some(prev) = prev_ms
            && ch.start_ms < prev
        {
            return Err(InterchangeError::TtmlValidation("chpl chapters must be monotonically non-decreasing".to_owned(),));
        }
        prev_ms = Some(ch.start_ms);
        let title_bytes = ch.title.as_bytes();
        if title_bytes.len() > u8::MAX as usize {
            return Err(InterchangeError::TtmlValidation("chpl chapter title exceeds 255 UTF-8 bytes".to_owned(),));
        }
        let ticks_100ns = ch.start_ms.checked_mul(10_000).ok_or_else(|| {
            InterchangeError::TtmlValidation("chpl timestamp overflow".to_owned())
        })?;
        payload.extend_from_slice(&ticks_100ns.to_be_bytes());
        payload.push(title_bytes.len() as u8);
        payload.extend_from_slice(title_bytes);
    }
    let total_size = u32::try_from(8 + payload.len())
        .map_err(|_| InterchangeError::TtmlValidation("chpl box exceeds u32 size".to_owned()))?;
    let mut out = Vec::with_capacity(total_size as usize);
    out.extend_from_slice(&total_size.to_be_bytes());
    out.extend_from_slice(b"chpl");
    out.extend_from_slice(&payload);
    Ok(out)
}

/// Decodes and validates an MP4 Nero `chpl` FullBox (`version = 1`).
pub fn decode_mp4_chpl_box(bytes: &[u8]) -> InterchangeResult<Vec<Mp4Chapter>> {
    if bytes.len() < 17 {
        return Err(InterchangeError::TtmlParse("chpl box shorter than 17-byte header".to_owned(),));
    }
    let declared_size = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
    if declared_size != bytes.len() {
        return Err(InterchangeError::TtmlParse("chpl declared size mismatch".to_owned(),));
    }
    if bytes.get(4..8) != Some(b"chpl".as_slice()) {
        return Err(InterchangeError::TtmlParse("box type is not chpl".to_owned()));
    }
    if bytes[8] != 1 {
        return Err(InterchangeError::TtmlParse(format!("unsupported chpl version {}", bytes[8])));
    }
    let entry_count = bytes[16] as usize;
    let remaining = bytes.len().saturating_sub(17);
    if entry_count > remaining / 9 {
        return Err(InterchangeError::TtmlParse("chpl entry_count exceeds remaining bytes".to_owned(),));
    }
    let mut chapters = Vec::with_capacity(entry_count);
    let mut pos = 17usize;
    for _ in 0..entry_count {
        let tick_slice = bytes
            .get(pos..pos + 8)
            .ok_or_else(|| InterchangeError::TtmlParse("truncated chpl timestamp".to_owned()))?;
        let ticks = u64::from_be_bytes([
            tick_slice[0],
            tick_slice[1],
            tick_slice[2],
            tick_slice[3],
            tick_slice[4],
            tick_slice[5],
            tick_slice[6],
            tick_slice[7],
        ]);
        pos += 8;
        let title_len = *bytes
            .get(pos)
            .ok_or_else(|| InterchangeError::TtmlParse("truncated chpl title_len".to_owned()))?
            as usize;
        pos += 1;
        let title_bytes = bytes
            .get(pos..pos + title_len)
            .ok_or_else(|| InterchangeError::TtmlParse("truncated chpl title".to_owned()))?;
        pos += title_len;
        let title = std::str::from_utf8(title_bytes)
            .map_err(|_| InterchangeError::TtmlParse("non-UTF8 chpl chapter title".to_owned()))?
            .to_owned();
        chapters.push(Mp4Chapter {
            start_ms: ticks / 10_000,
            title,
        });
    }
    if pos != bytes.len() {
        return Err(InterchangeError::TtmlParse("trailing bytes after chpl entries".to_owned(),));
    }
    Ok(chapters)
}

/// Encodes a minimal QuickTime / 3GPP TS 26.245 `tx3g` timed-text sample entry box.
pub fn encode_tx3g_sample_entry(
    font_name: &str,
    font_size: u8,
    width: i16,
    height: i16,
) -> InterchangeResult<Vec<u8>> {
    let fname = font_name.as_bytes();
    if fname.is_empty() || fname.len() > u8::MAX as usize || font_size == 0 {
        return Err(InterchangeError::TtmlValidation("invalid tx3g font_name or font_size".to_owned(),));
    }
    let ftab_size = u32::try_from(8 + 2 + 2 + 1 + fname.len())
        .map_err(|_| InterchangeError::TtmlValidation("ftab size overflow".to_owned()))?;
    let mut ftab = Vec::with_capacity(ftab_size as usize);
    ftab.extend_from_slice(&ftab_size.to_be_bytes());
    ftab.extend_from_slice(b"ftab");
    ftab.extend_from_slice(&1u16.to_be_bytes()); // entry_count = 1
    ftab.extend_from_slice(&1u16.to_be_bytes()); // font_id = 1
    ftab.push(fname.len() as u8);
    ftab.extend_from_slice(fname);
    let total_size = u32::try_from(50 + ftab.len())
        .map_err(|_| InterchangeError::TtmlValidation("tx3g size overflow".to_owned()))?;
    let mut out = Vec::with_capacity(total_size as usize);
    out.extend_from_slice(&total_size.to_be_bytes());
    out.extend_from_slice(b"tx3g");
    out.extend_from_slice(&[0u8; 6]); // reserved
    out.extend_from_slice(&1u16.to_be_bytes()); // data_reference_index
    out.extend_from_slice(&0u32.to_be_bytes()); // displayFlags
    out.push(1u8); // horizontalJustification = center
    out.push(0xFFu8); // verticalJustification = bottom (-1)
    out.extend_from_slice(&[0, 0, 0, 0]); // backgroundColorRGBA
    out.extend_from_slice(&0i16.to_be_bytes()); // top
    out.extend_from_slice(&0i16.to_be_bytes()); // left
    out.extend_from_slice(&height.to_be_bytes()); // bottom
    out.extend_from_slice(&width.to_be_bytes()); // right
    out.extend_from_slice(&0u64.to_be_bytes()); // reserved
    out.extend_from_slice(&1u16.to_be_bytes()); // fontID
    out.push(0u8); // faceStyleFlags
    out.push(font_size);
    out.extend_from_slice(&[255, 255, 255, 255]); // textColorRGBA
    out.extend_from_slice(&ftab);
    Ok(out)
}
