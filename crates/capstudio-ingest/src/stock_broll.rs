// SPDX-License-Identifier: Apache-2.0

//! Stock B-Roll provider query sanitization, Zero-GPL license verification,
//! and 1-tap magnetic timeline placement with word/beat boundary snapping.

use serde::{Deserialize, Serialize};

use crate::error::{IngestError, IngestResult};
use crate::link_metadata::validate_public_http_url;

const MAX_QUERY_LEN: usize = 128;
const MAX_RESULTS_LIMIT: u8 = 50;

/// Supported stock B-Roll providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StockProvider {
    /// Pexels stock video API (`api.pexels.com`).
    Pexels,
    /// Pixabay stock video API (`pixabay.com`).
    Pixabay,
    /// Local offline CC0 B-Roll bundle (no network requests).
    OfflineCc0,
}

impl StockProvider {
    /// Human-readable provider display name.
    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Pexels => "Pexels",
            Self::Pixabay => "Pixabay",
            Self::OfflineCc0 => "Offline CC0",
        }
    }

    /// Canonical HTTPS API host for network providers, or `None` for offline bundles.
    #[must_use]
    pub const fn canonical_host(self) -> Option<&'static str> {
        match self {
            Self::Pexels => Some("api.pexels.com"),
            Self::Pixabay => Some("pixabay.com"),
            Self::OfflineCc0 => None,
        }
    }

    fn is_allowed_host(self, host: &str) -> bool {
        match self {
            Self::Pexels => matches!(host, "api.pexels.com" | "images.pexels.com" | "videos.pexels.com"),
            Self::Pixabay => matches!(host, "pixabay.com" | "cdn.pixabay.com"),
            Self::OfflineCc0 => false,
        }
    }
}

/// Caller request for querying a stock B-Roll provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockQueryRequest {
    /// Target stock provider.
    pub provider: StockProvider,
    /// Raw search query entered by the creator.
    pub query: String,
    /// Optional custom HTTPS endpoint override (validated against SSRF & provider allowlist).
    pub endpoint_url: Option<String>,
    /// Maximum number of clips requested (`1..=50`).
    pub max_results: u8,
    /// Minimum clip duration filter in milliseconds.
    pub min_duration_ms: u64,
    /// Maximum clip duration filter in milliseconds.
    pub max_duration_ms: u64,
}

/// Validated and sanitized stock B-Roll query ready for execution or offline lookup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SanitizedStockQuery {
    /// Target stock provider.
    pub provider: StockProvider,
    /// Whitespace-normalized, injection-free query string.
    pub sanitized_query: String,
    /// Validated HTTPS endpoint URL (`None` for [`StockProvider::OfflineCc0`]).
    pub resolved_https_url: Option<String>,
    /// Bounded result count.
    pub max_results: u8,
    /// Minimum clip duration filter in milliseconds.
    pub min_duration_ms: u64,
    /// Maximum clip duration filter in milliseconds.
    pub max_duration_ms: u64,
}

impl StockQueryRequest {
    /// Constructs a new [`StockQueryRequest`].
    #[must_use]
    pub fn new(provider: StockProvider, query: impl Into<String>, max_results: u8, min_duration_ms: u64, max_duration_ms: u64) -> Self {
        Self { provider, query: query.into(), endpoint_url: None, max_results, min_duration_ms, max_duration_ms }
    }

    /// Attaches an explicit endpoint URL override for validation.
    #[must_use]
    pub fn with_endpoint_url(mut self, url: impl Into<String>) -> Self {
        self.endpoint_url = Some(url.into());
        self
    }

    /// Validates SSRF/HTTPS rules, duration bounds, and sanitizes the search query.
    pub fn validate_and_sanitize(&self) -> IngestResult<SanitizedStockQuery> {
        if self.max_results == 0 || self.max_results > MAX_RESULTS_LIMIT {
            return Err(IngestError::InvalidArgument(format!("max_results must be in 1..={MAX_RESULTS_LIMIT}")));
        }
        if self.max_duration_ms == 0 || self.min_duration_ms > self.max_duration_ms {
            return Err(IngestError::InvalidArgument(format!("invalid duration range {}..={} ms", self.min_duration_ms, self.max_duration_ms)));
        }
        let sanitized_query = sanitize_search_query(&self.query)?;
        let resolved_https_url = match self.provider {
            StockProvider::OfflineCc0 => {
                if let Some(url) = &self.endpoint_url {
                    return Err(IngestError::UnsafeUrl { url: url.clone(), reason: "OfflineCc0 does not permit network URLs".into() });
                }
                None
            }
            StockProvider::Pexels | StockProvider::Pixabay => Some(match &self.endpoint_url {
                Some(custom) => validate_provider_https_url(self.provider, custom)?,
                None => build_default_https_url(self.provider, &sanitized_query, self.max_results),
            }),
        };
        Ok(SanitizedStockQuery {
            provider: self.provider,
            sanitized_query,
            resolved_https_url,
            max_results: self.max_results,
            min_duration_ms: self.min_duration_ms,
            max_duration_ms: self.max_duration_ms,
        })
    }
}

