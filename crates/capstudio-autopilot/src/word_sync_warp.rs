// SPDX-License-Identifier: Apache-2.0

//! Word-level Action/FX cue binding and voice-warp retiming engine (`M35.3`).
//!
//! Clean-room implementation combining word-timestamp FX cue binding with
//! monotonic piecewise-linear voice-warp retiming (`words_ref -> words_new`).

use serde::{Deserialize, Serialize};

use crate::error::{AutopilotError, AutopilotResult};

/// A single word aligned to an audio/transcript timeline in milliseconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordTimestamp {
    /// Raw word text as emitted by alignment or ASR.
    pub word: String,
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Inclusive/exclusive end timestamp in milliseconds (`>= start_ms`).
    pub end_ms: u64,
}

/// Editorial/FX action triggered by a specific spoken word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionCueKind {
    /// Transient sound-effect impact hit (e.g., slap, whoosh, bass drop).
    SfxImpact,
    /// Single-frame or brief bright flash overlay.
    FlashFrame,
    /// Temporary freeze-frame hold for comedic or dramatic emphasis.
    FreezeFrame,
    /// Fast camera punch-in scale bump.
    CameraPunchIn,
    /// Swap character or avatar expression preset.
    FaceSwap {
        /// Expression identifier mapped by the renderer/rig.
        expression_id: u16,
    },
    /// Pop-in kinetic caption emphasis.
    CaptionPop,
}

/// Declarative rule binding a normalized word occurrence to an [`ActionCueKind`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordActionRule {
    /// Trigger word matched after case-insensitive alphanumeric normalization.
    pub trigger_word: String,
    /// Zero-based occurrence index (`0` = first match, `1` = second match, etc.).
    pub occurrence: usize,
    /// Action/FX cue kind to emit when matched.
    pub kind: ActionCueKind,
    /// Signed offset relative to the matched word's `start_ms` in milliseconds.
    pub offset_ms: i64,
    /// Duration of the bound cue in milliseconds.
    pub duration_ms: u64,
    /// Human-readable label for timeline inspection and deterministic sorting.
    pub label: String,
}

/// Concrete timeline-bound Action/FX cue produced by [`bind_word_action_cues`]
/// or retimed by [`warp_cues_to_new_voice`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoundActionCue {
    /// Bound cue start timestamp in milliseconds.
    pub time_ms: u64,
    /// Bound cue end timestamp in milliseconds (`>= time_ms`).
    pub end_ms: u64,
    /// Original trigger word from the binding rule.
    pub trigger_word: String,
    /// Action/FX cue kind.
    pub kind: ActionCueKind,
    /// Descriptive cue label.
    pub label: String,
}

/// Output summary produced when warping action cues onto a new voice recording.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceWarpReport {
    /// Total duration of the reference voice timeline in milliseconds.
    pub ref_duration_ms: u64,
    /// Total duration of the new voice timeline in milliseconds.
    pub new_duration_ms: u64,
    /// Total monotonic anchor pairs used for interpolation (including endpoints).
    pub anchor_count: usize,
    /// Action cues mapped onto the new voice timeline, preserving order.
    pub warped_cues: Vec<BoundActionCue>,
    /// Signed time shift with the largest absolute magnitude across warped cues.
    pub max_shift_ms: i64,
}

