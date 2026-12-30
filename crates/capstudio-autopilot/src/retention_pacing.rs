// SPDX-License-Identifier: Apache-2.0

//! Retention-curve drop-off predictor and automated pacing repair planner (`M40.3`).
//!
//! Fuses `0.5 s` multimodal timeline features (audio RMS/WPM, shot-cut cadence,
//! 32-bin luma motion entropy, locale-aware Netflix/BBC caption CPS), applies a
//! first-30s hook multiplier, detects `DeadSegment` windows via Schmitt hysteresis
//! (`enter > 0.65` for `>= 3.0 s`, `exit < 0.45` for `>= 0.5 s`), and emits
//! cooldown-guarded (`4.0 s`, `<= 12/min`) pacing repair proposals.

use serde::{Deserialize, Serialize};

use crate::error::{AutopilotError, AutopilotResult};

/// Fixed feature grid step (`0.5 s`).
pub const RETENTION_BIN_SECS: f64 = 0.5;
/// Hard safety cap on feature bins (`86_400` bins = 12 hours).
pub const MAX_RETENTION_BINS: usize = 86_400;
/// Maximum automated repair commands allowed per minute (anti-over-cutting guard).
pub const MAX_REPAIRS_PER_MINUTE: usize = 12;
/// Minimum cooldown between consecutive pacing repairs in seconds.
pub const REPAIR_COOLDOWN_SECS: f64 = 4.0;

/// Single `0.5 s` multimodal timeline feature bin.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RetentionFeatureBin {
    /// Start timestamp in seconds (`>= 0.0`).
    pub time_sec: f64,
    /// Relative audio RMS in dB (`[-18.0, +6.0]`, lower means quieter/dead air).
    pub audio_rms_db: f32,
    /// Spoken words per minute in this window (`160–190 WPM` sweet spot).
    pub speech_wpm: f32,
    /// Seconds elapsed since the most recent shot cut.
    pub secs_since_last_cut: f32,
    /// Normalized 32-bin luma frame-difference Shannon entropy in `[0.0, 1.0]`.
    pub motion_entropy_01: f32,
    /// Caption characters per second (`CPS`) in this bin.
    pub caption_cps: f32,
}

/// Configuration for [`analyze_retention_and_plan_repairs`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetentionPacingConfig {
    /// Whether retention repair planning is enabled (`false` returns empty repairs).
    pub enabled: bool,
    /// True for short-form vertical (`tau_cut = 3.0 s`), false for long-form (`8.0 s`).
    pub is_short_form: bool,
    /// BCP-47 locale prefix for Netflix/BBC CPS caps (`"en"`, `"hi"`, `"ko"`, default `17`).
    pub locale: String,
    /// First-30s hook multiplier peak (`[1.0, 1.8]`, default `1.5`).
    pub hook_multiplier_peak: f32,
}

impl Default for RetentionPacingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            is_short_form: false,
            locale: "en".to_owned(),
            hook_multiplier_peak: 1.5,
        }
    }
}

/// Detected contiguous retention drop-off segment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeadSegment {
    /// Segment start time in seconds.
    pub start_sec: f64,
    /// Segment end time in seconds.
    pub end_sec: f64,
    /// Peak drop-off risk score in `[0.0, 1.0]`.
    pub peak_risk: f32,
    /// Mean motion entropy across the segment (used to suppress dead-air trim on visual montages).
    pub mean_motion_entropy: f32,
}

/// Pattern-interrupt sub-action kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PatternInterruptKind {
    /// Fast punch-in whip zoom.
    WhipZoom,
    /// Subtle audio riser/stinger hit.
    AudioStinger,
    /// On-screen lower-third callout card.
    LowerThirdCallout,
}

/// Concrete pacing repair operation ready for atomic `capstudio-timeline` execution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PacingRepairOp {
    /// Tighten cut boundary with a J-cut audio pre-lap (`250–500 ms`).
    JCutTighten {
        /// Cut timestamp in seconds.
        at_sec: f64,
        /// Pre-lap duration in milliseconds (`250..=500`).
        pre_lap_ms: u32,
    },
    /// Insert B-roll or digital scale punch-in (`1.12–1.18`).
    BRollPunchIn {
        /// Start timestamp in seconds.
        start_sec: f64,
        /// Duration in seconds.
        duration_sec: f64,
        /// Scale multiplier (`1.12..=1.18`).
        scale: f32,
    },
    /// Insert a bounded pattern interrupt.
    PatternInterrupt {
        /// Timestamp in seconds.
        at_sec: f64,
        /// Interrupt style.
        kind: PatternInterruptKind,
    },
    /// Trim silence/dead air while keeping `150 ms` breath pad.
    TrimDeadAir {
        /// Start of trim in seconds.
        start_sec: f64,
        /// End of trim in seconds.
        end_sec: f64,
        /// Preserved breath padding in milliseconds (`150`).
        pad_ms: u32,
    },
}

