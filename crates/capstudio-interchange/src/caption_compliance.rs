// SPDX-License-Identifier: Apache-2.0

//! Multi-standard broadcast caption compliance validator and auto-fixer (M23.5).
//!
//! Supports CEA-608, CEA-708, EBU-TT-D / W3C TTML2, and Netflix Timed Text rules
//! with Unicode UAX #29 Devanagari conjunct/matra line-break protection and
//! Unicode UAX #9 Arabic BiDi `FSI`/`PDI` isolation guards.

use serde::{Deserialize, Serialize};

use crate::error::{InterchangeError, Result};

/// Unicode First Strong Isolate (UAX #9).
pub const BIDI_FSI: char = '\u{2068}';
/// Unicode Pop Directional Isolate (UAX #9).
pub const BIDI_PDI: char = '\u{2069}';

const DEFAULT_FPS: f64 = 24.0;
const NETFLIX_MIN_DUR_FRAMES: f64 = 20.0;
const NETFLIX_MIN_GAP_FRAMES: f64 = 2.0;
const NETFLIX_GAP_CLOSE_MIN_FRAMES: f64 = 3.0;
const NETFLIX_GAP_CLOSE_MAX_FRAMES: f64 = 11.0;
const NETFLIX_SHOT_SNAP_SEC: f64 = 0.5;
const NETFLIX_CPS_LATIN: f64 = 20.0;
const NETFLIX_CPS_CJK_INDIC: f64 = 17.0;
const EBU_TTD_CPS_MIN: f64 = 15.0;
const EBU_TTD_CPS_MAX: f64 = 17.0;
const MAX_CUES_LIMIT: usize = 50_000;
const FLOAT_EPS: f64 = 0.05;

/// Broadcast caption compliance standard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptionStandard {
    /// CEA-608 line-21 captions (`32` chars/line, max `2` lines).
    Cea608,
    /// CEA-708 DTV closed captions (`42` chars/line, max `2` lines).
    Cea708,
    /// EBU-TT-D / W3C TTML2 broadcast delivery (`42` chars/line, `15–17` CPS).
    EbuTtD,
    /// Netflix Timed Text (`20f` min dur, `2f` gap, `3–11f` close, `0.5s` snap @ `24 fps`).
    NetflixTimedText,
}

/// Severity level for a caption compliance violation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViolationSeverity {
    Info,
    Warning,
    Error,
}

/// Single subtitle/caption cue with millisecond timing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaptionCue {
    pub index: usize,
    pub start_ms: f64,
    pub end_ms: f64,
    pub text: String,
}

/// Structured violation emitted during caption compliance validation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptionViolation {
    pub cue_index: usize,
    pub rule_code: String,
    pub severity: ViolationSeverity,
    pub message: String,
}

/// Request payload for caption compliance validation and optional auto-fixing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaptionComplianceRequest {
    pub standard: CaptionStandard,
    #[serde(default = "default_fps")]
    pub fps: f64,
    pub cues: Vec<CaptionCue>,
    #[serde(default)]
    pub shot_changes_ms: Vec<f64>,
    #[serde(default)]
    pub cps_latin_override: Option<f64>,
    #[serde(default)]
    pub cps_cjk_indic_override: Option<f64>,
    #[serde(default = "default_true")]
    pub auto_fix: bool,
}

/// Response payload returned by [`validate_and_fix_captions`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaptionComplianceReport {
    pub standard: CaptionStandard,
    pub compliant: bool,
    pub total_cues: usize,
    pub error_count: usize,
    pub warning_count: usize,
    pub info_count: usize,
    pub violations: Vec<CaptionViolation>,
    pub fixed_cues: Vec<CaptionCue>,
    pub summary: String,
}

fn default_fps() -> f64 { DEFAULT_FPS }
fn default_true() -> bool { true }

fn max_chars_for(standard: CaptionStandard) -> usize {
    match standard {
        CaptionStandard::Cea608 => 32,
        CaptionStandard::Cea708 | CaptionStandard::EbuTtD | CaptionStandard::NetflixTimedText => 42,
    }
}

