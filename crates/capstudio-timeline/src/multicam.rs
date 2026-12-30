// SPDX-License-Identifier: Apache-2.0

// CapStudio — Multi-Cam Audio-Sync & Podcast Auto-Director (capstudio-timeline)

//! Multi-camera audio envelope synchronization and podcast auto-director planning.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;

use capstudio_api::{Clip, RationalTime, TimelineCommand};
use serde::{Deserialize, Serialize};

/// Errors produced during multi-camera sync, cut planning, or command generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MulticamError {
    /// No camera angles were supplied.
    EmptyAngles,
    /// Two or more camera angles shared the same `angle_id`.
    DuplicateAngleId(String),
    /// Total timeline duration was zero.
    ZeroTotalDuration,
    /// Speaker activity segment had invalid bounds (`start_ms >= end_ms`) or non-finite energy.
    InvalidSegment {
        /// Speaker identifier.
        speaker_id: String,
        /// Start timestamp (ms).
        start_ms: u64,
        /// End timestamp (ms).
        end_ms: u64,
    },
    /// Audio amplitude envelope was empty, non-finite, or had `frame_ms == 0`.
    InvalidEnvelope(&'static str),
    /// Frame rate numerator or denominator was non-positive.
    InvalidFrameRate(i64, i64),
    /// Required identifier or plan payload was empty or malformed.
    InvalidInput(&'static str),
    /// Plan cut referenced an angle ID not present in `angles`.
    UnknownAngle(String),
    /// Plan cuts were non-contiguous or had non-positive duration.
    InvalidCut(u64, u64),
    /// Exact rational time conversion failed.
    TimeConversion(String),
}

impl fmt::Display for MulticamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyAngles => write!(f, "at least one camera angle is required"),
            Self::DuplicateAngleId(id) => write!(f, "duplicate camera angle_id '{id}'"),
            Self::ZeroTotalDuration => write!(f, "total_duration_ms must be greater than zero"),
            Self::InvalidSegment { speaker_id, start_ms, end_ms } => {
                write!(f, "invalid segment for '{speaker_id}' ({start_ms}..{end_ms} ms)")
            }
            Self::InvalidEnvelope(msg) => write!(f, "invalid audio envelope: {msg}"),
            Self::InvalidFrameRate(n, d) => write!(f, "invalid frame rate {n}/{d}"),
            Self::InvalidInput(msg) => write!(f, "invalid multicam input: {msg}"),
            Self::UnknownAngle(id) => write!(f, "cut references unknown angle_id '{id}'"),
            Self::InvalidCut(s, e) => write!(f, "invalid or non-contiguous cut ({s}..{e} ms)"),
            Self::TimeConversion(msg) => write!(f, "rational time conversion failed: {msg}"),
        }
    }
}

impl std::error::Error for MulticamError {}

/// Metadata describing a single synchronized camera angle in a multi-cam shoot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CameraAngle {
    /// Unique identifier for this camera angle.
    pub angle_id: String,
    /// Human-readable display label.
    pub label: String,
    /// Media URI or asset reference placed on timeline clips.
    pub media_uri: String,
    /// Optional speaker identifier mapped to this camera angle.
    pub speaker_id: Option<String>,
    /// Whether this angle is a wide / two-shot safety camera.
    pub is_wide_shot: bool,
    /// Audio sync offset relative to the reference track in milliseconds.
    pub sync_offset_ms: i64,
}

/// Active speech interval detected for a single speaker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeakerActivitySegment {
    /// Speaker identifier matching `CameraAngle::speaker_id`.
    pub speaker_id: String,
    /// Inclusive start timestamp on the master timeline in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp on the master timeline in milliseconds.
    pub end_ms: u64,
    /// Representative loudness in decibels (finite `f32`).
    pub energy_db: f32,
}

