// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Batch Multilingual Dubbing & MuseTalk Lip-Sync Timeline Scheduler.
//!
//! Plans multi-segment, multi-locale offline dubbing passes pairing shot-aware
//! WSOLA isochrony bounds with commercial-safe `MuseTalk` / `MuseTalk 1.5`
//! (`Apache-2.0`) zero-shot mouth-ROI lip-sync within CapStudio's `<= 128 MiB`
//! mobile RAM ceiling, with deterministic `0-LSB` bypass and strict Zero-GPL /
//! non-commercial model firewalling.

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};

/// Hard mobile RAM ceiling (`128 MiB`) for batch MuseTalk lip-sync scheduling.
pub const MAX_DUBBING_BATCH_RAM_MIB: u32 = 128;

/// Default commercial-safe MuseTalk model identifier.
pub const DEFAULT_DUBBING_BATCH_MODEL_ID: &str = "musetalk-1.5-int8";

/// Default commercial-safe SPDX license identifier.
pub const DEFAULT_DUBBING_BATCH_LICENSE: &str = "Apache-2.0";

/// Maximum dialogue segments accepted in a single batch dubbing pass.
pub const MAX_DUBBING_BATCH_SEGMENTS: usize = 64;

/// Maximum target BCP-47 locales accepted in a single batch dubbing pass.
pub const MAX_DUBBING_BATCH_LOCALES: usize = 12;

/// Minimum segment duration in milliseconds (`10 ms`).
pub const MIN_DUBBING_SEGMENT_MS: f64 = 10.0;

/// Maximum segment duration in milliseconds (`10 minutes`).
pub const MAX_DUBBING_SEGMENT_MS: f64 = 600_000.0;

/// Maximum BCP-47 locale tag byte length.
pub const MAX_LOCALE_TAG_BYTES: usize = 32;

/// Maximum segment identifier byte length.
pub const MAX_SEGMENT_ID_BYTES: usize = 64;

/// Shot framing category controlling WSOLA stretch bounds and mouth-ROI lip-sync gating.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DubbingBatchShotKind {
    /// Tight speaker close-up (`[0.85, 1.18]` natural stretch, `±80 ms` tolerance).
    CloseUp,
    /// Medium or wide shot (`[0.78, 1.28]` natural stretch, `±150 ms` tolerance).
    MediumWide,
    /// Off-screen narration / voice-over (`[0.70, 1.40]` stretch, `0-LSB` video bypass).
    VoiceOver,
}

impl DubbingBatchShotKind {
    /// Returns the natural WSOLA time-stretch bounds `(min_ratio, max_ratio)`.
    #[must_use]
    pub const fn stretch_bounds(self) -> (f64, f64) {
        match self {
            Self::CloseUp => (0.85, 1.18),
            Self::MediumWide => (0.78, 1.28),
            Self::VoiceOver => (0.70, 1.40),
        }
    }

    /// Returns the lip-sync timing tolerance in milliseconds.
    #[must_use]
    pub const fn tolerance_ms(self) -> f64 {
        match self {
            Self::CloseUp => 80.0,
            Self::MediumWide => 150.0,
            Self::VoiceOver => 300.0,
        }
    }
}

/// Single dialogue segment specification in a multilingual dubbing timeline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DubbingSegmentSpec {
    /// Segment identifier (RFC 6901 safe, `1..=64` ASCII bytes).
    pub segment_id: String,
    /// Segment start timestamp on the timeline in milliseconds.
    pub start_ms: u64,
    /// Source dialogue duration in milliseconds (`10..=600_000`).
    pub source_duration_ms: f64,
    /// Dubbed target dialogue duration in milliseconds (`10..=600_000`).
    pub target_duration_ms: f64,
    /// Shot framing category.
    pub shot_type: DubbingBatchShotKind,
    /// Mouth-ROI lip-sync blend strength in `[0.0, 1.0]`.
    pub blend_strength: f32,
}

/// Request payload for [`plan_dubbing_timeline_timeline`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DubbingBatchPlanRequest {
    /// Declared lip-sync model identifier verified by the license firewall.
    pub model_id: String,
    /// Declared SPDX license identifier verified by the Zero-GPL firewall.
    pub license: String,
    /// Estimated peak mobile RAM footprint in MiB (`<= 128`).
    pub estimated_ram_mib: u32,
    /// Target BCP-47 locale tags (`1..=12`, e.g. `["hi-IN", "es-ES", "ar-SA"]`).
    pub target_locales: Vec<String>,
    /// Timeline dialogue segments (`1..=64`).
    pub segments: Vec<DubbingSegmentSpec>,
    /// Timeline frame rate in FPS (`1.0..=120.0`).
    pub fps: f32,
    /// Explicit `0-LSB` bypass flag.
    pub bypass: bool,
}

