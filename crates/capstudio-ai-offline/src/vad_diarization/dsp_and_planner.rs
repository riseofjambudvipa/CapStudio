// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! On-device Whisper model tier planner and acoustic DSP helpers for VAD and diarization.

use std::f32::consts::PI;

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::onnx_manager::QuantizationKind;

/// On-device Whisper model tier options with deterministic RAM and thread budgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WhisperModelTier {
    /// Ultra-light quantized model (~128 MiB).
    Tiny,
    /// Balanced mobile default (~256 MiB).
    Base,
    /// High-accuracy multilingual model (~512 MiB).
    Small,
    /// Studio-grade multilingual model (~1200 MiB).
    Medium,
    /// Flagship high-speed large-v3-turbo model (~1800 MiB).
    LargeV3Turbo,
}

/// Static capability and RAM specification for a `WhisperModelTier`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WhisperModelSpec {
    /// Model tier enum.
    pub tier: WhisperModelTier,
    /// Stable model identifier for `OnnxSessionManager`.
    pub model_id: &'static str,
    /// Weight quantization format.
    pub quantization: QuantizationKind,
    /// Permissive SPDX license string.
    pub license_spdx: &'static str,
    /// Estimated peak RAM footprint in MiB.
    pub estimated_ram_mb: u32,
    /// Maximum recommended CPU inference threads.
    pub max_recommended_threads: usize,
}

/// Computed thread and memory execution plan for Whisper inference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WhisperThreadPlan {
    /// Selected Whisper model tier.
    pub tier: WhisperModelTier,
    /// Planned inference worker thread count.
    pub worker_threads: usize,
    /// Required RAM footprint in MiB.
    pub estimated_ram_mb: u32,
    /// Device RAM ceiling in MiB.
    pub ram_budget_mb: u32,
}

impl WhisperModelTier {
    /// Returns the static RAM, license, and threading specification for this tier.
    #[must_use]
    pub const fn spec(self) -> WhisperModelSpec {
        let (model_id, estimated_ram_mb, max_recommended_threads) = match self {
            Self::Tiny => ("whisper_tiny_int8", 128, 4),
            Self::Base => ("whisper_base_int8", 256, 4),
            Self::Small => ("whisper_small_int8", 512, 6),
            Self::Medium => ("whisper_medium_int8", 1_200, 8),
            Self::LargeV3Turbo => ("whisper_large_v3_turbo_int8", 1_800, 12),
        };
        WhisperModelSpec {
            tier: self,
            model_id,
            quantization: QuantizationKind::Int8,
            license_spdx: "MIT",
            estimated_ram_mb,
            max_recommended_threads,
        }
    }

    /// Selects the highest-accuracy Whisper tier that fits within `ram_budget_mb`.
    pub fn select_best_for_ram(ram_budget_mb: u32) -> OfflineAiResult<Self> {
        for tier in [
            Self::LargeV3Turbo,
            Self::Medium,
            Self::Small,
            Self::Base,
            Self::Tiny,
        ] {
            if tier.spec().estimated_ram_mb <= ram_budget_mb {
                return Ok(tier);
            }
        }
        let tiny = Self::Tiny.spec();
        Err(OfflineAiError::MemoryBudgetExceeded {
            model_id: tiny.model_id.into(),
            required_mb: tiny.estimated_ram_mb,
            limit_mb: ram_budget_mb,
        })
    }

    /// Plans worker threads for this tier while enforcing the device `ram_budget_mb` guard.
    pub fn plan_execution(
        self,
        available_cpu_cores: usize,
        ram_budget_mb: u32,
    ) -> OfflineAiResult<WhisperThreadPlan> {
        if available_cpu_cores == 0 {
            return Err(inv("available_cpu_cores must be > 0"));
        }
        let spec = self.spec();
        if spec.estimated_ram_mb > ram_budget_mb {
            return Err(OfflineAiError::MemoryBudgetExceeded {
                model_id: spec.model_id.into(),
                required_mb: spec.estimated_ram_mb,
                limit_mb: ram_budget_mb,
            });
        }
        let usable = if available_cpu_cores > 2 {
            available_cpu_cores - 1
        } else {
            available_cpu_cores
        };
        Ok(WhisperThreadPlan {
            tier: self,
            worker_threads: usable.min(spec.max_recommended_threads).max(1),
            estimated_ram_mb: spec.estimated_ram_mb,
            ram_budget_mb,
        })
    }
}

