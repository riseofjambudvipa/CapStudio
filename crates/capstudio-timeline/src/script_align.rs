// SPDX-License-Identifier: Apache-2.0
// CapStudio — Script-to-Timeline Auto-Assembly Aligner (Smith-Waterman DP)
// Module: crates/capstudio-timeline/src/script_align.rs | License: Apache-2.0

//! Script-to-timeline auto-assembly aligner using Smith–Waterman local DP.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Maximum number of DP matrix cells allowed for a single alignment pair.
pub const MAX_DP_MATRIX_CELLS: usize = 2_000_000;

/// Errors returned by script-to-timeline alignment validation or execution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScriptAlignError {
    /// The input script contained no lines.
    EmptyScript,
    /// No take transcripts were supplied.
    EmptyTakes,
    /// A take transcript had an empty or whitespace-only identifier.
    EmptyTakeId,
    /// A transcript token had an inverted or zero-length timestamp range.
    InvalidTimestamp {
        /// Identifier of the take containing the invalid token.
        take_id: String,
        /// Token start timestamp in milliseconds.
        start_ms: u64,
        /// Token end timestamp in milliseconds.
        end_ms: u64,
    },
    /// Required DP matrix size exceeded `MAX_DP_MATRIX_CELLS`.
    MatrixLimitExceeded {
        /// Requested matrix cell count (`(m + 1) * (n + 1)`).
        cells: usize,
        /// Configured maximum cell limit.
        limit: usize,
    },
    /// Alignment configuration parameters failed validation.
    InvalidConfig {
        /// Human-readable reason for rejection.
        reason: String,
    },
}

impl fmt::Display for ScriptAlignError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyScript => write!(f, "script must contain at least one line"),
            Self::EmptyTakes => write!(f, "takes must contain at least one transcript"),
            Self::EmptyTakeId => write!(f, "take_id must not be empty"),
            Self::InvalidTimestamp { take_id, start_ms, end_ms } => write!(
                f, "invalid timestamp on take '{take_id}': start_ms={start_ms}, end_ms={end_ms}"
            ),
            Self::MatrixLimitExceeded { cells, limit } => write!(f, "DP matrix size {cells} exceeds limit {limit}"),
            Self::InvalidConfig { reason } => write!(f, "invalid script align config: {reason}"),
        }
    }
}

impl std::error::Error for ScriptAlignError {}

/// A single word-level transcript token with source media timestamps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscriptToken {
    /// Surface token text as emitted by ASR or transcript import.
    pub text: String,
    /// Token start time in milliseconds within the take's source media.
    pub start_ms: u64,
    /// Token end time in milliseconds within the take's source media.
    pub end_ms: u64,
}

/// Transcript for a single recorded media take.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TakeTranscript {
    /// Unique identifier for the take.
    pub take_id: String,
    /// Ordered sequence of timed transcript tokens.
    pub tokens: Vec<TranscriptToken>,
}

/// A single line from the target editing script.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptLine {
    /// Unique identifier for the script line.
    pub line_id: String,
    /// Text content of the script line.
    pub text: String,
}

/// Scoring and handle-padding configuration for Smith–Waterman alignment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptAlignConfig {
    /// Positive score awarded for an exact normalized token match (`> 0`).
    pub match_score: i32,
    /// Negative penalty for a token substitution mismatch (`< 0`).
    pub mismatch_penalty: i32,
    /// Negative penalty for a linear token insertion/deletion gap (`< 0`).
    pub gap_penalty: i32,
    /// Leading handle padding subtracted from matched source in-point (ms).
    pub pre_roll_ms: u64,
    /// Trailing handle padding added to matched source out-point (ms).
    pub post_roll_ms: u64,
}

impl Default for ScriptAlignConfig {
    fn default() -> Self {
        Self { match_score: 2, mismatch_penalty: -1, gap_penalty: -1, pre_roll_ms: 100, post_roll_ms: 150 }
    }
}