/// Planned per-segment isochrony and lip-sync telemetry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlannedDubbingSegment {
    /// Segment identifier.
    pub segment_id: String,
    /// Segment start timestamp in milliseconds.
    pub start_ms: u64,
    /// Computed WSOLA stretch ratio (`source_duration_ms / target_duration_ms`).
    pub raw_stretch_ratio: f64,
    /// Clamped WSOLA stretch ratio within shot-aware bounds.
    pub clamped_stretch_ratio: f64,
    /// True when the raw stretch ratio falls outside natural shot bounds.
    pub needs_script_trim: bool,
    /// True when this segment overlaps the preceding timeline segment.
    pub overlaps_previous: bool,
    /// True when mouth-ROI synthesis is skipped (`VoiceOver`, `blend == 0`, or global bypass).
    pub video_zero_lsb_bypass: bool,
    /// Planned MuseTalk mouth-ROI synthesis frames for this segment.
    pub lipsync_frames: u32,
}

/// Output report returned by [`plan_dubbing_timeline_timeline`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DubbingBatchPlanReport {
    /// Validated commercial-safe model identifier.
    pub model_id: String,
    /// Validated canonical SPDX license.
    pub license: String,
    /// Estimated peak mobile RAM in MiB.
    pub estimated_ram_mib: u32,
    /// Normalized target locales scheduled.
    pub target_locales: Vec<String>,
    /// Number of dialogue segments processed.
    pub segment_count: u32,
    /// Count of segments requiring script trimming for natural isochrony.
    pub trim_warning_count: u32,
    /// Count of timeline overlap collisions detected between consecutive segments.
    pub overlap_collision_count: u32,
    /// Total mouth-ROI lip-sync frames across all segments and target locales.
    pub total_lipsync_frames: u64,
    /// True when the entire batch is a `0-LSB` identity bypass.
    pub zero_lsb_bypass: bool,
    /// Per-segment planned telemetry in chronological order.
    pub planned_segments: Vec<PlannedDubbingSegment>,
}

const fn invalid(reason: &'static str) -> VfxError {
    VfxError::InvalidConfig { reason }
}

/// Validates that `model_id` and `license` pass the Zero-GPL & commercial-safe firewall.
pub fn validate_dubbing_timeline_firewall(model_id: &str, license: &str) -> VfxResult<String> {
    let model = model_id.trim();
    let lic = license.trim();
    if model.is_empty() || lic.is_empty() {
        return Err(invalid(
            "model_id and license must be non-empty",
        ));
    }
    if !model.is_ascii() || !lic.is_ascii() {
        return Err(invalid(
            "non-ASCII characters rejected by lip-sync license firewall",
        ));
    }
    let m_lower = model.to_ascii_lowercase();
    let m_compact: String = m_lower
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    for banned in [
        "wav2lip",
        "sadtalker",
        "liveportrait",
        "latentsync",
        "videoretalking",
        "ccbync",
        "noncommercial",
        "researchonly",
        "agpl",
        "gpl",
        "lgpl",
    ] {
        if m_compact.contains(banned) {
            return Err(invalid("blocked non-commercial or copyleft lip-sync model"));
        }
    }
    let has_nc_segment = m_lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|tok| tok == "nc");
    if has_nc_segment {
        return Err(invalid("blocked non-commercial model token"));
    }
    let allowed_family = m_compact.starts_with("musetalk")
        || m_compact.starts_with("purerustlipsync")
        || m_compact.starts_with("purerustoffline");
    if !allowed_family {
        return Err(invalid("model is outside the approved MuseTalk Apache-2.0 / pure-Rust allowlist"));
    }

    let l_lower = lic.to_ascii_lowercase();
    let l_compact: String = l_lower
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    let canonical = match l_compact.as_str() {
        "apache20" | "apache2" => "Apache-2.0",
        "mit" => "MIT",
        "bsd3clause" => "BSD-3-Clause",
        "bsd2clause" => "BSD-2-Clause",
        "cc010" | "cc0" => "CC0-1.0",
        _ => {
            return Err(invalid("license rejected by commercial-safe SPDX firewall"));
        }
    };
    Ok(canonical.to_owned())
}

fn validate_safe_id(id: &str, max_len: usize) -> VfxResult<String> {
    let trimmed = id.trim();
    if trimmed.is_empty() || trimmed.len() > max_len {
        return Err(invalid("segment_id must be 1..=64 ASCII bytes"));
    }
    if !trimmed.is_ascii()
        || trimmed.contains('/')
        || trimmed.contains('~')
        || trimmed.bytes().any(|b| b < 0x20 || b == 0x7F)
    {
        return Err(invalid("segment_id contains forbidden RFC 6901 or control characters"));
    }
    Ok(trimmed.to_owned())
}

fn validate_locale(raw: &str) -> VfxResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_LOCALE_TAG_BYTES {
        return Err(invalid(
            "target locale must be 1..=32 ASCII bytes",
        ));
    }
    if !trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(invalid("invalid BCP-47 locale tag"));
    }
    Ok(trimmed.to_owned())
}