/// Metadata for a stock B-Roll clip subject to Zero-GPL license verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockClipMetadata {
    /// Stable clip identifier.
    pub clip_id: String,
    /// Originating stock provider.
    pub provider: StockProvider,
    /// Human-readable clip title.
    pub title: String,
    /// SPDX or provider license identifier (must pass Zero-GPL policy).
    pub license: String,
    /// Native clip duration in milliseconds.
    pub duration_ms: u64,
    /// Video frame width in pixels.
    pub width: u32,
    /// Video frame height in pixels.
    pub height: u32,
    /// Optional remote HTTPS source URL (`None` for offline CC0 assets).
    pub source_url: Option<String>,
    /// Searchable keyword tags.
    pub tags: Vec<String>,
}

impl StockClipMetadata {
    /// Validates clip metadata, Zero-GPL license compliance, and optional HTTPS source URL.
    pub fn validate(&self) -> IngestResult<()> {
        if self.clip_id.trim().is_empty() || self.title.trim().is_empty() {
            return Err(IngestError::InvalidArgument("clip_id and title must not be empty".into()));
        }
        if self.duration_ms == 0 || self.width == 0 || self.height == 0 {
            return Err(IngestError::InvalidArgument("duration_ms, width, height must be positive".into()));
        }
        if !is_zero_gpl_license(&self.license) {
            return Err(IngestError::InvalidArgument(format!("license `{}` violates Zero-GPL policy", self.license)));
        }
        if let Some(url) = &self.source_url {
            if self.provider == StockProvider::OfflineCc0 {
                return Err(IngestError::UnsafeUrl { url: url.clone(), reason: "OfflineCc0 clip cannot have remote source_url".into() });
            }
            validate_provider_https_url(self.provider, url)?;
        }
        Ok(())
    }
}

/// Returns `true` if `license` is an approved Zero-GPL permissive/CC0/stock license.
#[must_use]
pub fn is_zero_gpl_license(license: &str) -> bool {
    let norm = license.trim().to_ascii_lowercase();
    if norm.is_empty() || ["gpl", "agpl", "lgpl", "sspl", "sharealike", "-sa"].iter().any(|b| norm.contains(b)) {
        return false;
    }
    matches!(norm.as_str(), "cc0" | "cc0-1.0" | "public-domain" | "pexels-license" | "pixabay-content-license" | "apache-2.0" | "mit")
}

/// Half-open timeline interval `[start_ms, end_ms)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineInterval {
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds.
    pub end_ms: u64,
}

impl TimelineInterval {
    /// Creates a validated interval where `start_ms < end_ms`.
    pub fn new(start_ms: u64, end_ms: u64) -> IngestResult<Self> {
        if start_ms >= end_ms {
            return Err(IngestError::InvalidArgument(format!("interval must satisfy start_ms < end_ms ({start_ms}..{end_ms})")));
        }
        Ok(Self { start_ms, end_ms })
    }

    /// Returns `true` if `self` overlaps `other` (including `min_gap_ms` padding).
    #[must_use]
    pub const fn overlaps_with_gap(self, other: Self, min_gap_ms: u64) -> bool {
        self.start_ms < other.end_ms.saturating_add(min_gap_ms) && other.start_ms < self.end_ms.saturating_add(min_gap_ms)
    }
}

/// Type of magnetic timeline snap boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SnapBoundaryKind {
    /// Caption word boundary timestamp.
    Word,
    /// Audio/BGM beat grid timestamp.
    Beat,
}

/// A magnetic snap point on the timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapBoundary {
    /// Boundary timestamp in milliseconds.
    pub timestamp_ms: u64,
    /// Whether this boundary comes from a word or a musical beat.
    pub kind: SnapBoundaryKind,
}