/// Configuration governing the podcast/interview auto-director switching rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MulticamDirectorConfig {
    /// Minimum duration a shot must hold before cutting to another angle (default `1500` ms).
    pub min_shot_duration_ms: u64,
    /// Short transient duration threshold ignored to prevent flicker (default `350` ms).
    pub hysteresis_ms: u64,
    /// Whether simultaneous multi-speaker overlap routes to a wide shot (default `true`).
    pub wide_shot_on_overlap: bool,
    /// Whether silence intervals route to a wide shot (default `true`).
    pub wide_shot_on_silence: bool,
    /// Default timeline frame rate numerator (default `30`).
    pub fps_num: i64,
    /// Default timeline frame rate denominator (default `1`).
    pub fps_den: i64,
}

impl Default for MulticamDirectorConfig {
    fn default() -> Self {
        Self {
            min_shot_duration_ms: 1500, hysteresis_ms: 350,
            wide_shot_on_overlap: true, wide_shot_on_silence: true,
            fps_num: 30, fps_den: 1,
        }
    }
}

/// Single contiguous camera selection in a generated multi-cam switching plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MulticamCutDecision {
    /// Selected `CameraAngle::angle_id`.
    pub angle_id: String,
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds.
    pub end_ms: u64,
    /// Human-readable director rationale for this cut.
    pub reason: String,
}

/// Complete multi-camera switching plan with per-angle screen-time breakdown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MulticamPlan {
    /// Total covered timeline duration in milliseconds.
    pub total_duration_ms: u64,
    /// Contiguous, non-overlapping sequence of camera cuts covering `0..total_duration_ms`.
    pub cuts: Vec<MulticamCutDecision>,
    /// Total screen time in milliseconds per angle ID in deterministic angle order.
    pub angle_usage_ms: Vec<(String, u64)>,
}

/// Estimates the time offset (ms) of `target_env` relative to `reference_env`
/// using normalized cross-correlation over `[-max_lag_frames, +max_lag_frames]`.
pub fn estimate_audio_sync_offset_ms(
    reference_env: &[f32],
    target_env: &[f32],
    frame_ms: u32,
    max_lag_frames: usize,
) -> Result<(i64, f32), MulticamError> {
    if reference_env.is_empty() || target_env.is_empty() {
        return Err(MulticamError::InvalidEnvelope("envelopes must not be empty"));
    }
    if frame_ms == 0 {
        return Err(MulticamError::InvalidEnvelope("frame_ms must be positive"));
    }
    if reference_env.iter().chain(target_env.iter()).any(|v| !v.is_finite()) {
        return Err(MulticamError::InvalidEnvelope("envelope samples must be finite"));
    }

    let max_effective = reference_env
        .len()
        .max(target_env.len())
        .saturating_sub(1);
    let clamped_lag = max_lag_frames.min(max_effective).min(isize::MAX as usize);
    let max_lag = clamped_lag as isize;
    let mut best_lag = 0_isize;
    let mut best_score = f64::NEG_INFINITY;

    for lag in -max_lag..=max_lag {
        let (r, t) = if lag >= 0 {
            let s = lag as usize;
            if s >= target_env.len() { continue; }
            let len = reference_env.len().min(target_env.len() - s);
            (&reference_env[..len], &target_env[s..s + len])
        } else {
            let s = lag.unsigned_abs();
            if s >= reference_env.len() { continue; }
            let len = target_env.len().min(reference_env.len() - s);
            (&reference_env[s..s + len], &target_env[..len])
        };
        let score = normalized_correlation(r, t);
        let better = score > best_score + 1e-12
            || ((score - best_score).abs() <= 1e-12
                && (lag.unsigned_abs() < best_lag.unsigned_abs()
                    || (lag.unsigned_abs() == best_lag.unsigned_abs() && lag > best_lag)));
        if better { best_score = score; best_lag = lag; }
    }

    let score = if best_score.is_finite() { best_score.clamp(-1.0, 1.0) } else { 0.0 };
    Ok(((best_lag as i64) * i64::from(frame_ms), score as f32))
}

