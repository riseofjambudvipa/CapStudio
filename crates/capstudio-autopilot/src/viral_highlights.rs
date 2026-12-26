// SPDX-License-Identifier: Apache-2.0

//! Milestone 32.4 — Multi-Modal Viral Highlight Scorer & Exact Weighted Interval Scheduling
//! (WIS-DP) Rough-Cut Auto-Assembler.
//!
//! Combines deterministic Hook Density (`H`), Acoustic RMS/Pitch Excitement (`A`),
//! Shot-Boundary Alignment (`B`), and Pause/Filler/Cold-Start Pronoun Penalty (`P`)
//! with exact `O(N log N + N * K)` Weighted Interval Scheduling DP for zero-overlap
//! non-destructive rough-cut EDL generation.

use serde::{Deserialize, Serialize};

use crate::error::{AutopilotError, AutopilotResult};

/// Maximum candidate spans accepted per highlight-scoring request.
pub const MAX_HIGHLIGHT_CANDIDATES: usize = 2_048;

/// Input candidate span extracted from word-level transcript + VAD + visual scene cuts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HighlightSpanInput {
    /// Stable span identifier.
    pub span_id: String,
    /// Start timestamp in milliseconds (snapped to VAD/word boundary).
    pub start_ms: u64,
    /// End timestamp in milliseconds (snapped to VAD/word boundary).
    pub end_ms: u64,
    /// Opening transcript text of this candidate span.
    pub transcript_text: String,
    /// Normalized acoustic excitement score `[0.0, 1.0]` (RMS delta + pitch variance).
    pub acoustic_excitement: f32,
    /// Normalized shot-boundary / visual motion alignment `[0.0, 1.0]`.
    pub shot_boundary_score: f32,
    /// Pause / filler ratio `[0.0, 1.0]` inside the span.
    pub pause_filler_ratio: f32,
}

/// Request parameters for viral highlight scoring and WIS-DP rough-cut selection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ViralHighlightRequest {
    /// Candidate spans to evaluate.
    pub candidates: Vec<HighlightSpanInput>,
    /// Maximum number of non-overlapping highlights to select (`1..=32`).
    pub max_clips: usize,
    /// Minimum cooldown gap in milliseconds between selected clips.
    pub min_cooldown_ms: u64,
    /// Target ideal clip duration in milliseconds (e.g., `30_000` or `60_000`).
    pub target_clip_duration_ms: u64,
    /// Minimum allowed clip duration in milliseconds (e.g., `10_000`).
    pub min_clip_duration_ms: u64,
    /// Maximum allowed clip duration in milliseconds (e.g., `90_000`).
    pub max_clip_duration_ms: u64,
}

/// Scored & ranked highlight clip with full transparent score breakdown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoredHighlightClip {
    /// Source candidate identifier.
    pub span_id: String,
    /// Start timestamp in milliseconds.
    pub start_ms: u64,
    /// End timestamp in milliseconds.
    pub end_ms: u64,
    /// Duration in milliseconds.
    pub duration_ms: u64,
    /// Opening hook density score `[0.0, 1.0]`.
    pub hook_score: f32,
    /// Acoustic excitement score `[0.0, 1.0]`.
    pub acoustic_score: f32,
    /// Shot-boundary alignment score `[0.0, 1.0]`.
    pub boundary_score: f32,
    /// Pause/filler + cold-start pronoun penalty `[0.0, 1.0]`.
    pub penalty_score: f32,
    /// Final composite virality weight `[0.0, 1.0]`.
    pub composite_score: f32,
    /// True if cold-start pronoun guard flagged the opening sentence.
    pub cold_start_penalized: bool,
}

/// Output rough-cut assembly plan from [`select_viral_highlights`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ViralHighlightPlan {
    /// Selected non-overlapping clips in chronological order (optimal WIS-DP solution).
    pub selected_clips: Vec<ScoredHighlightClip>,
    /// Sum of composite scores of the selected optimal subset.
    pub total_selected_score: f32,
    /// Total duration of the assembled rough cut in milliseconds.
    pub assembled_duration_ms: u64,
    /// Number of valid candidates evaluated after duration filtering.
    pub evaluated_candidates: usize,
}

fn score_opening_hook(text: &str) -> (f32, bool) {
    let lower = text.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return (0.0, false);
    }
    let first_word = lower.split_whitespace().next().unwrap_or("");
    let cold_start = matches!(
        first_word,
        "and" | "but" | "so" | "he" | "she" | "they" | "it" | "that" | "those" | "then"
    );

    let mut hook = 0.25_f32;
    if lower.contains('?') {
        hook += 0.28;
    }
    if lower.chars().any(|c| c.is_ascii_digit()) {
        hook += 0.18;
    }
    for kw in [
        "why", "how", "secret", "never", "stop", "mistake", "truth", "best", "worst", "3 ",
        "5 ", "actually",
    ] {
        if lower.contains(kw) {
            hook += 0.14;
        }
    }
    (hook.clamp(0.0, 1.0), cold_start)
}

fn duration_preference_phi(dur_ms: u64, target_ms: u64) -> f32 {
    if target_ms == 0 {
        return 1.0;
    }
    let ratio = (dur_ms as f32 - target_ms as f32).abs() / target_ms as f32;
    (1.0 - 0.35 * ratio).clamp(0.55, 1.0)
}