/// Normalizes a word to lowercase ASCII/Unicode alphanumerics for robust matching.
fn normalize_word(raw: &str) -> String {
    raw.chars()
        .filter(|ch| ch.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Validates that a word slice is non-empty and monotonically non-decreasing.
fn validate_words(words: &[WordTimestamp], empty_msg: &'static str) -> AutopilotResult<u64> {
    if words.is_empty() {
        return Err(AutopilotError::InvalidJobSpec { reason: empty_msg });
    }
    let mut prev_start = 0_u64;
    let mut max_end = 0_u64;
    for word in words {
        if word.end_ms < word.start_ms {
            return Err(AutopilotError::InvalidJobSpec {
                reason: "word timestamp end_ms must be >= start_ms",
            });
        }
        if word.start_ms < prev_start {
            return Err(AutopilotError::InvalidJobSpec {
                reason: "word timestamps must be sorted by monotonic start_ms",
            });
        }
        prev_start = word.start_ms;
        if word.end_ms > max_end {
            max_end = word.end_ms;
        }
    }
    Ok(max_end)
}

/// Binds declarative word-level action/FX rules to concrete timeline timestamps.
///
/// Matches are case-insensitive and ignore punctuation via alphanumeric normalization.
/// Cue start times are clamped to `[0, total_audio_ms]`, end times are clamped to
/// `[time_ms, total_audio_ms]`, and output cues are sorted by `(time_ms, label)`.
pub fn bind_word_action_cues(
    words: &[WordTimestamp],
    rules: &[WordActionRule],
) -> AutopilotResult<Vec<BoundActionCue>> {
    let total_audio_ms = validate_words(words, "words slice cannot be empty")?;
    let normalized_words: Vec<String> = words.iter().map(|w| normalize_word(&w.word)).collect();

    let mut cues = Vec::new();
    for rule in rules {
        let target = normalize_word(&rule.trigger_word);
        if target.is_empty() {
            return Err(AutopilotError::InvalidJobSpec {
                reason: "word action rule trigger_word cannot be empty",
            });
        }

        let mut seen = 0_usize;
        let mut matched_idx = None;
        for (idx, norm) in normalized_words.iter().enumerate() {
            if norm == &target {
                if seen == rule.occurrence {
                    matched_idx = Some(idx);
                    break;
                }
                seen += 1;
            }
        }

        if let Some(idx) = matched_idx {
            let word = &words[idx];
            let shifted = i128::from(word.start_ms) + i128::from(rule.offset_ms);
            let clamped_i128 = shifted.clamp(0, i128::from(total_audio_ms));
            let time_ms = clamped_i128 as u64;
            let end_ms = time_ms.saturating_add(rule.duration_ms).min(total_audio_ms);
            cues.push(BoundActionCue {
                time_ms,
                end_ms,
                trigger_word: rule.trigger_word.clone(),
                kind: rule.kind,
                label: rule.label.clone(),
            });
        }
    }

    cues.sort_by(|a, b| a.time_ms.cmp(&b.time_ms).then_with(|| a.label.cmp(&b.label)));
    Ok(cues)
}

/// Builds monotonic `(ref_ms, new_ms)` anchors using a greedy forward word scan
/// plus synthetic `(0, 0)` and `(ref_end, new_end)` endpoints.
fn build_warp_anchors(
    ref_words: &[WordTimestamp],
    new_words: &[WordTimestamp],
    ref_duration_ms: u64,
    new_duration_ms: u64,
) -> Vec<(u64, u64)> {
    let ref_norm: Vec<String> = ref_words.iter().map(|w| normalize_word(&w.word)).collect();
    let new_norm: Vec<String> = new_words.iter().map(|w| normalize_word(&w.word)).collect();

    let mut anchors: Vec<(u64, u64)> = vec![(0, 0)];
    let mut new_cursor = 0_usize;

    for (r_idx, r_word) in ref_norm.iter().enumerate() {
        if r_word.is_empty() {
            continue;
        }
        if let Some(offset) = new_norm[new_cursor..].iter().position(|nw| nw == r_word) {
            let n_idx = new_cursor + offset;
            let r_ms = ref_words[r_idx].start_ms;
            let n_ms = new_words[n_idx].start_ms;
            if let Some(last) = anchors.last_mut() {
                if r_ms > last.0 && n_ms >= last.1 {
                    anchors.push((r_ms, n_ms));
                } else if r_ms == 0 && last.0 == 0 && n_ms == 0 {
                    // Exact origin anchor already present.
                }
            }
            new_cursor = n_idx + 1;
            if new_cursor >= new_norm.len() {
                break;
            }
        }
    }

    match anchors.last_mut() {
        Some(last) if last.0 < ref_duration_ms => {
            let clamped_new = new_duration_ms.max(last.1);
            anchors.push((ref_duration_ms, clamped_new));
        }
        Some(last) => {
            last.1 = new_duration_ms.max(last.1);
        }
        None => {
            anchors.push((ref_duration_ms, new_duration_ms));
        }
    }

    anchors
}

/// Evaluates piecewise-linear interpolation for `t` over strictly increasing `ref_ms` anchors.
fn interpolate_anchor_time(t: u64, anchors: &[(u64, u64)]) -> u64 {
    let Some(first) = anchors.first() else {
        return t;
    };
    if t <= first.0 {
        return first.1;
    }
    for pair in anchors.windows(2) {
        let (r0, n0) = pair[0];
        let (r1, n1) = pair[1];
        if t <= r1 {
            if r1 == r0 {
                return n1;
            }
            let frac = (t - r0) as f64 / (r1 - r0) as f64;
            let mapped = (n0 as f64) + frac * ((n1 as f64) - (n0 as f64));
            return mapped.round().max(0.0) as u64;
        }
    }
    anchors.last().map_or(t, |last| last.1)
}

/// Retimes bound action cues from a reference voice timeline onto a new voice take.
///
/// Uses monotonic normalized word anchors with synthetic origin and end anchors,
/// applying piecewise-linear interpolation while preserving cue ordering and `end_ms >= time_ms`.
pub fn warp_cues_to_new_voice(
    ref_words: &[WordTimestamp],
    new_words: &[WordTimestamp],
    cues: &[BoundActionCue],
) -> AutopilotResult<VoiceWarpReport> {
    let ref_duration_ms = validate_words(ref_words, "ref_words slice cannot be empty")?;
    let new_duration_ms = validate_words(new_words, "new_words slice cannot be empty")?;

    let anchors = build_warp_anchors(ref_words, new_words, ref_duration_ms, new_duration_ms);
    let mut warped_cues = Vec::with_capacity(cues.len());
    let mut max_shift_ms = 0_i64;

    for cue in cues {
        let new_time = interpolate_anchor_time(cue.time_ms, &anchors).min(new_duration_ms);
        let new_end = interpolate_anchor_time(cue.end_ms, &anchors)
            .min(new_duration_ms)
            .max(new_time);

        let shift_i128 = i128::from(new_time) - i128::from(cue.time_ms);
        let shift_i64 = shift_i128.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64;
        if shift_i64.unsigned_abs() > max_shift_ms.unsigned_abs() {
            max_shift_ms = shift_i64;
        }

        warped_cues.push(BoundActionCue {
            time_ms: new_time,
            end_ms: new_end,
            trigger_word: cue.trigger_word.clone(),
            kind: cue.kind,
            label: cue.label.clone(),
        });
    }

    warped_cues.sort_by(|a, b| a.time_ms.cmp(&b.time_ms).then_with(|| a.label.cmp(&b.label)));

    Ok(VoiceWarpReport {
        ref_duration_ms,
        new_duration_ms,
        anchor_count: anchors.len(),
        warped_cues,
        max_shift_ms,
    })
}
