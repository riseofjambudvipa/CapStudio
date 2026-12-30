// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Timestamp, block-splitting, and ASS karaoke helpers for `subtitles.rs`.

use super::WordHighlight;
use crate::error::{OfflineAiError, OfflineAiResult};

pub(super) fn inv(msg: impl Into<String>) -> OfflineAiError {
    OfflineAiError::InvalidArgument(msg.into())
}

pub(super) fn normalize_input(input: &str) -> OfflineAiResult<String> {
    let norm = input.strip_prefix('\u{feff}').unwrap_or(input).replace("\r\n", "\n").replace('\r', "\n");
    if norm.trim().is_empty() { return Err(inv("subtitle input is empty")); }
    Ok(norm)
}

pub(super) fn split_blocks(norm: &str) -> Vec<String> {
    let (mut blocks, mut cur) = (Vec::new(), Vec::new());
    for line in norm.lines() {
        if line.trim().is_empty() {
            if !cur.is_empty() { blocks.push(cur.join("\n")); cur.clear(); }
        } else {
            cur.push(line);
        }
    }
    if !cur.is_empty() { blocks.push(cur.join("\n")); }
    blocks
}

pub(super) fn parse_arrow_range(line: &str, srt_mode: bool) -> OfflineAiResult<(u64, u64)> {
    let mut parts = line.split("-->");
    let (start_raw, end_opts) = (parts.next().unwrap_or("").trim(), parts.next().unwrap_or("").trim());
    if parts.next().is_some() || start_raw.is_empty() || end_opts.is_empty() {
        return Err(inv(format!("malformed timecode range `{line}`")));
    }
    let start_ms = parse_hms_ts(start_raw, srt_mode)?;
    let end_ms = parse_hms_ts(end_opts.split_whitespace().next().unwrap_or(""), srt_mode)?;
    if end_ms <= start_ms { return Err(inv(format!("reversed/zero timecode `{line}`"))); }
    Ok((start_ms, end_ms))
}

pub(super) fn parse_hms_ts(raw: &str, srt_mode: bool) -> OfflineAiResult<u64> {
    let (hms, frac) = raw.split_once(if srt_mode { ',' } else { '.' }).ok_or_else(|| inv(format!("malformed timestamp `{raw}`")))?;
    if frac.len() != 3 || !frac.bytes().all(|b| b.is_ascii_digit()) {
        return Err(inv(format!("invalid milliseconds in `{raw}`")));
    }
    let ms: u64 = frac.parse().map_err(|_| inv("invalid ms"))?;
    let parts: Vec<&str> = hms.split(':').collect();
    let (h, m, s) = match (srt_mode, parts.as_slice()) {
        (_, [h, m, s]) => (parse_u64(h)?, parse_u64(m)?, parse_u64(s)?),
        (false, [m, s]) => (0, parse_u64(m)?, parse_u64(s)?),
        _ => return Err(inv(format!("malformed timestamp `{raw}`"))),
    };
    if m >= 60 || s >= 60 { return Err(inv(format!("out-of-range timestamp `{raw}`"))); }
    checked_hms_to_ms(h, m, s, ms)
}

pub(super) fn parse_ass_ts(raw: &str) -> OfflineAiResult<u64> {
    let (hms, frac) = raw.split_once('.').ok_or_else(|| inv(format!("malformed ASS timestamp `{raw}`")))?;
    if !(2..=3).contains(&frac.len()) || !frac.bytes().all(|b| b.is_ascii_digit()) {
        return Err(inv(format!("invalid ASS fraction `{raw}`")));
    }
    let val: u64 = frac.parse().map_err(|_| inv("invalid ASS fraction"))?;
    let ms = if frac.len() == 2 { val * 10 } else { val };
    let parts: Vec<&str> = hms.split(':').collect();
    if parts.len() != 3 { return Err(inv(format!("malformed ASS timestamp `{raw}`"))); }
    let (h, m, s) = (parse_u64(parts[0])?, parse_u64(parts[1])?, parse_u64(parts[2])?);
    if m >= 60 || s >= 60 { return Err(inv(format!("out-of-range ASS timestamp `{raw}`"))); }
    checked_hms_to_ms(h, m, s, ms)
}

