// SPDX-License-Identifier: Apache-2.0

//! Deterministic podcast multicam auto-director with Schmitt-trigger hysteresis,
//! mic-bleed dominance gating, crosstalk wide-shot fallback, backchannel rejection,
//! minimum shot dwell enforcement, and J-cut lead clamping.

use serde::{Deserialize, Serialize};

use crate::error::{AutopilotError, AutopilotResult};

const SILENT_FLOOR_DB: f32 = -120.0;

/// Target camera framing selected for a multicam timeline segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CameraShotTarget {
    /// Tight shot focused on the active speaker index.
    SingleSpeaker(usize),
    /// Reaction hold on a listener index.
    ReactionHold(usize),
    /// Two-shot or wide room shot used during sustained crosstalk.
    Wide,
    /// Explicit manual override targeting a camera index.
    ManualOverride(usize),
}

/// Tuning parameters for podcast multicam camera switching.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PodcastCamConfig {
    /// Step size between consecutive energy frames in milliseconds.
    pub frame_step_ms: u64,
    /// Rising threshold (dBFS) required to trigger speaker onset.
    pub onset_threshold_db: f32,
    /// Hysteresis drop (dB) below `onset_threshold_db` for speaker exit.
    pub hysteresis_db: f32,
    /// Sustained duration above onset required before a speaker activates.
    pub attack_ms: u64,
    /// Sustained duration below exit required before a speaker deactivates.
    pub hangover_ms: u64,
    /// Maximum dB gap from the loudest speaker allowed to beat mic bleed.
    pub dominance_margin_db: f32,
    /// Sustained multi-speaker overlap duration before cutting to [`CameraShotTarget::Wide`].
    pub overlap_to_wide_ms: u64,
    /// Sustained single-speaker duration required to exit [`CameraShotTarget::Wide`].
    pub single_exit_wide_ms: u64,
    /// Hard minimum dwell duration (ms) before switching between single-speaker shots.
    pub min_shot_duration_ms: u64,
    /// Short utterances below this duration (ms) are ignored as backchannels.
    pub backchannel_ignore_ms: u64,
    /// Audio J-cut lookahead lead time (ms) requested before a visual switch.
    pub j_cut_lead_ms: u64,
    /// Audio L-cut trail duration (ms) carried past a visual switch.
    pub l_cut_trail_ms: u64,
    /// Whether automatic switching is enabled.
    pub enabled: bool,
}

impl Default for PodcastCamConfig {
    fn default() -> Self {
        Self {
            frame_step_ms: 10,
            onset_threshold_db: -38.0,
            hysteresis_db: 6.0,
            attack_ms: 120,
            hangover_ms: 250,
            dominance_margin_db: 9.0,
            overlap_to_wide_ms: 400,
            single_exit_wide_ms: 800,
            min_shot_duration_ms: 2_500,
            backchannel_ignore_ms: 700,
            j_cut_lead_ms: 250,
            l_cut_trail_ms: 300,
            enabled: true,
        }
    }
}

/// Per-frame RMS energy snapshot (dBFS) for each podcast microphone channel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeakerEnergyFrame {
    /// Timestamp of this frame in milliseconds.
    pub time_ms: u64,
    /// Per-speaker energy levels in dBFS.
    pub speaker_db: Vec<f32>,
}

/// A contiguous camera shot segment in the generated multicam timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MulticamCutSegment {
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds.
    pub end_ms: u64,
    /// Selected camera target for this segment.
    pub target: CameraShotTarget,
    /// Clamped J-cut audio lead offset in milliseconds (`0` for the first segment).
    pub audio_lead_ms: i64,
}

/// Complete multicam switching plan returned by [`plan_podcast_multicam`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PodcastMulticamPlan {
    /// Total covered timeline duration in milliseconds.
    pub total_duration_ms: u64,
    /// Number of speaker microphone channels analyzed.
    pub speaker_count: usize,
    /// Number of camera switches (`segments.len().saturating_sub(1)`).
    pub switch_count: usize,
    /// Number of segments targeting [`CameraShotTarget::Wide`].
    pub wide_shot_count: usize,
    /// True when the planner bypassed switching (disabled or `<= 1` speaker).
    pub bypassed: bool,
    /// Ordered, contiguous, non-overlapping camera cut segments.
    pub segments: Vec<MulticamCutSegment>,
}

#[derive(Debug, Clone, Copy)]
struct SpeakerGate {
    active: bool,
    attack_accum_ms: u64,
    hangover_accum_ms: u64,
}

