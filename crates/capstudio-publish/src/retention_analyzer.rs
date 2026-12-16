// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust Viral Hook-Score & Retention Pacing Analyzer for short-form and long-form video.

use std::cmp::Reverse;

use serde::{Deserialize, Serialize};

use crate::error::{PublishError, PublishResult};

const HOOK_WINDOW_MAX_MS: u64 = 3_000;
const MIN_SUGGESTION_SPAN_MS: u64 = 250;

/// Target distribution platform whose pacing thresholds govern the retention audit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RetentionPlatform {
    YoutubeShorts,
    InstagramReels,
    TikTok,
    YoutubeLong,
}

/// Word-level caption timing with optional emoji and sound-effect emphasis markers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptionWordTiming {
    pub text: String,
    pub start_ms: u64,
    pub end_ms: u64,
    pub has_emoji: bool,
    pub has_sfx: bool,
}

/// Classification of a visual pacing event on the timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VisualEventKind {
    Cut,
    Zoom,
    Broll,
    HookTitle,
    Transition,
}

/// Timestamped visual change or pattern-interrupt event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisualEvent {
    pub timestamp_ms: u64,
    pub kind: VisualEventKind,
}

/// Actionable editorial fix category recommended by the retention analyzer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PacingFixKind {
    TrimDeadAir,
    InsertAutoZoom,
    InsertBroll,
    BoostHookOpening,
    AddEmphasisSfx,
}

/// Deterministic, non-overlapping timeline fix recommendation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PacingSuggestion {
    pub start_ms: u64,
    pub end_ms: u64,
    pub kind: PacingFixKind,
    pub severity_0_to_100: u8,
    pub reason: String,
}

/// Complete hook-score and retention pacing audit output.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetentionAuditReport {
    pub overall_score_0_to_100: u8,
    pub hook_3s_score_0_to_100: u8,
    pub hook_wpm: f64,
    pub dead_air_ms: u64,
    pub longest_static_span_ms: u64,
    pub visual_changes_per_10s: f64,
    pub suggestions: Vec<PacingSuggestion>,
}

#[derive(Debug, Clone, Copy)]
struct PlatformProfile {
    is_short_form: bool,
    dead_air_ms: u64,
    static_span_ms: u64,
    wpm_min: f64,
    wpm_max: f64,
    target_changes_per_10s: f64,
    hook_onset_ideal_ms: u64,
    emphasis_window_ms: u64,
}

impl PlatformProfile {
    const fn for_platform(platform: RetentionPlatform) -> Self {
        match platform {
            RetentionPlatform::YoutubeShorts | RetentionPlatform::InstagramReels => Self {
                is_short_form: true, dead_air_ms: 650, static_span_ms: 2_500, wpm_min: 140.0,
                wpm_max: 190.0, target_changes_per_10s: 4.0, hook_onset_ideal_ms: 250,
                emphasis_window_ms: 3_500,
            },
            RetentionPlatform::TikTok => Self {
                is_short_form: true, dead_air_ms: 650, static_span_ms: 2_500, wpm_min: 140.0,
                wpm_max: 190.0, target_changes_per_10s: 4.5, hook_onset_ideal_ms: 200,
                emphasis_window_ms: 3_000,
            },
            RetentionPlatform::YoutubeLong => Self {
                is_short_form: false, dead_air_ms: 1_200, static_span_ms: 6_000, wpm_min: 120.0,
                wpm_max: 170.0, target_changes_per_10s: 1.5, hook_onset_ideal_ms: 600,
                emphasis_window_ms: 7_000,
            },
        }
    }
}

