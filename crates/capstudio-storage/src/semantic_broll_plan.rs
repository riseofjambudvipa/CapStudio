// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! IntelliSearch Semantic Auto-B-Roll Cutaway Planner.
//!
//! Pairs commercial-safe `SigLIP 2` (`Apache-2.0`, INT8, `<= 128 MiB`) visual
//! similarity with SQLite FTS5 BM25 transcript relevance via Hybrid Reciprocal
//! Rank Fusion (`RRF`), snapping non-overlapping B-roll cutaways to audio beats
//! with deterministic pacing bounds and exact `0-LSB` bypass support.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::error::{StorageError, StorageResult};
/// Default commercial-safe SigLIP 2 quantized model identifier (`Apache-2.0`).
pub const DEFAULT_SIGLIP2_MODEL_ID: &str = "google/siglip2-base-patch16-224";
/// Default SPDX license for the SigLIP 2 encoder.
pub const DEFAULT_SIGLIP2_LICENSE: &str = "Apache-2.0";
/// Default INT8 RAM footprint in MiB for mobile devices.
pub const DEFAULT_SIGLIP2_RAM_MIB: u32 = 92;
/// Hard mobile RAM ceiling in MiB (`128 MiB`).
pub const MAX_BROLL_RAM_MIB: u32 = 128;
/// Maximum transcript cue windows per planning call.
pub const MAX_BROLL_CUES: usize = 256;
/// Maximum local candidate clips per planning call.
pub const MAX_BROLL_CANDIDATES: usize = 1_024;
/// Maximum beat timestamps accepted per planning call.
pub const MAX_BROLL_BEATS: usize = 2_048;
/// Default Hybrid RRF smoothing constant (`k = 60`).
pub const DEFAULT_BROLL_RRF_K: f32 = 60.0;

const ALLOWED_SPDX: &[&str] = &["apache20", "mit", "bsd2clause", "bsd3clause", "cc010"];
const BANNED_TOKENS: &[&str] = &[
    "mobileclip",
    "edgesam",
    "clipnc",
    "mmaudio",
    "gpl",
    "agpl",
    "lgpl",
    "ccbync",
    "noncommercial",
    "researchonly",
];
/// A single transcript or narrative cue window eligible for B-roll coverage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrollCueWindow {
    /// Stable cue identifier.
    pub cue_id: String,
    /// Timeline start timestamp in milliseconds.
    pub start_ms: u64,
    /// Timeline end timestamp in milliseconds (strictly greater than `start_ms`).
    pub end_ms: u64,
    /// Semantic query or transcript excerpt for this cue.
    pub query_text: String,
}
/// A local indexed B-roll candidate clip scored for a specific cue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrollCandidate {
    /// Local media asset identifier.
    pub media_id: String,
    /// Target cue identifier this candidate was scored against.
    pub cue_id: String,
    /// Recommended source in-point in milliseconds.
    pub clip_in_ms: u64,
    /// Available source clip duration in milliseconds.
    pub clip_duration_ms: u64,
    /// SigLIP 2 L2-normalized visual cosine similarity (`-1.0..=1.0`).
    pub visual_cosine: f32,
    /// SQLite FTS5 BM25 transcript/tag relevance score (`>= 0.0`).
    pub bm25_score: f32,
}
/// Configuration for the Semantic Auto-B-Roll Cutaway Planner.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrollPlanConfig {
    /// Commercial-safe multimodal embedding model identifier.
    pub model_id: String,
    /// Declared SPDX license string.
    pub spdx_license: String,
    /// Estimated peak RAM footprint in MiB (`1..=128`).
    pub estimated_ram_mib: u32,
    /// Reciprocal Rank Fusion constant `k` (`1.0..=1000.0`).
    pub rrf_k: f32,
    /// Minimum cutaway clip duration in milliseconds (`>= 200`).
    pub min_cutaway_ms: u64,
    /// Maximum cutaway clip duration in milliseconds (`<= 60_000`).
    pub max_cutaway_ms: u64,
    /// Minimum spacing gap between consecutive cutaways in milliseconds.
    pub min_gap_ms: u64,
    /// Maximum beat-snapping pull tolerance in milliseconds.
    pub snap_tolerance_ms: u64,
    /// Maximum number of cutaways emitted (`0..=256`).
    pub max_cutaways: usize,
    /// Whether the same `media_id` may be reused across multiple cutaways.
    pub allow_repeat_media: bool,
    /// When `true`, guarantees exact `0-LSB` bypass with zero timeline edits.
    pub bypass: bool,
}