/// Scores candidate spans and solves exact Weighted Interval Scheduling DP with cooldown `g_min`.
pub fn select_viral_highlights(req: &ViralHighlightRequest) -> AutopilotResult<ViralHighlightPlan> {
    if req.candidates.is_empty() || req.candidates.len() > MAX_HIGHLIGHT_CANDIDATES {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "candidates must be non-empty and <= 2048",
        });
    }
    if req.max_clips == 0 || req.max_clips > 32 {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "max_clips must be in 1..=32",
        });
    }
    if req.min_clip_duration_ms == 0 || req.min_clip_duration_ms > req.max_clip_duration_ms {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "min_clip_duration_ms must be > 0 and <= max_clip_duration_ms",
        });
    }

    let mut scored: Vec<ScoredHighlightClip> = Vec::with_capacity(req.candidates.len());
    for c in &req.candidates {
        if c.span_id.trim().is_empty() || c.end_ms <= c.start_ms {
            return Err(AutopilotError::InvalidJobSpec {
                reason: "each candidate requires non-empty span_id and end_ms > start_ms",
            });
        }
        if !c.acoustic_excitement.is_finite()
            || !c.shot_boundary_score.is_finite()
            || !c.pause_filler_ratio.is_finite()
            || !(0.0..=1.0).contains(&c.acoustic_excitement)
            || !(0.0..=1.0).contains(&c.shot_boundary_score)
            || !(0.0..=1.0).contains(&c.pause_filler_ratio)
        {
            return Err(AutopilotError::InvalidJobSpec {
                reason: "candidate normalized feature scores must be finite in [0.0, 1.0]",
            });
        }

        let dur = c.end_ms - c.start_ms;
        if dur < req.min_clip_duration_ms || dur > req.max_clip_duration_ms {
            continue;
        }
        let (hook_score, cold_start) = score_opening_hook(&c.transcript_text);
        let penalty = (c.pause_filler_ratio + if cold_start { 0.25 } else { 0.0 }).clamp(0.0, 1.0);
        let raw = (0.35 * hook_score
            + 0.40 * c.acoustic_excitement
            + 0.25 * c.shot_boundary_score
            - 0.30 * penalty)
            .clamp(0.0, 1.0);
        let composite = raw * duration_preference_phi(dur, req.target_clip_duration_ms);

        scored.push(ScoredHighlightClip {
            span_id: c.span_id.clone(),
            start_ms: c.start_ms,
            end_ms: c.end_ms,
            duration_ms: dur,
            hook_score,
            acoustic_score: c.acoustic_excitement,
            boundary_score: c.shot_boundary_score,
            penalty_score: penalty,
            composite_score: composite,
            cold_start_penalized: cold_start,
        });
    }

    // Deterministic sort by (end_ms, start_ms, span_id) for exact WIS-DP predecessor search.
    scored.sort_by(|a, b| {
        a.end_ms
            .cmp(&b.end_ms)
            .then_with(|| a.start_ms.cmp(&b.start_ms))
            .then_with(|| a.span_id.cmp(&b.span_id))
    });

    let n = scored.len();
    let max_k = req.max_clips.min(n);
    if n == 0 {
        return Ok(ViralHighlightPlan {
            selected_clips: Vec::new(),
            total_selected_score: 0.0,
            assembled_duration_ms: 0,
            evaluated_candidates: 0,
        });
    }

    // Precompute p(j): largest 1-based index i < j such that end_ms[i-1] + cooldown <= start_ms[j-1].
    let mut pred = vec![0_usize; n + 1];
    for j in 1..=n {
        let start_j = scored[j - 1].start_ms;
        let limit = start_j.saturating_sub(req.min_cooldown_ms);
        // Binary search on end_ms in scored[0..j-1].
        let idx = scored[..j - 1].partition_point(|clip| clip.end_ms <= limit);
        pred[j] = idx; // 0 means none compatible; otherwise 1-based index idx.
    }

    // DP table: dp[j][k] = max score using first j intervals with at most k clips.
    let mut dp = vec![vec![0.0_f64; max_k + 1]; n + 1];
    let mut take = vec![vec![false; max_k + 1]; n + 1];
    for j in 1..=n {
        let w_j = f64::from(scored[j - 1].composite_score);
        let p_j = pred[j];
        for k in 1..=max_k {
            let skip = dp[j - 1][k];
            let pick = w_j + dp[p_j][k - 1];
            if pick > skip + 1e-9 {
                dp[j][k] = pick;
                take[j][k] = true;
            } else {
                dp[j][k] = skip;
            }
        }
    }

    // Backtrack optimal subset.
    let mut selected = Vec::new();
    let mut j = n;
    let mut k = max_k;
    while j > 0 && k > 0 {
        if take[j][k] {
            selected.push(scored[j - 1].clone());
            j = pred[j];
            k -= 1;
        } else {
            j -= 1;
        }
    }
    selected.reverse();

    let total_selected_score: f32 = selected.iter().map(|c| c.composite_score).sum();
    let assembled_duration_ms: u64 = selected.iter().map(|c| c.duration_ms).sum();
    Ok(ViralHighlightPlan {
        selected_clips: selected,
        total_selected_score,
        assembled_duration_ms,
        evaluated_candidates: n,
    })
}
