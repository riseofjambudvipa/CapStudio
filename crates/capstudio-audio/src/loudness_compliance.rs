// SPDX-License-Identifier: Apache-2.0

//! Broadcast Loudness Compliance Engine (M21.2):
//! - ITU-R BS.1770-5 (11/2023) K-weighted integrated loudness & true-peak metering
//! - EBU R 128 v5.0 / Tech 3341–3342 (`-23.0 LUFS`, `-1.0 dBTP`, R 128 s1 `-18.0 LUFS` short-term max, LRA)
//! - ATSC A/85:2026-07 (`-24.0 LKFS ±2.0 LU`, `-2.0 dBTP`, optional dialogue-gated LKFS spans)
//! - Creator streaming presets (YouTube `-14.0 LUFS`, Podcast `-16.0 LUFS`)
//! - Strict fail-closed NaN/±Inf rejection and JSON-safe `-120.0` digital silence sentinel

use ebur128::{EbuR128, Mode};
use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};
use crate::loudness::validate_interleaved_buffer;

/// JSON-safe floor sentinel used instead of `-inf` when audio is digitally silent.
pub const SILENCE_LUFS_SENTINEL: f64 = -120.0;

/// Minimum program duration (60 seconds) for a statistically stable EBU Tech 3342 LRA reading.
pub const MIN_STABLE_LRA_DURATION_MS: u64 = 60_000;

/// Maximum dialogue spans accepted in a single compliance audit call.
pub const MAX_DIALOGUE_SPANS: usize = 4_096;

/// Target broadcast or streaming loudness compliance standard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BroadcastLoudnessProfile {
    /// EBU R 128 broadcast standard (`-23.0 LUFS ±0.5 LU`, `-1.0 dBTP` ceiling).
    EbuR128Broadcast,
    /// EBU R 128 s1 short-form / commercial (`-23.0 LUFS ±1.0 LU`, `-1.0 dBTP`, `-18.0 LUFS` 3s max).
    EbuR128ShortForm,
    /// ATSC A/85:2026-07 broadcast standard (`-24.0 LKFS ±2.0 LU`, `-2.0 dBTP`, dialogue-gated when spans exist).
    AtscA85Broadcast,
    /// YouTube / creator streaming target (`-14.0 LUFS ±1.0 LU`, `-1.0 dBTP`).
    YouTubeStreaming,
    /// Podcast / spoken-word delivery target (`-16.0 LUFS ±1.0 LU`, `-1.0 dBTP`).
    PodcastVoice,
}

/// Numeric compliance limits for a [`BroadcastLoudnessProfile`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BroadcastProfileSpec {
    /// Target integrated (or dialogue-gated) loudness in LUFS/LKFS.
    pub target_lufs: f64,
    /// Symmetric tolerance window in LU (`±tolerance_lu`).
    pub tolerance_lu: f64,
    /// Maximum permitted true peak in dBTP.
    pub max_true_peak_dbtp: f64,
    /// Optional 3-second maximum short-term loudness cap in LUFS (EBU R 128 s1).
    pub max_short_term_lufs: Option<f64>,
    /// Whether dialogue-gated LKFS governs compliance when dialogue spans are supplied.
    pub prefers_dialogue_gating: bool,
}

impl BroadcastLoudnessProfile {
    /// Returns the normative specification limits for this profile.
    #[must_use]
    pub const fn spec(self) -> BroadcastProfileSpec {
        let (target_lufs, tolerance_lu, max_true_peak_dbtp, max_short_term_lufs, prefers_dialogue_gating) =
            match self {
                Self::EbuR128Broadcast => (-23.0, 0.5, -1.0, None, false),
                Self::EbuR128ShortForm => (-23.0, 1.0, -1.0, Some(-18.0), false),
                Self::AtscA85Broadcast => (-24.0, 2.0, -2.0, None, true),
                Self::YouTubeStreaming => (-14.0, 1.0, -1.0, None, false),
                Self::PodcastVoice => (-16.0, 1.0, -1.0, None, false),
            };
        BroadcastProfileSpec {
            target_lufs,
            tolerance_lu,
            max_true_peak_dbtp,
            max_short_term_lufs,
            prefers_dialogue_gating,
        }
    }
}

/// Time span in milliseconds marking speech/dialogue for ATSC A/85 dialogue-gated LKFS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogueSpanMs {
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds (must be strictly greater than `start_ms`).
    pub end_ms: u64,
}