fn checked_hms_to_ms(h: u64, m: u64, s: u64, ms: u64) -> OfflineAiResult<u64> {
    h.checked_mul(60)
        .and_then(|v| v.checked_add(m))
        .and_then(|v| v.checked_mul(60))
        .and_then(|v| v.checked_add(s))
        .and_then(|v| v.checked_mul(1_000))
        .and_then(|v| v.checked_add(ms))
        .ok_or_else(|| inv("timecode numeric overflow"))
}

pub(super) fn parse_u64(tok: &str) -> OfflineAiResult<u64> {
    if tok.is_empty() || !tok.bytes().all(|b| b.is_ascii_digit()) {
        return Err(inv(format!("non-numeric timecode `{tok}`")));
    }
    tok.parse().map_err(|_| inv("timecode numeric overflow"))
}

pub(super) fn fmt_hms(ms: u64, sep: char) -> String {
    format!("{:02}:{:02}:{:02}{sep}{:03}", ms / 3_600_000, (ms / 60_000) % 60, (ms / 1_000) % 60, ms % 1_000)
}

pub(super) fn fmt_ass_ts(ms: u64) -> String {
    format!("{}:{:02}:{:02}.{:02}", ms / 3_600_000, (ms / 60_000) % 60, (ms / 1_000) % 60, (ms / 10) % 100)
}

pub(super) fn extract_vtt_voice_tag(raw: &str) -> (Option<String>, String) {
    if let Some(rest) = raw.strip_prefix("<v ")
        && let Some((speaker, body)) = rest.split_once('>')
        && !speaker.trim().is_empty()
    {
        return (Some(speaker.trim().to_string()), body.strip_suffix("</v>").unwrap_or(body).to_string());
    }
    (None, raw.to_string())
}

pub(super) fn fmt_ass_words(words: &[WordHighlight], color: &str) -> String {
    words
        .iter()
        .map(|w| format!("{{\\kf{}\\1c{color}&}}{}", w.end_ms.saturating_sub(w.start_ms).div_ceil(10).max(1), w.text.replace('\n', "\\N")))
        .collect::<Vec<_>>()
        .join(" ")
}

pub(super) fn parse_ass_text_and_highlights(raw: &str, cue_start_ms: u64) -> (String, Vec<WordHighlight>) {
    let (mut plain, mut words, mut cursor_ms, mut rest) = (String::with_capacity(raw.len()), Vec::new(), cue_start_ms, raw);
    while let Some(open) = rest.find('{') {
        plain.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else { plain.push_str(&rest[open..]); rest = ""; break; };
        let tag = &after[..close];
        rest = &after[close + 1..];
        if let Some(cs) = extract_ass_karaoke_cs(tag) {
            let end_seg = rest.find('{').unwrap_or(rest.len());
            let seg = &rest[..end_seg];
            plain.push_str(seg);
            rest = &rest[end_seg..];
            let clean = seg.replace("\\N", "\n").replace("\\n", "\n");
            let trimmed = clean.trim();
            let dur_ms = cs.saturating_mul(10).max(10);
            if !trimmed.is_empty() {
                words.push(WordHighlight { text: trimmed.to_string(), start_ms: cursor_ms, end_ms: cursor_ms.saturating_add(dur_ms) });
            }
            cursor_ms = cursor_ms.saturating_add(dur_ms);
        }
    }
    plain.push_str(rest);
    (plain.replace("\\N", "\n").replace("\\n", "\n"), words)
}

fn extract_ass_karaoke_cs(tag: &str) -> Option<u64> {
    for part in tag.split('\\').skip(1) {
        let d = part.strip_prefix("kf").or_else(|| part.strip_prefix("ko")).or_else(|| part.strip_prefix('k'))?;
        let num: String = d.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(cs) = num.parse::<u64>() { return Some(cs); }
    }
    None
}
