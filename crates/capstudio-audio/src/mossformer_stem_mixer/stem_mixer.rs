// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust LUFS-locked 3-stem audio mixer and loudness-matching helpers.

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};
use crate::loudness::{LoudnessTarget, measure_loudness_f32};

const SILENCE_FLOOR_DB: f32 = -120.0;
const SILENCE_RMS_EPS: f32 = 1e-9;
const MAX_MAKEUP_BOOST_DB: f32 = 36.0;
const MAX_MAKEUP_CUT_DB: f32 = -48.0;

/// Validated configuration for [`LufsLockedStemMixer`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StemMixConfig {
    /// Sample rate in Hz (`8_000..=384_000`).
    pub sample_rate_hz: u32,
    /// Dry-to-wet dereverb/enhancement speech blend (`0.0` = 100% dry, `1.0` = 100% wet).
    pub dry_wet_mix: f32,
    /// Speech bus gain in dB (`-24.0..=12.0`).
    pub voice_gain_db: f32,
    /// Background music stem gain in dB (`-48.0..=6.0`).
    pub music_gain_db: f32,
    /// Target integrated loudness in LUFS (`-24.0..=-10.0`).
    pub target_lufs: f32,
    /// Brickwall output ceiling in dBFS (`-3.0..=-0.1`).
    pub ceiling_dbfs: f32,
}

impl Default for StemMixConfig {
    fn default() -> Self {
        Self {
            sample_rate_hz: 48_000,
            dry_wet_mix: 0.85,
            voice_gain_db: 0.0,
            music_gain_db: -14.0,
            target_lufs: -14.0,
            ceiling_dbfs: -1.0,
        }
    }
}

impl StemMixConfig {
    /// Validates every parameter against broadcast-safe numeric bounds.
    pub fn validate(&self) -> AudioResult<()> {
        if !(8_000..=384_000).contains(&self.sample_rate_hz) {
            return Err(AudioError::InvalidSampleRate(self.sample_rate_hz));
        }
        check_range(self.dry_wet_mix, 0.0, 1.0, "dry_wet_mix")?;
        check_range(self.voice_gain_db, -24.0, 12.0, "voice_gain_db")?;
        check_range(self.music_gain_db, -48.0, 6.0, "music_gain_db")?;
        check_range(self.target_lufs, -24.0, -10.0, "target_lufs")?;
        check_range(self.ceiling_dbfs, -3.0, -0.1, "ceiling_dbfs")
    }

    /// Returns the linear brickwall ceiling amplitude corresponding to `ceiling_dbfs`.
    #[must_use]
    pub fn ceiling_linear(&self) -> f32 {
        db_to_linear(self.ceiling_dbfs)
    }
}

/// Telemetry returned by [`LufsLockedStemMixer::mix_stems`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StemMixReport {
    /// Estimated loudness in LUFS (or RMS dBFS fallback on short buffers) before makeup gain.
    pub pre_makeup_lufs: f32,
    /// Output loudness in LUFS (or RMS dBFS fallback on short buffers) after makeup & limiting.
    pub output_lufs: f32,
    /// Loudness-matching compensation gain applied in dB.
    pub applied_makeup_gain_db: f32,
    /// Maximum absolute linear peak in the output buffer (`<= ceiling_linear`).
    pub peak_linear: f32,
    /// Maximum sample peak in dBFS (`<= ceiling_dbfs`).
    pub peak_dbfs: f32,
    /// Number of output samples clamped by the brickwall ceiling.
    pub clipped_samples: usize,
    /// Total number of mono PCM samples mixed.
    pub samples_processed: usize,
}

/// Pure-Rust LUFS-locked 3-stem mixer blending dry speech, dereverbed/enhanced speech,
/// and a background music stem with loudness-matched makeup gain and brickwall peak clamping.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct LufsLockedStemMixer {
    config: StemMixConfig,
}

impl LufsLockedStemMixer {
    /// Constructs a new [`LufsLockedStemMixer`] after validating `config`.
    pub fn new(config: StemMixConfig) -> AudioResult<Self> {
        config.validate()?;
        Ok(Self { config })
    }

    /// Returns the active validated [`StemMixConfig`].
    #[must_use]
    pub const fn config(&self) -> &StemMixConfig {
        &self.config
    }

    /// Returns the linear brickwall amplitude ceiling.
    #[must_use]
    pub fn ceiling_linear(&self) -> f32 {
        self.config.ceiling_linear()
    }