/// Configuration for [`audit_broadcast_loudness`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoudnessComplianceConfig {
    /// Target broadcast or streaming standard to audit against.
    pub profile: BroadcastLoudnessProfile,
    /// Optional speech/dialogue spans for ATSC A/85 dialogue-gated LKFS measurement.
    #[serde(default)]
    pub dialogue_spans_ms: Vec<DialogueSpanMs>,
}

impl Default for LoudnessComplianceConfig {
    fn default() -> Self {
        Self {
            profile: BroadcastLoudnessProfile::EbuR128Broadcast,
            dialogue_spans_ms: Vec::new(),
        }
    }
}

/// Category of loudness compliance violation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoudnessViolationKind {
    /// Buffer is digitally silent (no measurable program loudness).
    DigitalSilence,
    /// Governing loudness exceeds `target_lufs + tolerance_lu`.
    IntegratedTooLoud,
    /// Governing loudness falls below `target_lufs - tolerance_lu`.
    IntegratedTooQuiet,
    /// True peak exceeds profile `max_true_peak_dbtp`.
    TruePeakExceeded,
    /// Maximum 3-second short-term loudness exceeds profile cap (e.g., EBU R 128 s1 `-18.0 LUFS`).
    ShortTermMaxExceeded,
}

/// Concrete compliance breach with measured vs. permitted values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LoudnessViolation {
    /// Violation classification.
    pub kind: LoudnessViolationKind,
    /// Measured metric value (finite JSON-safe number).
    pub measured: f64,
    /// Normative profile limit that was breached.
    pub limit: f64,
}

/// Full broadcast loudness compliance report (100% finite JSON-safe fields).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LoudnessComplianceReport {
    /// Audited compliance profile.
    pub profile: BroadcastLoudnessProfile,
    /// Normative profile specification applied.
    pub spec: BroadcastProfileSpec,
    /// Total audio duration in milliseconds.
    pub duration_ms: u64,
    /// True if all profile rules passed with zero violations.
    pub compliant: bool,
    /// True if the input buffer is digitally silent.
    pub is_silent: bool,
    /// Program integrated loudness in LUFS (`-120.0` when silent).
    pub integrated_lufs: f64,
    /// Optional dialogue-gated LKFS over merged `dialogue_spans_ms`.
    pub dialogue_gated_lkfs: Option<f64>,
    /// Governing loudness used for compliance evaluation (dialogue-gated for ATSC A/85 when present).
    pub governing_loudness_lufs: f64,
    /// Maximum 3-second short-term loudness in LUFS (`-120.0` when silent or `< 3s` uninitialized).
    pub max_short_term_lufs: f64,
    /// Maximum 400 ms momentary loudness in LUFS (`-120.0` when silent).
    pub max_momentary_lufs: f64,
    /// Loudness Range (LRA, `P95 - P10` with `-70 LUFS` abs / `-20 LU` rel gate) in LU.
    pub lra_lu: f64,
    /// True when program duration is `< 60 s` (EBU Tech 3342 stability warning).
    pub lra_unstable: bool,
    /// Maximum inter-sample true peak across all channels in dBTP (`-120.0` when silent).
    pub true_peak_dbtp: f64,
    /// Maximum sample peak across all channels in dBFS (`-120.0` when silent).
    pub sample_peak_dbfs: f64,
    /// Peak-safe linear gain delta in dB toward `spec.target_lufs` without breaching `max_true_peak_dbtp`.
    pub recommended_gain_db: f64,
    /// Ordered list of compliance violations (empty iff `compliant == true`).
    pub violations: Vec<LoudnessViolation>,
}