impl SpeakerGate {
    const fn new() -> Self {
        Self { active: false, attack_accum_ms: 0, hangover_accum_ms: 0 }
    }

    fn step(&mut self, db: f32, max_db: f32, cfg: &PodcastCamConfig, exit_db: f32) {
        let within_margin = (max_db - db) <= cfg.dominance_margin_db.max(0.0);
        if !self.active {
            if db >= cfg.onset_threshold_db && within_margin {
                self.attack_accum_ms = self.attack_accum_ms.saturating_add(cfg.frame_step_ms);
                if self.attack_accum_ms >= cfg.attack_ms {
                    self.active = true;
                    self.attack_accum_ms = 0;
                    self.hangover_accum_ms = 0;
                }
            } else {
                self.attack_accum_ms = 0;
            }
        } else if db < exit_db || !within_margin {
            self.hangover_accum_ms = self.hangover_accum_ms.saturating_add(cfg.frame_step_ms);
            if self.hangover_accum_ms >= cfg.hangover_ms {
                self.active = false;
                self.hangover_accum_ms = 0;
                self.attack_accum_ms = 0;
            }
        } else {
            self.hangover_accum_ms = 0;
        }
    }
}

#[inline]
fn sanitize_db(db: f32) -> f32 {
    if db.is_finite() { db } else { SILENT_FLOOR_DB }
}

fn validate_inputs(
    frames: &[SpeakerEnergyFrame],
    cfg: &PodcastCamConfig,
) -> AutopilotResult<(usize, u64)> {
    let first = frames.first().ok_or(AutopilotError::InvalidJobSpec {
        reason: "podcast multicam frames must not be empty",
    })?;
    if cfg.frame_step_ms == 0
        || !cfg.onset_threshold_db.is_finite()
        || !cfg.hysteresis_db.is_finite()
        || !cfg.dominance_margin_db.is_finite()
    {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "podcast multicam frame_step_ms > 0 and finite dB thresholds required",
        });
    }
    let speaker_count = first.speaker_db.len();
    if speaker_count == 0 {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "podcast multicam speaker_count must be >= 1",
        });
    }
    if frames.iter().any(|f| f.speaker_db.len() != speaker_count) {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "inconsistent speaker_db channel count across frames",
        });
    }
    let total_duration_ms = frames
        .last()
        .map_or(0, |f| f.time_ms)
        .saturating_add(cfg.frame_step_ms);
    Ok((speaker_count, total_duration_ms))
}

fn apply_j_cut_offsets(segments: &mut [MulticamCutSegment], cfg: &PodcastCamConfig) {
    if let Some(first) = segments.first_mut() {
        first.audio_lead_ms = 0;
    }
    for idx in 1..segments.len() {
        let prev_dur = segments[idx - 1].end_ms.saturating_sub(segments[idx - 1].start_ms);
        let cur_dur = segments[idx].end_ms.saturating_sub(segments[idx].start_ms);
        let clamped = cfg
            .j_cut_lead_ms
            .min(prev_dur.saturating_sub(cfg.frame_step_ms))
            .min(cur_dur.saturating_sub(cfg.frame_step_ms));
        segments[idx].audio_lead_ms = clamped.min(i64::MAX as u64) as i64;
    }
}

