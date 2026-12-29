// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Milestone 21.5: Smart Proxy Transcode Planner & Deterministic Relink Scorer.
//!
//! Enforces portrait-aware short-edge scaling (default `540p`), even `YUV420p`
//! dimensions (`((x + 1) / 2) * 2`), mobile RAM budget gating (`< 128 MiB` default),
//! strict path-traversal rejection, and deterministic SHA-256 / metadata relink scoring.

use serde::{Deserialize, Serialize};

use crate::error::{ContainerError, ContainerResult};

/// Default mobile RAM budget cap in MiB for smart proxy transcoding.
pub const DEFAULT_MOBILE_RAM_BUDGET_MIB: u64 = 128;

/// Default duration matching tolerance in milliseconds for metadata relinking.
pub const DEFAULT_DURATION_TOLERANCE_MS: u64 = 500;

/// Confidence score for an exact SHA-256 content match.
pub const RELINK_SCORE_EXACT_SHA256: f64 = 1.0;

/// Base confidence score for a normalized filename + duration tolerance match.
pub const RELINK_SCORE_FILENAME_DURATION_BASE: f64 = 0.85;

/// Confidence score for a normalized filename-only match.
pub const RELINK_SCORE_FILENAME_ONLY: f64 = 0.50;

const BYTES_PER_MIB: f64 = 1024.0 * 1024.0;
const YUV420P_BYTES_PER_PIXEL: f64 = 1.5;
const SOURCE_RING_FRAMES: f64 = 4.0;
const PROXY_RING_FRAMES: f64 = 4.0;
const CODEC_OVERHEAD_BYTES: f64 = 8.0 * BYTES_PER_MIB;

const fn default_mobile_ram_budget_mib() -> u64 {
    DEFAULT_MOBILE_RAM_BUDGET_MIB
}

const fn default_duration_tolerance_ms() -> u64 {
    DEFAULT_DURATION_TOLERANCE_MS
}

/// Target short-edge resolution tier for smart proxy transcoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProxyTier {
    /// 540p short-edge proxy tier (default mobile-friendly tier).
    Proxy540p,
    /// 720p short-edge proxy tier.
    Proxy720p,
    /// 1080p short-edge proxy tier.
    Proxy1080p,
}

impl ProxyTier {
    /// Returns the target short-edge dimension in pixels for this tier.
    #[must_use]
    pub const fn short_edge_px(self) -> u32 {
        match self {
            Self::Proxy540p => 540,
            Self::Proxy720p => 720,
            Self::Proxy1080p => 1080,
        }
    }
}

/// Input parameters for [`plan_smart_proxy`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProxyPlanRequest {
    /// Source frame width in pixels (must be `> 0`).
    pub source_width: u32,
    /// Source frame height in pixels (must be `> 0`).
    pub source_height: u32,
    /// Source frame rate in frames per second (must be finite and `> 0.0`).
    pub fps: f64,
    /// Target short-edge proxy tier.
    pub target_tier: ProxyTier,
    /// Maximum allowed RAM working set in MiB (defaults to `128`).
    #[serde(default = "default_mobile_ram_budget_mib")]
    pub mobile_ram_budget_mib: u64,
    /// Codec label for the planned proxy (e.g., `"av1"`, `"h264"`, `"hevc"`).
    pub codec_label: String,
}

/// Computed smart proxy transcode plan and mobile RAM compliance report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProxyPlanReport {
    /// Even-aligned output proxy width in pixels (`YUV420p`-safe).
    pub proxy_width: u32,
    /// Even-aligned output proxy height in pixels (`YUV420p`-safe).
    pub proxy_height: u32,
    /// Whether the source frame is portrait (`source_height > source_width`).
    pub is_portrait: bool,
    /// Estimated peak transcode RAM working set in MiB.
    pub estimated_ram_mib: f64,
    /// Whether `estimated_ram_mib <= mobile_ram_budget_mib`.
    pub within_ram_budget: bool,
    /// Short-edge scale factor applied to the source dimensions (`<= 1.0`).
    pub scale_ratio: f64,
    /// Whether both `proxy_width` and `proxy_height` are even and non-zero.
    pub yuv420p_even_aligned: bool,
}

/// Original media record seeking deterministic relinking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelinkOriginalMedia {
    /// Stable project media identifier.
    pub media_id: String,
    /// Safe relative path of the original media asset.
    pub relative_path: String,
    /// Expected lowercase or uppercase SHA-256 hex digest.
    pub sha256_hex: String,
    /// Original asset duration in milliseconds.
    pub duration_ms: u64,
    /// Original asset byte size.
    pub file_size_bytes: u64,
}

