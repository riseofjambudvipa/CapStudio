// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Full `.srt`, `.vtt` (WebVTT), and `.ass` (SubStation Alpha) subtitle parser and exporter.

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};

/// Supported subtitle container formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleFormat {
    /// SubRip Text (`.srt`).
    Srt,
    /// Web Video Text Tracks (`.vtt`).
    Vtt,
    /// Advanced SubStation Alpha v4+ (`.ass`).
    Ass,
}

/// Word-level timing entry for active-word karaoke/highlight rendering.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordHighlight {
    /// Surface text of the word (Unicode/Devanagari preserved).
    pub text: String,
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds (`> start_ms`).
    pub end_ms: u64,
}

/// A single validated subtitle cue with exact millisecond timing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubtitleCue {
    /// 1-based cue index.
    pub index: usize,
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds (`> start_ms`).
    pub end_ms: u64,
    /// Cue body text (multi-line `\n` and Unicode preserved).
    pub text: String,
    /// Optional speaker label (e.g. `"Speaker 1"`).
    pub speaker: Option<String>,
    /// Optional word-level highlight spans for ASS active-word styling.
    pub words: Vec<WordHighlight>,
}

impl SubtitleCue {
    /// Validates cue timestamps, non-empty text, and optional word highlight spans.
    pub fn validate(&self) -> OfflineAiResult<()> {
        if self.end_ms <= self.start_ms {
            return Err(inv(format!("cue {} has non-positive duration", self.index)));
        }
        if self.text.trim().is_empty() {
            return Err(inv(format!("cue {} has empty text", self.index)));
        }
        if self.words.iter().any(|w| w.text.trim().is_empty() || w.end_ms <= w.start_ms) {
            return Err(inv(format!("cue {} has invalid word highlight", self.index)));
        }
        Ok(())
    }

    /// Builds validated subtitle cues from Whisper `WordTimestamp` entries.
    pub fn from_word_timestamps(
        words: &[crate::whisper_onnx::WordTimestamp],
        max_words_per_cue: usize,
        max_gap_ms: u64,
        speaker: Option<&str>,
    ) -> OfflineAiResult<Vec<Self>> {
        crate::whisper_onnx::words_to_subtitle_cues(words, max_words_per_cue, max_gap_ms, speaker)
    }
}

/// Styling configuration for the `[V4+ Styles]` section of an `.ass` export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssStyle {
    /// Style name referenced by `Dialogue:` rows.
    pub name: String,
    /// Font family name.
    pub font_name: String,
    /// Font size in script pixels.
    pub font_size: u32,
    /// Primary text color (`&HAABBGGRR`).
    pub primary_color: String,
    /// Secondary highlight color (`&HAABBGGRR`).
    pub secondary_color: String,
    /// Outline border color (`&HAABBGGRR`).
    pub outline_color: String,
    /// Shadow/box background color (`&HAABBGGRR`).
    pub back_color: String,
    /// Numpad alignment (`1..=9`, default `2`).
    pub alignment: u8,
    /// Vertical margin in script pixels.
    pub margin_v: u32,
}

impl Default for AssStyle {
    fn default() -> Self {
        Self {
            name: "Default".into(),
            font_name: "Noto Sans".into(),
            font_size: 54,
            primary_color: "&H00FFFFFF".into(),
            secondary_color: "&H0000FFFF".into(),
            outline_color: "&H00000000".into(),
            back_color: "&H80000000".into(),
            alignment: 2,
            margin_v: 48,
        }
    }
}

/// Export options for `.ass` (SubStation Alpha) subtitle serialization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssExportOptions {
    /// Script title written to `[Script Info]`.
    pub title: String,
    /// Horizontal canvas resolution (`PlayResX`).
    pub play_res_x: u32,
    /// Vertical canvas resolution (`PlayResY`).
    pub play_res_y: u32,
    /// Primary subtitle style definition.
    pub style: AssStyle,
    /// Active-word highlight color override (`&HAABBGGRR`).
    pub highlight_color: String,
}

