// SPDX-License-Identifier: Apache-2.0

//! Beat-synchronous exact-duration music retargeting (`M38.3`, `#149`).
//!
//! Solves constrained bar-phase-locked DP pathfinding over a 12-bin chroma +
//! 13-MFCC + RMS self-similarity matrix while preserving intro/outro anchors,
//! splicing seams via equal-power zero-crossing crossfades and bounded `±3%`
//! residual time-stretch.

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};
pub use crate::music_retarget_dsp::{compute_beat_similarity_matrix, extract_beat_features};
use crate::music_retarget_dsp::{find_zero_crossing_offset, resample_linear};

/// Maximum supported beats in a single retargeting pass.
pub const MAX_RETARGET_BEATS: usize = 4096;
/// Maximum permitted residual time-stretch percentage (`±3%`).
pub const MAX_RESIDUAL_STRETCH_PCT: f64 = 3.0;
/// Number of pitch-class chroma bins.
pub const CHROMA_BINS: usize = 12;
/// Number of MFCC cepstral coefficients.
pub const MFCC_BINS: usize = 13;

/// Per-beat acoustic feature vector used to construct the SSM.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BeatFeatureVector {
    /// Zero-based beat index in the source audio.
    pub beat_index: usize,
    /// Inclusive start sample index in source PCM.
    pub start_sample: usize,
    /// Exclusive end sample index in source PCM.
    pub end_sample: usize,
    /// Musical bar phase (`beat_index % beats_per_bar`).
    pub bar_phase: usize,
    /// L2-normalized 12-bin pitch-class chroma vector.
    pub chroma: [f32; CHROMA_BINS],
    /// 13-bin DCT-II log-mel MFCC vector.
    pub mfcc: [f32; MFCC_BINS],
    /// Root-mean-square amplitude of the beat span.
    pub rms: f32,
}

/// Configuration for beat-synchronous music retargeting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MusicRetargetConfig {
    /// Audio sample rate in Hz (`8_000..=384_000`).
    pub sample_rate: u32,
    /// Beats per musical bar (typically `4`, bounded `1..=12`).
    pub beats_per_bar: usize,
    /// Desired exact output duration in seconds.
    pub target_duration_secs: f64,
    /// Leading intro beats locked sequentially at the start.
    pub preserve_intro_beats: usize,
    /// Trailing outro beats locked sequentially at the end.
    pub preserve_outro_beats: usize,
    /// Equal-power crossfade length in milliseconds at splice points.
    pub crossfade_ms: f64,
    /// Bounded residual stretch tolerance in percent (`0.0..=3.0`).
    pub max_residual_stretch_pct: f64,
    /// Minimum jump stride in beats for non-sequential splices.
    pub min_jump_distance_beats: usize,
}

impl Default for MusicRetargetConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48_000,
            beats_per_bar: 4,
            target_duration_secs: 15.0,
            preserve_intro_beats: 2,
            preserve_outro_beats: 2,
            crossfade_ms: 24.0,
            max_residual_stretch_pct: MAX_RESIDUAL_STRETCH_PCT,
            min_jump_distance_beats: 2,
        }
    }
}

impl MusicRetargetConfig {
    /// Validates retargeting parameters fail-closed.
    pub fn validate(&self) -> AudioResult<()> {
        if !(8_000..=384_000).contains(&self.sample_rate) {
            return Err(AudioError::InvalidSampleRate(self.sample_rate));
        }
        if !(1..=12).contains(&self.beats_per_bar) {
            return Err(AudioError::InvalidArgument(
                "beats_per_bar must be in 1..=12".into(),
            ));
        }
        if !self.target_duration_secs.is_finite() || self.target_duration_secs <= 0.1 {
            return Err(AudioError::InvalidArgument(
                "target_duration_secs must be finite and > 0.1".into(),
            ));
        }
        if !self.crossfade_ms.is_finite() || !(0.0..=250.0).contains(&self.crossfade_ms) {
            return Err(AudioError::InvalidArgument(
                "crossfade_ms must be finite in 0..=250".into(),
            ));
        }
        if !self.max_residual_stretch_pct.is_finite()
            || !(0.0..=MAX_RESIDUAL_STRETCH_PCT).contains(&self.max_residual_stretch_pct)
        {
            return Err(AudioError::InvalidArgument(
                "max_residual_stretch_pct must be finite in 0.0..=3.0".into(),
            ));
        }
        Ok(())
    }
}

