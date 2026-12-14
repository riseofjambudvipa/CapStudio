// SPDX-License-Identifier: Apache-2.0

//! `strsim` sliding-window voice-synced teleprompter tracker.

use serde::{Deserialize, Serialize};
use strsim::jaro_winkler;

use crate::error::{OfflineAiError, OfflineAiResult};

/// Tuning parameters for the sliding-window voice-synced teleprompter.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TeleprompterConfig {
    /// Maximum words ahead of the current cursor to search for the speaker's phrase.
    pub lookahead_words: usize,
    /// Maximum words behind the current cursor to allow minor re-reads/stutters.
    pub lookbehind_words: usize,
    /// Minimum Jaro-Winkler similarity (`0.0..=1.0`) required to move the cursor.
    pub min_similarity: f64,
}

impl Default for TeleprompterConfig {
    fn default() -> Self {
        Self {
            lookahead_words: 12,
            lookbehind_words: 2,
            min_similarity: 0.78,
        }
    }
}

/// Tracking result emitted after evaluating a live ASR transcript snippet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeleprompterUpdate {
    /// Current zero-based word index in the script.
    pub cursor_word_index: usize,
    /// Whether the cursor moved or matched cleanly on this ASR update.
    pub matched: bool,
    /// Best similarity score (`0.0..=1.0`) observed inside the sliding window.
    pub similarity_score: f64,
    /// Normalized script completion progress in `[0.0, 1.0]`.
    pub progress_ratio: f64,
}

/// Stateful sliding-window tracker that follows live speech along a creator's script.
#[derive(Debug, Clone)]
pub struct VoiceTeleprompterTracker {
    words: Vec<String>,
    cursor: usize,
    config: TeleprompterConfig,
}

impl VoiceTeleprompterTracker {
    /// Initializes a tracker from raw `script_text` (Unicode/Devanagari/Latin friendly).
    pub fn new(script_text: &str, config: TeleprompterConfig) -> OfflineAiResult<Self> {
        if config.lookahead_words == 0 {
            return Err(OfflineAiError::InvalidArgument(
                "lookahead_words must be greater than zero".to_string(),
            ));
        }
        if !config.min_similarity.is_finite() || !(0.0..=1.0).contains(&config.min_similarity) {
            return Err(OfflineAiError::InvalidArgument(
                "min_similarity must be finite and within [0.0, 1.0]".to_string(),
            ));
        }

        let words = tokenize_words(script_text);
        if words.is_empty() {
            return Err(OfflineAiError::InvalidArgument(
                "teleprompter script must contain at least one word".to_string(),
            ));
        }

        Ok(Self {
            words,
            cursor: 0,
            config,
        })
    }

    /// Returns total tokenized word count in the script.
    #[must_use]
    pub fn word_count(&self) -> usize {
        self.words.len()
    }

    /// Returns the current zero-based word cursor.
    #[must_use]
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Advances the teleprompter cursor using the latest partial or final ASR transcript chunk.
    pub fn advance_with_asr(&mut self, spoken_transcript: &str) -> TeleprompterUpdate {
        let spoken_tokens = tokenize_words(spoken_transcript);
        if spoken_tokens.is_empty() {
            return self.build_update(false, 0.0);
        }

        // Anchor on the trailing 1-3 words spoken most recently.
        let tail_len = spoken_tokens.len().min(3);
        let tail_phrase = spoken_tokens[spoken_tokens.len() - tail_len..].join(" ");

        let win_start = self.cursor.saturating_sub(self.config.lookbehind_words);
        let win_end = (self.cursor + self.config.lookahead_words).min(self.words.len() - 1);

        let mut best_end_idx = self.cursor;
        let mut best_score = 0.0_f64;

        for start_idx in win_start..=win_end {
            let max_span = tail_len.min(self.words.len() - start_idx);
            let candidate_phrase = self.words[start_idx..start_idx + max_span].join(" ");
            let score = jaro_winkler(&tail_phrase, &candidate_phrase);
            if score > best_score {
                best_score = score;
                best_end_idx = (start_idx + max_span - 1).min(self.words.len() - 1);
            }
        }

        if best_score >= self.config.min_similarity {
            self.cursor = best_end_idx;
            self.build_update(true, best_score)
        } else {
            self.build_update(false, best_score)
        }
    }

    fn build_update(&self, matched: bool, similarity_score: f64) -> TeleprompterUpdate {
        let denom = self.words.len().saturating_sub(1).max(1) as f64;
        TeleprompterUpdate {
            cursor_word_index: self.cursor,
            matched,
            similarity_score,
            progress_ratio: (self.cursor as f64 / denom).clamp(0.0, 1.0),
        }
    }
}

fn tokenize_words(input: &str) -> Vec<String> {
    input
        .split_whitespace()
        .map(|raw| {
            raw.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect()
}
