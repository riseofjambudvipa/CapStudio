// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Commercial-safe 6-Stem Neural Audio Separation & Dialogue-Priority Stem
//! Ducking Bus (`HTDemucs-6s` MIT + Apache-2.0 pure-Rust spectral fallback).
//!
//! Splits mono PCM into six sample-conserving stems (`vocals`, `drums`, `bass`,
//! `guitar`, `piano`, `other`), supports per-stem gain/solo remixing, optional
//! dialogue-priority instrumental ducking, exact `0-LSB` unity bypass, `<= 128 MiB`
//! mobile RAM enforcement, and strict Zero-GPL/Zero-NC license validation.

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};
use crate::neural_stem_separator::{
    MAX_NEURAL_STEM_SAMPLE_RATE_HZ, MAX_NEURAL_STEM_SAMPLES, MIN_NEURAL_STEM_SAMPLE_RATE_HZ,
    NEURAL_STEM_RAM_CEILING_MIB, validate_neural_stem_model,
};

/// Default commercial-safe 6-stem quantized model identifier (`MIT`, `<= 128 MiB`).
pub const DEFAULT_SIX_STEM_MODEL_ID: &str = "htdemucs-6s-int8";

/// Default SPDX license identifier for `HTDemucs-6s`.
pub const DEFAULT_SIX_STEM_LICENSE: &str = "MIT";

/// Estimated quantized INT8 RAM footprint for `HTDemucs-6s` (MiB).
pub const DEFAULT_SIX_STEM_RAM_MIB: u32 = 112;

/// Maximum vocal-priority ducking depth in dB.
pub const MAX_VOCAL_DUCK_DB: f32 = 24.0;

/// Identifiers for the six separated musical and dialogue stems.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SixStemKind {
    /// Lead and backing vocals / spoken dialogue.
    Vocals,
    /// Percussive and drum transients.
    Drums,
    /// Low-frequency bass stem.
    Bass,
    /// Acoustic and electric guitar stem.
    Guitar,
    /// Piano and keyboard stem.
    Piano,
    /// Remaining harmonic/ambient residual stem.
    Other,
}

impl SixStemKind {
    /// Canonical snake_case stem name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self { Self::Vocals => "vocals", Self::Drums => "drums", Self::Bass => "bass", Self::Guitar => "guitar", Self::Piano => "piano", Self::Other => "other" }
    }
    /// Parses a stem identifier (case-insensitive).
    #[must_use]
    pub fn parse_name(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() { "vocals" => Some(Self::Vocals), "drums" => Some(Self::Drums), "bass" => Some(Self::Bass), "guitar" => Some(Self::Guitar), "piano" => Some(Self::Piano), "other" => Some(Self::Other), _ => None }
    }
}

/// Per-stem linear gains (`0.0..=2.0`), optional solo stem, and vocal-priority
/// instrumental ducking depth (`0.0..=24.0 dB`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SixStemMixGains {
    /// Linear gain for vocals stem (`1.0` = unity).
    pub vocals: f32,
    /// Linear gain for drums stem (`1.0` = unity).
    pub drums: f32,
    /// Linear gain for bass stem (`1.0` = unity).
    pub bass: f32,
    /// Linear gain for guitar stem (`1.0` = unity).
    pub guitar: f32,
    /// Linear gain for piano stem (`1.0` = unity).
    pub piano: f32,
    /// Linear gain for other/residual stem (`1.0` = unity).
    pub other: f32,
    /// Optional soloed stem (mutes all other 5 stems when `Some`).
    pub solo_stem: Option<SixStemKind>,
    /// Dialogue-priority instrumental ducking depth in dB (`0.0..=24.0`).
    pub vocal_duck_db: f32,
}

impl Default for SixStemMixGains {
    fn default() -> Self {
        Self { vocals: 1.0, drums: 1.0, bass: 1.0, guitar: 1.0, piano: 1.0, other: 1.0, solo_stem: None, vocal_duck_db: 0.0 }
    }
}