/// Result of a 1-tap magnetic B-Roll placement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MagneticPlacement {
    /// Placed clip identifier.
    pub clip_id: String,
    /// Target B-Roll overlay track index.
    pub track_index: u8,
    /// Final overlap-free start timestamp in milliseconds.
    pub start_ms: u64,
    /// Final overlap-free end timestamp in milliseconds.
    pub end_ms: u64,
    /// Boundary kind snapped to, if any.
    pub snapped_to: Option<SnapBoundaryKind>,
    /// Original requested playhead timestamp prior to snapping/conflict resolution.
    pub requested_playhead_ms: u64,
}

/// Deterministic 1-tap magnetic B-Roll planner that avoids overlaps and snaps to word/beat edges.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MagneticBrollPlanner {
    timeline_duration_ms: u64,
    snap_tolerance_ms: u64,
    min_gap_ms: u64,
    boundaries: Vec<SnapBoundary>,
    occupied: Vec<TimelineInterval>,
}

impl MagneticBrollPlanner {
    /// Creates a planner for a timeline of `timeline_duration_ms`.
    pub fn new(timeline_duration_ms: u64, snap_tolerance_ms: u64, min_gap_ms: u64) -> IngestResult<Self> {
        if timeline_duration_ms == 0 {
            return Err(IngestError::InvalidArgument("timeline_duration_ms must be positive".into()));
        }
        Ok(Self { timeline_duration_ms, snap_tolerance_ms, min_gap_ms, boundaries: Vec::new(), occupied: Vec::new() })
    }

    /// Registers word and beat snap boundaries.
    #[must_use]
    pub fn with_boundaries(mut self, mut boundaries: Vec<SnapBoundary>) -> Self {
        boundaries.sort_by_key(|b| b.timestamp_ms);
        self.boundaries = boundaries;
        self
    }

    /// Registers pre-existing occupied B-Roll intervals on the target track.
    #[must_use]
    pub fn with_occupied(mut self, mut occupied: Vec<TimelineInterval>) -> Self {
        occupied.sort_by_key(|i| i.start_ms);
        self.occupied = occupied;
        self
    }

    /// Returns all currently occupied intervals in chronological order.
    #[must_use]
    pub fn occupied(&self) -> &[TimelineInterval] {
        &self.occupied
    }

    /// Plans and commits a 1-tap overlap-free magnetic placement for `clip`.
    pub fn plan_one_tap(&mut self, clip: &StockClipMetadata, playhead_ms: u64, desired_duration_ms: Option<u64>, track_index: u8) -> IngestResult<MagneticPlacement> {
        clip.validate()?;
        let duration_ms = desired_duration_ms.unwrap_or(clip.duration_ms).min(clip.duration_ms);
        if duration_ms == 0 || duration_ms > self.timeline_duration_ms {
            return Err(IngestError::InvalidArgument(format!("duration {duration_ms} ms does not fit timeline")));
        }
        let max_start = self.timeline_duration_ms - duration_ms;
        let (snapped_anchor, initial_kind) = self.snap_timestamp(playhead_ms.min(max_start), max_start);
        let chosen = self.find_free_slot_from(snapped_anchor, duration_ms, initial_kind)
            .or_else(|| self.find_free_slot_before(snapped_anchor, duration_ms))
            .ok_or_else(|| IngestError::InvalidArgument("no overlap-free slot available on timeline".into()))?;
        let placed = TimelineInterval::new(chosen.0, chosen.0 + duration_ms)?;
        self.occupied.push(placed);
        self.occupied.sort_by_key(|i| i.start_ms);
        Ok(MagneticPlacement {
            clip_id: clip.clip_id.clone(),
            track_index,
            start_ms: placed.start_ms,
            end_ms: placed.end_ms,
            snapped_to: chosen.1,
            requested_playhead_ms: playhead_ms,
        })
    }

    fn snap_timestamp(&self, target_ms: u64, max_start: u64) -> (u64, Option<SnapBoundaryKind>) {
        let mut best: Option<(u64, u64, SnapBoundaryKind)> = None;
        for b in &self.boundaries {
            if b.timestamp_ms > max_start { continue; }
            let dist = b.timestamp_ms.abs_diff(target_ms);
            if dist <= self.snap_tolerance_ms && best.is_none_or(|(bd, _, bk)| dist < bd || (dist == bd && b.kind == SnapBoundaryKind::Beat && bk == SnapBoundaryKind::Word)) {
                best = Some((dist, b.timestamp_ms, b.kind));
            }
        }
        best.map_or((target_ms, None), |(_, ts, kind)| (ts, Some(kind)))
    }

