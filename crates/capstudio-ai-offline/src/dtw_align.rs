// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! M10.4 pure-Rust Whisper cross-attention Dynamic Time Warping (DTW) word aligner
//! and zero-extra-RAM acoustic-onset `.srt` timestamp refiner.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::error::OfflineAiError;

/// Aligned word timestamp produced by cross-attention DTW or acoustic-onset refinement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AlignedWord {
    /// Word text token.
    pub word: String,
    /// Inclusive start timestamp in milliseconds (`>= 0.0`, `<= end_ms`).
    pub start_ms: f64,
    /// Inclusive/exclusive end timestamp in milliseconds (`>= start_ms`).
    pub end_ms: f64,
    /// Mean smoothed attention weight or onset confidence score in `[0.0, 1.0]`.
    pub confidence: f32,
}

/// Errors returned by pure-Rust Whisper cross-attention DTW word alignment.
#[derive(Debug, Error, Clone, PartialEq)]
pub enum DtwAlignError {
    /// Required input slice or dimension was empty/zero.
    #[error("empty DTW alignment input: {0}")]
    EmptyInput(&'static str),

    /// Flattened attention buffer length did not match `num_tokens * num_frames`.
    #[error("attention buffer length mismatch: expected {expected}, got {actual}")]
    DimensionMismatch {
        /// Expected number of elements (`num_tokens * num_frames`).
        expected: usize,
        /// Actual slice length provided.
        actual: usize,
    },

    /// Word list length did not match the token row count.
    #[error("word count mismatch: expected {tokens} words to match token rows, got {words}")]
    WordCountMismatch {
        /// Number of token rows in the cross-attention matrix.
        tokens: usize,
        /// Number of words supplied by the caller.
        words: usize,
    },

    /// Caller supplied an invalid numeric parameter (e.g. non-positive frame hop).
    #[error("invalid DTW parameter: {0}")]
    InvalidParameter(String),

    /// Cross-attention matrix contained a `NaN` or infinite weight.
    #[error("non-finite attention weight at row {row}, col {col}")]
    NonFiniteWeight {
        /// Zero-based token row index.
        row: usize,
        /// Zero-based frame column index.
        col: usize,
    },
}

impl From<DtwAlignError> for OfflineAiError {
    fn from(err: DtwAlignError) -> Self {
        Self::InvalidArgument(err.to_string())
    }
}

/// Applies 1D row-wise median smoothing across a row-major `rows x cols` cross-attention
/// matrix using edge-replicated boundary padding.
///
/// Matches Whisper's median-filter pre-processing step to suppress isolated attention spikes
/// before DTW alignment. Returns an empty `Vec` if `rows == 0`, `cols == 0`, or
/// `weights.len() != rows * cols`.
#[must_use]
pub fn median_filter_attention(
    weights: &[f32],
    rows: usize,
    cols: usize,
    kernel: usize,
) -> Vec<f32> {
    if rows == 0 || cols == 0 || weights.len() != rows.saturating_mul(cols) {
        return Vec::new();
    }
    if kernel <= 1 {
        return weights.to_vec();
    }

    let max_kernel = cols.saturating_mul(2).saturating_add(1).min(4_095);
    let capped = kernel.min(max_kernel);
    let eff_kernel = if capped.is_multiple_of(2) { capped.saturating_add(1) } else { capped };
    let radius = eff_kernel / 2;
    let mut out = vec![0.0_f32; weights.len()];
    let mut window = Vec::with_capacity(eff_kernel);

    for r in 0..rows {
        let row_start = r * cols;
        let row = &weights[row_start..row_start + cols];
        for c in 0..cols {
            window.clear();
            for offset in 0..eff_kernel {
                let idx = (c + offset)
                    .saturating_sub(radius)
                    .min(cols - 1);
                window.push(row[idx]);
            }
            window.sort_by(f32::total_cmp);
            out[row_start + c] = window[radius];
        }
    }

    out
}

/// Aligns decoded words to acoustic frame timestamps via monotonic Dynamic Time Warping
/// over a row-major `num_tokens x num_frames` Whisper cross-attention matrix.
///
/// Each token row is z-score standardized and negated into a DTW cost matrix, followed by
/// standard monotonic backtracking `(diag / up / left)`. Returned timestamps strictly enforce
/// `start_ms <= end_ms` and `next.start_ms >= prev.end_ms`.
pub fn dtw_align_tokens(
    attention: &[f32],
    num_tokens: usize,
    num_frames: usize,
    frame_hop_ms: f64,
    words: &[String],
) -> Result<Vec<AlignedWord>, DtwAlignError> {
    if num_tokens == 0 {
        return Err(DtwAlignError::EmptyInput("num_tokens must be > 0"));
    }
    if num_frames == 0 {
        return Err(DtwAlignError::EmptyInput("num_frames must be > 0"));
    }
    if words.is_empty() {
        return Err(DtwAlignError::EmptyInput("words must not be empty"));
    }
    let expected = num_tokens
        .checked_mul(num_frames)
        .ok_or_else(|| DtwAlignError::InvalidParameter("matrix dimensions overflow usize".into()))?;
    if attention.len() != expected {
        return Err(DtwAlignError::DimensionMismatch {
            expected,
            actual: attention.len(),
        });
    }
    if words.len() != num_tokens {
        return Err(DtwAlignError::WordCountMismatch {
            tokens: num_tokens,
            words: words.len(),
        });
    }
    if !frame_hop_ms.is_finite() || frame_hop_ms <= 0.0 {
        return Err(DtwAlignError::InvalidParameter(
            "frame_hop_ms must be finite and > 0".into(),
        ));
    }

    // Guard DP and cost-matrix bounds before any large allocation.
    const MAX_DTW_DP_CELLS: usize = 4_000_000;
    let rows_dp = num_tokens.checked_add(1).ok_or_else(|| DtwAlignError::InvalidParameter("DP row count overflow".into()))?;
    let cols_dp = num_frames.checked_add(1).ok_or_else(|| DtwAlignError::InvalidParameter("DP col count overflow".into()))?;
    let dp_cells = rows_dp.checked_mul(cols_dp).ok_or_else(|| DtwAlignError::InvalidParameter("DP table size overflow".into()))?;
    if dp_cells > MAX_DTW_DP_CELLS {
        return Err(DtwAlignError::InvalidParameter(format!("DP table cells {dp_cells} exceed {MAX_DTW_DP_CELLS} cap")));
    }

    // Validate finiteness and build negated z-scored cost matrix.
    let mut costs = Vec::new();
    costs.try_reserve_exact(expected).map_err(|_| DtwAlignError::InvalidParameter("cost matrix allocation failed".into()))?;
    costs.resize(expected, 0.0_f64);
    for r in 0..num_tokens {
        let row_start = r * num_frames;
        let row = &attention[row_start..row_start + num_frames];
        let mut sum = 0.0_f64;
        for (c, &w) in row.iter().enumerate() {
            if !w.is_finite() {
                return Err(DtwAlignError::NonFiniteWeight { row: r, col: c });
            }
            sum += f64::from(w);
        }
        let mean = sum / num_frames as f64;
        let var = row
            .iter()
            .map(|&w| {
                let d = f64::from(w) - mean;
                d * d
            })
            .sum::<f64>()
            / num_frames as f64;
        let std = var.sqrt();
        for (c, &w) in row.iter().enumerate() {
            let z = if std > 1e-6 {
                (f64::from(w) - mean) / std
            } else {
                0.0
            };
            costs[row_start + c] = -z;
        }
    }

    // Standard monotonic DTW forward pass (1-indexed DP table).
    let mut dp = Vec::new();
    dp.try_reserve_exact(dp_cells).map_err(|_| DtwAlignError::InvalidParameter("DP table allocation failed".into()))?;
    dp.resize(dp_cells, f64::INFINITY);
    let mut trace = Vec::new();
    trace.try_reserve_exact(dp_cells).map_err(|_| DtwAlignError::InvalidParameter("DTW trace allocation failed".into()))?;
    trace.resize(dp_cells, 0_u8);
    dp[0] = 0.0;
    trace[1..cols_dp].fill(2); // left
    for i in 1..rows_dp {
        trace[i * cols_dp] = 1; // up
    }

    for i in 1..rows_dp {
        let row_off = i * cols_dp;
        let prev_row_off = (i - 1) * cols_dp;
        let cost_row_off = (i - 1) * num_frames;
        for j in 1..cols_dp {
            let c_diag = dp[prev_row_off + j - 1];
            let c_up = dp[prev_row_off + j];
            let c_left = dp[row_off + j - 1];

            let (best_prev, dir) = if c_diag <= c_up && c_diag <= c_left {
                (c_diag, 0_u8)
            } else if c_up <= c_left {
                (c_up, 1_u8)
            } else {
                (c_left, 2_u8)
            };

            dp[row_off + j] = costs[cost_row_off + j - 1] + best_prev;
            trace[row_off + j] = dir;
        }
    }

    // Backtrack from (num_tokens, num_frames) to (0, 0).
    let mut path: Vec<(usize, usize)> = Vec::with_capacity(num_tokens + num_frames);
    let mut i = num_tokens;
    let mut j = num_frames;
    while i > 0 || j > 0 {
        if i > 0 && j > 0 {
            path.push((i - 1, j - 1));
        }
        match trace[i * cols_dp + j] {
            0 => {
                i = i.saturating_sub(1);
                j = j.saturating_sub(1);
            }
            1 => {
                i = i.saturating_sub(1);
            }
            _ => {
                j = j.saturating_sub(1);
            }
        }
    }
    path.reverse();

    // Aggregate per-token frame spans and mean attention confidence.
    let mut min_frame = vec![usize::MAX; num_tokens];
    let mut max_frame = vec![0usize; num_tokens];
    let mut attn_sum = vec![0.0_f64; num_tokens];
    let mut attn_count = vec![0usize; num_tokens];

    for &(t, f) in &path {
        if f < min_frame[t] {
            min_frame[t] = f;
        }
        if f > max_frame[t] {
            max_frame[t] = f;
        }
        attn_sum[t] += f64::from(attention[t * num_frames + f]);
        attn_count[t] += 1;
    }

    let mut aligned = Vec::with_capacity(num_tokens);
    let mut prev_end_ms = 0.0_f64;

    for t in 0..num_tokens {
        let (raw_start_ms, raw_end_ms, conf) = if attn_count[t] > 0 {
            let s = min_frame[t] as f64 * frame_hop_ms;
            let e = (max_frame[t] + 1) as f64 * frame_hop_ms;
            let mean_w = (attn_sum[t] / attn_count[t] as f64) as f32;
            (s, e, mean_w.clamp(0.0, 1.0))
        } else {
            (prev_end_ms, prev_end_ms, 0.0)
        };

        let start_ms = raw_start_ms.max(prev_end_ms);
        let end_ms = raw_end_ms.max(start_ms);
        prev_end_ms = end_ms;

        aligned.push(AlignedWord {
            word: words[t].clone(),
            start_ms,
            end_ms,
            confidence: conf,
        });
    }

    Ok(aligned)
}

/// Refines coarse imported `.srt` word timestamps by snapping each word start onto the
/// strongest local acoustic energy onset within `±max_shift_ms` of the original boundary.
///
/// Requires zero additional AI model RAM — operates directly on a frame-wise RMS energy
/// envelope (`hop_ms` per frame) and preserves strict monotonic non-overlapping ordering
/// (`start_ms <= end_ms`, `next.start_ms >= prev.end_ms`).
#[must_use]
pub fn refine_srt_with_audio_onsets(
    words: &[AlignedWord],
    rms_envelope: &[f32],
    hop_ms: f64,
    max_shift_ms: f64,
) -> Vec<AlignedWord> {
    if words.is_empty() {
        return Vec::new();
    }
    if rms_envelope.is_empty()
        || !hop_ms.is_finite()
        || hop_ms <= 0.0
        || !max_shift_ms.is_finite()
        || max_shift_ms <= 0.0
    {
        return enforce_monotonicity(words);
    }

    // Half-wave rectified first-order difference gives sharp onset peaks.
    let n = rms_envelope.len();
    let mut onset = vec![0.0_f32; n];
    let mut max_rms = 0.0_f32;
    for (idx, &v) in rms_envelope.iter().enumerate() {
        let clean = if v.is_finite() { v.max(0.0) } else { 0.0 };
        if clean > max_rms {
            max_rms = clean;
        }
        if idx == 0 {
            onset[0] = clean;
        } else {
            let prev = if rms_envelope[idx - 1].is_finite() {
                rms_envelope[idx - 1].max(0.0)
            } else {
                0.0
            };
            onset[idx] = (clean - prev).max(0.0);
        }
    }

    if max_rms <= 1e-6 {
        return enforce_monotonicity(words);
    }

    let onset_threshold = max_rms * 0.05;
    let max_shift_frames = (max_shift_ms / hop_ms).floor() as isize;
    let envelope_end_ms = n as f64 * hop_ms;

    let mut refined: Vec<AlignedWord> = Vec::with_capacity(words.len());

    for word in words {
        let orig_start = word.start_ms.max(0.0);
        let orig_end = word.end_ms.max(orig_start);
        let orig_dur = orig_end - orig_start;

        let center_frame = (orig_start / hop_ms).round() as isize;
        let lo = (center_frame - max_shift_frames).max(0) as usize;
        let hi = (center_frame + max_shift_frames).min((n - 1) as isize) as usize;

        // Find strongest positive energy onset within the local search window.
        let mut best_frame: Option<usize> = None;
        let mut best_score = onset_threshold;
        for (f, &strength) in onset.iter().enumerate().take(hi + 1).skip(lo) {
            if strength > best_score {
                best_score = strength;
                best_frame = Some(f);
            }
        }

        // Fallback to local RMS peak if the energy plateau has no sharp edge in-window.
        let snapped_start_ms = if let Some(f) = best_frame {
            f as f64 * hop_ms
        } else {
            let mut peak_frame = None;
            let mut peak_rms = onset_threshold;
            for (f, &v) in rms_envelope.iter().enumerate().take(hi + 1).skip(lo) {
                let clean = if v.is_finite() { v.max(0.0) } else { 0.0 };
                if clean > peak_rms {
                    peak_rms = clean;
                    peak_frame = Some(f);
                }
            }
            peak_frame.map_or(orig_start, |f| f as f64 * hop_ms)
        };

        let mut new_start_ms = snapped_start_ms.clamp(0.0, envelope_end_ms);
        let shift = new_start_ms - orig_start;
        let mut new_end_ms = (orig_start + orig_dur + shift)
            .max(new_start_ms)
            .min(envelope_end_ms.max(orig_end));

        // Maintain strict non-overlapping monotonicity with the preceding word.
        if let Some(prev) = refined.last_mut() {
            if new_start_ms < prev.end_ms {
                if new_start_ms >= prev.start_ms {
                    prev.end_ms = new_start_ms;
                } else {
                    new_start_ms = prev.end_ms;
                }
            }
            if new_end_ms < new_start_ms {
                new_end_ms = new_start_ms;
            }
        }

        refined.push(AlignedWord {
            word: word.word.clone(),
            start_ms: new_start_ms,
            end_ms: new_end_ms,
            confidence: word.confidence,
        });
    }

    refined
}

fn enforce_monotonicity(words: &[AlignedWord]) -> Vec<AlignedWord> {
    let mut out = Vec::with_capacity(words.len());
    let mut prev_end = 0.0_f64;
    for w in words {
        let start_ms = w.start_ms.max(prev_end);
        let end_ms = w.end_ms.max(start_ms);
        prev_end = end_ms;
        out.push(AlignedWord {
            word: w.word.clone(),
            start_ms,
            end_ms,
            confidence: w.confidence,
        });
    }
    out
}