pub(super) fn inv(msg: impl Into<String>) -> OfflineAiError {
    OfflineAiError::InvalidArgument(msg.into())
}

pub(super) fn slice_ms(samples: &[f32], sr: u32, start_ms: u64, end_ms: u64) -> &[f32] {
    let s = (((start_ms * u64::from(sr)) / 1_000) as usize).min(samples.len());
    let e = (((end_ms * u64::from(sr)) / 1_000) as usize)
        .min(samples.len())
        .max(s);
    &samples[s..e]
}

pub(super) fn rms_dbfs(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return -120.0;
    }
    let msq = samples
        .iter()
        .map(|&x| f64::from(x) * f64::from(x))
        .sum::<f64>()
        / samples.len() as f64;
    (20.0 * msq.sqrt().max(1e-6).log10()) as f32
}

pub(super) fn zcr(samples: &[f32]) -> f32 {
    if samples.len() < 2 {
        return 0.0;
    }
    let c = samples
        .windows(2)
        .filter(|w| (w[0] >= 0.0 && w[1] < 0.0) || (w[0] < 0.0 && w[1] >= 0.0))
        .count();
    c as f32 / (samples.len() - 1) as f32
}

pub(super) fn feat_dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dhz, ddb) = ((a.0 - b.0) / 500.0, (a.1 - b.1) / 24.0);
    (dhz * dhz + 0.25 * ddb * ddb).sqrt()
}

pub(super) fn spectral_centroid_hz(samples: &[f32], sr: u32) -> f32 {
    const N: usize = 256;
    if samples.len() < 16 {
        return 0.0;
    }
    let (mut num, mut den, mut off, bin_hz) = (0.0f64, 0.0f64, 0usize, f64::from(sr) / N as f64);
    loop {
        let (mut re, mut im) = ([0.0f32; N], [0.0f32; N]);
        let len = (off + N).min(samples.len()) - off;
        for i in 0..len {
            re[i] = samples[off + i] * 0.5 * (1.0 - (2.0 * PI * i as f32 / (N - 1) as f32).cos());
        }
        fft_radix2(&mut re, &mut im);
        for k in 1..(N / 2) {
            let mag = (f64::from(re[k]).powi(2) + f64::from(im[k]).powi(2)).sqrt();
            num += (k as f64 * bin_hz) * mag;
            den += mag;
        }
        if off + N >= samples.len() {
            break;
        }
        off += N / 2;
    }
    if den > 1e-9 {
        (num / den) as f32
    } else {
        0.0
    }
}

fn fft_radix2(re: &mut [f32], im: &mut [f32]) {
    let (n, mut j) = (re.len(), 0usize);
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2usize;
    while len <= n {
        let ang = -2.0 * PI / len as f32;
        let (wl_re, wl_im, half) = (ang.cos(), ang.sin(), len / 2);
        for i in (0..n).step_by(len) {
            let (mut w_re, mut w_im) = (1.0f32, 0.0f32);
            for k in 0..half {
                let (u_re, u_im) = (re[i + k], im[i + k]);
                let v_re = re[i + k + half] * w_re - im[i + k + half] * w_im;
                let v_im = re[i + k + half] * w_im + im[i + k + half] * w_re;
                re[i + k] = u_re + v_re;
                im[i + k] = u_im + v_im;
                re[i + k + half] = u_re - v_re;
                im[i + k + half] = u_im - v_im;
                (w_re, w_im) = (w_re * wl_re - w_im * wl_im, w_re * wl_im + w_im * wl_re);
            }
        }
        len <<= 1;
    }
}