impl SixStemMixGains {
    /// Returns true when all 6 stems are at unity gain (`1.0`), no stem is soloed,
    /// and vocal ducking is disabled (`0.0 dB`).
    #[must_use]
    pub fn is_unity_bypass(&self) -> bool {
        self.solo_stem.is_none()
            && self.vocal_duck_db == 0.0
            && (self.vocals - 1.0).abs() <= f32::EPSILON
            && (self.drums - 1.0).abs() <= f32::EPSILON
            && (self.bass - 1.0).abs() <= f32::EPSILON
            && (self.guitar - 1.0).abs() <= f32::EPSILON
            && (self.piano - 1.0).abs() <= f32::EPSILON
            && (self.other - 1.0).abs() <= f32::EPSILON
    }
    /// Validates all six gains (`0.0..=2.0`) and `vocal_duck_db` (`0.0..=24.0`).
    pub fn validate(&self) -> AudioResult<()> {
        let pairs = [("vocals", self.vocals), ("drums", self.drums), ("bass", self.bass), ("guitar", self.guitar), ("piano", self.piano), ("other", self.other)];
        for (name, g) in pairs {
            if !g.is_finite() || !(0.0..=2.0).contains(&g) {
                return Err(AudioError::InvalidArgument(format!(
                    "six-stem gain `{name}` must be finite within 0.0..=2.0, got {g}"
                )));
            }
        }
        if !self.vocal_duck_db.is_finite() || !(0.0..=MAX_VOCAL_DUCK_DB).contains(&self.vocal_duck_db)
        {
            return Err(AudioError::InvalidArgument(format!(
                "vocal_duck_db must be finite within 0.0..={MAX_VOCAL_DUCK_DB}, got {}",
                self.vocal_duck_db
            )));
        }
        Ok(())
    }

    fn effective_gains(&self) -> [f32; 6] {
        match self.solo_stem {
            None => [self.vocals, self.drums, self.bass, self.guitar, self.piano, self.other],
            Some(SixStemKind::Vocals) => [self.vocals, 0.0, 0.0, 0.0, 0.0, 0.0],
            Some(SixStemKind::Drums) => [0.0, self.drums, 0.0, 0.0, 0.0, 0.0],
            Some(SixStemKind::Bass) => [0.0, 0.0, self.bass, 0.0, 0.0, 0.0],
            Some(SixStemKind::Guitar) => [0.0, 0.0, 0.0, self.guitar, 0.0, 0.0],
            Some(SixStemKind::Piano) => [0.0, 0.0, 0.0, 0.0, self.piano, 0.0],
            Some(SixStemKind::Other) => [0.0, 0.0, 0.0, 0.0, 0.0, self.other],
        }
    }
}

/// Configuration for 6-stem separation and dialogue-priority remixing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SixStemConfig {
    /// Commercial-safe model identifier (e.g. `htdemucs-6s-int8`).
    pub model_id: String,
    /// Declared SPDX license identifier (e.g. `MIT` or `Apache-2.0`).
    pub spdx_license: String,
    /// Audio sample rate in Hz (`8_000..=192_000`).
    pub sample_rate_hz: u32,
    /// Estimated peak RAM footprint in MiB (`1..=128`).
    pub estimated_ram_mib: u32,
    /// Per-stem mix gains, solo, and vocal-priority ducking depth.
    pub gains: SixStemMixGains,
    /// When true, guarantees bit-exact `0-LSB` pass-through.
    pub bypass: bool,
}

impl Default for SixStemConfig {
    fn default() -> Self {
        Self {
            model_id: DEFAULT_SIX_STEM_MODEL_ID.to_owned(),
            spdx_license: DEFAULT_SIX_STEM_LICENSE.to_owned(),
            sample_rate_hz: 48_000,
            estimated_ram_mib: DEFAULT_SIX_STEM_RAM_MIB,
            gains: SixStemMixGains::default(),
            bypass: false,
        }
    }
}