impl ScriptAlignConfig {
    /// Validates scoring signs so Smith–Waterman local alignment remains well-posed.
    pub fn validate(&self) -> Result<(), ScriptAlignError> {
        if self.match_score <= 0 {
            return Err(ScriptAlignError::InvalidConfig { reason: format!("match_score must be > 0, got {}", self.match_score) });
        }
        if self.mismatch_penalty >= 0 {
            return Err(ScriptAlignError::InvalidConfig { reason: format!("mismatch_penalty must be < 0, got {}", self.mismatch_penalty) });
        }
        if self.gap_penalty >= 0 {
            return Err(ScriptAlignError::InvalidConfig { reason: format!("gap_penalty must be < 0, got {}", self.gap_penalty) });
        }
        Ok(())
    }
}

/// A single script line aligned to the best-scoring take segment on the timeline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AlignedTakeSegment {
    /// Matched script line identifier.
    pub line_id: String,
    /// Selected take identifier.
    pub take_id: String,
    /// Source media in-point in milliseconds (with `pre_roll_ms` applied).
    pub source_in_ms: u64,
    /// Source media out-point in milliseconds (with `post_roll_ms` applied).
    pub source_out_ms: u64,
    /// Sequential timeline start timestamp in milliseconds.
    pub timeline_start_ms: u64,
    /// Sequential timeline end timestamp in milliseconds.
    pub timeline_end_ms: u64,
    /// Peak Smith–Waterman local alignment score.
    pub sw_score: i32,
    /// Fraction of normalized script line tokens matched exactly (`0.0..=1.0`).
    pub coverage: f64,
    /// Token-level Levenshtein edit distance between script line and aligned span.
    pub edit_distance: usize,
}

/// Output assembly plan produced by [`align_script_to_timeline`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScriptAssemblyPlan {
    /// Ordered, non-overlapping aligned segments forming the assembled timeline.
    pub segments: Vec<AlignedTakeSegment>,
    /// Total duration of the assembled timeline in milliseconds.
    pub total_duration_ms: u64,
    /// Arithmetic mean coverage across all matched segments (`0.0` if none matched).
    pub mean_coverage: f64,
    /// Script line identifiers that produced no positive local alignment match.
    pub unmatched_line_ids: Vec<String>,
}

#[inline]
fn is_split_char(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '।' | '॥' | '.' | ',' | '?' | '!' | ':' | ';' | '"' | '\'' | '(' | ')' | '-' | '/'
        )
}

#[inline]
fn is_devanagari(c: char) -> bool {
    ('\u{0900}'..='\u{097F}').contains(&c)
}