    /// Mixes equal-length mono `f32` PCM stems (`dry_speech`, `wet_speech`, `music_stem`),
    /// applies RMS/EBU-R128 loudness-matched makeup gain toward `target_lufs`, and enforces
    /// a brickwall peak ceiling at `ceiling_dbfs` with zero NaN/Inf overshoot.
    pub fn mix_stems(
        &self,
        dry_speech: &[f32],
        wet_speech: &[f32],
        music_stem: &[f32],
    ) -> AudioResult<(Vec<f32>, StemMixReport)> {
        self.config.validate()?;
        validate_stem_buffers(dry_speech, wet_speech, music_stem)?;

        let (dry_w, wet_w) = (1.0 - self.config.dry_wet_mix, self.config.dry_wet_mix);
        let (voice_gain, music_gain) = (
            db_to_linear(self.config.voice_gain_db),
            db_to_linear(self.config.music_gain_db),
        );

        let mut mixed: Vec<f32> = dry_speech
            .iter()
            .zip(wet_speech.iter())
            .zip(music_stem.iter())
            .map(|((&dry, &wet), &music)| (dry * dry_w + wet * wet_w) * voice_gain + music * music_gain)
            .collect();

        let pre_makeup_lufs = estimate_loudness_lufs(&mixed, self.config.sample_rate_hz);
        let applied_makeup_gain_db = if pre_makeup_lufs > SILENCE_FLOOR_DB + 1.0 {
            (self.config.target_lufs - pre_makeup_lufs).clamp(MAX_MAKEUP_CUT_DB, MAX_MAKEUP_BOOST_DB)
        } else {
            0.0
        };

        let makeup_linear = db_to_linear(applied_makeup_gain_db);
        let ceiling_linear = self.config.ceiling_linear();
        let (mut clipped_samples, mut peak_linear) = (0usize, 0.0_f32);

        for sample in &mut mixed {
            let scaled = *sample * makeup_linear;
            let clamped = if scaled > ceiling_linear {
                clipped_samples += 1;
                ceiling_linear
            } else if scaled < -ceiling_linear {
                clipped_samples += 1;
                -ceiling_linear
            } else if scaled.is_finite() {
                scaled
            } else {
                clipped_samples += 1;
                0.0
            };
            peak_linear = peak_linear.max(clamped.abs());
            *sample = clamped;
        }

        let output_lufs = estimate_loudness_lufs(&mixed, self.config.sample_rate_hz);
        let peak_dbfs = if peak_linear <= SILENCE_RMS_EPS {
            SILENCE_FLOOR_DB
        } else {
            20.0 * peak_linear.log10()
        };

        Ok((
            mixed,
            StemMixReport {
                pre_makeup_lufs,
                output_lufs,
                applied_makeup_gain_db,
                peak_linear,
                peak_dbfs,
                clipped_samples,
                samples_processed: dry_speech.len(),
            },
        ))
    }
}

fn validate_stem_buffers(dry: &[f32], wet: &[f32], music: &[f32]) -> AudioResult<()> {
    if dry.is_empty() || wet.is_empty() || music.is_empty() {
        return Err(AudioError::InvalidBufferLayout("stem audio buffers must not be empty".into()));
    }
    if dry.len() != wet.len() || dry.len() != music.len() {
        return Err(AudioError::InvalidBufferLayout(format!(
            "stem lengths must match (dry={}, wet={}, music={})",
            dry.len(),
            wet.len(),
            music.len()
        )));
    }
    for (name, buf) in [("dry_speech", dry), ("wet_speech", wet), ("music_stem", music)] {
        if !buf.iter().all(|s| s.is_finite()) {
            return Err(AudioError::InvalidArgument(format!(
                "{name} contains NaN or infinite samples"
            )));
        }
    }
    Ok(())
}

fn check_range(value: f32, min: f32, max: f32, name: &str) -> AudioResult<()> {
    if !value.is_finite() || !(min..=max).contains(&value) {
        return Err(AudioError::InvalidArgument(format!(
            "{name} must be within {min}..={max}, got {value}"
        )));
    }
    Ok(())
}

fn db_to_linear(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0)
}

fn estimate_loudness_lufs(samples: &[f32], sample_rate_hz: u32) -> f32 {
    let rms_db = measure_rms_dbfs(samples);
    if rms_db <= SILENCE_FLOOR_DB + 1.0 {
        return SILENCE_FLOOR_DB;
    }
    if let Ok(m) = measure_loudness_f32(samples, 1, sample_rate_hz, LoudnessTarget::YouTubeStreaming)
        && m.integrated_lufs.is_finite()
        && m.integrated_lufs > f64::from(SILENCE_FLOOR_DB)
    {
        return m.integrated_lufs as f32;
    }
    rms_db
}

fn measure_rms_dbfs(samples: &[f32]) -> f32 {
    let sq_sum: f64 = samples.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
    let rms = (sq_sum / samples.len().max(1) as f64).sqrt() as f32;
    if rms <= SILENCE_RMS_EPS {
        SILENCE_FLOOR_DB
    } else {
        20.0 * rms.log10()
    }
}