impl Default for BrollPlanConfig {
    fn default() -> Self {
        Self {
            model_id: DEFAULT_SIGLIP2_MODEL_ID.to_owned(),
            spdx_license: DEFAULT_SIGLIP2_LICENSE.to_owned(),
            estimated_ram_mib: DEFAULT_SIGLIP2_RAM_MIB,
            rrf_k: DEFAULT_BROLL_RRF_K,
            min_cutaway_ms: 1_200,
            max_cutaway_ms: 4_500,
            min_gap_ms: 500,
            snap_tolerance_ms: 180,
            max_cutaways: 16,
            allow_repeat_media: false,
            bypass: false,
        }
    }
}
/// A single scheduled non-overlapping B-roll cutaway placement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlannedBrollCutaway {
    /// Matched cue identifier.
    pub cue_id: String,
    /// Selected local B-roll media identifier.
    pub media_id: String,
    /// Timeline placement start in milliseconds.
    pub timeline_start_ms: u64,
    /// Timeline placement end in milliseconds.
    pub timeline_end_ms: u64,
    /// Source clip in-point in milliseconds.
    pub clip_in_ms: u64,
    /// Combined Hybrid RRF fusion score.
    pub hybrid_rrf_score: f64,
    /// Whether `timeline_start_ms` snapped to an audio beat.
    pub beat_snapped: bool,
}
/// Summary report returned by [`plan_semantic_broll_cutaways`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrollPlanReport {
    /// Verified commercial-safe embedding model identifier.
    pub model_id: String,
    /// Verified SPDX license identifier.
    pub spdx_license: String,
    /// Verified RAM footprint in MiB (`<= 128`).
    pub estimated_ram_mib: u32,
    /// True when `bypass = true` emitted zero cutaways (`0-LSB`).
    pub bypassed_zero_lsb: bool,
    /// Number of transcript cue windows evaluated.
    pub evaluated_cues: usize,
    /// Number of candidate B-roll clips evaluated.
    pub evaluated_candidates: usize,
    /// Ordered non-overlapping B-roll cutaway placements.
    pub cutaways: Vec<PlannedBrollCutaway>,
    /// Cumulative B-roll coverage duration in milliseconds.
    pub total_broll_ms: u64,
    /// Count of cutaways snapped to an audio beat.
    pub beat_snapped_count: usize,
}

fn norm_ascii(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}
/// Fail-closed commercial-safe license firewall for IntelliSearch B-roll models.
pub fn validate_broll_model_firewall(model_id: &str, spdx_license: &str) -> StorageResult<()> {
    if !model_id.is_ascii() || !spdx_license.is_ascii() {
        return Err(StorageError::InvalidInput("model_id and spdx_license must be strictly ASCII".to_owned(),));
    }
    let norm_id = norm_ascii(model_id);
    let norm_lic = norm_ascii(spdx_license);
    if norm_id.is_empty() || norm_lic.is_empty() {
        return Err(StorageError::InvalidInput("model_id and spdx_license must not be empty".to_owned(),));
    }
    for banned in BANNED_TOKENS {
        if norm_id.contains(banned) || norm_lic.contains(banned) {
            return Err(StorageError::InvalidInput(format!(    "blocked non-commercial or GPL vision model/license: {model_id} ({spdx_license})"
            )));
        }
    }
    if !ALLOWED_SPDX.contains(&norm_lic.as_str()) {
        return Err(StorageError::InvalidInput(format!("unapproved SPDX license for IntelliSearch model {model_id}: {spdx_license}")));
    }
    Ok(())
}

fn validate_config(cfg: &BrollPlanConfig) -> StorageResult<()> {
    validate_broll_model_firewall(&cfg.model_id, &cfg.spdx_license)?;
    if cfg.estimated_ram_mib == 0 || cfg.estimated_ram_mib > MAX_BROLL_RAM_MIB {
        return Err(StorageError::InvalidInput(format!("estimated_ram_mib must be within 1..={MAX_BROLL_RAM_MIB}")));
    }
    if !cfg.rrf_k.is_finite() || !(1.0..=1_000.0).contains(&cfg.rrf_k) {
        return Err(StorageError::InvalidInput("rrf_k must be finite within 1.0..=1000.0".to_owned(),));
    }
    if cfg.min_cutaway_ms < 200 || cfg.min_cutaway_ms > cfg.max_cutaway_ms || cfg.max_cutaway_ms > 60_000 {
        return Err(StorageError::InvalidInput("cutaway duration bounds must satisfy 200 <= min_cutaway_ms <= max_cutaway_ms <= 60000"
                .to_owned(),));
    }
    if cfg.max_cutaways > MAX_BROLL_CUES {
        return Err(StorageError::InvalidInput(format!("max_cutaways exceeds limit of {MAX_BROLL_CUES}")));
    }
    Ok(())
}

