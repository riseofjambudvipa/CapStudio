// SPDX-License-Identifier: Apache-2.0

//! Zero-duplicate priority topic queue using canonical URL matching and token Jaccard similarity.

use std::collections::BTreeSet;

use crate::error::{TrendsError, TrendsResult};
use crate::feed_parser::{RawTrendSignal, validate_public_signal_url};
use crate::hook_scorer::{HookScoringConfig, ScoredTopic, classify_angle, score_topic_signal};

/// Outcome of attempting to enqueue a trend signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnqueueOutcome {
    InsertedNew,
    MergedDuplicate,
    SkippedAlreadyPublished,
}

#[derive(Debug, Clone)]
struct QueuedTopicEntry {
    signal: RawTrendSignal,
    canonical_url: String,
    title_tokens: BTreeSet<String>,
    corroboration_count: u32,
    hook_score: f32,
}

/// Priority queue guaranteeing zero duplicate topics across URL variants, paraphrased headlines,
/// and previously published videos.
#[derive(Debug, Clone)]
pub struct ZeroDuplicateTopicQueue {
    config: HookScoringConfig,
    jaccard_dedup_threshold: f32,
    entries: Vec<QueuedTopicEntry>,
    published_urls: BTreeSet<String>,
    published_token_sets: Vec<BTreeSet<String>>,
}

impl ZeroDuplicateTopicQueue {
    /// Creates a new zero-duplicate queue with validated scoring config and Jaccard threshold.
    pub fn new(config: HookScoringConfig, jaccard_dedup_threshold: f32) -> TrendsResult<Self> {
        config.validate()?;
        if !jaccard_dedup_threshold.is_finite()
            || jaccard_dedup_threshold <= 0.0
            || jaccard_dedup_threshold > 1.0
        {
            return Err(TrendsError::InvalidConfig {
                reason: "jaccard_dedup_threshold must be in (0.0, 1.0]",
            });
        }
        Ok(Self {
            config,
            jaccard_dedup_threshold,
            entries: Vec::new(),
            published_urls: BTreeSet::new(),
            published_token_sets: Vec::new(),
        })
    }

    /// Enqueues a trend signal, deduplicating by canonical URL and title Jaccard similarity.
    pub fn enqueue(&mut self, signal: RawTrendSignal) -> TrendsResult<EnqueueOutcome> {
        if signal.title.trim().is_empty() {
            return Err(TrendsError::EmptyTopicTitle);
        }
        validate_public_signal_url(&signal.source_url)?;

        let canonical_url = canonicalize_url(&signal.source_url);
        let title_tokens = tokenize_title(&signal.title);

        if self.published_urls.contains(&canonical_url)
            || self
                .published_token_sets
                .iter()
                .any(|seen| jaccard_similarity(seen, &title_tokens) >= self.jaccard_dedup_threshold)
        {
            return Ok(EnqueueOutcome::SkippedAlreadyPublished);
        }

        if let Some(existing) = self.entries.iter_mut().find(|e| {
            e.canonical_url == canonical_url
                || jaccard_similarity(&e.title_tokens, &title_tokens)
                    >= self.jaccard_dedup_threshold
        }) {
            existing.corroboration_count += 1;
            existing.hook_score =
                score_topic_signal(&existing.signal, existing.corroboration_count, &self.config)?;
            return Ok(EnqueueOutcome::MergedDuplicate);
        }

        let hook_score = score_topic_signal(&signal, 1, &self.config)?;
        self.entries.push(QueuedTopicEntry {
            signal,
            canonical_url,
            title_tokens,
            corroboration_count: 1,
            hook_score,
        });
        Ok(EnqueueOutcome::InsertedNew)
    }

    /// Pops the highest-scoring topic and records it as published so it cannot be re-queued.
    pub fn pop_best_for_production(&mut self) -> Option<ScoredTopic> {
        if self.entries.is_empty() {
            return None;
        }
        let best_idx = self
            .entries
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| {
                a.hook_score
                    .total_cmp(&b.hook_score)
                    .then_with(|| b.canonical_url.cmp(&a.canonical_url))
            })
            .map(|(i, _)| i)?;

        let entry = self.entries.swap_remove(best_idx);
        self.published_urls.insert(entry.canonical_url.clone());
        self.published_token_sets.push(entry.title_tokens);

        Some(ScoredTopic {
            canonical_url: entry.canonical_url,
            angle: classify_angle(&entry.signal.title, &entry.signal.summary),
            title: entry.signal.title,
            summary: entry.signal.summary,
            corroboration_count: entry.corroboration_count,
            hook_score: entry.hook_score,
        })
    }

    /// Returns the number of distinct pending topics in the queue.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` if no pending topics remain.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Strips query tracking parameters (`utm_*`, `ref`, fragments) and trailing slashes.
#[must_use]
pub fn canonicalize_url(url: &str) -> String {
    let trimmed = url.trim();
    let without_fragment = trimmed.split('#').next().unwrap_or(trimmed);
    let (base, query_opt) = match without_fragment.split_once('?') {
        Some((b, q)) => (b, Some(q)),
        None => (without_fragment, None),
    };
    let clean_base = base.trim_end_matches('/').to_ascii_lowercase();
    let Some(query) = query_opt else {
        return clean_base;
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|pair| {
            let key = pair.split('=').next().unwrap_or_default().to_ascii_lowercase();
            !key.is_empty() && !key.starts_with("utm_") && key != "ref" && key != "fbclid"
        })
        .collect();
    if kept.is_empty() {
        clean_base
    } else {
        format!("{clean_base}?{}", kept.join("&"))
    }
}

fn tokenize_title(title: &str) -> BTreeSet<String> {
    const STOPWORDS: &[&str] = &["the", "a", "an", "to", "in", "of", "for", "on", "with", "and"];
    title
        .to_ascii_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() >= 2 && !STOPWORDS.contains(w))
        .map(str::to_owned)
        .collect()
}

fn jaccard_similarity(a: &BTreeSet<String>, b: &BTreeSet<String>) -> f32 {
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    let intersection = a.intersection(b).count();
    let union = a.union(b).count();
    if union == 0 {
        0.0
    } else {
        intersection as f32 / union as f32
    }
}
