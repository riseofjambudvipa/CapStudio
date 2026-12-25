// SPDX-License-Identifier: Apache-2.0

//! Public configuration, request, and report types for `phase_vocoder_stretch.rs`.

use serde::{Deserialize, Serialize};

use super::DEFAULT_PVOC_FFT_SIZE;

/// Configuration for the Laroche–Dolson phase-locked STFT phase vocoder.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PhaseVocoderConfig {
    /// Power-of-two FFT window size in `512..=4096` (default `1024`).
    pub fft_size: usize,
    /// Analysis overlap factor in `2..=8` (default `4` => 75% overlap).
    pub overlap_factor: usize,
    /// Time-stretch ratio in `0.25..=4.0` (`> 1.0` slows down / lengthens).
    pub stretch_ratio: f32,
    /// Pitch shift in semitones in `-12.0..=12.0` (`0.0` disables pitch shift).
    pub pitch_semitones: f32,
    /// Enables Laroche–Dolson (1999) peak-based identity phase locking.
    pub phase_lock: bool,
    /// Enables spectral-flux transient detection and synthesis phase reset.
    pub transient_reset: bool,
    /// Adaptive spectral-flux ratio threshold for transient reset (e.g. `2.5..=8.0`).
    pub transient_threshold: f32,
    /// Uses 4-tap Catmull-Rom cubic resampling for pitch shift (`false` = linear).
    pub use_cubic_resample: bool,
}

impl Default for PhaseVocoderConfig {
    fn default() -> Self {
        Self {
            fft_size: DEFAULT_PVOC_FFT_SIZE,
            overlap_factor: 4,
            stretch_ratio: 1.0,
            pitch_semitones: 0.0,
            phase_lock: true,
            transient_reset: true,
            transient_threshold: 3.0,
            use_cubic_resample: true,
        }
    }
}

/// Request payload for mono phase-vocoder time-stretch and pitch-shift.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhaseVocoderRequest {
    /// Input mono `f32` PCM samples.
    pub samples: Vec<f32>,
    /// Sample rate in Hz (`8_000..=384_000`).
    pub sample_rate: u32,
    /// Phase vocoder processing parameters.
    pub config: PhaseVocoderConfig,
}

/// Output buffer and deterministic diagnostics from phase-vocoder processing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhaseVocoderReport {
    /// Time-stretched and/or pitch-shifted mono `f32` PCM samples.
    pub output: Vec<f32>,
    /// Input sample count.
    pub input_len: usize,
    /// Actual output sample count.
    pub output_len: usize,
    /// Exact target sample count (`round(input_len * stretch_ratio)`).
    pub target_len: usize,
    /// FFT size used for STFT analysis and synthesis.
    pub fft_size: usize,
    /// Analysis hop size `Ha` in samples.
    pub analysis_hop: usize,
    /// Synthesis hop size `Hs` in samples.
    pub synthesis_hop: usize,
    /// Number of STFT frames processed.
    pub stft_frames_processed: usize,
    /// Number of spectral-flux transient phase resets triggered.
    pub transient_resets: usize,
    /// Maximum absolute amplitude observed in input.
    pub input_peak_abs: f32,
    /// Maximum absolute amplitude observed in output.
    pub output_peak_abs: f32,
    /// Whether the `+3 dB` ceiling scaler was engaged.
    pub peak_clamped: bool,
}

