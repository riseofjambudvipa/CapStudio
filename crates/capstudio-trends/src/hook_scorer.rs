// SPDX-License-Identifier: Apache-2.0

//! Deterministic hook & creator-angle scorer for autonomous topic selection.

use serde::{Deserialize, Serialize};

use crate::error::{TrendsError, TrendsResult};
use crate::feed_parser::RawTrendSignal;

/// Recommended editorial video angle inferred from a topic headline and summary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SuggestedAngle {
    BreakingNews,
    Tutorial,
    Comparison,
    Explainer,
}

/// Creator niche profile used to score candidate topics deterministically.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HookScoringConfig {
    pub niche_keywords: Vec<String>,
    /// Maximum age in hours before freshness bonus reaches zero.
    pub freshness_horizon_hours: u32,
}

impl Default for HookScoringConfig {
    fn default() -> Self {
        Self {
            niche_keywords: vec![
                "rust".to_owned(),
                "ai".to_owned(),
                "video".to_owned(),
                "gpu".to_owned(),
                "creator".to_owned(),
            ],
            freshness_horizon_hours: 72,
        }
    }
}

impl HookScoringConfig {
    /// Validates scoring configuration parameters.
    pub fn validate(&self) -> TrendsResult<()> {
        if self.freshness_horizon_hours == 0 {
            return Err(TrendsError::InvalidConfig {
                reason: "freshness_horizon_hours must be > 0",
            });
        }
        Ok(())
    }
}

/// Scored and angle-classified topic ready for the autonomous creator pipeline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoredTopic {
    pub canonical_url: String,
    pub title: String,
    pub summary: String,
    pub angle: SuggestedAngle,
    pub corroboration_count: u32,
    /// Composite score in `[0.0, 100.0]`.
    pub hook_score: f32,
}

/// Infers the most engaging editorial angle from a topic headline and summary.
#[must_use]
pub fn classify_angle(title: &str, summary: &str) -> SuggestedAngle {
    let lower = format!("{title} {summary}").to_ascii_lowercase();
    if lower.contains(" vs ") || lower.contains("versus") || lower.contains("benchmark") {
        SuggestedAngle::Comparison
    } else if lower.contains("how to") || lower.contains("guide") || lower.contains("step-by-step")
    {
        SuggestedAngle::Tutorial
    } else if lower.contains("release")
        || lower.contains("launches")
        || lower.contains("announced")
        || lower.contains("breaking")
    {
        SuggestedAngle::BreakingNews
    } else {
        SuggestedAngle::Explainer
    }
}

/// Computes a deterministic `[0.0, 100.0]` hook score for a candidate topic signal.
pub fn score_topic_signal(
    signal: &RawTrendSignal,
    corroboration_count: u32,
    config: &HookScoringConfig,
) -> TrendsResult<f32> {
    config.validate()?;
    let lower = format!("{} {}", signal.title, signal.summary).to_ascii_lowercase();

    // 1. Niche keyword relevance (up to 40 pts).
    let keyword_hits = config
        .niche_keywords
        .iter()
        .filter(|kw| !kw.trim().is_empty() && lower.contains(&kw.to_ascii_lowercase()))
        .count();
    let relevance_pts = (keyword_hits as f32 * 14.0).min(40.0);

    // 2. Freshness decay (up to 25 pts).
    let freshness_ratio = 1.0
        - (signal.age_hours.min(config.freshness_horizon_hours) as f32
            / config.freshness_horizon_hours as f32);
    let freshness_pts = freshness_ratio * 25.0;

    // 3. Hook punchiness: concise title length + numeric specificity + curiosity framing (up to 20 pts).
    let word_count = signal.title.split_whitespace().count();
    let length_pts = if (4..=14).contains(&word_count) {
        10.0
    } else {
        4.0
    };
    let digit_pts = if signal.title.chars().any(|c| c.is_ascii_digit()) {
        5.0
    } else {
        0.0
    };
    let framing_pts = if lower.contains("why ")
        || lower.contains("how ")
        || lower.contains("secret")
        || lower.contains("faster")
        || lower.contains("free")
    {
        5.0
    } else {
        0.0
    };

    // 4. Cross-source corroboration bonus (up to 15 pts).
    let corroboration_pts = (corroboration_count.saturating_sub(1) as f32 * 7.5).min(15.0);

    Ok((relevance_pts + freshness_pts + length_pts + digit_pts + framing_pts + corroboration_pts)
        .clamp(0.0, 100.0))
}
