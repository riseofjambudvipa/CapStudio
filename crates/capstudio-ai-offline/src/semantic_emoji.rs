// SPDX-License-Identifier: Apache-2.0

//! Offline Tier-2 semantic emoji vector matcher (`ADR-005`).

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};

/// Precomputed embedding entry for an emoji inside a CapStudio Ultra-HD Emoji Pack.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmojiEmbeddingEntry {
    /// Canonical emoji shortcode (e.g. `"rocket"`, `"fire"`).
    pub shortcode: String,
    /// Owning emoji pack identifier.
    pub pack_id: String,
    /// Fixed-dimension dense semantic vector from an offline quantized ONNX text encoder.
    pub vector: Vec<f32>,
}

/// Ranked semantic match returned by [`SemanticEmojiMatcher::query`].
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticEmojiMatch {
    /// Matched emoji shortcode.
    pub shortcode: String,
    /// Owning pack identifier.
    pub pack_id: String,
    /// Cosine similarity score in `[-1.0, 1.0]`.
    pub cosine_similarity: f32,
}

/// Fixed-dimension cosine-similarity index for offline multilingual semantic emoji lookup.
#[derive(Debug, Clone)]
pub struct SemanticEmojiMatcher {
    dimension: usize,
    entries: Vec<EmojiEmbeddingEntry>,
}

impl SemanticEmojiMatcher {
    /// Creates a new matcher enforcing embedding vector dimensionality `dimension`.
    pub fn new(dimension: usize) -> OfflineAiResult<Self> {
        if dimension == 0 {
            return Err(OfflineAiError::InvalidArgument(
                "embedding dimension must be greater than zero".to_string(),
            ));
        }
        Ok(Self {
            dimension,
            entries: Vec::new(),
        })
    }

    /// Registers an [`EmojiEmbeddingEntry`] after checking vector dimension and finiteness.
    pub fn register(&mut self, entry: EmojiEmbeddingEntry) -> OfflineAiResult<()> {
        if entry.vector.len() != self.dimension {
            return Err(OfflineAiError::InvalidArgument(format!(
                "expected embedding dimension {}, got {}",
                self.dimension,
                entry.vector.len()
            )));
        }
        if entry.vector.iter().any(|v| !v.is_finite()) {
            return Err(OfflineAiError::InvalidArgument(
                "embedding vector contains non-finite floats".to_string(),
            ));
        }
        self.entries.push(entry);
        Ok(())
    }

    /// Returns up to `limit` semantic matches with `cosine_similarity >= min_score`.
    pub fn query(
        &self,
        query_vector: &[f32],
        min_score: f32,
        limit: usize,
    ) -> OfflineAiResult<Vec<SemanticEmojiMatch>> {
        if query_vector.len() != self.dimension {
            return Err(OfflineAiError::InvalidArgument(format!(
                "query vector dimension {} does not match index dimension {}",
                query_vector.len(),
                self.dimension
            )));
        }
        if limit == 0 {
            return Ok(Vec::new());
        }

        let mut matches: Vec<SemanticEmojiMatch> = self
            .entries
            .iter()
            .filter_map(|entry| {
                let score = cosine_similarity(query_vector, &entry.vector);
                if score >= min_score {
                    Some(SemanticEmojiMatch {
                        shortcode: entry.shortcode.clone(),
                        pack_id: entry.pack_id.clone(),
                        cosine_similarity: score,
                    })
                } else {
                    None
                }
            })
            .collect();

        matches.sort_by(|a, b| {
            b.cosine_similarity
                .total_cmp(&a.cosine_similarity)
                .then_with(|| a.shortcode.cmp(&b.shortcode))
        });
        matches.truncate(limit);
        Ok(matches)
    }
}

fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    let mut dot = 0.0_f64;
    let mut norm_a = 0.0_f64;
    let mut norm_b = 0.0_f64;
    for (&x, &y) in a.iter().zip(b.iter()) {
        let xf = f64::from(x);
        let yf = f64::from(y);
        dot += xf * yf;
        norm_a += xf * xf;
        norm_b += yf * yf;
    }
    let denom = (norm_a * norm_b).sqrt();
    if denom <= 1e-12 {
        0.0
    } else {
        (dot / denom) as f32
    }
}