fn validate_inputs(
    cues: &[BrollCueWindow],
    candidates: &[BrollCandidate],
    beats_ms: &[u64],
) -> StorageResult<()> {
    if cues.len() > MAX_BROLL_CUES {
        return Err(StorageError::InvalidInput(format!("cues count exceeds limit of {MAX_BROLL_CUES}")));
    }
    if candidates.len() > MAX_BROLL_CANDIDATES {
        return Err(StorageError::InvalidInput(format!("candidates count exceeds limit of {MAX_BROLL_CANDIDATES}")));
    }
    if beats_ms.len() > MAX_BROLL_BEATS {
        return Err(StorageError::InvalidInput(format!("beats_ms count exceeds limit of {MAX_BROLL_BEATS}")));
    }
    for cue in cues {
        if cue.cue_id.trim().is_empty() || cue.query_text.trim().is_empty() {
            return Err(StorageError::InvalidInput(    "cue_id and query_text must not be empty".to_owned(),
            ));
        }
        if cue.end_ms <= cue.start_ms {
            return Err(StorageError::InvalidInput(format!(    "cue '{}' end_ms must be strictly greater than start_ms",
                cue.cue_id
            )));
        }
    }
    for cand in candidates {
        if cand.media_id.trim().is_empty() || cand.cue_id.trim().is_empty() {
            return Err(StorageError::InvalidInput(    "candidate media_id and cue_id must not be empty".to_owned(),
            ));
        }
        if cand.clip_duration_ms < 200 {
            return Err(StorageError::InvalidInput(format!(    "candidate '{}' clip_duration_ms must be >= 200",
                cand.media_id
            )));
        }
        if !cand.visual_cosine.is_finite() || !(-1.0..=1.0).contains(&cand.visual_cosine) {
            return Err(StorageError::InvalidInput(format!(    "candidate '{}' visual_cosine must be finite within -1.0..=1.0",
                cand.media_id
            )));
        }
        if !cand.bm25_score.is_finite() || cand.bm25_score < 0.0 {
            return Err(StorageError::InvalidInput(format!(    "candidate '{}' bm25_score must be finite and >= 0.0",
                cand.media_id
            )));
        }
    }
    Ok(())
}

fn nearest_beat(target_ms: u64, min_allowed_ms: u64, tolerance_ms: u64, beats_ms: &[u64]) -> Option<u64> {
    if tolerance_ms == 0 || beats_ms.is_empty() {
        return None;
    }
    let mut best: Option<(u64, u64)> = None;
    for &beat in beats_ms {
        if beat < min_allowed_ms {
            continue;
        }
        let dist = target_ms.abs_diff(beat);
        if dist <= tolerance_ms {
            match best {
                None => best = Some((dist, beat)),
                Some((best_dist, best_beat)) if dist < best_dist || (dist == best_dist && beat < best_beat) => {
                    best = Some((dist, beat));
                }
                _ => {}
            }
        }
    }
    best.map(|(_, b)| b)
}