fn is_devanagari_virama(c: char) -> bool { c == '\u{094D}' }
fn is_devanagari_char(c: char) -> bool { ('\u{0900}'..='\u{097F}').contains(&c) }

fn is_devanagari_combining(c: char) -> bool {
    matches!(
        c,
        '\u{0900}'..='\u{0903}'
            | '\u{093A}'..='\u{093C}'
            | '\u{093E}'..='\u{094F}'
            | '\u{0951}'..='\u{0957}'
            | '\u{0962}'..='\u{0963}'
            | '\u{200C}'..='\u{200D}'
    )
}

fn is_indic_or_cjk(c: char) -> bool {
    matches!(
        c,
        '\u{0900}'..='\u{0DFF}' | '\u{2E80}'..='\u{9FFF}' | '\u{AC00}'..='\u{D7AF}' | '\u{F900}'..='\u{FAFF}'
    )
}

fn is_arabic_char(c: char) -> bool {
    matches!(
        c,
        '\u{0600}'..='\u{06FF}'
            | '\u{0750}'..='\u{077F}'
            | '\u{08A0}'..='\u{08FF}'
            | '\u{FB50}'..='\u{FDFF}'
            | '\u{FE70}'..='\u{FEFF}'
    )
}

fn line_has_mixed_arabic_ltr(line: &str) -> bool {
    line.chars().any(is_arabic_char) && line.chars().any(|c| c.is_ascii_alphanumeric())
}

fn is_bidi_isolated(line: &str) -> bool {
    let t = line.trim();
    t.contains(BIDI_FSI) && t.contains(BIDI_PDI)
}

/// Wraps a mixed Arabic + LTR line with Unicode `FSI` (`\u{2068}`) and `PDI` (`\u{2069}`).
/// Already-isolated lines are returned unchanged.
pub fn isolate_arabic_bidi(line: &str) -> String {
    if !line_has_mixed_arabic_ltr(line) || is_bidi_isolated(line) {
        return line.to_owned();
    }
    let mut out = String::with_capacity(line.len() + 6);
    out.push(BIDI_FSI);
    out.push_str(line);
    out.push(BIDI_PDI);
    out
}

/// Segments text into atomic grapheme-like clusters respecting Devanagari
/// virama conjuncts (`C + \u{094D} + C`) and dependent vowel matras/combining marks.
pub fn segment_grapheme_clusters(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut clusters: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        let mut cluster = String::new();
        cluster.push(chars[i]);
        i += 1;
        while i < chars.len() && is_devanagari_combining(chars[i]) {
            let next = chars[i];
            cluster.push(next);
            let was_virama = is_devanagari_virama(next);
            i += 1;
            if was_virama && i < chars.len() && is_devanagari_char(chars[i]) {
                cluster.push(chars[i]);
                i += 1;
            }
        }
        clusters.push(cluster);
    }
    clusters
}

fn visible_cluster_count(s: &str) -> usize {
    let filtered: String = s.chars().filter(|c| *c != BIDI_FSI && *c != BIDI_PDI).collect();
    segment_grapheme_clusters(&filtered).len()
}

fn push_long_word(result: &mut Vec<String>, current: &mut String, cur_len: &mut usize, word: &str, limit: usize) {
    for cluster in segment_grapheme_clusters(word) {
        if *cur_len >= limit && !current.is_empty() {
            result.push(std::mem::take(current));
            *cur_len = 0;
        }
        current.push_str(&cluster);
        *cur_len += 1;
    }
}