impl Default for AssExportOptions {
    fn default() -> Self {
        Self {
            title: "CapStudio Subtitles".into(),
            play_res_x: 1920,
            play_res_y: 1080,
            style: AssStyle::default(),
            highlight_color: "&H0000FFFF".into(),
        }
    }
}

/// Parses subtitles in the specified `format`.
pub fn parse_subtitles(format: SubtitleFormat, input: &str) -> OfflineAiResult<Vec<SubtitleCue>> {
    match format {
        SubtitleFormat::Srt => parse_srt(input),
        SubtitleFormat::Vtt => parse_vtt(input),
        SubtitleFormat::Ass => parse_ass(input),
    }
}

/// Serializes validated cues into the specified `format`.
pub fn serialize_subtitles(
    format: SubtitleFormat,
    cues: &[SubtitleCue],
    ass_options: Option<&AssExportOptions>,
) -> OfflineAiResult<String> {
    match format {
        SubtitleFormat::Srt => serialize_srt(cues),
        SubtitleFormat::Vtt => serialize_vtt(cues),
        SubtitleFormat::Ass => serialize_ass(cues, ass_options.unwrap_or(&AssExportOptions::default())),
    }
}

/// Parses a SubRip (`.srt`) document into validated millisecond-accurate cues.
pub fn parse_srt(input: &str) -> OfflineAiResult<Vec<SubtitleCue>> {
    let norm = normalize_input(input)?;
    let mut cues = Vec::new();
    for block in split_blocks(&norm) {
        let lines: Vec<&str> = block.lines().collect();
        if lines.len() < 2 {
            return Err(inv(format!("malformed SRT block: `{block}`")));
        }
        let (tc_idx, index) = if lines[0].contains("-->") {
            (0usize, cues.len() + 1)
        } else {
            let idx = lines[0].trim().parse::<usize>().map_err(|_| inv("invalid SRT cue index"))?;
            (1usize, idx)
        };
        if tc_idx >= lines.len() || !lines[tc_idx].contains("-->") {
            return Err(inv("missing SRT timecode separator"));
        }
        let (start_ms, end_ms) = parse_arrow_range(lines[tc_idx], true)?;
        let text = lines[tc_idx + 1..].join("\n").trim_matches('\n').to_string();
        let cue = SubtitleCue { index, start_ms, end_ms, text, speaker: None, words: Vec::new() };
        cue.validate()?;
        cues.push(cue);
    }
    if cues.is_empty() {
        return Err(inv("SRT input contains no subtitle cues"));
    }
    Ok(cues)
}

/// Parses a WebVTT (`.vtt`) document into validated millisecond-accurate cues.
pub fn parse_vtt(input: &str) -> OfflineAiResult<Vec<SubtitleCue>> {
    let norm = normalize_input(input)?;
    let blocks = split_blocks(&norm);
    if !blocks.first().and_then(|b| b.lines().next()).unwrap_or("").trim().starts_with("WEBVTT") {
        return Err(inv("VTT input must begin with a WEBVTT header"));
    }
    let mut cues = Vec::new();
    for block in blocks.into_iter().skip(1) {
        let t = block.trim_start();
        if t.starts_with("NOTE") || t.starts_with("STYLE") || t.starts_with("REGION") {
            continue;
        }
        let lines: Vec<&str> = block.lines().collect();
        let tc_idx = lines.iter().position(|l| l.contains("-->")).ok_or_else(|| inv("missing VTT timecode"))?;
        let (start_ms, end_ms) = parse_arrow_range(lines[tc_idx], false)?;
        let raw_text = lines[tc_idx + 1..].join("\n").trim_matches('\n').to_string();
        let (speaker, text) = extract_vtt_voice_tag(&raw_text);
        let cue = SubtitleCue { index: cues.len() + 1, start_ms, end_ms, text, speaker, words: Vec::new() };
        cue.validate()?;
        cues.push(cue);
    }
    if cues.is_empty() {
        return Err(inv("VTT input contains no subtitle cues"));
    }
    Ok(cues)
}