/// Analyzes opening 3-second hook strength, speech dead-air gaps, and visual pattern-interrupt
/// cadence, returning scores and deterministic, sorted, non-overlapping pacing fixes.
pub fn analyze_retention(
    duration_ms: u64,
    platform: RetentionPlatform,
    words: &[CaptionWordTiming],
    events: &[VisualEvent],
) -> PublishResult<RetentionAuditReport> {
    validate_inputs(duration_ms, words, events)?;

    let profile = PlatformProfile::for_platform(platform);
    let mut sorted_words: Vec<&CaptionWordTiming> = words.iter().collect();
    sorted_words.sort_by_key(|w| (w.start_ms, w.end_ms));
    let mut sorted_events: Vec<&VisualEvent> = events.iter().collect();
    sorted_events.sort_by_key(|e| (e.timestamp_ms, event_kind_rank(e.kind)));

    let hook_window_ms = duration_ms.min(HOOK_WINDOW_MAX_MS);
    let (hook_3s_score_0_to_100, hook_wpm, hook_reasons) =
        score_hook(hook_window_ms, profile, &sorted_words, &sorted_events);
    let (dead_air_ms, dead_air_gaps) = detect_dead_air(duration_ms, profile.dead_air_ms, &sorted_words);
    let (longest_static_span_ms, static_valleys) =
        detect_static_spans(duration_ms, profile.static_span_ms, &sorted_events);
    let visual_changes_per_10s = (sorted_events.len() as f64) * 10_000.0 / (duration_ms as f64);

    let overall_score_0_to_100 = compute_overall_score(
        duration_ms, profile, hook_3s_score_0_to_100, dead_air_ms,
        longest_static_span_ms, visual_changes_per_10s, &sorted_words,
    );
    let candidates = build_candidates(
        duration_ms, hook_window_ms, profile, hook_3s_score_0_to_100,
        &hook_reasons, &dead_air_gaps, &static_valleys, &sorted_words,
    );

    Ok(RetentionAuditReport {
        overall_score_0_to_100,
        hook_3s_score_0_to_100,
        hook_wpm,
        dead_air_ms,
        longest_static_span_ms,
        visual_changes_per_10s,
        suggestions: resolve_non_overlapping(candidates),
    })
}

fn timeline_err(reason: impl Into<String>) -> PublishError {
    PublishError::InvalidRetentionTimeline { reason: reason.into() }
}

fn validate_inputs(duration_ms: u64, words: &[CaptionWordTiming], events: &[VisualEvent]) -> PublishResult<()> {
    if duration_ms == 0 {
        return Err(timeline_err("duration_ms must be greater than zero"));
    }
    if words.is_empty() {
        return Err(timeline_err("words list must not be empty"));
    }
    for (idx, w) in words.iter().enumerate() {
        if w.text.trim().is_empty() {
            return Err(timeline_err(format!("word at index {idx} has empty text")));
        }
        if w.end_ms <= w.start_ms {
            return Err(timeline_err(format!("word at index {idx} has inverted/zero duration ({}..{})", w.start_ms, w.end_ms)));
        }
        if w.end_ms > duration_ms {
            return Err(timeline_err(format!("word at index {idx} end_ms ({}) exceeds duration_ms ({duration_ms})", w.end_ms)));
        }
    }
    for (idx, e) in events.iter().enumerate() {
        if e.timestamp_ms > duration_ms {
            return Err(timeline_err(format!("visual event at index {idx} timestamp_ms ({}) exceeds duration_ms ({duration_ms})", e.timestamp_ms)));
        }
    }
    Ok(())
}

fn score_hook(
    hook_window_ms: u64,
    profile: PlatformProfile,
    sorted_words: &[&CaptionWordTiming],
    sorted_events: &[&VisualEvent],
) -> (u8, f64, Vec<&'static str>) {
    let mut reasons = Vec::new();
    let first_start = sorted_words[0].start_ms;
    let onset_score = if first_start <= profile.hook_onset_ideal_ms {
        30.0
    } else {
        let max_delay = if profile.is_short_form { 1_800.0 } else { 2_500.0 };
        if first_start > profile.dead_air_ms {
            reasons.push("delayed speech onset");
        }
        let excess = (first_start - profile.hook_onset_ideal_ms) as f64;
        (30.0 * (1.0 - (excess / max_delay).clamp(0.0, 1.0))).clamp(0.0, 30.0)
    };

    let hook_words: Vec<&CaptionWordTiming> =
        sorted_words.iter().copied().filter(|w| w.start_ms < hook_window_ms).collect();
    let hook_wpm = (hook_words.len() as f64) * 60_000.0 / (hook_window_ms as f64);
    let wpm_score = if hook_wpm < profile.wpm_min {
        reasons.push("slow hook speaking pace");
        30.0 * (hook_wpm / profile.wpm_min).clamp(0.0, 1.0)
    } else if hook_wpm > profile.wpm_max {
        (30.0 - ((hook_wpm - profile.wpm_max) / 80.0) * 30.0).clamp(5.0, 30.0)
    } else {
        30.0
    };

    let has_hook_title = sorted_events
        .iter()
        .any(|e| e.timestamp_ms <= hook_window_ms && e.kind == VisualEventKind::HookTitle);
    let early_motion = sorted_events
        .iter()
        .filter(|e| e.timestamp_ms <= hook_window_ms && e.kind != VisualEventKind::HookTitle)
        .count();
    let visual_score = match (has_hook_title, early_motion) {
        (true, 1..) => 25.0,
        (true, 0) => 18.0,
        (false, 2..) => 20.0,
        (false, 1) => { reasons.push("missing opening hook title"); 12.0 }
        (false, 0) => { reasons.push("no visual hook or motion in first 3s"); 0.0 }
    };

    let has_emoji = hook_words.iter().any(|w| w.has_emoji);
    let has_sfx = hook_words.iter().any(|w| w.has_sfx);
    let punch_score = match (has_emoji, has_sfx) {
        (true, true) => 15.0,
        (true, false) | (false, true) => 9.0,
        (false, false) => { reasons.push("no emoji or SFX punch in hook"); 0.0 }
    };

    let total = (onset_score + wpm_score + visual_score + punch_score).round().clamp(0.0, 100.0) as u8;
    (total, hook_wpm, reasons)
}