    fn fits(&self, start_ms: u64, duration_ms: u64) -> bool {
        start_ms.checked_add(duration_ms).is_some_and(|end_ms| {
            end_ms <= self.timeline_duration_ms && !self.occupied.iter().any(|occ| occ.overlaps_with_gap(TimelineInterval { start_ms, end_ms }, self.min_gap_ms))
        })
    }

    fn find_free_slot_from(&self, start_ms: u64, duration_ms: u64, initial_kind: Option<SnapBoundaryKind>) -> Option<(u64, Option<SnapBoundaryKind>)> {
        let max_start = self.timeline_duration_ms.checked_sub(duration_ms)?;
        if self.fits(start_ms, duration_ms) { return Some((start_ms, initial_kind)); }
        let mut cursor = start_ms;
        for occ in &self.occupied {
            if occ.end_ms.saturating_add(self.min_gap_ms) <= cursor { continue; }
            if occ.overlaps_with_gap(TimelineInterval { start_ms: cursor, end_ms: cursor.saturating_add(duration_ms) }, self.min_gap_ms) {
                cursor = occ.end_ms.saturating_add(self.min_gap_ms);
                if cursor > max_start { return None; }
                let (snapped, kind) = self.snap_timestamp(cursor, max_start);
                if snapped >= cursor && self.fits(snapped, duration_ms) { return Some((snapped, kind)); }
            }
        }
        if cursor <= max_start && self.fits(cursor, duration_ms) {
            let (snapped, kind) = self.snap_timestamp(cursor, max_start);
            return Some(if snapped >= cursor && self.fits(snapped, duration_ms) { (snapped, kind) } else { (cursor, None) });
        }
        None
    }

    fn find_free_slot_before(&self, before_ms: u64, duration_ms: u64) -> Option<(u64, Option<SnapBoundaryKind>)> {
        let max_start = self.timeline_duration_ms.checked_sub(duration_ms)?;
        let mut cursor = 0_u64;
        for occ in &self.occupied {
            if cursor >= before_ms { break; }
            if cursor.saturating_add(duration_ms).saturating_add(self.min_gap_ms) <= occ.start_ms {
                let (snapped, kind) = self.snap_timestamp(cursor, max_start);
                if self.fits(snapped, duration_ms) { return Some((snapped, kind)); }
                if self.fits(cursor, duration_ms) { return Some((cursor, None)); }
            }
            cursor = cursor.max(occ.end_ms.saturating_add(self.min_gap_ms));
        }
        (cursor < before_ms && self.fits(cursor, duration_ms)).then_some((cursor, None))
    }
}

fn sanitize_search_query(raw: &str) -> IngestResult<String> {
    if raw.chars().any(char::is_control) {
        return Err(IngestError::InvalidArgument("search query must not contain control characters".into()));
    }
    let normalized = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.is_empty() || normalized.chars().count() > MAX_QUERY_LEN {
        return Err(IngestError::InvalidArgument(format!("search query length must be 1..={MAX_QUERY_LEN}")));
    }
    let lower = normalized.to_ascii_lowercase();
    for forbidden in ["../", "..\\", "://", "<script", "javascript:"] {
        if lower.contains(forbidden) {
            return Err(IngestError::InvalidArgument(format!("query contains forbidden sequence `{forbidden}`")));
        }
    }
    Ok(normalized)
}

fn validate_provider_https_url(provider: StockProvider, url: &str) -> IngestResult<String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") {
        return Err(IngestError::UnsafeUrl { url: trimmed.into(), reason: "stock provider URLs must use https://".into() });
    }
    let validated = validate_public_http_url(trimmed)?;
    let authority = validated.strip_prefix("https://").unwrap_or_default().split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority.split(':').next().unwrap_or_default().to_ascii_lowercase();
    if !provider.is_allowed_host(&host) {
        return Err(IngestError::UnsafeUrl { url: validated, reason: format!("host `{host}` is not allowlisted for {}", provider.display_name()) });
    }
    Ok(validated)
}

fn build_default_https_url(provider: StockProvider, query: &str, max_results: u8) -> String {
    let encoded: String = query.bytes().map(|b| match b {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
        b' ' => "%20".into(),
        _ => format!("%{b:02X}"),
    }).collect();
    match provider {
        StockProvider::Pexels => format!("https://api.pexels.com/videos/search?query={encoded}&per_page={max_results}"),
        StockProvider::Pixabay => format!("https://pixabay.com/api/videos/?q={encoded}&per_page={max_results}"),
        StockProvider::OfflineCc0 => String::new(),
    }
}