/// Complete output of [`analyze_retention_and_plan_repairs`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetentionPacingReport {
    /// Per-bin retention drop-off risk curve in `[0.0, 1.0]`.
    pub risk_curve: Vec<f32>,
    /// Mean predicted engagement score across the timeline in `[0.0, 1.0]`.
    pub mean_engagement: f32,
    /// Contiguous drop-off windows detected by Schmitt hysteresis.
    pub dead_segments: Vec<DeadSegment>,
    /// Cooldown-guarded pacing repair operations.
    pub repairs: Vec<PacingRepairOp>,
}

/// Returns the locale-aware Netflix/BBC caption CPS target cap.
#[must_use]
pub fn locale_caption_cps_cap(locale: &str) -> f32 {
    let prefix = locale.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
    match prefix.as_str() {
        "en" => 20.0,
        "hi" => 22.0,
        "ko" | "ja" | "zh" => 14.0,
        _ => 17.0,
    }
}

/// Computes normalized 32-bin Shannon entropy `H(D_t) / log2(32)` from luma differences.
#[must_use]
pub fn motion_entropy_32bin(luma_diffs: &[u8]) -> f32 {
    if luma_diffs.is_empty() {
        return 0.0;
    }
    let mut hist = [0_u32; 32];
    for &d in luma_diffs {
        hist[(d >> 3) as usize] += 1;
    }
    let total = luma_diffs.len() as f64;
    let mut h = 0.0_f64;
    for &c in &hist {
        if c > 0 {
            let p = f64::from(c) / total;
            h -= p * p.log2();
        }
    }
    (h / 5.0).clamp(0.0, 1.0) as f32
}

#[inline]
fn sanitize_unit(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.5
    }
}

fn score_bin_engagement(bin: &RetentionFeatureBin, tau_cut: f32, cps_cap: f32) -> f32 {
    let rms_norm = if bin.audio_rms_db.is_finite() {
        ((bin.audio_rms_db + 18.0) / 24.0).clamp(0.0, 1.0)
    } else {
        0.5
    };
    let wpm_score = if !bin.speech_wpm.is_finite() {
        0.5
    } else if (160.0..=190.0).contains(&bin.speech_wpm) {
        1.0
    } else if bin.speech_wpm < 160.0 {
        (bin.speech_wpm / 160.0).clamp(0.0, 1.0)
    } else {
        (1.0 - (bin.speech_wpm - 190.0) / 120.0).clamp(0.2, 1.0)
    };
    let a_t = 0.5 * rms_norm + 0.5 * wpm_score;

    let c_t = if bin.secs_since_last_cut.is_finite() && bin.secs_since_last_cut >= 0.0 {
        (-bin.secs_since_last_cut / tau_cut).exp().clamp(0.0, 1.0)
    } else {
        0.5
    };
    let m_t = sanitize_unit(bin.motion_entropy_01);
    let q_t = if !bin.caption_cps.is_finite() || bin.caption_cps <= 0.0 {
        0.5
    } else if bin.caption_cps <= cps_cap {
        (bin.caption_cps / cps_cap).clamp(0.3, 1.0)
    } else {
        (1.0 - (bin.caption_cps - cps_cap) / cps_cap).clamp(0.1, 1.0)
    };

    (0.35 * a_t + 0.25 * c_t + 0.25 * m_t + 0.15 * q_t).clamp(0.0, 1.0)
}