/// Normalizes text into comparable tokens while preserving Devanagari matras and virama.
///
/// Splits on whitespace and standard Latin/Devanagari punctuation (`।`, `॥`, `.`, `,`,
/// `?`, `!`, `:`, `;`, `"`, `'`, `(`, `)`, `-`, `/`). Latin characters are case-folded.
#[must_use]
pub fn tokenize_script_text(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for c in text.chars() {
        if is_split_char(c) {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
        } else if is_devanagari(c) {
            current.push(c);
        } else {
            current.extend(c.to_lowercase());
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

struct NormalizedToken { text: String, start_ms: u64, end_ms: u64 }
struct AlignmentCandidate {
    take_idx: usize, start_j: usize, end_j: usize,
    sw_score: i32, coverage: f64, edit_distance: usize,
}
const TB_STOP: u8 = 0;
const TB_DIAG: u8 = 1;
const TB_UP: u8 = 2;
const TB_LEFT: u8 = 3;

fn checked_matrix_dims(m: usize, n: usize) -> Result<(usize, usize), ScriptAlignError> {
    let over = || ScriptAlignError::MatrixLimitExceeded { cells: usize::MAX, limit: MAX_DP_MATRIX_CELLS };
    let rows = m.checked_add(1).ok_or_else(over)?;
    let cols = n.checked_add(1).ok_or_else(over)?;
    let cells = rows.checked_mul(cols).ok_or_else(over)?;
    if cells > MAX_DP_MATRIX_CELLS {
        return Err(ScriptAlignError::MatrixLimitExceeded { cells, limit: MAX_DP_MATRIX_CELLS });
    }
    Ok((cols, cells))
}

fn token_levenshtein(query: &[String], target: &[NormalizedToken]) -> usize {
    let n = target.len();
    let mut prev: Vec<usize> = (0..=n).collect();
    let mut curr = vec![0usize; n + 1];
    for (i, q_tok) in query.iter().enumerate() {
        curr[0] = i + 1;
        for (j, t_tok) in target.iter().enumerate() {
            let cost = usize::from(q_tok != &t_tok.text);
            curr[j + 1] = prev[j]
                .saturating_add(cost)
                .min(prev[j + 1].saturating_add(1))
                .min(curr[j].saturating_add(1));
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[n]
}

fn smith_waterman_align(
    query: &[String],
    target: &[NormalizedToken],
    take_idx: usize,
    config: &ScriptAlignConfig,
) -> Result<Option<AlignmentCandidate>, ScriptAlignError> {
    let (m, n) = (query.len(), target.len());
    if m == 0 || n == 0 {
        return Ok(None);
    }
    let (cols, cells) = checked_matrix_dims(m, n)?;
    let mut scores = vec![0i32; cells];
    let mut trace = vec![TB_STOP; cells];
    let (mut best_score, mut best_i, mut best_j) = (0i32, 0usize, 0usize);

    for i in 1..=m {
        for j in 1..=n {
            let sim = if query[i - 1] == target[j - 1].text {
                config.match_score
            } else {
                config.mismatch_penalty
            };
            let diag = scores[(i - 1) * cols + (j - 1)].saturating_add(sim);
            let up = scores[(i - 1) * cols + j].saturating_add(config.gap_penalty);
            let left = scores[i * cols + (j - 1)].saturating_add(config.gap_penalty);
            let (mut cell, mut dir) = (0i32, TB_STOP);
            if diag > cell {
                (cell, dir) = (diag, TB_DIAG);
            }
            if up > cell {
                (cell, dir) = (up, TB_UP);
            }
            if left > cell {
                (cell, dir) = (left, TB_LEFT);
            }
            let idx = i * cols + j;
            scores[idx] = cell;
            trace[idx] = dir;
            if cell > best_score {
                (best_score, best_i, best_j) = (cell, i, j);
            }
        }
    }
    if best_score <= 0 {
        return Ok(None);
    }

    let (mut i, mut j) = (best_i, best_j);
    let (mut start_j, mut end_j, mut exact_matches) = (None::<usize>, None::<usize>, 0usize);
    while i > 0 && j > 0 && scores[i * cols + j] > 0 {
        match trace[i * cols + j] {
            TB_DIAG => {
                let tj = j - 1;
                start_j = Some(start_j.map_or(tj, |c| c.min(tj)));
                end_j = Some(end_j.map_or(tj, |c| c.max(tj)));
                exact_matches += usize::from(query[i - 1] == target[tj].text);
                i -= 1;
                j -= 1;
            }
            TB_UP => i -= 1,
            TB_LEFT => {
                let tj = j - 1;
                start_j = Some(start_j.map_or(tj, |c| c.min(tj)));
                end_j = Some(end_j.map_or(tj, |c| c.max(tj)));
                j -= 1;
            }
            _ => break,
        }
    }
    let (Some(sj), Some(ej)) = (start_j, end_j) else {
        return Ok(None);
    };
    Ok(Some(AlignmentCandidate {
        take_idx,
        start_j: sj,
        end_j: ej,
        sw_score: best_score,
        coverage: (exact_matches as f64 / m as f64).clamp(0.0, 1.0),
        edit_distance: token_levenshtein(query, &target[sj..=ej]),
    }))
}

/// Aligns every script line to the best-scoring take transcript using Smith–Waterman DP.
///
/// Produces a sequential, non-overlapping [`ScriptAssemblyPlan`] with `pre_roll_ms` and
/// `post_roll_ms` handle padding applied safely via saturating arithmetic.
pub fn align_script_to_timeline(
    script: &[ScriptLine],
    takes: &[TakeTranscript],
    config: &ScriptAlignConfig,
) -> Result<ScriptAssemblyPlan, ScriptAlignError> {
    config.validate()?;
    if script.is_empty() {
        return Err(ScriptAlignError::EmptyScript);
    }
    if takes.is_empty() {
        return Err(ScriptAlignError::EmptyTakes);
    }
    let mut normalized_takes: Vec<Vec<NormalizedToken>> = Vec::with_capacity(takes.len());
    for take in takes {
        if take.take_id.trim().is_empty() {
            return Err(ScriptAlignError::EmptyTakeId);
        }
        let mut norm = Vec::with_capacity(take.tokens.len());
        for tok in &take.tokens {
            if tok.end_ms <= tok.start_ms {
                return Err(ScriptAlignError::InvalidTimestamp {
                    take_id: take.take_id.clone(),
                    start_ms: tok.start_ms,
                    end_ms: tok.end_ms,
                });
            }
            for sub in tokenize_script_text(&tok.text) {
                norm.push(NormalizedToken {
                    text: sub,
                    start_ms: tok.start_ms,
                    end_ms: tok.end_ms,
                });
            }
        }
        normalized_takes.push(norm);
    }

    let (mut segments, mut unmatched_line_ids) = (Vec::new(), Vec::new());
    let (mut cursor_ms, mut cov_sum) = (0u64, 0.0f64);
    for line in script {
        let query = tokenize_script_text(&line.text);
        if query.is_empty() {
            unmatched_line_ids.push(line.line_id.clone());
            continue;
        }
        let mut best: Option<AlignmentCandidate> = None;
        for (take_idx, take_tokens) in normalized_takes.iter().enumerate() {
            if let Some(cand) = smith_waterman_align(&query, take_tokens, take_idx, config)? {
                let better = best.as_ref().is_none_or(|cur| {
                    cand.sw_score > cur.sw_score
                        || (cand.sw_score == cur.sw_score
                            && cand.coverage.total_cmp(&cur.coverage).is_gt())
                });
                if better {
                    best = Some(cand);
                }
            }
        }
        let Some(w) = best else {
            unmatched_line_ids.push(line.line_id.clone());
            continue;
        };
        let span = &normalized_takes[w.take_idx][w.start_j..=w.end_j];
        let raw_in = span.iter().map(|t| t.start_ms).min().unwrap_or(0);
        let raw_out = span.iter().map(|t| t.end_ms).max().unwrap_or(raw_in);
        let source_in_ms = raw_in.saturating_sub(config.pre_roll_ms);
        let source_out_ms = raw_out.saturating_add(config.post_roll_ms);
        let timeline_start_ms = cursor_ms;
        let timeline_end_ms = cursor_ms.saturating_add(source_out_ms.saturating_sub(source_in_ms));
        cursor_ms = timeline_end_ms;
        cov_sum += w.coverage;
        segments.push(AlignedTakeSegment {
            line_id: line.line_id.clone(),
            take_id: takes[w.take_idx].take_id.clone(),
            source_in_ms,
            source_out_ms,
            timeline_start_ms,
            timeline_end_ms,
            sw_score: w.sw_score,
            coverage: w.coverage,
            edit_distance: w.edit_distance,
        });
    }
    let mean_coverage = if segments.is_empty() {
        0.0
    } else {
        cov_sum / segments.len() as f64
    };
    Ok(ScriptAssemblyPlan {
        segments,
        total_duration_ms: cursor_ms,
        mean_coverage,
        unmatched_line_ids,
    })
}