/// Wraps text to at most `max_chars` grapheme clusters per line without ever
/// splitting Devanagari virama conjuncts or combining vowel matras.
pub fn wrap_lines_grapheme_safe(text: &str, max_chars: usize) -> Vec<String> {
    let limit = max_chars.max(1);
    let mut result: Vec<String> = Vec::new();
    for paragraph in text.split('\n') {
        let words: Vec<&str> = paragraph.split_whitespace().collect();
        if words.is_empty() {
            continue;
        }
        let mut current = String::new();
        let mut cur_len = 0usize;
        for word in words {
            let wlen = visible_cluster_count(word);
            if current.is_empty() {
                if wlen <= limit {
                    current.push_str(word);
                    cur_len = wlen;
                } else {
                    push_long_word(&mut result, &mut current, &mut cur_len, word, limit);
                }
            } else if cur_len + 1 + wlen <= limit {
                current.push(' ');
                current.push_str(word);
                cur_len += 1 + wlen;
            } else {
                result.push(std::mem::take(&mut current));
                cur_len = 0;
                if wlen <= limit {
                    current.push_str(word);
                    cur_len = wlen;
                } else {
                    push_long_word(&mut result, &mut current, &mut cur_len, word, limit);
                }
            }
        }
        if !current.is_empty() {
            result.push(current);
        }
    }
    if result.is_empty() { result.push(String::new()); }
    result
}

fn push_v(out: &mut Vec<CaptionViolation>, cue_index: usize, rule_code: &str, severity: ViolationSeverity, message: String) {
    out.push(CaptionViolation { cue_index, rule_code: rule_code.to_owned(), severity, message });
}

fn check_cps(
    req: &CaptionComplianceRequest,
    cue: &CaptionCue,
    violations: &mut Vec<CaptionViolation>,
) {
    let dur_sec = ((cue.end_ms - cue.start_ms) / 1000.0).max(0.001);
    let cps = visible_cluster_count(&cue.text.replace('\n', "")) as f64 / dur_sec;
    match req.standard {
        CaptionStandard::EbuTtD => {
            if cps > EBU_TTD_CPS_MAX + FLOAT_EPS {
                push_v(violations, cue.index, "EBU_TTD_CPS_EXCEEDED", ViolationSeverity::Error,
                    format!("reading speed {cps:.2} CPS exceeds EBU-TT-D ceiling {EBU_TTD_CPS_MAX:.1}"));
            } else if cps + FLOAT_EPS < EBU_TTD_CPS_MIN {
                push_v(violations, cue.index, "EBU_TTD_CPS_BELOW_TARGET", ViolationSeverity::Info,
                    format!("reading speed {cps:.2} CPS below EBU-TT-D target {EBU_TTD_CPS_MIN:.1}–{EBU_TTD_CPS_MAX:.1}"));
            }
        }
        CaptionStandard::NetflixTimedText => {
            let ceiling = if cue.text.chars().any(is_indic_or_cjk) {
                req.cps_cjk_indic_override.unwrap_or(NETFLIX_CPS_CJK_INDIC)
            } else {
                req.cps_latin_override.unwrap_or(NETFLIX_CPS_LATIN)
            };
            if cps > ceiling + FLOAT_EPS {
                push_v(violations, cue.index, "NETFLIX_CPS_EXCEEDED", ViolationSeverity::Error,
                    format!("reading speed {cps:.2} CPS exceeds Netflix ceiling {ceiling:.1}"));
            }
        }
        CaptionStandard::Cea608 | CaptionStandard::Cea708 => {}
    }
}