/// Parses an Advanced SubStation Alpha (`.ass`) document into validated cues.
pub fn parse_ass(input: &str) -> OfflineAiResult<Vec<SubtitleCue>> {
    let norm = normalize_input(input)?;
    let (mut in_events, mut s_col, mut e_col, mut n_col, mut t_col) = (false, 1, 2, 4, 9);
    let mut cues = Vec::new();
    for raw_line in norm.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_events = line.eq_ignore_ascii_case("[Events]");
            continue;
        }
        if !in_events {
            continue;
        }
        if let Some(rest) = line.strip_prefix("Format:") {
            for (i, col) in rest.split(',').map(str::trim).enumerate() {
                if col.eq_ignore_ascii_case("Start") { s_col = i; }
                else if col.eq_ignore_ascii_case("End") { e_col = i; }
                else if col.eq_ignore_ascii_case("Name") || col.eq_ignore_ascii_case("Actor") { n_col = i; }
                else if col.eq_ignore_ascii_case("Text") { t_col = i; }
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("Dialogue:") {
            let fields: Vec<&str> = rest.trim_start().splitn(t_col + 1, ',').collect();
            if fields.len() <= t_col.max(s_col).max(e_col).max(n_col) {
                return Err(inv(format!("malformed ASS Dialogue line: `{line}`")));
            }
            let start_ms = parse_ass_ts(fields[s_col].trim())?;
            let end_ms = parse_ass_ts(fields[e_col].trim())?;
            let actor = fields[n_col].trim();
            let speaker = (!actor.is_empty()).then(|| actor.to_string());
            let (text, words) = parse_ass_text_and_highlights(fields[t_col], start_ms);
            let cue = SubtitleCue { index: cues.len() + 1, start_ms, end_ms, text, speaker, words };
            cue.validate()?;
            cues.push(cue);
        }
    }
    if cues.is_empty() {
        return Err(inv("ASS input contains no Dialogue events"));
    }
    Ok(cues)
}

/// Serializes cues to SubRip (`.srt`) format.
pub fn serialize_srt(cues: &[SubtitleCue]) -> OfflineAiResult<String> {
    if cues.is_empty() {
        return Err(inv("cannot serialize empty subtitle cue list"));
    }
    let mut out = String::new();
    for (i, cue) in cues.iter().enumerate() {
        cue.validate()?;
        if i > 0 { out.push('\n'); }
        out.push_str(&format!("{}\n{} --> {}\n{}\n", i + 1, fmt_hms(cue.start_ms, ','), fmt_hms(cue.end_ms, ','), cue.text));
    }
    Ok(out)
}

/// Serializes cues to WebVTT (`.vtt`) format.
pub fn serialize_vtt(cues: &[SubtitleCue]) -> OfflineAiResult<String> {
    if cues.is_empty() {
        return Err(inv("cannot serialize empty subtitle cue list"));
    }
    let mut out = String::from("WEBVTT\n\n");
    for (i, cue) in cues.iter().enumerate() {
        cue.validate()?;
        if i > 0 { out.push('\n'); }
        out.push_str(&format!("{} --> {}\n", fmt_hms(cue.start_ms, '.'), fmt_hms(cue.end_ms, '.')));
        if let Some(sp) = cue.speaker.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            out.push_str(&format!("<v {sp}>"));
        }
        out.push_str(&cue.text);
        out.push('\n');
    }
    Ok(out)
}