/// Candidate media file discovered during relink scanning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelinkCandidate {
    /// Safe relative path of the candidate media asset.
    pub relative_path: String,
    /// Candidate file SHA-256 hex digest.
    pub sha256_hex: String,
    /// Candidate asset duration in milliseconds.
    pub duration_ms: u64,
    /// Candidate asset byte size.
    pub file_size_bytes: u64,
}

/// Per-asset deterministic relink scoring outcome.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RelinkMatchResult {
    /// Project media identifier from [`RelinkOriginalMedia`].
    pub media_id: String,
    /// Selected candidate relative path when `matched` is `true`.
    pub matched_path: Option<String>,
    /// Deterministic confidence score in `[0.0, 1.0]`.
    pub confidence_score: f64,
    /// Machine-readable match reason (`"exact_sha256"`, `"filename_and_duration"`, `"filename_only"`, `"no_match"`).
    pub match_reason: String,
    /// Whether a candidate met the minimum match threshold (`>= 0.50`).
    pub matched: bool,
}

/// Input batch for [`score_deterministic_relink`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelinkRequest {
    /// Original missing/moved media items to resolve.
    pub originals: Vec<RelinkOriginalMedia>,
    /// Candidate media files scanned from user-authorized storage.
    pub candidates: Vec<RelinkCandidate>,
    /// Duration tolerance in milliseconds for filename + duration matching.
    #[serde(default = "default_duration_tolerance_ms")]
    pub duration_tolerance_ms: u64,
}

/// Aggregate deterministic relink report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RelinkReport {
    /// Individual match result for each requested original media asset.
    pub results: Vec<RelinkMatchResult>,
    /// Count of originals that matched a candidate.
    pub matched_count: usize,
    /// Count of originals that remained unmatched.
    pub unmatched_count: usize,
}

/// Rounds a pixel dimension up to the nearest non-zero even integer for `YUV420p` chroma alignment.
#[must_use]
pub const fn round_even_yuv420p(dim: u32) -> u32 {
    let clamped = if dim == 0 { 1 } else if dim == u32::MAX { u32::MAX - 1 } else { dim };
    clamped.div_ceil(2) * 2
}

/// Plans a portrait-aware, even-aligned `YUV420p` smart proxy transcode and enforces the mobile RAM cap.
pub fn plan_smart_proxy(request: &ProxyPlanRequest) -> ContainerResult<ProxyPlanReport> {
    if request.source_width == 0 || request.source_height == 0 {
        return Err(ContainerError::InvalidArgument(format!(
            "source dimensions must be non-zero, got {}x{}",
            request.source_width, request.source_height
        )));
    }
    if !request.fps.is_finite() || request.fps <= 0.0 {
        return Err(ContainerError::InvalidArgument(format!(
            "fps must be finite and > 0.0, got {}",
            request.fps
        )));
    }
    if request.mobile_ram_budget_mib == 0 {
        return Err(ContainerError::InvalidArgument(
            "mobile_ram_budget_mib must be > 0".to_string(),
        ));
    }

    let is_portrait = request.source_height > request.source_width;
    let short_edge = request.source_width.min(request.source_height);
    let target_short_edge = request.target_tier.short_edge_px();
    let scale_ratio = if short_edge <= target_short_edge {
        1.0
    } else {
        f64::from(target_short_edge) / f64::from(short_edge)
    };

    let raw_w = (f64::from(request.source_width) * scale_ratio).round() as u32;
    let raw_h = (f64::from(request.source_height) * scale_ratio).round() as u32;
    let proxy_width = round_even_yuv420p(raw_w);
    let proxy_height = round_even_yuv420p(raw_h);
    let yuv420p_even_aligned =
        proxy_width > 0 && proxy_height > 0 && proxy_width.is_multiple_of(2) && proxy_height.is_multiple_of(2);

    let source_frame_bytes =
        f64::from(request.source_width) * f64::from(request.source_height) * YUV420P_BYTES_PER_PIXEL;
    let proxy_frame_bytes =
        f64::from(proxy_width) * f64::from(proxy_height) * YUV420P_BYTES_PER_PIXEL;
    let fps_factor = if request.fps > 60.0 { 1.25 } else { 1.0 };
    let estimated_bytes = (source_frame_bytes * SOURCE_RING_FRAMES
        + proxy_frame_bytes * PROXY_RING_FRAMES)
        * fps_factor
        + CODEC_OVERHEAD_BYTES;
    let estimated_ram_mib = estimated_bytes / BYTES_PER_MIB;
    let budget_mib = request.mobile_ram_budget_mib as f64;
    let within_ram_budget = estimated_ram_mib <= budget_mib;

    if !within_ram_budget {
        return Err(ContainerError::InvalidArgument(format!(
            "estimated proxy RAM {estimated_ram_mib:.2} MiB exceeds mobile_ram_budget_mib={budget_mib:.0} MiB for {}x{} -> {proxy_width}x{proxy_height}",
            request.source_width, request.source_height
        )));
    }

    Ok(ProxyPlanReport {
        proxy_width,
        proxy_height,
        is_portrait,
        estimated_ram_mib,
        within_ram_budget,
        scale_ratio,
        yuv420p_even_aligned,
    })
}