/// Audits interleaved `f32` PCM against ITU-R BS.1770-5 / EBU R 128 / ATSC A/85 compliance limits.
pub fn audit_broadcast_loudness(
    samples: &[f32],
    channels: u32,
    sample_rate: u32,
    config: &LoudnessComplianceConfig,
) -> AudioResult<LoudnessComplianceReport> {
    validate_interleaved_buffer(samples, channels, sample_rate)?;
    if samples.iter().any(|s| !s.is_finite()) {
        return Err(AudioError::InvalidArgument(
            "audio samples must be finite (no NaN or Inf)".to_string(),
        ));
    }

    let ch = channels as usize;
    let total_frames = samples.len() / ch;
    let duration_ms = ((total_frames as u128 * 1_000) / u128::from(sample_rate)) as u64;
    let merged_spans = validate_and_merge_spans(&config.dialogue_spans_ms, duration_ms)?;

    let mode = Mode::I | Mode::S | Mode::M | Mode::LRA | Mode::TRUE_PEAK | Mode::SAMPLE_PEAK;
    let mut meter = EbuR128::new(channels, sample_rate, mode)
        .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;

    let hop_frames = (sample_rate as usize / 10).max(1);
    let mut max_short_term_raw = f64::NEG_INFINITY;
    let mut max_momentary_raw = f64::NEG_INFINITY;

    let mut frame_offset = 0usize;
    while frame_offset < total_frames {
        let end_frame = (frame_offset + hop_frames).min(total_frames);
        let slice = &samples[frame_offset * ch..end_frame * ch];
        meter
            .add_frames_f32(slice)
            .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;

        if let Ok(st) = meter.loudness_shortterm()
            && st.is_finite()
            && st > max_short_term_raw
        {
            max_short_term_raw = st;
        }
        if let Ok(mom) = meter.loudness_momentary()
            && mom.is_finite()
            && mom > max_momentary_raw
        {
            max_momentary_raw = mom;
        }
        frame_offset = end_frame;
    }

    let raw_integrated = meter
        .loudness_global()
        .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;
    let raw_lra = meter
        .loudness_range()
        .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;

    let mut max_true_peak_lin = 0.0_f64;
    let mut max_sample_peak_lin = 0.0_f64;
    for c in 0..channels {
        let tp = meter
            .true_peak(c)
            .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;
        let sp = meter
            .sample_peak(c)
            .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;
        if tp.is_finite() {
            max_true_peak_lin = max_true_peak_lin.max(tp);
        }
        if sp.is_finite() {
            max_sample_peak_lin = max_sample_peak_lin.max(sp);
        }
    }

    let is_silent = !raw_integrated.is_finite()
        || raw_integrated <= SILENCE_LUFS_SENTINEL
        || max_sample_peak_lin <= 0.0;

    let dialogue_gated_lkfs = if merged_spans.is_empty() {
        None
    } else {
        Some(measure_dialogue_gated_lkfs(
            samples,
            channels,
            sample_rate,
            &merged_spans,
        )?)
    };

    let spec = config.profile.spec();
    let lra_unstable = duration_ms < MIN_STABLE_LRA_DURATION_MS;

    if is_silent {
        return Ok(LoudnessComplianceReport {
            profile: config.profile,
            spec,
            duration_ms,
            compliant: false,
            is_silent: true,
            integrated_lufs: SILENCE_LUFS_SENTINEL,
            dialogue_gated_lkfs,
            governing_loudness_lufs: SILENCE_LUFS_SENTINEL,
            max_short_term_lufs: SILENCE_LUFS_SENTINEL,
            max_momentary_lufs: SILENCE_LUFS_SENTINEL,
            lra_lu: 0.0,
            lra_unstable,
            true_peak_dbtp: SILENCE_LUFS_SENTINEL,
            sample_peak_dbfs: SILENCE_LUFS_SENTINEL,
            recommended_gain_db: 0.0,
            violations: vec![LoudnessViolation {
                kind: LoudnessViolationKind::DigitalSilence,
                measured: SILENCE_LUFS_SENTINEL,
                limit: spec.target_lufs - spec.tolerance_lu,
            }],
        });
    }

    let integrated_lufs = sanitize_lufs(raw_integrated);
    let max_short_term_lufs = sanitize_lufs(max_short_term_raw);
    let max_momentary_lufs = sanitize_lufs(max_momentary_raw);
    let true_peak_dbtp = sanitize_linear_to_db(max_true_peak_lin);
    let sample_peak_dbfs = sanitize_linear_to_db(max_sample_peak_lin);
    let lra_lu = if raw_lra.is_finite() && raw_lra >= 0.0 {
        raw_lra
    } else {
        0.0
    };

    let governing_loudness_lufs = if spec.prefers_dialogue_gating {
        match dialogue_gated_lkfs {
            Some(val) if val > SILENCE_LUFS_SENTINEL => val,
            _ => integrated_lufs,
        }
    } else {
        integrated_lufs
    };

    let mut violations = Vec::new();
    let max_allowed = spec.target_lufs + spec.tolerance_lu;
    let min_allowed = spec.target_lufs - spec.tolerance_lu;

    if governing_loudness_lufs > max_allowed {
        violations.push(LoudnessViolation {
            kind: LoudnessViolationKind::IntegratedTooLoud,
            measured: governing_loudness_lufs,
            limit: max_allowed,
        });
    } else if governing_loudness_lufs < min_allowed {
        violations.push(LoudnessViolation {
            kind: LoudnessViolationKind::IntegratedTooQuiet,
            measured: governing_loudness_lufs,
            limit: min_allowed,
        });
    }

    if true_peak_dbtp > spec.max_true_peak_dbtp {
        violations.push(LoudnessViolation {
            kind: LoudnessViolationKind::TruePeakExceeded,
            measured: true_peak_dbtp,
            limit: spec.max_true_peak_dbtp,
        });
    }

    if let Some(st_limit) = spec.max_short_term_lufs
        && max_short_term_lufs > SILENCE_LUFS_SENTINEL
        && max_short_term_lufs > st_limit
    {
        violations.push(LoudnessViolation {
            kind: LoudnessViolationKind::ShortTermMaxExceeded,
            measured: max_short_term_lufs,
            limit: st_limit,
        });
    }

    let raw_gain = spec.target_lufs - governing_loudness_lufs;
    let max_safe_gain = spec.max_true_peak_dbtp - true_peak_dbtp;
    let recommended_gain_db = raw_gain.min(max_safe_gain);

    Ok(LoudnessComplianceReport {
        profile: config.profile,
        spec,
        duration_ms,
        compliant: violations.is_empty(),
        is_silent: false,
        integrated_lufs,
        dialogue_gated_lkfs,
        governing_loudness_lufs,
        max_short_term_lufs,
        max_momentary_lufs,
        lra_lu,
        lra_unstable,
        true_peak_dbtp,
        sample_peak_dbfs,
        recommended_gain_db,
        violations,
    })
}