/// Serializes cues to Advanced SubStation Alpha (`.ass`) format with active-word highlight tags.
pub fn serialize_ass(cues: &[SubtitleCue], options: &AssExportOptions) -> OfflineAiResult<String> {
    if cues.is_empty() {
        return Err(inv("cannot serialize empty subtitle cue list"));
    }
    let s = &options.style;
    let mut out = format!(
        "[Script Info]\nTitle: {}\nScriptType: v4.00+\nPlayResX: {}\nPlayResY: {}\nWrapStyle: 0\nScaledBorderAndShadow: yes\n\n\
         [V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n\
         Style: {},{},{},{},{},{},{},0,0,0,0,100,100,0,0,1,2,1,{},32,32,{},1\n\n\
         [Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n",
        options.title, options.play_res_x, options.play_res_y, s.name, s.font_name, s.font_size,
        s.primary_color, s.secondary_color, s.outline_color, s.back_color, s.alignment, s.margin_v
    );
    for cue in cues {
        cue.validate()?;
        let actor = cue.speaker.as_deref().unwrap_or("").trim();
        let body = if cue.words.is_empty() {
            cue.text.replace('\n', "\\N")
        } else {
            fmt_ass_words(&cue.words, &options.highlight_color)
        };
        out.push_str(&format!("Dialogue: 0,{},{},{},{actor},0,0,0,,{body}\n", fmt_ass_ts(cue.start_ms), fmt_ass_ts(cue.end_ms), s.name));
    }
    Ok(out)
}

fn inv(msg: impl Into<String>) -> OfflineAiError {
    OfflineAiError::InvalidArgument(msg.into())
}

fn normalize_input(input: &str) -> OfflineAiResult<String> {
    let norm = input.strip_prefix('\u{feff}').unwrap_or(input).replace("\r\n", "\n").replace('\r', "\n");
    if norm.trim().is_empty() { return Err(inv("subtitle input is empty")); }
    Ok(norm)
}

fn split_blocks(norm: &str) -> Vec<String> {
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

fn parse_arrow_range(line: &str, srt_mode: bool) -> OfflineAiResult<(u64, u64)> {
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

fn parse_hms_ts(raw: &str, srt_mode: bool) -> OfflineAiResult<u64> {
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
    Ok(((h * 60 + m) * 60 + s) * 1_000 + ms)
}

fn parse_ass_ts(raw: &str) -> OfflineAiResult<u64> {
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
    Ok(((h * 60 + m) * 60 + s) * 1_000 + ms)
}

fn parse_u64(tok: &str) -> OfflineAiResult<u64> {
    if tok.is_empty() || !tok.bytes().all(|b| b.is_ascii_digit()) {
        return Err(inv(format!("non-numeric timecode `{tok}`")));
    }
    tok.parse().map_err(|_| inv("timecode numeric overflow"))
}

fn fmt_hms(ms: u64, sep: char) -> String {
    format!("{:02}:{:02}:{:02}{sep}{:03}", ms / 3_600_000, (ms / 60_000) % 60, (ms / 1_000) % 60, ms % 1_000)
}

fn fmt_ass_ts(ms: u64) -> String {
    format!("{}:{:02}:{:02}.{:02}", ms / 3_600_000, (ms / 60_000) % 60, (ms / 1_000) % 60, (ms / 10) % 100)
}

fn extract_vtt_voice_tag(raw: &str) -> (Option<String>, String) {
    if let Some(rest) = raw.strip_prefix("<v ")
        && let Some((speaker, body)) = rest.split_once('>')
        && !speaker.trim().is_empty()
    {
        return (Some(speaker.trim().to_string()), body.strip_suffix("</v>").unwrap_or(body).to_string());
    }
    (None, raw.to_string())
}

fn fmt_ass_words(words: &[WordHighlight], color: &str) -> String {
    words
        .iter()
        .map(|w| format!("{{\\kf{}\\1c{color}&}}{}", w.end_ms.saturating_sub(w.start_ms).div_ceil(10).max(1), w.text.replace('\n', "\\N")))
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse_ass_text_and_highlights(raw: &str, cue_start_ms: u64) -> (String, Vec<WordHighlight>) {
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