/// Metadata describing a single non-sequential beat splice point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MusicSplicePoint {
    /// Source beat index immediately preceding the jump.
    pub from_beat: usize,
    /// Destination beat index jumped to.
    pub to_beat: usize,
    /// Self-similarity score `[0.0, 1.0]` across the seam.
    pub similarity: f32,
    /// Crossfade length in samples.
    pub crossfade_samples: usize,
    /// Zero-crossing snap offset applied in samples.
    pub zero_crossing_offset: usize,
}

/// Contiguous source beat run emitted in the remixed arrangement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MusicRemixSegment {
    /// Inclusive first beat index of the contiguous run.
    pub start_beat: usize,
    /// Exclusive end beat index of the contiguous run.
    pub end_beat: usize,
    /// Inclusive start sample index in the source audio.
    pub source_start_sample: usize,
    /// Exclusive end sample index in the source audio.
    pub source_end_sample: usize,
}

/// Deterministic retargeting plan produced by constrained DP pathfinding.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MusicRetargetPlan {
    /// Ordered sequence of source beat indices forming the remix.
    pub selected_beats: Vec<usize>,
    /// Coalesced contiguous source runs.
    pub segments: Vec<MusicRemixSegment>,
    /// Non-sequential bar-phase-locked splice points.
    pub splices: Vec<MusicSplicePoint>,
    /// Unstretched stitched duration in seconds.
    pub raw_duration_secs: f64,
    /// Requested exact target duration in seconds.
    pub target_duration_secs: f64,
    /// Bounded residual stretch ratio applied (`target / raw`, clamped to `±3%`).
    pub residual_stretch_ratio: f64,
    /// Mean SSM similarity across all splice seams (`1.0` if no jumps needed).
    pub mean_seam_similarity: f32,
    /// Whether the intro anchor was preserved verbatim.
    pub intro_preserved: bool,
    /// Whether the outro anchor was preserved verbatim.
    pub outro_preserved: bool,
}

/// Complete retargeting output containing the plan and rendered mono PCM.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MusicRetargetResult {
    /// Computed beat path, segments, splices, and stretch telemetry.
    pub plan: MusicRetargetPlan,
    /// Rendered exact-duration mono PCM buffer.
    pub pcm: Vec<f32>,
}

/// Solves constrained bar-phase-locked DP pathfinding for exact target duration.
pub fn plan_music_retarget(
    features: &[BeatFeatureVector],
    config: &MusicRetargetConfig,
) -> AudioResult<MusicRetargetPlan> {
    config.validate()?;
    let n = features.len();
    if !(4..=MAX_RETARGET_BEATS).contains(&n) {
        return Err(AudioError::InvalidArgument(format!(
            "beat count {n} must be within 4..={MAX_RETARGET_BEATS}"
        )));
    }
    let intro = config.preserve_intro_beats.min(n / 2);
    let outro = config.preserve_outro_beats.min(n.saturating_sub(intro));
    if features.iter().any(|f| f.end_sample < f.start_sample) {
        return Err(AudioError::InvalidArgument(
            "beat feature end_sample must be >= start_sample".into(),
        ));
    }
    let total_samples: usize = features
        .iter()
        .map(|f| f.end_sample.saturating_sub(f.start_sample))
        .sum();
    if total_samples == 0 {
        return Err(AudioError::InvalidArgument("beat features must span > 0 samples".into()));
    }
    let mean_beat_secs = (total_samples as f64 / f64::from(config.sample_rate)) / n as f64;
    let min_beats = (intro + outro).max(2);
    let target_beats = ((config.target_duration_secs / mean_beat_secs).round() as usize)
        .max(min_beats)
        .min(MAX_RETARGET_BEATS);

    let ssm = compute_beat_similarity_matrix(features);
    let selected_beats = solve_beat_dp(features, &ssm, target_beats, intro, outro, config);
    let (segments, splices) = build_segments_and_splices(&selected_beats, features, &ssm, config);

    let raw_samples: usize = selected_beats
        .iter()
        .map(|&b| features[b].end_sample.saturating_sub(features[b].start_sample))
        .sum();
    let raw_duration_secs = raw_samples as f64 / f64::from(config.sample_rate);
    let max_delta = config.max_residual_stretch_pct / 100.0;
    let raw_ratio = if raw_duration_secs > 1e-6 {
        config.target_duration_secs / raw_duration_secs
    } else {
        1.0
    };
    let residual_stretch_ratio = raw_ratio.clamp(1.0 - max_delta, 1.0 + max_delta);

    let mean_seam_similarity = if splices.is_empty() {
        1.0
    } else {
        splices.iter().map(|s| s.similarity).sum::<f32>() / splices.len() as f32
    };
    let intro_preserved =
        selected_beats.len() >= intro && (0..intro).all(|i| selected_beats[i] == i);
    let outro_preserved = selected_beats.len() >= outro
        && (0..outro).all(|k| selected_beats[selected_beats.len() - outro + k] == n - outro + k);

    Ok(MusicRetargetPlan {
        selected_beats,
        segments,
        splices,
        raw_duration_secs,
        target_duration_secs: config.target_duration_secs,
        residual_stretch_ratio,
        mean_seam_similarity,
        intro_preserved,
        outro_preserved,
    })
}