/// Validates caption cues against the requested broadcast standard and optionally
/// returns auto-fixed cues honoring timing, line-length, Devanagari, and Arabic BiDi rules.
pub fn validate_and_fix_captions(req: &CaptionComplianceRequest) -> Result<CaptionComplianceReport> {
    if !req.fps.is_finite() || req.fps <= 0.0 || req.fps > 240.0 {
        return Err(InterchangeError::FcpxmlParse(format!("invalid caption fps: {} (expected (0, 240])", req.fps)));
    }
    if req.cues.len() > MAX_CUES_LIMIT {
        return Err(InterchangeError::FcpxmlParse(format!("caption cue count {} exceeds {MAX_CUES_LIMIT}", req.cues.len())));
    }
    if req.shot_changes_ms.len() > MAX_CUES_LIMIT {
        return Err(InterchangeError::FcpxmlParse(format!("shot_changes_ms count {} exceeds {MAX_CUES_LIMIT}", req.shot_changes_ms.len())));
    }
    for (name, ov) in [("cps_latin_override", req.cps_latin_override), ("cps_cjk_indic_override", req.cps_cjk_indic_override)] {
        if let Some(v) = ov && (!v.is_finite() || v <= 0.0 || v > 120.0) {
            return Err(InterchangeError::FcpxmlParse(format!("invalid {name}: {v} (expected finite (0, 120])")));
        }
    }
    for cue in &req.cues {
        if !cue.start_ms.is_finite() || !cue.end_ms.is_finite() || cue.start_ms < 0.0 {
            return Err(InterchangeError::FcpxmlParse(format!("invalid timing on cue {}", cue.index)));
        }
    }

    let ms_per_frame = 1000.0 / req.fps;
    let max_chars = max_chars_for(req.standard);
    let min_dur_ms = NETFLIX_MIN_DUR_FRAMES * ms_per_frame;
    let min_gap_ms = NETFLIX_MIN_GAP_FRAMES * ms_per_frame;
    let close_min_ms = NETFLIX_GAP_CLOSE_MIN_FRAMES * ms_per_frame;
    let close_max_ms = NETFLIX_GAP_CLOSE_MAX_FRAMES * ms_per_frame;
    let snap_window_ms = NETFLIX_SHOT_SNAP_SEC * 1000.0;

    let mut violations: Vec<CaptionViolation> = Vec::new();
    let mut fixed = req.cues.clone();
    fixed.sort_by(|a, b| a.start_ms.total_cmp(&b.start_ms));

    let sorted_shots: Vec<f64> = if req.standard == CaptionStandard::NetflixTimedText
        && !req.shot_changes_ms.is_empty()
    {
        let mut s: Vec<f64> = req.shot_changes_ms.iter().copied().filter(|v| v.is_finite()).collect();
        s.sort_by(f64::total_cmp);
        s
    } else {
        Vec::new()
    };

    for cue in &mut fixed {
        let orig_dur = cue.end_ms - cue.start_ms;
        if orig_dur <= 0.0 {
            push_v(&mut violations, cue.index, "NON_POSITIVE_DURATION", ViolationSeverity::Error,
                format!("cue duration {orig_dur:.2} ms must be positive"));
            if req.auto_fix { cue.end_ms = cue.start_ms + min_dur_ms; }
        } else if req.standard == CaptionStandard::NetflixTimedText && orig_dur + FLOAT_EPS < min_dur_ms {
            push_v(&mut violations, cue.index, "NETFLIX_MIN_DURATION", ViolationSeverity::Error,
                format!("duration {orig_dur:.2} ms < {min_dur_ms:.2} ms ({NETFLIX_MIN_DUR_FRAMES}f @ {} fps)", req.fps));
            if req.auto_fix { cue.end_ms = cue.start_ms + min_dur_ms; }
        }

        let raw_lines: Vec<&str> = cue.text.split('\n').collect();
        if raw_lines.len() > 2 {
            push_v(&mut violations, cue.index, "MAX_LINES_EXCEEDED", ViolationSeverity::Error,
                format!("line count {} exceeds maximum 2", raw_lines.len()));
        }
        let (mut needs_wrap, mut needs_bidi) = (false, false);
        for line in &raw_lines {
            let count = visible_cluster_count(line);
            if count > max_chars {
                needs_wrap = true;
                push_v(&mut violations, cue.index, "MAX_LINE_CHARS_EXCEEDED", ViolationSeverity::Error,
                    format!("line length {count} exceeds maximum {max_chars} chars"));
            }
            if line_has_mixed_arabic_ltr(line) && !is_bidi_isolated(line) {
                needs_bidi = true;
                push_v(&mut violations, cue.index, "BIDI_ISOLATE_MISSING", ViolationSeverity::Warning,
                    "mixed Arabic and LTR text should be wrapped in FSI/PDI isolates".to_owned());
            }
        }
        if req.auto_fix && (needs_wrap || needs_bidi) {
            let wrapped = wrap_lines_grapheme_safe(&cue.text, max_chars);
            cue.text = wrapped.into_iter().map(|l| isolate_arabic_bidi(&l)).collect::<Vec<_>>().join("\n");
        }

        check_cps(req, cue, &mut violations);

        if !sorted_shots.is_empty() {
            let shots = &sorted_shots;
            let win = snap_window_ms + FLOAT_EPS;
            let s_lo = shots.partition_point(|&s| s < cue.start_ms - win);
            let s_hi = cue.start_ms + win;
            for &shot_ms in shots[s_lo..].iter().take_while(|&&s| s <= s_hi) {
                if (cue.start_ms - shot_ms).abs() > FLOAT_EPS {
                    push_v(&mut violations, cue.index, "NETFLIX_SHOT_SNAP_START", ViolationSeverity::Warning,
                        format!("cue start {:.2} ms within {:.0} ms of shot change {shot_ms:.2} ms", cue.start_ms, snap_window_ms));
                    if req.auto_fix { cue.start_ms = shot_ms; }
                }
            }
            let e_lo = shots.partition_point(|&s| s < cue.end_ms - win);
            let e_hi = cue.end_ms + win;
            for &shot_ms in shots[e_lo..].iter().take_while(|&&s| s <= e_hi) {
                if (cue.end_ms - shot_ms).abs() > min_gap_ms + FLOAT_EPS {
                    push_v(&mut violations, cue.index, "NETFLIX_SHOT_SNAP_END", ViolationSeverity::Warning,
                        format!("cue end {:.2} ms within {:.0} ms of shot change {shot_ms:.2} ms", cue.end_ms, snap_window_ms));
                    if req.auto_fix { cue.end_ms = (shot_ms - min_gap_ms).max(cue.start_ms + ms_per_frame); }
                }
            }
        }
    }

    if req.standard == CaptionStandard::NetflixTimedText && fixed.len() >= 2 {
        for i in 0..(fixed.len() - 1) {
            let cue_idx = fixed[i].index;
            let gap_ms = fixed[i + 1].start_ms - fixed[i].end_ms;
            if gap_ms + FLOAT_EPS < min_gap_ms {
                push_v(&mut violations, cue_idx, "NETFLIX_MIN_GAP", ViolationSeverity::Error,
                    format!("gap {gap_ms:.2} ms < {min_gap_ms:.2} ms ({NETFLIX_MIN_GAP_FRAMES}f @ {} fps)", req.fps));
                if req.auto_fix {
                    fixed[i].end_ms = (fixed[i + 1].start_ms - min_gap_ms).max(fixed[i].start_ms + ms_per_frame);
                }
            } else if gap_ms + FLOAT_EPS >= close_min_ms && gap_ms <= close_max_ms + FLOAT_EPS {
                push_v(&mut violations, cue_idx, "NETFLIX_GAP_CLOSURE", ViolationSeverity::Warning,
                    format!("gap {gap_ms:.2} ms in 3-11f closure window [{close_min_ms:.2}, {close_max_ms:.2}] ms"));
                if req.auto_fix {
                    fixed[i].end_ms = (fixed[i + 1].start_ms - min_gap_ms).max(fixed[i].end_ms);
                }
            }
        }
    }

    let error_count = violations.iter().filter(|v| v.severity == ViolationSeverity::Error).count();
    let warning_count = violations.iter().filter(|v| v.severity == ViolationSeverity::Warning).count();
    let info_count = violations.iter().filter(|v| v.severity == ViolationSeverity::Info).count();
    let compliant = error_count == 0;
    let summary = format!("{:?}: {} cues, {error_count} errors, {warning_count} warnings, {info_count} info (compliant={compliant})", req.standard, fixed.len());

    Ok(CaptionComplianceReport {
        standard: req.standard, compliant, total_cues: fixed.len(),
        error_count, warning_count, info_count, violations, fixed_cues: fixed, summary,
    })
}

/// Top-level JSON entrypoint ready for C-ABI FFI `#86` (`capstudio_caption_compliance_json`).
pub fn capstudio_caption_compliance_json(input_json: &str) -> Result<String> {
    if input_json.len() > 16 * 1024 * 1024 {
        return Err(InterchangeError::InvalidRationalTime("caption compliance JSON exceeds 16 MiB cap".into()));
    }
    let req: CaptionComplianceRequest = serde_json::from_str(input_json)?;
    Ok(serde_json::to_string(&validate_and_fix_captions(&req)?)?)
}