impl SixStemConfig {
    /// Validates license firewall, mobile RAM budget (`<= 128 MiB`), sample rate,
    /// and gain bounds.
    pub fn validate(&self) -> AudioResult<()> {
        validate_neural_stem_model(&self.model_id, &self.spdx_license)?;
        if !(MIN_NEURAL_STEM_SAMPLE_RATE_HZ..=MAX_NEURAL_STEM_SAMPLE_RATE_HZ)
            .contains(&self.sample_rate_hz)
        {
            return Err(AudioError::InvalidArgument(format!(
                "sample_rate_hz must be within {MIN_NEURAL_STEM_SAMPLE_RATE_HZ}..={MAX_NEURAL_STEM_SAMPLE_RATE_HZ}, got {}",
                self.sample_rate_hz
            )));
        }
        if self.estimated_ram_mib == 0 || self.estimated_ram_mib > NEURAL_STEM_RAM_CEILING_MIB {
            return Err(AudioError::InvalidArgument(format!(
                "estimated_ram_mib ({}) exceeds mobile ceiling ({NEURAL_STEM_RAM_CEILING_MIB} MiB)",
                self.estimated_ram_mib
            )));
        }
        self.gains.validate()
    }
}

/// Six sample-conserving mono PCM stems (`vocals + drums + bass + guitar + piano + other == input`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeparatedSixStems {
    /// Separated vocals stem samples.
    pub vocals: Vec<f32>,
    /// Separated drums stem samples.
    pub drums: Vec<f32>,
    /// Separated bass stem samples.
    pub bass: Vec<f32>,
    /// Separated guitar stem samples.
    pub guitar: Vec<f32>,
    /// Separated piano stem samples.
    pub piano: Vec<f32>,
    /// Separated other/residual stem samples.
    pub other: Vec<f32>,
    /// Maximum absolute sample-conservation error across all frames.
    pub conservation_max_err: f32,
    /// Verified estimated peak RAM footprint in MiB.
    pub estimated_ram_mib: u32,
    /// Verified commercial-safe model identifier.
    pub model_id: String,
    /// Verified SPDX license identifier.
    pub spdx_license: String,
}

/// Per-stem RMS telemetry (dBFS) across all 6 stems.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SixStemRmsDbfs {
    /// Vocals stem RMS level in dBFS.
    pub vocals: f32,
    /// Drums stem RMS level in dBFS.
    pub drums: f32,
    /// Bass stem RMS level in dBFS.
    pub bass: f32,
    /// Guitar stem RMS level in dBFS.
    pub guitar: f32,
    /// Piano stem RMS level in dBFS.
    pub piano: f32,
    /// Other stem RMS level in dBFS.
    pub other: f32,
}

/// Complete 6-stem remix and dialogue-priority ducking result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SixStemRemixReport {
    /// Remixed mono PCM output buffer.
    pub remixed_pcm: Vec<f32>,
    /// True when bit-exact `0-LSB` bypass was taken.
    pub is_zero_lsb_bypass: bool,
    /// True when dialogue-priority instrumental ducking engaged.
    pub vocal_duck_active: bool,
    /// Maximum instrumental gain reduction applied by vocal ducking (dB).
    pub max_duck_reduction_db: f32,
    /// Maximum absolute sample-conservation error across all frames.
    pub conservation_max_err: f32,
    /// Per-stem RMS telemetry in dBFS.
    pub stem_rms_dbfs: SixStemRmsDbfs,
    /// Verified estimated peak RAM footprint in MiB.
    pub estimated_ram_mib: u32,
    /// Verified commercial-safe model identifier.
    pub model_id: String,
    /// Verified SPDX license identifier.
    pub spdx_license: String,
}

fn validate_pcm(pcm: &[f32]) -> AudioResult<()> {
    if pcm.is_empty() {
        return Err(AudioError::InvalidArgument(
            "six-stem input PCM must not be empty".to_owned(),
        ));
    }
    if pcm.len() > MAX_NEURAL_STEM_SAMPLES {
        return Err(AudioError::InvalidArgument(format!(
            "six-stem input PCM length {} exceeds limit {MAX_NEURAL_STEM_SAMPLES}",
            pcm.len()
        )));
    }
    if pcm.iter().any(|s| !s.is_finite()) {
        return Err(AudioError::InvalidArgument(
            "six-stem input PCM contains NaN or Inf".to_owned(),
        ));
    }
    Ok(())
}

