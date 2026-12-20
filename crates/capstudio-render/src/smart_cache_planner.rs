// SPDX-License-Identifier: Apache-2.0

//! Deterministic smart render-cache invalidation and budget eviction planner.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::error::{RenderError, RenderResult};

/// Describes a render-cacheable timeline segment and its content fingerprint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheSegmentSpec {
    /// Unique identifier for the segment within a cache snapshot.
    pub segment_id: String,
    /// Inclusive starting frame index.
    pub start_frame: u64,
    /// Exclusive ending frame index (must be strictly greater than `start_frame`).
    pub end_frame: u64,
    /// Non-empty content hash or fingerprint representing inputs, effects, and settings.
    pub content_fingerprint: String,
    /// Estimated cached storage footprint in bytes.
    pub estimated_bytes: u64,
    /// Retention priority (higher values are preserved longer under budget pressure).
    pub priority: u32,
}

/// Output plan specifying cache hits, segments requiring re-render, and evictions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SmartCachePlan {
    /// Segment IDs that matched an existing cached fingerprint and remain retained.
    pub cache_hits: Vec<String>,
    /// Segment IDs that are missing or whose content fingerprint changed.
    pub dirty_segments: Vec<String>,
    /// Segment IDs removed from cache due to staleness or budget eviction.
    pub evicted_segments: Vec<String>,
    /// Projected total bytes retained in cache after evictions.
    pub projected_bytes: u64,
    /// Fraction of `desired` segments served directly from cache (`0.0..=1.0`).
    pub hit_ratio: f32,
}

fn validate_segments<'a>(
    segments: &'a [CacheSegmentSpec],
    label: &str,
) -> RenderResult<HashMap<&'a str, &'a CacheSegmentSpec>> {
    let mut index = HashMap::with_capacity(segments.len());
    for seg in segments {
        if seg.segment_id.trim().is_empty() {
            return Err(RenderError::InvalidArgument(format!(
                "{label} segment_id must not be empty"
            )));
        }
        if seg.end_frame <= seg.start_frame {
            return Err(RenderError::InvalidArgument(format!(
                "{label} segment `{}` must satisfy end_frame > start_frame (got {}..={})",
                seg.segment_id, seg.start_frame, seg.end_frame
            )));
        }
        if seg.content_fingerprint.trim().is_empty() {
            return Err(RenderError::InvalidArgument(format!(
                "{label} segment `{}` content_fingerprint must not be empty",
                seg.segment_id
            )));
        }
        if index.insert(seg.segment_id.as_str(), seg).is_some() {
            return Err(RenderError::InvalidArgument(format!(
                "duplicate segment_id `{}` in {label}",
                seg.segment_id
            )));
        }
    }
    Ok(index)
}

/// Plans render-cache reuse, dirty invalidation, and deterministic budget eviction.
///
/// Existing segments absent from `desired` are evicted first. If the projected footprint of
/// `desired` segments still exceeds `max_budget_bytes`, segments are evicted in ascending order
/// of `(priority, original_desired_index, segment_id)` until the budget is satisfied.
pub fn plan_smart_render_cache(
    existing: &[CacheSegmentSpec],
    desired: &[CacheSegmentSpec],
    max_budget_bytes: u64,
) -> RenderResult<SmartCachePlan> {
    let existing_map = validate_segments(existing, "existing")?;
    let desired_map = validate_segments(desired, "desired")?;

    let mut cache_hits = Vec::new();
    let mut dirty_segments = Vec::new();
    let mut evicted_segments = Vec::new();

    for seg in existing {
        if !desired_map.contains_key(seg.segment_id.as_str()) {
            evicted_segments.push(seg.segment_id.clone());
        }
    }

    let mut projected_bytes = 0_u64;
    for seg in desired {
        projected_bytes = projected_bytes.saturating_add(seg.estimated_bytes);
        match existing_map.get(seg.segment_id.as_str()) {
            Some(prev) if prev.content_fingerprint == seg.content_fingerprint => {
                cache_hits.push(seg.segment_id.clone());
            }
            _ => {
                dirty_segments.push(seg.segment_id.clone());
            }
        }
    }

    if projected_bytes > max_budget_bytes {
        let mut order: Vec<(usize, &CacheSegmentSpec)> = desired.iter().enumerate().collect();
        order.sort_by(|(idx_a, a), (idx_b, b)| {
            a.priority
                .cmp(&b.priority)
                .then_with(|| idx_a.cmp(idx_b))
                .then_with(|| a.segment_id.cmp(&b.segment_id))
        });

        let mut evicted_set = HashSet::new();
        for (_, seg) in order {
            if projected_bytes <= max_budget_bytes {
                break;
            }
            projected_bytes = projected_bytes.saturating_sub(seg.estimated_bytes);
            evicted_segments.push(seg.segment_id.clone());
            evicted_set.insert(seg.segment_id.as_str());
        }

        if !evicted_set.is_empty() {
            cache_hits.retain(|id| !evicted_set.contains(id.as_str()));
        }
    }

    let hit_ratio = if desired.is_empty() {
        1.0
    } else {
        cache_hits.len() as f32 / desired.len() as f32
    };

    Ok(SmartCachePlan {
        cache_hits,
        dirty_segments,
        evicted_segments,
        projected_bytes,
        hit_ratio,
    })
}