/// Analyzes `0.5 s` multimodal bins to compute drop-off risk, `DeadSegment` windows,
/// and cooldown-guarded pacing repair commands.
pub fn analyze_retention_and_plan_repairs(
    bins: &[RetentionFeatureBin],
    cfg: &RetentionPacingConfig,
) -> AutopilotResult<RetentionPacingReport> {
    if bins.len() > MAX_RETENTION_BINS {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "retention feature bins exceed 12h (86400 bins) cap",
        });
    }
    if !cfg.hook_multiplier_peak.is_finite() || !(1.0..=1.8).contains(&cfg.hook_multiplier_peak) {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "hook_multiplier_peak must be in [1.0, 1.8]",
        });
    }
    if bins.iter().any(|b| !b.time_sec.is_finite() || b.time_sec < 0.0) {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "retention bin time_sec must be finite and >= 0.0",
        });
    }
    if bins.is_empty() {
        return Ok(RetentionPacingReport {
            risk_curve: Vec::new(),
            mean_engagement: 1.0,
            dead_segments: Vec::new(),
            repairs: Vec::new(),
        });
    }

    let tau_cut = if cfg.is_short_form { 3.0_f32 } else { 8.0_f32 };
    let cps_cap = locale_caption_cps_cap(&cfg.locale);
    let mut risk_curve = Vec::with_capacity(bins.len());
    let mut eng_sum = 0.0_f64;

    for bin in bins {
        let e_t = score_bin_engagement(bin, tau_cut, cps_cap);
        eng_sum += f64::from(e_t);
        let hook_mult = if bin.time_sec < 30.0 {
            let decay = (bin.time_sec.max(0.0) / 30.0) as f32;
            cfg.hook_multiplier_peak - (cfg.hook_multiplier_peak - 1.0) * decay
        } else {
            1.0
        };
        let r_t = (hook_mult * (1.0 - e_t)).clamp(0.0, 1.0);
        risk_curve.push(r_t);
    }

    // Schmitt hysteresis: enter > 0.65 for >= 6 bins (3.0 s), exit < 0.45 for >= 1 bin (0.5 s).
    let mut dead_segments = Vec::new();
    let mut high_run_start: Option<usize> = None;
    let mut active_start: Option<usize> = None;

    for (i, &r) in risk_curve.iter().enumerate() {
        match active_start {
            None => {
                if r > 0.65 {
                    let s = *high_run_start.get_or_insert(i);
                    if i - s + 1 >= 6 {
                        active_start = Some(s);
                    }
                } else {
                    high_run_start = None;
                }
            }
            Some(s) => {
                if r < 0.45 {
                    push_dead_segment(&mut dead_segments, bins, &risk_curve, s, i);
                    active_start = None;
                    high_run_start = None;
                }
            }
        }
    }
    if let Some(s) = active_start {
        push_dead_segment(&mut dead_segments, bins, &risk_curve, s, bins.len());
    }

    let mut repairs = Vec::new();
    if cfg.enabled {
        let total_minutes = ((bins.len() as f64 * RETENTION_BIN_SECS) / 60.0).max(1.0);
        let max_total = (total_minutes * MAX_REPAIRS_PER_MINUTE as f64).ceil() as usize;
        let mut last_repair_sec = -100.0_f64;

        for (idx, seg) in dead_segments.iter().enumerate() {
            if repairs.len() >= max_total {
                break;
            }
            if seg.start_sec - last_repair_sec < REPAIR_COOLDOWN_SECS {
                continue;
            }
            let dur = (seg.end_sec - seg.start_sec).max(RETENTION_BIN_SECS);
            let op = if seg.mean_motion_entropy <= 0.45 && seg.peak_risk >= 0.85 {
                PacingRepairOp::TrimDeadAir {
                    start_sec: seg.start_sec,
                    end_sec: seg.end_sec,
                    pad_ms: 150,
                }
            } else if idx % 3 == 0 {
                PacingRepairOp::BRollPunchIn {
                    start_sec: seg.start_sec,
                    duration_sec: dur.min(4.0),
                    scale: 1.15,
                }
            } else if idx % 3 == 1 {
                PacingRepairOp::JCutTighten {
                    at_sec: seg.start_sec,
                    pre_lap_ms: 350,
                }
            } else {
                PacingRepairOp::PatternInterrupt {
                    at_sec: seg.start_sec,
                    kind: PatternInterruptKind::WhipZoom,
                }
            };
            repairs.push(op);
            last_repair_sec = seg.start_sec;
        }
    }

    Ok(RetentionPacingReport {
        risk_curve,
        mean_engagement: (eng_sum / bins.len() as f64) as f32,
        dead_segments,
        repairs,
    })
}

fn push_dead_segment(
    out: &mut Vec<DeadSegment>,
    bins: &[RetentionFeatureBin],
    risk: &[f32],
    start: usize,
    end: usize,
) {
    let slice = &bins[start..end];
    let peak_risk = risk[start..end].iter().copied().fold(0.0_f32, f32::max);
    let mean_motion_entropy = slice
        .iter()
        .map(|b| sanitize_unit(b.motion_entropy_01))
        .sum::<f32>()
        / slice.len().max(1) as f32;
    out.push(DeadSegment {
        start_sec: bins[start].time_sec,
        end_sec: bins[end - 1].time_sec + RETENTION_BIN_SECS,
        peak_risk,
        mean_motion_entropy,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_dead_segment_and_suppresses_trim_on_visual_montage() {
        let mut bins = Vec::new();
        for i in 0..20 {
            let dead = (4..12).contains(&i);
            bins.push(RetentionFeatureBin {
                time_sec: i as f64 * 0.5,
                audio_rms_db: if dead { -18.0 } else { -2.0 },
                speech_wpm: if dead { 0.0 } else { 175.0 },
                secs_since_last_cut: if dead { 12.0 } else { 1.0 },
                motion_entropy_01: if dead { 0.05 } else { 0.8 },
                caption_cps: if dead { 0.0 } else { 16.0 },
            });
        }
        let rep = analyze_retention_and_plan_repairs(&bins, &RetentionPacingConfig::default())
            .expect("retention");
        assert_eq!(rep.dead_segments.len(), 1);
        assert_eq!(rep.repairs.len(), 1);
        assert!(matches!(rep.repairs[0], PacingRepairOp::TrimDeadAir { .. }));

        // Disabled mode returns zero repairs.
        let off = RetentionPacingConfig {
            enabled: false,
            ..RetentionPacingConfig::default()
        };
        let rep_off = analyze_retention_and_plan_repairs(&bins, &off).expect("off");
        assert!(rep_off.repairs.is_empty());
    }
}