fn validate_and_merge_spans(
    spans: &[DialogueSpanMs],
    duration_ms: u64,
) -> AudioResult<Vec<DialogueSpanMs>> {
    if spans.len() > MAX_DIALOGUE_SPANS {
        return Err(AudioError::InvalidArgument(format!(
            "dialogue_spans_ms count {} exceeds maximum {MAX_DIALOGUE_SPANS}",
            spans.len()
        )));
    }
    if spans.is_empty() {
        return Ok(Vec::new());
    }

    let mut sorted = Vec::with_capacity(spans.len());
    for span in spans {
        if span.start_ms >= span.end_ms {
            return Err(AudioError::InvalidArgument(format!(
                "invalid dialogue span [{}, {}): start_ms must be < end_ms",
                span.start_ms, span.end_ms
            )));
        }
        if span.end_ms > duration_ms {
            return Err(AudioError::InvalidArgument(format!(
                "dialogue span end_ms {} exceeds audio duration {} ms",
                span.end_ms, duration_ms
            )));
        }
        sorted.push(*span);
    }

    sorted.sort_by_key(|s| (s.start_ms, s.end_ms));
    let mut merged: Vec<DialogueSpanMs> = Vec::with_capacity(sorted.len());
    for span in sorted {
        if let Some(last) = merged.last_mut()
            && span.start_ms <= last.end_ms
        {
            last.end_ms = last.end_ms.max(span.end_ms);
            continue;
        }
        merged.push(span);
    }
    Ok(merged)
}

fn measure_dialogue_gated_lkfs(
    samples: &[f32],
    channels: u32,
    sample_rate: u32,
    merged_spans: &[DialogueSpanMs],
) -> AudioResult<f64> {
    let ch = channels as usize;
    let total_frames = samples.len() / ch;
    let mut meter = EbuR128::new(channels, sample_rate, Mode::I)
        .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;

    let mut any_frames = false;
    for span in merged_spans {
        let start_frame =
            ((u128::from(span.start_ms) * u128::from(sample_rate)) / 1_000) as usize;
        let end_frame = (((u128::from(span.end_ms) * u128::from(sample_rate)) / 1_000) as usize)
            .min(total_frames);
        if start_frame < end_frame {
            any_frames = true;
            meter
                .add_frames_f32(&samples[start_frame * ch..end_frame * ch])
                .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;
        }
    }

    if !any_frames {
        return Ok(SILENCE_LUFS_SENTINEL);
    }
    let raw = meter
        .loudness_global()
        .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;
    Ok(sanitize_lufs(raw))
}

fn sanitize_lufs(val: f64) -> f64 {
    if val.is_finite() && val > SILENCE_LUFS_SENTINEL { val } else { SILENCE_LUFS_SENTINEL }
}

fn sanitize_linear_to_db(linear: f64) -> f64 {
    if !linear.is_finite() || linear <= 0.0 {
        return SILENCE_LUFS_SENTINEL;
    }
    sanitize_lufs(20.0 * linear.log10())
}