/// Renders beat-retargeted mono PCM using equal-power zero-crossing crossfades
/// and bounded `±3%` residual duration adjustment.
pub fn render_retargeted_music(
    mono: &[f32],
    beat_samples: &[usize],
    config: &MusicRetargetConfig,
) -> AudioResult<MusicRetargetResult> {
    let features =
        extract_beat_features(mono, beat_samples, config.sample_rate, config.beats_per_bar)?;
    let mut plan = plan_music_retarget(&features, config)?;
    let xfade_target =
        ((config.crossfade_ms * 0.001) * f64::from(config.sample_rate)).round() as usize;

    let mut stitched: Vec<f32> = Vec::new();
    for (seg_idx, seg) in plan.segments.iter().enumerate() {
        let end = seg.source_end_sample.min(mono.len());
        let mut start = seg.source_start_sample.min(end);
        if seg_idx == 0 {
            stitched.extend_from_slice(&mono[start..end]);
            continue;
        }
        let zc_offset = find_zero_crossing_offset(mono, start, 64);
        start = (start + zc_offset).min(end);
        let seg_slice = &mono[start..end];
        let xfade = xfade_target.min(stitched.len() / 2).min(seg_slice.len() / 2);
        if let Some(splice) = plan.splices.get_mut(seg_idx - 1) {
            splice.crossfade_samples = xfade;
            splice.zero_crossing_offset = zc_offset;
        }
        if xfade > 0 {
            let tail_start = stitched.len() - xfade;
            for i in 0..xfade {
                let t = (i as f64 + 0.5) / xfade as f64;
                let fade_out = (t * PI * 0.5).cos() as f32;
                let fade_in = (t * PI * 0.5).sin() as f32;
                stitched[tail_start + i] =
                    stitched[tail_start + i] * fade_out + seg_slice[i] * fade_in;
            }
            stitched.extend_from_slice(&seg_slice[xfade..]);
        } else {
            stitched.extend_from_slice(seg_slice);
        }
    }

    let target_samples =
        ((config.target_duration_secs * f64::from(config.sample_rate)).round() as usize).max(1);
    let max_delta = config.max_residual_stretch_pct / 100.0;
    let actual_ratio = if !stitched.is_empty() {
        (target_samples as f64 / stitched.len() as f64).clamp(1.0 - max_delta, 1.0 + max_delta)
    } else {
        1.0
    };
    plan.residual_stretch_ratio = actual_ratio;
    let out_len = ((stitched.len() as f64 * actual_ratio).round() as usize).max(1);
    let pcm = resample_linear(&stitched, out_len);

    Ok(MusicRetargetResult { plan, pcm })
}