fn normalized_correlation(a: &[f32], b: &[f32]) -> f64 {
    let n = a.len();
    if n == 0 { return 0.0; }
    let nf = n as f64;
    let mean_a = a.iter().map(|&v| f64::from(v)).sum::<f64>() / nf;
    let mean_b = b.iter().map(|&v| f64::from(v)).sum::<f64>() / nf;
    let (mut cov, mut va, mut vb, mut dot, mut na, mut nb) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for (&x, &y) in a.iter().zip(b.iter()) {
        let (xf, yf) = (f64::from(x), f64::from(y));
        let (da, db) = (xf - mean_a, yf - mean_b);
        cov += da * db; va += da * da; vb += db * db;
        dot += xf * yf; na += xf * xf; nb += yf * yf;
    }
    if n >= 2 && va > 1e-12 && vb > 1e-12 {
        (cov / (va * vb).sqrt()).clamp(-1.0, 1.0)
    } else if na > 1e-12 && nb > 1e-12 {
        (dot / (na * nb).sqrt()).clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

/// Plans contiguous multi-camera cut decisions across `0..total_duration_ms`.
pub fn plan_multicam_cuts(
    angles: &[CameraAngle],
    segments: &[SpeakerActivitySegment],
    total_duration_ms: u64,
    cfg: &MulticamDirectorConfig,
) -> Result<MulticamPlan, MulticamError> {
    validate_angles(angles)?;
    if total_duration_ms == 0 { return Err(MulticamError::ZeroTotalDuration); }
    if cfg.fps_num <= 0 || cfg.fps_den <= 0 {
        return Err(MulticamError::InvalidFrameRate(cfg.fps_num, cfg.fps_den));
    }
    for seg in segments {
        if seg.start_ms >= seg.end_ms || !seg.energy_db.is_finite() {
            return Err(MulticamError::InvalidSegment {
                speaker_id: seg.speaker_id.clone(), start_ms: seg.start_ms, end_ms: seg.end_ms,
            });
        }
    }

    let wide = angles.iter().find(|a| a.is_wide_shot);
    let fallback = wide.unwrap_or(&angles[0]);
    let mut speaker_map: HashMap<&str, &CameraAngle> = HashMap::new();
    for angle in angles {
        if let Some(ref spk) = angle.speaker_id {
            speaker_map.entry(spk.as_str()).or_insert(angle);
        }
    }

    let mut bounds = vec![0_u64, total_duration_ms];
    for seg in segments {
        let (s, e) = (seg.start_ms.min(total_duration_ms), seg.end_ms.min(total_duration_ms));
        if s < e { bounds.extend_from_slice(&[s, e]); }
    }
    bounds.sort_unstable();
    bounds.dedup();

    let mut raw = Vec::with_capacity(bounds.len());
    for win in bounds.windows(2) {
        let (t0, t1) = (win[0], win[1]);
        let mut active: BTreeMap<&str, f32> = BTreeMap::new();
        for seg in segments.iter().filter(|s| s.start_ms <= t0 && s.end_ms >= t1) {
            active.entry(seg.speaker_id.as_str())
                .and_modify(|e| *e = e.max(seg.energy_db))
                .or_insert(seg.energy_db);
        }
        let (angle_id, reason) = select_angle(&active, &raw, wide, fallback, &speaker_map, cfg);
        raw.push(MulticamCutDecision { angle_id, start_ms: t0, end_ms: t1, reason });
    }

    let cuts = apply_min_shot_duration(apply_hysteresis(merge_adjacent(raw), cfg.hysteresis_ms), cfg.min_shot_duration_ms);
    let mut usage: HashMap<&str, u64> = HashMap::new();
    for cut in &cuts {
        *usage.entry(cut.angle_id.as_str()).or_insert(0) += cut.end_ms - cut.start_ms;
    }
    let angle_usage_ms = angles.iter().map(|a| (a.angle_id.clone(), usage.get(a.angle_id.as_str()).copied().unwrap_or(0))).collect();
    Ok(MulticamPlan { total_duration_ms, cuts, angle_usage_ms })
}

fn select_angle(
    active: &BTreeMap<&str, f32>,
    prev: &[MulticamCutDecision],
    wide: Option<&CameraAngle>,
    fallback: &CameraAngle,
    speaker_map: &HashMap<&str, &CameraAngle>,
    cfg: &MulticamDirectorConfig,
) -> (String, String) {
    match active.len() {
        0 => match (cfg.wide_shot_on_silence, wide) {
            (true, Some(w)) => (w.angle_id.clone(), "silence_wide_shot".to_owned()),
            _ => (
                prev.last().map_or(fallback.angle_id.as_str(), |c| c.angle_id.as_str()).to_owned(),
                "silence_hold".to_owned(),
            ),
        },
        1 => {
            if let Some((&spk, _)) = active.iter().next() {
                match speaker_map.get(spk) {
                    Some(a) => (a.angle_id.clone(), format!("active_speaker:{spk}")),
                    None => (fallback.angle_id.clone(), format!("unmapped_speaker_fallback:{spk}")),
                }
            } else {
                (fallback.angle_id.clone(), "silence_fallback".to_owned())
            }
        }
        _ => match (cfg.wide_shot_on_overlap, wide) {
            (true, Some(w)) => (w.angle_id.clone(), "overlap_wide_shot".to_owned()),
            _ => {
                let best = active.iter().max_by(|(ka, va), (kb, vb)| {
                    va.total_cmp(vb).then_with(|| kb.cmp(ka))
                });
                if let Some((&spk, _)) = best && let Some(a) = speaker_map.get(spk) {
                    return (a.angle_id.clone(), format!("overlap_dominant:{spk}"));
                }
                (fallback.angle_id.clone(), "overlap_fallback".to_owned())
            }
        },
    }
}

fn merge_adjacent(cuts: Vec<MulticamCutDecision>) -> Vec<MulticamCutDecision> {
    let mut out: Vec<MulticamCutDecision> = Vec::with_capacity(cuts.len());
    for cut in cuts {
        if let Some(last) = out.last_mut().filter(|l| l.angle_id == cut.angle_id) {
            last.end_ms = cut.end_ms;
        } else {
            out.push(cut);
        }
    }
    out
}

fn apply_hysteresis(cuts: Vec<MulticamCutDecision>, hysteresis_ms: u64) -> Vec<MulticamCutDecision> {
    if hysteresis_ms == 0 || cuts.len() <= 1 { return cuts; }
    let mut out: Vec<MulticamCutDecision> = Vec::with_capacity(cuts.len());
    for cut in cuts {
        if (cut.end_ms - cut.start_ms) < hysteresis_ms && let Some(last) = out.last_mut() {
            last.end_ms = cut.end_ms;
            continue;
        }
        out.push(cut);
    }
    if out.len() > 1 && (out[0].end_ms - out[0].start_ms) < hysteresis_ms {
        let start = out.remove(0).start_ms;
        out[0].start_ms = start;
    }
    merge_adjacent(out)
}

fn apply_min_shot_duration(
    cuts: Vec<MulticamCutDecision>,
    min_shot_ms: u64,
) -> Vec<MulticamCutDecision> {
    if min_shot_ms == 0 || cuts.len() <= 1 { return cuts; }
    let mut out: Vec<MulticamCutDecision> = Vec::with_capacity(cuts.len());
    for cut in cuts {
        let is_first = out.len() == 1;
        let Some(last) = out.last_mut() else { out.push(cut); continue; };
        if last.angle_id == cut.angle_id { last.end_ms = cut.end_ms; continue; }
        let (cur_dur, cand_dur) = (last.end_ms - last.start_ms, cut.end_ms - cut.start_ms);
        if cur_dur >= min_shot_ms && cand_dur >= min_shot_ms {
            out.push(cut);
        } else if cur_dur < min_shot_ms {
            let delayed = last.start_ms.saturating_add(min_shot_ms);
            if cut.end_ms >= delayed.saturating_add(min_shot_ms) {
                last.end_ms = delayed;
                out.push(MulticamCutDecision { start_ms: delayed, ..cut });
            } else if is_first && cand_dur > cur_dur {
                last.angle_id = cut.angle_id; last.reason = cut.reason; last.end_ms = cut.end_ms;
            } else { last.end_ms = cut.end_ms; }
        } else { last.end_ms = cut.end_ms; }
    }
    merge_adjacent(out)
}

fn validate_angles(angles: &[CameraAngle]) -> Result<(), MulticamError> {
    if angles.is_empty() { return Err(MulticamError::EmptyAngles); }
    let mut seen = HashSet::with_capacity(angles.len());
    for angle in angles {
        if angle.angle_id.is_empty() {
            return Err(MulticamError::InvalidInput("angle_id must not be empty"));
        }
        if !seen.insert(angle.angle_id.as_str()) {
            return Err(MulticamError::DuplicateAngleId(angle.angle_id.clone()));
        }
    }
    Ok(())
}

/// Converts a `MulticamPlan` into atomic `TimelineCommand` edits (`BeginGroup`,
/// `AddClip` per cut, `CommitGroup`) for `TimelineEngine` execution with Undo/Redo.
pub fn build_multicam_timeline_commands(
    track_id: &str,
    plan: &MulticamPlan,
    angles: &[CameraAngle],
    fps_num: i64,
    fps_den: i64,
) -> Result<Vec<TimelineCommand>, MulticamError> {
    if track_id.is_empty() { return Err(MulticamError::InvalidInput("track_id must not be empty")); }
    if fps_num <= 0 || fps_den <= 0 { return Err(MulticamError::InvalidFrameRate(fps_num, fps_den)); }
    validate_angles(angles)?;
    if plan.cuts.is_empty() { return Err(MulticamError::InvalidInput("plan contains no cuts")); }

    let angle_map: HashMap<&str, &CameraAngle> =
        angles.iter().map(|a| (a.angle_id.as_str(), a)).collect();
    let mut commands = Vec::with_capacity(plan.cuts.len() + 2);
    commands.push(TimelineCommand::BeginGroup { label: format!("multicam_auto_director:{track_id}") });

    let mut expected_ms: Option<u64> = None;
    let mut cursor_frame = 0_i64;
    for (idx, cut) in plan.cuts.iter().enumerate() {
        if cut.start_ms >= cut.end_ms || expected_ms.is_some_and(|p| cut.start_ms != p) {
            return Err(MulticamError::InvalidCut(cut.start_ms, cut.end_ms));
        }
        expected_ms = Some(cut.end_ms);
        let angle = angle_map
            .get(cut.angle_id.as_str())
            .ok_or_else(|| MulticamError::UnknownAngle(cut.angle_id.clone()))?;

        let start_frame = if idx == 0 { ms_to_frames(i128::from(cut.start_ms), fps_num, fps_den) } else { cursor_frame };
        let end_frame = ms_to_frames(i128::from(cut.end_ms), fps_num, fps_den).max(start_frame + 1);
        cursor_frame = end_frame;

        let start = RationalTime::from_frames(start_frame, fps_num, fps_den).map_err(|e| MulticamError::TimeConversion(e.to_string()))?;
        let duration = RationalTime::from_frames(end_frame - start_frame, fps_num, fps_den).map_err(|e| MulticamError::TimeConversion(e.to_string()))?;
        let source_ms = (i128::from(cut.start_ms) + i128::from(angle.sync_offset_ms)).max(0);
        let src_f = ms_to_frames(source_ms, fps_num, fps_den);
        let source_in = RationalTime::from_frames(src_f, fps_num, fps_den).map_err(|e| MulticamError::TimeConversion(e.to_string()))?;

        commands.push(TimelineCommand::AddClip(Clip {
            id: format!("mc_{track_id}_{idx:04}"),
            track_id: track_id.to_owned(),
            asset_ref: angle.media_uri.clone(),
            start, duration, source_in,
        }));
    }
    commands.push(TimelineCommand::CommitGroup);
    Ok(commands)
}

fn ms_to_frames(ms: i128, fps_num: i64, fps_den: i64) -> i64 {
    let num = ms * i128::from(fps_num) + 500 * i128::from(fps_den);
    (num / (1000 * i128::from(fps_den))) as i64
}