fn pick_best_candidate<'a>(
    pool: &[&'a BrollCandidate],
    rrf_k: f64,
) -> Option<(&'a BrollCandidate, f64)> {
    if pool.is_empty() {
        return None;
    }
    let mut by_vis: Vec<usize> = (0..pool.len()).collect();
    by_vis.sort_by(|&a, &b| {
        pool[b]
            .visual_cosine
            .total_cmp(&pool[a].visual_cosine)
            .then_with(|| pool[a].media_id.cmp(&pool[b].media_id))
    });
    let mut by_bm25: Vec<usize> = (0..pool.len()).collect();
    by_bm25.sort_by(|&a, &b| {
        pool[b]
            .bm25_score
            .total_cmp(&pool[a].bm25_score)
            .then_with(|| pool[a].media_id.cmp(&pool[b].media_id))
    });

    let mut vis_rank = vec![0usize; pool.len()];
    for (rank, &idx) in by_vis.iter().enumerate() {
        vis_rank[idx] = rank + 1;
    }
    let mut bm25_rank = vec![0usize; pool.len()];
    for (rank, &idx) in by_bm25.iter().enumerate() {
        bm25_rank[idx] = rank + 1;
    }

    let mut best_idx = 0usize;
    let mut best_score = -1.0_f64;
    for i in 0..pool.len() {
        let score = 1.0 / (rrf_k + vis_rank[i] as f64) + 1.0 / (rrf_k + bm25_rank[i] as f64);
        if score > best_score
            || ((score - best_score).abs() <= f64::EPSILON
                && pool[i].media_id < pool[best_idx].media_id)
        {
            best_score = score;
            best_idx = i;
        }
    }
    Some((pool[best_idx], best_score))
}
/// Plans non-overlapping, beat-aligned B-roll cutaways using Hybrid RRF
/// (`SigLIP 2` visual similarity + SQLite FTS5 BM25 transcript relevance).
pub fn plan_semantic_broll_cutaways(
    cues: &[BrollCueWindow],
    candidates: &[BrollCandidate],
    beats_ms: &[u64],
    cfg: &BrollPlanConfig,
) -> StorageResult<BrollPlanReport> {
    validate_config(cfg)?;
    validate_inputs(cues, candidates, beats_ms)?;

    if cfg.bypass || cfg.max_cutaways == 0 {
        return Ok(BrollPlanReport {
            model_id: cfg.model_id.clone(),
            spdx_license: cfg.spdx_license.clone(),
            estimated_ram_mib: cfg.estimated_ram_mib,
            bypassed_zero_lsb: cfg.bypass,
            evaluated_cues: cues.len(),
            evaluated_candidates: candidates.len(),
            cutaways: Vec::new(),
            total_broll_ms: 0,
            beat_snapped_count: 0,
        });
    }

    let mut ordered_cues: Vec<&BrollCueWindow> = cues.iter().collect();
    ordered_cues.sort_by(|a, b| {
        a.start_ms
            .cmp(&b.start_ms)
            .then_with(|| a.end_ms.cmp(&b.end_ms))
            .then_with(|| a.cue_id.cmp(&b.cue_id))
    });

    let mut used_media: HashSet<&str> = HashSet::new();
    let mut cutaways: Vec<PlannedBrollCutaway> = Vec::new();
    let mut last_end_ms: Option<u64> = None;
    let mut total_broll_ms: u64 = 0;
    let mut beat_snapped_count: usize = 0;

    for cue in ordered_cues {
        if cutaways.len() >= cfg.max_cutaways {
            break;
        }
        let min_start = last_end_ms.map_or(0, |prev| prev.saturating_add(cfg.min_gap_ms));
        let base_start = cue.start_ms.max(min_start);
        if cue.end_ms.saturating_sub(base_start) < cfg.min_cutaway_ms {
            continue;
        }

        let pool: Vec<&BrollCandidate> = candidates
            .iter()
            .filter(|c| {
                c.cue_id == cue.cue_id
                    && c.clip_duration_ms >= cfg.min_cutaway_ms
                    && (cfg.allow_repeat_media || !used_media.contains(c.media_id.as_str()))
            })
            .collect();

        let Some((best, rrf_score)) = pick_best_candidate(&pool, f64::from(cfg.rrf_k)) else {
            continue;
        };

        let (start_ms, beat_snapped) = match nearest_beat(base_start, min_start, cfg.snap_tolerance_ms, beats_ms) {
            Some(beat) if cue.end_ms.saturating_sub(beat) >= cfg.min_cutaway_ms => (beat, true),
            _ => (base_start, false),
        };

        let available_window = cue.end_ms.saturating_sub(start_ms);
        let dur_ms = available_window
            .min(cfg.max_cutaway_ms)
            .min(best.clip_duration_ms);
        if dur_ms < cfg.min_cutaway_ms {
            continue;
        }
        let end_ms = start_ms.saturating_add(dur_ms);

        if beat_snapped {
            beat_snapped_count += 1;
        }
        total_broll_ms = total_broll_ms.saturating_add(dur_ms);
        last_end_ms = Some(end_ms);
        used_media.insert(best.media_id.as_str());

        cutaways.push(PlannedBrollCutaway {
            cue_id: cue.cue_id.clone(),
            media_id: best.media_id.clone(),
            timeline_start_ms: start_ms,
            timeline_end_ms: end_ms,
            clip_in_ms: best.clip_in_ms,
            hybrid_rrf_score: rrf_score,
            beat_snapped,
        });
    }

    Ok(BrollPlanReport {
        model_id: cfg.model_id.clone(),
        spdx_license: cfg.spdx_license.clone(),
        estimated_ram_mib: cfg.estimated_ram_mib,
        bypassed_zero_lsb: false,
        evaluated_cues: cues.len(),
        evaluated_candidates: candidates.len(),
        cutaways,
        total_broll_ms,
        beat_snapped_count,
    })
}