fn solve_beat_dp(
    features: &[BeatFeatureVector],
    ssm: &[Vec<f32>],
    target_beats: usize,
    intro: usize,
    outro: usize,
    config: &MusicRetargetConfig,
) -> Vec<usize> {
    let n = features.len();
    let mid_steps = target_beats.saturating_sub(outro);
    let outro_start = n.saturating_sub(outro);
    if mid_steps <= intro || outro_start == 0 {
        let mut fallback: Vec<usize> = (0..intro).collect();
        for k in 0..outro {
            fallback.push(outro_start + k);
        }
        return fallback;
    }

    let inf = f64::INFINITY;
    let mut dp = vec![vec![inf; n]; mid_steps];
    let mut prev = vec![vec![usize::MAX; n]; mid_steps];
    let start_step = intro.saturating_sub(1);
    let start_beat = intro.saturating_sub(1);
    dp[start_step][start_beat] = 0.0;

    for step in (start_step + 1)..mid_steps {
        for b in 0..n {
            let base = dp[step - 1][b];
            if !base.is_finite() {
                continue;
            }
            if b + 1 < n && base < dp[step][b + 1] {
                dp[step][b + 1] = base;
                prev[step][b + 1] = b;
            }
            let expected_phase = (features[b].bar_phase + 1) % config.beats_per_bar;
            for (j, feat_j) in features.iter().enumerate() {
                if feat_j.bar_phase != expected_phase
                    || j == b + 1
                    || j.abs_diff(b + 1) < config.min_jump_distance_beats
                {
                    continue;
                }
                let seam_sim = f64::from(ssm[b][j.saturating_sub(1)]);
                let cost = base + 0.35 + (1.0 - seam_sim);
                if cost < dp[step][j] {
                    dp[step][j] = cost;
                    prev[step][j] = b;
                }
            }
        }
    }

    let last_step = mid_steps - 1;
    let mut best_end = (0..n)
        .min_by(|&a, &b_idx| {
            let ca = dp[last_step][a] + outro_transition_cost(a, outro_start, features, ssm);
            let cb = dp[last_step][b_idx] + outro_transition_cost(b_idx, outro_start, features, ssm);
            ca.total_cmp(&cb)
        })
        .unwrap_or(start_beat);
    if !dp[last_step][best_end].is_finite() {
        best_end = start_beat;
    }

    let mut path = vec![0usize; mid_steps];
    for (i, slot) in path.iter_mut().enumerate().take(intro) {
        *slot = i;
    }
    let mut cur = best_end;
    for step in (start_step..mid_steps).rev() {
        path[step] = cur;
        if step > start_step && prev[step][cur] != usize::MAX {
            cur = prev[step][cur];
        }
    }
    for k in 0..outro {
        path.push(outro_start + k);
    }
    path
}

fn outro_transition_cost(
    last_mid: usize,
    outro_start: usize,
    features: &[BeatFeatureVector],
    ssm: &[Vec<f32>],
) -> f64 {
    if last_mid + 1 == outro_start {
        return 0.0;
    }
    let sim = f64::from(ssm[last_mid][outro_start.saturating_sub(1)]);
    let phase_pen =
        if (features[last_mid].bar_phase + 1) % 4 == features[outro_start].bar_phase % 4 {
            0.0
        } else {
            0.5
        };
    0.35 + (1.0 - sim) + phase_pen
}

fn build_segments_and_splices(
    selected: &[usize],
    features: &[BeatFeatureVector],
    ssm: &[Vec<f32>],
    config: &MusicRetargetConfig,
) -> (Vec<MusicRemixSegment>, Vec<MusicSplicePoint>) {
    let mut segments = Vec::new();
    let mut splices = Vec::new();
    if selected.is_empty() {
        return (segments, splices);
    }
    let xfade_samples =
        ((config.crossfade_ms * 0.001) * f64::from(config.sample_rate)).round() as usize;
    let mut seg_start = selected[0];
    let mut seg_prev = selected[0];

    for &b in selected.iter().skip(1) {
        if b == seg_prev + 1 {
            seg_prev = b;
        } else {
            segments.push(MusicRemixSegment {
                start_beat: seg_start,
                end_beat: seg_prev + 1,
                source_start_sample: features[seg_start].start_sample,
                source_end_sample: features[seg_prev].end_sample,
            });
            splices.push(MusicSplicePoint {
                from_beat: seg_prev,
                to_beat: b,
                similarity: ssm[seg_prev][b.saturating_sub(1)],
                crossfade_samples: xfade_samples,
                zero_crossing_offset: 0,
            });
            seg_start = b;
            seg_prev = b;
        }
    }
    segments.push(MusicRemixSegment {
        start_beat: seg_start,
        end_beat: seg_prev + 1,
        source_start_sample: features[seg_start].start_sample,
        source_end_sample: features[seg_prev].end_sample,
    });
    (segments, splices)
}