/// Validates that `path` is a safe relative path with no traversal, NUL bytes, or absolute prefixes.
pub fn validate_safe_relative_path(path: &str) -> ContainerResult<()> {
    if path.trim().is_empty() {
        return Err(ContainerError::InvalidArgument(
            "relative path cannot be empty".to_string(),
        ));
    }
    if path.contains('\0') {
        return Err(ContainerError::InvalidArgument(
            "relative path must not contain NUL bytes".to_string(),
        ));
    }
    if path.starts_with('/') || path.starts_with('\\') {
        return Err(ContainerError::InvalidArgument(format!(
            "absolute path is not allowed: {path}"
        )));
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(ContainerError::InvalidArgument(format!(
            "Windows drive prefix is not allowed: {path}"
        )));
    }
    if path.split(['/', '\\']).any(|segment| segment == "..") {
        return Err(ContainerError::InvalidArgument(format!(
            "path traversal ('..') is not allowed: {path}"
        )));
    }
    Ok(())
}

/// Deterministically scores and matches missing original media against candidate files.
pub fn score_deterministic_relink(request: &RelinkRequest) -> ContainerResult<RelinkReport> {
    for orig in &request.originals {
        if orig.media_id.trim().is_empty() {
            return Err(ContainerError::InvalidArgument(
                "relink original media_id cannot be empty".to_string(),
            ));
        }
        validate_safe_relative_path(&orig.relative_path)?;
    }
    for cand in &request.candidates {
        validate_safe_relative_path(&cand.relative_path)?;
    }

    let mut results = Vec::with_capacity(request.originals.len());
    let mut matched_count = 0_usize;
    let mut unmatched_count = 0_usize;

    for orig in &request.originals {
        let mut best: Option<(&RelinkCandidate, f64, &'static str)> = None;
        for cand in &request.candidates {
            let (score, reason) = score_pair(orig, cand, request.duration_tolerance_ms);
            if score < RELINK_SCORE_FILENAME_ONLY {
                continue;
            }
            let replace = match best {
                None => true,
                Some((prev_cand, prev_score, _)) => {
                    score > prev_score
                        || ((score - prev_score).abs() < f64::EPSILON
                            && cand.relative_path < prev_cand.relative_path)
                }
            };
            if replace {
                best = Some((cand, score, reason));
            }
        }

        if let Some((cand, score, reason)) = best {
            matched_count += 1;
            results.push(RelinkMatchResult {
                media_id: orig.media_id.clone(),
                matched_path: Some(cand.relative_path.clone()),
                confidence_score: score,
                match_reason: reason.to_string(),
                matched: true,
            });
        } else {
            unmatched_count += 1;
            results.push(RelinkMatchResult {
                media_id: orig.media_id.clone(),
                matched_path: None,
                confidence_score: 0.0,
                match_reason: "no_match".to_string(),
                matched: false,
            });
        }
    }

    Ok(RelinkReport {
        results,
        matched_count,
        unmatched_count,
    })
}

fn score_pair(
    orig: &RelinkOriginalMedia,
    cand: &RelinkCandidate,
    duration_tolerance_ms: u64,
) -> (f64, &'static str) {
    let orig_hash = orig.sha256_hex.trim();
    let cand_hash = cand.sha256_hex.trim();
    if !orig_hash.is_empty() && !cand_hash.is_empty() && orig_hash.eq_ignore_ascii_case(cand_hash) {
        return (RELINK_SCORE_EXACT_SHA256, "exact_sha256");
    }

    let orig_name = normalized_basename(&orig.relative_path);
    let cand_name = normalized_basename(&cand.relative_path);
    if !orig_name.is_empty() && orig_name == cand_name {
        let diff = orig.duration_ms.abs_diff(cand.duration_ms);
        if diff <= duration_tolerance_ms {
            let mut score = RELINK_SCORE_FILENAME_DURATION_BASE;
            if diff == 0 {
                score += 0.05;
            }
            if orig.file_size_bytes > 0 && orig.file_size_bytes == cand.file_size_bytes {
                score += 0.05;
            }
            return (score, "filename_and_duration");
        }
        return (RELINK_SCORE_FILENAME_ONLY, "filename_only");
    }

    (0.0, "no_match")
}

fn normalized_basename(path: &str) -> String {
    path.split(['/', '\\'])
        .next_back()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
}