/// Evaluates a multi-segment, multi-locale offline dubbing & MuseTalk lip-sync timeline plan.
pub fn plan_dubbing_timeline_timeline(
    req: &DubbingBatchPlanRequest,
) -> VfxResult<DubbingBatchPlanReport> {
    let canonical_license = validate_dubbing_timeline_firewall(&req.model_id, &req.license)?;
    if req.estimated_ram_mib > MAX_DUBBING_BATCH_RAM_MIB {
        return Err(invalid("estimated_ram_mib exceeds 128 MiB mobile ceiling"));
    }
    if !req.fps.is_finite() || !(1.0..=120.0).contains(&req.fps) {
        return Err(invalid(
            "fps must be finite and in 1.0..=120.0",
        ));
    }
    if req.target_locales.is_empty() || req.target_locales.len() > MAX_DUBBING_BATCH_LOCALES {
        return Err(invalid("target_locales must contain 1..=12 locales"));
    }
    if req.segments.is_empty() || req.segments.len() > MAX_DUBBING_BATCH_SEGMENTS {
        return Err(invalid("segments must contain 1..=64 items"));
    }

    let mut locales = Vec::with_capacity(req.target_locales.len());
    for raw_loc in &req.target_locales {
        locales.push(validate_locale(raw_loc)?);
    }

    let mut sorted_segments = req.segments.clone();
    sorted_segments.sort_by_key(|s| s.start_ms);

    let mut planned = Vec::with_capacity(sorted_segments.len());
    let mut prev_end_ms: Option<u64> = None;
    let mut trim_warning_count: u32 = 0;
    let mut overlap_collision_count: u32 = 0;
    let mut per_locale_frames: u64 = 0;
    let mut all_video_bypassed = true;

    for seg in &sorted_segments {
        let seg_id = validate_safe_id(&seg.segment_id, MAX_SEGMENT_ID_BYTES)?;
        if !seg.source_duration_ms.is_finite()
            || !seg.target_duration_ms.is_finite()
            || !(MIN_DUBBING_SEGMENT_MS..=MAX_DUBBING_SEGMENT_MS).contains(&seg.source_duration_ms)
            || !(MIN_DUBBING_SEGMENT_MS..=MAX_DUBBING_SEGMENT_MS).contains(&seg.target_duration_ms)
        {
            return Err(invalid("segment durations must be finite in 10..=600000 ms"));
        }
        if !seg.blend_strength.is_finite() || !(0.0..=1.0).contains(&seg.blend_strength) {
            return Err(invalid("segment blend_strength must be finite in 0.0..=1.0"));
        }

        let overlaps_previous = prev_end_ms.is_some_and(|end| seg.start_ms < end);
        if overlaps_previous {
            overlap_collision_count = overlap_collision_count.saturating_add(1);
        }
        let seg_end_ms = seg
            .start_ms
            .saturating_add(seg.source_duration_ms.round() as u64);
        prev_end_ms = Some(prev_end_ms.map_or(seg_end_ms, |p| p.max(seg_end_ms)));

        let raw_ratio = seg.source_duration_ms / seg.target_duration_ms;
        let (lo, hi) = seg.shot_type.stretch_bounds();
        let clamped_ratio = raw_ratio.clamp(lo, hi);
        let needs_trim = raw_ratio < lo || raw_ratio > hi;
        if needs_trim {
            trim_warning_count = trim_warning_count.saturating_add(1);
        }

        let video_bypass =
            req.bypass || seg.shot_type == DubbingBatchShotKind::VoiceOver || seg.blend_strength == 0.0;
        let lipsync_frames = if video_bypass {
            0
        } else {
            all_video_bypassed = false;
            ((seg.source_duration_ms / 1000.0) * f64::from(req.fps))
                .ceil()
                .clamp(1.0, u32::MAX as f64) as u32
        };
        per_locale_frames = per_locale_frames.saturating_add(u64::from(lipsync_frames));

        planned.push(PlannedDubbingSegment {
            segment_id: seg_id,
            start_ms: seg.start_ms,
            raw_stretch_ratio: raw_ratio,
            clamped_stretch_ratio: clamped_ratio,
            needs_script_trim: needs_trim,
            overlaps_previous,
            video_zero_lsb_bypass: video_bypass,
            lipsync_frames,
        });
    }

    let total_lipsync_frames = per_locale_frames.saturating_mul(locales.len() as u64);

    Ok(DubbingBatchPlanReport {
        model_id: req.model_id.trim().to_owned(),
        license: canonical_license,
        estimated_ram_mib: req.estimated_ram_mib,
        target_locales: locales,
        segment_count: planned.len() as u32,
        trim_warning_count,
        overlap_collision_count,
        total_lipsync_frames,
        zero_lsb_bypass: req.bypass || all_video_bypassed,
        planned_segments: planned,
    })
}