/// Generates a deterministic podcast multicam cut plan from per-frame speaker energy levels.
///
/// When `!cfg.enabled` or `speaker_count <= 1`, returns a single bypass segment on
/// [`CameraShotTarget::SingleSpeaker`]`(0)` with `bypassed: true` and `switch_count: 0`.
pub fn plan_podcast_multicam(
    frames: &[SpeakerEnergyFrame],
    cfg: &PodcastCamConfig,
) -> AutopilotResult<PodcastMulticamPlan> {
    let (speaker_count, total_duration_ms) = validate_inputs(frames, cfg)?;
    if !cfg.enabled || speaker_count <= 1 {
        return Ok(PodcastMulticamPlan {
            total_duration_ms,
            speaker_count,
            switch_count: 0,
            wide_shot_count: 0,
            bypassed: true,
            segments: vec![MulticamCutSegment {
                start_ms: 0,
                end_ms: total_duration_ms,
                target: CameraShotTarget::SingleSpeaker(0),
                audio_lead_ms: 0,
            }],
        });
    }

    let exit_db = cfg.onset_threshold_db - cfg.hysteresis_db.max(0.0);
    let mut gates = vec![SpeakerGate::new(); speaker_count];
    let mut active_indices = Vec::with_capacity(speaker_count);
    let mut current_target = CameraShotTarget::SingleSpeaker(0);
    let mut shot_start_ms: u64 = 0;
    let mut in_wide = false;
    let mut overlap_accum_ms: u64 = 0;
    let mut single_accum_ms: u64 = 0;
    let mut pending_target: Option<CameraShotTarget> = None;
    let mut pending_accum_ms: u64 = 0;
    let mut segments: Vec<MulticamCutSegment> = Vec::new();

    for frame in frames {
        let max_db = frame
            .speaker_db
            .iter()
            .fold(SILENT_FLOOR_DB, |acc, &v| acc.max(sanitize_db(v)));

        active_indices.clear();
        for (idx, (&raw, gate)) in frame.speaker_db.iter().zip(gates.iter_mut()).enumerate() {
            gate.step(sanitize_db(raw), max_db, cfg, exit_db);
            if gate.active {
                active_indices.push(idx);
            }
        }

        if active_indices.len() >= 2 {
            overlap_accum_ms = overlap_accum_ms.saturating_add(cfg.frame_step_ms);
            single_accum_ms = 0;
            if overlap_accum_ms >= cfg.overlap_to_wide_ms {
                in_wide = true;
            }
        } else if active_indices.len() == 1 {
            overlap_accum_ms = 0;
            single_accum_ms = single_accum_ms.saturating_add(cfg.frame_step_ms);
            if in_wide && single_accum_ms >= cfg.single_exit_wide_ms {
                in_wide = false;
            }
        } else {
            overlap_accum_ms = 0;
            single_accum_ms = 0;
        }

        let desired = if in_wide {
            CameraShotTarget::Wide
        } else if active_indices.len() == 1 {
            CameraShotTarget::SingleSpeaker(active_indices[0])
        } else {
            current_target
        };
        if desired == current_target {
            pending_target = None;
            pending_accum_ms = 0;
            continue;
        }

        let cut_time = frame.time_ms.max(shot_start_ms.saturating_add(cfg.frame_step_ms));
        if desired == CameraShotTarget::Wide {
            if frame.time_ms > shot_start_ms {
                segments.push(MulticamCutSegment {
                    start_ms: shot_start_ms,
                    end_ms: cut_time,
                    target: current_target,
                    audio_lead_ms: 0,
                });
                shot_start_ms = cut_time;
            }
            current_target = CameraShotTarget::Wide;
            pending_target = None;
            pending_accum_ms = 0;
            continue;
        }

        if pending_target == Some(desired) {
            pending_accum_ms = pending_accum_ms.saturating_add(cfg.frame_step_ms);
        } else {
            pending_target = Some(desired);
            pending_accum_ms = cfg.frame_step_ms;
        }

        let exiting_wide = current_target == CameraShotTarget::Wide;
        let shot_elapsed = frame.time_ms.saturating_sub(shot_start_ms);
        let remaining_ms = total_duration_ms.saturating_sub(cut_time);
        let backchannel_ok = exiting_wide || pending_accum_ms >= cfg.backchannel_ignore_ms;
        let dwell_ok = exiting_wide
            || (shot_elapsed >= cfg.min_shot_duration_ms
                && remaining_ms >= cfg.min_shot_duration_ms);

        if backchannel_ok && dwell_ok {
            if frame.time_ms > shot_start_ms {
                segments.push(MulticamCutSegment {
                    start_ms: shot_start_ms,
                    end_ms: cut_time,
                    target: current_target,
                    audio_lead_ms: 0,
                });
                shot_start_ms = cut_time;
            }
            current_target = desired;
            pending_target = None;
            pending_accum_ms = 0;
        }
    }

    if shot_start_ms < total_duration_ms || segments.is_empty() {
        segments.push(MulticamCutSegment {
            start_ms: if segments.is_empty() { 0 } else { shot_start_ms },
            end_ms: total_duration_ms,
            target: current_target,
            audio_lead_ms: 0,
        });
    }

    apply_j_cut_offsets(&mut segments, cfg);
    let switch_count = segments.len().saturating_sub(1);
    let wide_shot_count = segments
        .iter()
        .filter(|s| s.target == CameraShotTarget::Wide)
        .count();

    Ok(PodcastMulticamPlan {
        total_duration_ms,
        speaker_count,
        switch_count,
        wide_shot_count,
        bypassed: false,
        segments,
    })
}