fn detect_dead_air(duration_ms: u64, threshold_ms: u64, sorted_words: &[&CaptionWordTiming]) -> (u64, Vec<(u64, u64)>) {
    let mut total_ms = 0u64;
    let mut gaps = Vec::new();
    let mut push_gap = |start: u64, end: u64| {
        let gap = end.saturating_sub(start);
        if gap > threshold_ms {
            total_ms += gap;
            gaps.push((start, end));
        }
    };

    push_gap(0, sorted_words[0].start_ms);
    let mut cursor = sorted_words[0].end_ms;
    for w in &sorted_words[1..] {
        if w.start_ms > cursor {
            push_gap(cursor, w.start_ms);
        }
        cursor = cursor.max(w.end_ms);
    }
    push_gap(cursor, duration_ms);
    (total_ms, gaps)
}

fn detect_static_spans(duration_ms: u64, threshold_ms: u64, sorted_events: &[&VisualEvent]) -> (u64, Vec<(u64, u64)>) {
    let mut bounds = Vec::with_capacity(sorted_events.len() + 2);
    bounds.push(0u64);
    for e in sorted_events {
        if matches!(e.kind, VisualEventKind::Cut | VisualEventKind::Zoom | VisualEventKind::Broll) {
            bounds.push(e.timestamp_ms);
        }
    }
    bounds.push(duration_ms);
    bounds.dedup();

    let mut longest = 0u64;
    let mut valleys = Vec::new();
    for pair in bounds.windows(2) {
        let span = pair[1].saturating_sub(pair[0]);
        longest = longest.max(span);
        if span > threshold_ms {
            valleys.push((pair[0], pair[1]));
        }
    }
    (longest, valleys)
}

fn compute_overall_score(
    duration_ms: u64,
    profile: PlatformProfile,
    hook_score: u8,
    dead_air_ms: u64,
    longest_static_span_ms: u64,
    visual_changes_per_10s: f64,
    sorted_words: &[&CaptionWordTiming],
) -> u8 {
    let dead_air_ratio = (dead_air_ms as f64) / (duration_ms as f64);
    let dead_air_score = (100.0 * (1.0 - (dead_air_ratio / 0.30).clamp(0.0, 1.0))).clamp(0.0, 100.0);

    let density_ratio = (visual_changes_per_10s / profile.target_changes_per_10s).clamp(0.0, 1.0);
    let static_penalty = if longest_static_span_ms <= profile.static_span_ms {
        0.0
    } else {
        let excess = (longest_static_span_ms - profile.static_span_ms) as f64;
        (excess / (profile.static_span_ms as f64 * 1.5)).clamp(0.0, 1.0)
    };
    let visual_score = (density_ratio * 60.0 + (1.0 - static_penalty) * 40.0).clamp(0.0, 100.0);

    let emphasis_count = sorted_words.iter().filter(|w| w.has_emoji || w.has_sfx).count();
    let target_emphasis = ((duration_ms as f64) / (profile.emphasis_window_ms as f64)).max(1.0);
    let emphasis_score = ((emphasis_count as f64) / target_emphasis).clamp(0.0, 1.0) * 100.0;

    let weighted = (hook_score as f64) * 0.35 + dead_air_score * 0.25 + visual_score * 0.25 + emphasis_score * 0.15;
    weighted.round().clamp(0.0, 100.0) as u8
}