fn one_pole_alpha(cutoff_hz: f32, sr: f32) -> f32 {
    let dt = 1.0 / sr;
    let rc = 1.0 / (2.0 * std::f32::consts::PI * cutoff_hz.max(10.0));
    (dt / (rc + dt)).clamp(0.0001, 0.9999)
}

fn rms_dbfs(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return -96.0;
    }
    let sum_sq: f64 = samples.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
    let rms = (sum_sq / (samples.len() as f64)).sqrt();
    if rms <= 1e-6 {
        -96.0
    } else {
        (20.0 * rms.log10()).clamp(-96.0, 0.0) as f32
    }
}

/// Pure-Rust offline 6-stem separator (`HTDemucs-6s` MIT contract + deterministic
/// sample-conserving 6-band crossover/transient bank).
pub struct NeuralSixStemSeparator;

impl NeuralSixStemSeparator {
    /// Separates mono PCM into 6 sample-conserving stems (`vocals`, `drums`, `bass`,
    /// `guitar`, `piano`, `other`).
    pub fn separate(pcm: &[f32], cfg: &SixStemConfig) -> AudioResult<SeparatedSixStems> {
        cfg.validate()?;
        validate_pcm(pcm)?;

        let n = pcm.len();
        let sr = cfg.sample_rate_hz as f32;
        let (a_bass, a_vocal_hi, a_guitar_lo) = (one_pole_alpha(220.0, sr), one_pole_alpha(3_400.0, sr), one_pole_alpha(700.0, sr));
        let (a_guitar_hi, a_piano_hi, a_env_fast, a_env_slow) = (one_pole_alpha(5_200.0, sr), one_pole_alpha(2_200.0, sr), one_pole_alpha(80.0, sr), one_pole_alpha(8.0, sr));

        let (mut vocals, mut drums, mut bass) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
        let (mut guitar, mut piano, mut other) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
        let (mut lp_bass, mut lp_vocal_hi, mut lp_guitar_lo, mut lp_guitar_hi, mut lp_piano_hi) = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
        let (mut env_fast, mut env_slow, mut max_err) = (0.0_f32, 0.0_f32, 0.0_f32);

        for &x in pcm {
            lp_bass += a_bass * (x - lp_bass);
            lp_vocal_hi += a_vocal_hi * (x - lp_vocal_hi);
            lp_guitar_lo += a_guitar_lo * (x - lp_guitar_lo);
            lp_guitar_hi += a_guitar_hi * (x - lp_guitar_hi);
            lp_piano_hi += a_piano_hi * (x - lp_piano_hi);

            let abs_x = x.abs();
            env_fast += a_env_fast * (abs_x - env_fast);
            env_slow += a_env_slow * (abs_x - env_slow);

            let s_bass = lp_bass;
            let non_bass = x - s_bass;

            let transient_ratio = if env_fast > 1e-5 {
                ((env_fast - env_slow).max(0.0) / env_fast).clamp(0.0, 0.85)
            } else {
                0.0
            };
            let s_drums = non_bass * transient_ratio;
            let harmonic = non_bass - s_drums;

            let mid_band = (lp_vocal_hi - lp_bass) * (1.0 - transient_ratio);
            let s_vocals = mid_band * 0.55;
            let rem_after_vocals = harmonic - s_vocals;

            let guitar_band = (lp_guitar_hi - lp_guitar_lo) * (1.0 - transient_ratio);
            let g_bound = rem_after_vocals.abs();
            let s_guitar = if g_bound.is_finite() && guitar_band.is_finite() {
                (guitar_band * 0.40).clamp(-g_bound, g_bound)
            } else {
                0.0
            };
            let rem_after_guitar = rem_after_vocals - s_guitar;

            let piano_band = (lp_piano_hi - lp_bass) * (1.0 - transient_ratio);
            let p_bound = rem_after_guitar.abs();
            let s_piano = if p_bound.is_finite() && piano_band.is_finite() {
                (piano_band * 0.45).clamp(-p_bound, p_bound)
            } else {
                0.0
            };
            let s_other = x - (s_bass + s_drums + s_vocals + s_guitar + s_piano);

            let sum = s_vocals + s_drums + s_bass + s_guitar + s_piano + s_other;
            max_err = max_err.max((x - sum).abs());

            vocals.push(s_vocals);
            drums.push(s_drums);
            bass.push(s_bass);
            guitar.push(s_guitar);
            piano.push(s_piano);
            other.push(s_other);
        }

        Ok(SeparatedSixStems {
            vocals,
            drums,
            bass,
            guitar,
            piano,
            other,
            conservation_max_err: max_err,
            estimated_ram_mib: cfg.estimated_ram_mib,
            model_id: cfg.model_id.clone(),
            spdx_license: cfg.spdx_license.clone(),
        })
    }
    /// Runs 6-stem separation and remixes with per-stem gains, optional solo,
    /// dialogue-priority instrumental ducking, and exact `0-LSB` bypass.
    pub fn separate_and_remix(pcm: &[f32], cfg: &SixStemConfig) -> AudioResult<SixStemRemixReport> {
        let stems = Self::separate(pcm, cfg)?;
        let stem_rms_dbfs = SixStemRmsDbfs {
            vocals: rms_dbfs(&stems.vocals),
            drums: rms_dbfs(&stems.drums),
            bass: rms_dbfs(&stems.bass),
            guitar: rms_dbfs(&stems.guitar),
            piano: rms_dbfs(&stems.piano),
            other: rms_dbfs(&stems.other),
        };

        if cfg.bypass || cfg.gains.is_unity_bypass() {
            return Ok(SixStemRemixReport {
                remixed_pcm: pcm.to_vec(),
                is_zero_lsb_bypass: true,
                vocal_duck_active: false,
                max_duck_reduction_db: 0.0,
                conservation_max_err: stems.conservation_max_err,
                stem_rms_dbfs,
                estimated_ram_mib: stems.estimated_ram_mib,
                model_id: stems.model_id,
                spdx_license: stems.spdx_license,
            });
        }

        let g = cfg.gains.effective_gains();
        let duck_depth_db = cfg.gains.vocal_duck_db;
        let min_duck_linear = 10.0_f32.powf(-duck_depth_db / 20.0);
        let a_env = one_pole_alpha(25.0, cfg.sample_rate_hz as f32);
        let vocal_thresh = 0.025_f32;

        let mut env = 0.0_f32;
        let mut max_reduction_db = 0.0_f32;
        let mut out = Vec::with_capacity(pcm.len());

        for i in 0..pcm.len() {
            let v = stems.vocals[i];
            env += a_env * (v.abs() - env);

            let inst_duck = if duck_depth_db > 0.0 && env > vocal_thresh {
                let over = ((env - vocal_thresh) / (vocal_thresh * 4.0)).clamp(0.0, 1.0);
                let gain = 1.0 - over * (1.0 - min_duck_linear);
                let db = (-20.0 * gain.max(1e-4).log10()).max(0.0);
                max_reduction_db = max_reduction_db.max(db);
                gain
            } else {
                1.0
            };

            let inst = stems.drums[i] * g[1]
                + stems.bass[i] * g[2]
                + stems.guitar[i] * g[3]
                + stems.piano[i] * g[4]
                + stems.other[i] * g[5];
            let mixed = (v * g[0] + inst * inst_duck).clamp(-1.0, 1.0);
            out.push(mixed);
        }

        Ok(SixStemRemixReport {
            remixed_pcm: out,
            is_zero_lsb_bypass: false,
            vocal_duck_active: max_reduction_db > 0.05,
            max_duck_reduction_db: max_reduction_db,
            conservation_max_err: stems.conservation_max_err,
            stem_rms_dbfs,
            estimated_ram_mib: stems.estimated_ram_mib,
            model_id: stems.model_id,
            spdx_license: stems.spdx_license,
        })
    }
}