#[allow(clippy::too_many_arguments)]
fn build_candidates(
    duration_ms: u64,
    hook_window_ms: u64,
    profile: PlatformProfile,
    hook_score: u8,
    hook_reasons: &[&'static str],
    dead_air_gaps: &[(u64, u64)],
    static_valleys: &[(u64, u64)],
    sorted_words: &[&CaptionWordTiming],
) -> Vec<PacingSuggestion> {
    let mut candidates = Vec::new();
    for &(start_ms, end_ms) in dead_air_gaps {
        let gap = end_ms - start_ms;
        let severity = (55.0 + ((gap - profile.dead_air_ms) as f64 / 30.0)).round().clamp(55.0, 98.0) as u8;
        candidates.push(PacingSuggestion {
            start_ms, end_ms, kind: PacingFixKind::TrimDeadAir, severity_0_to_100: severity,
            reason: format!("Trim {gap}ms dead-air gap (threshold {}ms)", profile.dead_air_ms),
        });
    }

    if hook_score < 65 {
        let opening_dead_end = dead_air_gaps.first().filter(|&&(s, _)| s == 0).map_or(0, |&(_, e)| e);
        let (hook_start, hook_end) = if opening_dead_end > 0 && opening_dead_end < hook_window_ms {
            (opening_dead_end, hook_window_ms)
        } else {
            (0, hook_window_ms)
        };
        let detail = if hook_reasons.is_empty() { "weak opening retention signals".to_owned() } else { hook_reasons.join(", ") };
        candidates.push(PacingSuggestion {
            start_ms: hook_start, end_ms: hook_end, kind: PacingFixKind::BoostHookOpening,
            severity_0_to_100: (100u8.saturating_sub(hook_score)).clamp(60, 95),
            reason: format!("Strengthen 0-3s hook (score {hook_score}/100): {detail}"),
        });
    }

    for &(start_ms, end_ms) in static_valleys {
        let span = end_ms - start_ms;
        let (kind, action) = if span >= profile.static_span_ms.saturating_mul(2) {
            (PacingFixKind::InsertBroll, "Insert B-roll overlay")
        } else {
            (PacingFixKind::InsertAutoZoom, "Insert punch-in auto-zoom")
        };
        let severity = (50.0 + ((span - profile.static_span_ms) as f64 / 80.0)).round().clamp(50.0, 92.0) as u8;
        candidates.push(PacingSuggestion {
            start_ms, end_ms, kind, severity_0_to_100: severity,
            reason: format!("{action} to break {span}ms static visual stretch (threshold {}ms)", profile.static_span_ms),
        });
    }

    if sorted_words.iter().all(|w| !w.has_emoji && !w.has_sfx) && duration_ms >= profile.emphasis_window_ms {
        let speech_start = sorted_words[0].start_ms;
        let speech_end = sorted_words.iter().map(|w| w.end_ms).max().unwrap_or(duration_ms);
        if speech_end > speech_start {
            candidates.push(PacingSuggestion {
                start_ms: speech_start, end_ms: speech_end, kind: PacingFixKind::AddEmphasisSfx,
                severity_0_to_100: 45,
                reason: "Add kinetic emoji or SFX emphasis beats on key spoken words".to_owned(),
            });
        }
    }
    candidates
}

fn resolve_non_overlapping(mut candidates: Vec<PacingSuggestion>) -> Vec<PacingSuggestion> {
    candidates.sort_by(|a, b| {
        fix_kind_rank(a.kind)
            .cmp(&fix_kind_rank(b.kind))
            .then_with(|| b.severity_0_to_100.cmp(&a.severity_0_to_100))
            .then_with(|| a.start_ms.cmp(&b.start_ms))
            .then_with(|| a.end_ms.cmp(&b.end_ms))
    });

    let mut accepted: Vec<PacingSuggestion> = Vec::new();
    for c in candidates {
        let mut free = vec![(c.start_ms, c.end_ms)];
        for ex in &accepted {
            let mut next = Vec::new();
            for (s, e) in free {
                if ex.end_ms <= s || ex.start_ms >= e {
                    next.push((s, e));
                } else {
                    if ex.start_ms > s { next.push((s, ex.start_ms)); }
                    if ex.end_ms < e { next.push((ex.end_ms, e)); }
                }
            }
            free = next;
        }
        if let Some(&(start_ms, end_ms)) = free
            .iter()
            .filter(|&&(s, e)| e.saturating_sub(s) >= MIN_SUGGESTION_SPAN_MS)
            .max_by_key(|&&(s, e)| (e - s, Reverse(s)))
        {
            accepted.push(PacingSuggestion { start_ms, end_ms, ..c });
        }
    }
    accepted.sort_by_key(|s| (s.start_ms, s.end_ms, fix_kind_rank(s.kind)));
    accepted
}

const fn event_kind_rank(kind: VisualEventKind) -> u8 {
    match kind {
        VisualEventKind::HookTitle => 0, VisualEventKind::Cut => 1,
        VisualEventKind::Zoom => 2, VisualEventKind::Broll => 3, VisualEventKind::Transition => 4,
    }
}

const fn fix_kind_rank(kind: PacingFixKind) -> u8 {
    match kind {
        PacingFixKind::TrimDeadAir => 0, PacingFixKind::BoostHookOpening => 1,
        PacingFixKind::InsertBroll => 2, PacingFixKind::InsertAutoZoom => 3,
        PacingFixKind::AddEmphasisSfx => 4,
    }
}
