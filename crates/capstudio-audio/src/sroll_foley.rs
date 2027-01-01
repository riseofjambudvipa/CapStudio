// SPDX-License-Identifier: Apache-2.0
//! Milestone 30.4 — 3-Layer Procedural S-Roll Auto-Foley Engine with 12 kHz Phone LPF.

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

/// Default ambient room-tone / pink-noise bed RMS target (`-26 dBFS`).
pub const SROLL_BED_TARGET_DB: f32 = -26.0;
/// Default tactile foley peak target (`-18 dBFS`).
pub const SROLL_TACTILE_TARGET_DB: f32 = -18.0;
/// Default transition whoosh/riser/impact peak target (`-13 dBFS`, within `-12..-14 dB`).
pub const SROLL_TRANSITION_TARGET_DB: f32 = -13.0;
/// Mandatory phone-speaker low-pass filter cutoff (`12 kHz`).
pub const SROLL_PHONE_LPF_HZ: f32 = 12_000.0;
/// Master output peak ceiling (`-1.0 dBFS`).
pub const SROLL_PEAK_CEILING_DBFS: f32 = -1.0;

/// Procedural S-Roll foley event kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SRollFoleyEventKind {
    /// Short bandpassed tactile UI click (`8 ms`).
    Click,
    /// Pitch-drooping tactile bubble pop (`35 ms`).
    Pop,
    /// Dual-transient mechanical keystroke (`18 ms`).
    Keystroke,
    /// Swept bandpass transition whoosh.
    Whoosh,
    /// Harmonic + filtered-noise tension riser.
    Riser,
    /// Sub-bass drop + transient impact hit.
    Impact,
}

/// Timed event on the S-Roll auto-foley timeline.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SRollFoleyEvent {
    /// Event start offset in milliseconds.
    pub timestamp_ms: u64,
    /// Event synthesis kind.
    pub kind: SRollFoleyEventKind,
    /// Event duration in milliseconds (clamped per kind if 0).
    pub duration_ms: u64,
    /// Per-event gain trim in dB (`-12.0..=6.0`).
    pub gain_offset_db: f32,
}

/// Configuration for 3-layer procedural S-Roll auto-foley synthesis.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SRollFoleyConfig {
    /// Output sample rate in Hz (`16_000..=192_000`).
    pub sample_rate_hz: u32,
    /// Total bed duration in milliseconds (`100..=600_000`).
    pub duration_ms: u64,
    /// Deterministic PRNG seed.
    pub seed: u64,
    /// Layer 1 ambient bed RMS target in dBFS (`-26.0` default).
    pub bed_gain_db: f32,
    /// Layer 2 tactile foley peak target in dBFS (`-18.0` default).
    pub tactile_gain_db: f32,
    /// Layer 3 transition sweep peak target in dBFS (`-13.0` default).
    pub transition_gain_db: f32,
    /// Mandatory phone-speaker LPF cutoff in Hz (`12_000.0` default).
    pub phone_lpf_hz: f32,
    /// Output peak ceiling in dBFS (`-1.0` default).
    pub peak_ceiling_dbfs: f32,
}

impl Default for SRollFoleyConfig {
    fn default() -> Self {
        Self {
            sample_rate_hz: 48_000,
            duration_ms: 2_000,
            seed: 0x5201_10F0_1E70_0001,
            bed_gain_db: SROLL_BED_TARGET_DB,
            tactile_gain_db: SROLL_TACTILE_TARGET_DB,
            transition_gain_db: SROLL_TRANSITION_TARGET_DB,
            phone_lpf_hz: SROLL_PHONE_LPF_HZ,
            peak_ceiling_dbfs: SROLL_PEAK_CEILING_DBFS,
        }
    }
}

/// Per-layer RMS and peak telemetry in dBFS.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SRollLayerStats {
    /// Layer RMS level in dBFS.
    pub rms_dbfs: f32,
    /// Layer peak level in dBFS.
    pub peak_dbfs: f32,
}

/// Output report and rendered mono PCM buffer from the S-Roll auto-foley engine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SRollFoleyReport {
    /// Layer 1 ambient bed stats.
    pub bed_stats: SRollLayerStats,
    /// Layer 2 tactile foley stats.
    pub tactile_stats: SRollLayerStats,
    /// Layer 3 transition sweep stats.
    pub transition_stats: SRollLayerStats,
    /// Final mastered mix peak in dBFS.
    pub mix_peak_dbfs: f32,
    /// Rendered mono PCM samples.
    pub samples: Vec<f32>,
}

struct XorShift64(u64);

impl XorShift64 {
    fn new(seed: u64) -> Self {
        Self(if seed == 0 { 0xCAFE_BABE_1234_5678 } else { seed })
    }

    #[inline]
    fn next_f64(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x as f64 / u64::MAX as f64) * 2.0 - 1.0
    }
}

#[derive(Clone, Copy)]
struct LpfBiquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl LpfBiquad {
    fn new(sr: f64, cutoff_hz: f64, q: f64) -> Self {
        let safe_sr = sr.max(100.0);
        let hi = (0.45 * safe_sr).max(40.0);
        let fc = if cutoff_hz.is_finite() { cutoff_hz.clamp(40.0, hi) } else { 40.0 };
        let w0 = 2.0 * PI * fc / safe_sr;
        let (s, c) = w0.sin_cos();
        let alpha = s / (2.0 * q.max(0.1));
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 - c) * 0.5) / a0,
            b1: (1.0 - c) / a0,
            b2: ((1.0 - c) * 0.5) / a0,
            a1: (-2.0 * c) / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

fn db_to_lin(db: f32) -> f64 {
    10.0_f64.powf(f64::from(db) / 20.0)
}

fn stats_of(buf: &[f64]) -> SRollLayerStats {
    let mut peak = 0.0_f64;
    let mut sum_sq = 0.0_f64;
    for &x in buf {
        let a = x.abs();
        if a > peak {
            peak = a;
        }
        sum_sq += a * a;
    }
    let rms = (sum_sq / buf.len().max(1) as f64).sqrt();
    let to_db = |v: f64| if v <= 1e-6 { -120.0 } else { (20.0 * v.log10()) as f32 };
    SRollLayerStats { rms_dbfs: to_db(rms), peak_dbfs: to_db(peak) }
}

fn normalize_peak(buf: &mut [f64], target_lin: f64) {
    let peak = buf.iter().fold(0.0_f64, |acc, &x| acc.max(x.abs()));
    if peak > 1e-9 {
        let scale = target_lin / peak;
        for x in buf.iter_mut() {
            *x *= scale;
        }
    }
}

/// Applies the mandatory 24 dB/oct (2-stage biquad) phone-speaker LPF to a signal.
pub fn apply_phone_speaker_lpf(samples: &mut [f64], sample_rate_hz: u32, cutoff_hz: f32) {
    if sample_rate_hz < 100 || !cutoff_hz.is_finite() {
        return;
    }
    let sr = f64::from(sample_rate_hz);
    let mut s1 = LpfBiquad::new(sr, f64::from(cutoff_hz), std::f64::consts::FRAC_1_SQRT_2);
    let mut s2 = LpfBiquad::new(sr, f64::from(cutoff_hz), std::f64::consts::FRAC_1_SQRT_2);
    for x in samples.iter_mut() {
        *x = s2.process(s1.process(*x));
    }
}

fn synth_event(ev: SRollFoleyEvent, sr: f64, rng: &mut XorShift64) -> Vec<f64> {
    let default_ms = match ev.kind {
        SRollFoleyEventKind::Click => 8,
        SRollFoleyEventKind::Pop => 35,
        SRollFoleyEventKind::Keystroke => 18,
        SRollFoleyEventKind::Whoosh => 260,
        SRollFoleyEventKind::Riser => 420,
        SRollFoleyEventKind::Impact => 220,
    };
    let dur_ms = if ev.duration_ms == 0 { default_ms } else { ev.duration_ms.min(60_000) };
    let len = ((dur_ms as f64 * sr) / 1000.0).round().max(16.0) as usize;
    let mut buf = vec![0.0_f64; len];
    match ev.kind {
        SRollFoleyEventKind::Click => {
            for (i, slot) in buf.iter_mut().enumerate() {
                let u = i as f64 / len as f64;
                let t = i as f64 / sr;
                *slot = (-u * 8.0).exp() * (2.0 * PI * 2800.0 * t).sin() * (0.6 + 0.4 * rng.next_f64());
            }
        }
        SRollFoleyEventKind::Pop => {
            let mut phase = 0.0;
            for (i, slot) in buf.iter_mut().enumerate() {
                let u = i as f64 / len as f64;
                let freq = 420.0 - 310.0 * u;
                phase += 2.0 * PI * freq / sr;
                let env = (u * PI).sin() * (-u * 3.0).exp();
                *slot = phase.sin() * env;
            }
        }
        SRollFoleyEventKind::Keystroke => {
            for (i, slot) in buf.iter_mut().enumerate() {
                let u = i as f64 / len as f64;
                let t = i as f64 / sr;
                let snap = (-u * 12.0).exp() * (2.0 * PI * 3800.0 * t).sin();
                let thump = (-u * 6.0).exp() * (2.0 * PI * 900.0 * t).sin();
                *slot = 0.65 * snap + 0.35 * thump;
            }
        }
        SRollFoleyEventKind::Whoosh => {
            let mut lpf = LpfBiquad::new(sr, 1200.0, 1.2);
            for (i, slot) in buf.iter_mut().enumerate() {
                let u = i as f64 / len as f64;
                let env = 0.5 - 0.5 * (2.0 * PI * u).cos();
                let n = rng.next_f64();
                *slot = lpf.process(n) * env;
            }
        }
        SRollFoleyEventKind::Riser => {
            let mut phase = 0.0;
            for (i, slot) in buf.iter_mut().enumerate() {
                let u = i as f64 / len as f64;
                let freq = 120.0 + 1680.0 * u * u;
                phase += 2.0 * PI * freq / sr;
                let env = u * u * (1.0 - 0.1 * u);
                *slot = (0.75 * phase.sin() + 0.25 * rng.next_f64()) * env;
            }
        }
        SRollFoleyEventKind::Impact => {
            let mut phase = 0.0;
            for (i, slot) in buf.iter_mut().enumerate() {
                let u = i as f64 / len as f64;
                let freq = 110.0 - 72.0 * u.sqrt();
                phase += 2.0 * PI * freq / sr;
                let sub = phase.sin() * (-u * 4.5).exp();
                let hit = rng.next_f64() * (-u * 18.0).exp();
                *slot = 0.8 * sub + 0.2 * hit;
            }
        }
    }
    buf
}

/// Renders a deterministic 3-layer procedural S-Roll auto-foley bed with mandatory 12 kHz phone LPF.
pub fn render_sroll_foley_mono(
    events: &[SRollFoleyEvent],
    config: &SRollFoleyConfig,
) -> AudioResult<SRollFoleyReport> {
    if !(16_000..=192_000).contains(&config.sample_rate_hz) {
        return Err(AudioError::InvalidSampleRate(config.sample_rate_hz));
    }
    let gains_ok = [config.bed_gain_db, config.tactile_gain_db, config.transition_gain_db]
        .iter()
        .all(|g| g.is_finite() && (-96.0..=12.0).contains(g));
    if !(100..=600_000).contains(&config.duration_ms)
        || !gains_ok
        || !config.phone_lpf_hz.is_finite()
        || config.phone_lpf_hz < 1_000.0
        || !config.peak_ceiling_dbfs.is_finite()
        || !(-12.0..=0.0).contains(&config.peak_ceiling_dbfs)
    {
        return Err(AudioError::InvalidArgument("invalid sroll_foley config".to_string()));
    }
    for ev in events {
        if ev.timestamp_ms > config.duration_ms || ev.duration_ms > 60_000 || !ev.gain_offset_db.is_finite() {
            return Err(AudioError::InvalidArgument(
                "foley event timestamp/duration out of bounds or gain non-finite".to_string(),
            ));
        }
    }

    const MAX_SROLL_FOLEY_SAMPLES: usize = 28_800_000;
    let sr = f64::from(config.sample_rate_hz);
    let total_samples_u64 = (config.duration_ms.saturating_mul(u64::from(config.sample_rate_hz)) + 500) / 1000;
    let total_samples = usize::try_from(total_samples_u64)
        .map_err(|_| AudioError::InvalidArgument("sroll_foley sample count overflow".to_string()))?;
    if total_samples > MAX_SROLL_FOLEY_SAMPLES {
        return Err(AudioError::InvalidArgument("sroll_foley total samples exceed safety cap".to_string()));
    }
    let mut rng = XorShift64::new(config.seed);

    // Layer 1: Paul Kellet pink-noise + 120 Hz room-tone bed normalized to bed_gain_db RMS.
    let mut bed = vec![0.0_f64; total_samples];
    let (mut b0, mut b1, mut b2, mut b3, mut b4, mut b5, mut b6) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let mut room_lpf = LpfBiquad::new(sr, 120.0, 0.707);
    for slot in &mut bed {
        let w = rng.next_f64();
        b0 = 0.99886 * b0 + w * 0.0555179;
        b1 = 0.99332 * b1 + w * 0.0750759;
        b2 = 0.96900 * b2 + w * 0.1538520;
        b3 = 0.86650 * b3 + w * 0.3104856;
        b4 = 0.55000 * b4 + w * 0.5329522;
        b5 = -0.7616 * b5 - w * 0.0168980;
        let pink = (b0 + b1 + b2 + b3 + b4 + b5 + b6 + w * 0.5362) * 0.11;
        b6 = w * 0.115926;
        *slot = 0.65 * pink + 0.35 * room_lpf.process(pink);
    }
    let bed_rms = (bed.iter().map(|x| x * x).sum::<f64>() / total_samples.max(1) as f64).sqrt();
    if bed_rms > 1e-9 {
        let scale = db_to_lin(config.bed_gain_db) / bed_rms;
        for x in &mut bed {
            *x *= scale;
        }
    }

    // Layer 2 (tactile) & Layer 3 (transition) event synthesis.
    let mut tactile = vec![0.0_f64; total_samples];
    let mut transition = vec![0.0_f64; total_samples];
    for &ev in events {
        let mut ev_buf = synth_event(ev, sr, &mut rng);
        let is_tactile = matches!(
            ev.kind,
            SRollFoleyEventKind::Click | SRollFoleyEventKind::Pop | SRollFoleyEventKind::Keystroke
        );
        let target_db = if is_tactile { config.tactile_gain_db } else { config.transition_gain_db }
            + ev.gain_offset_db.clamp(-12.0, 6.0);
        normalize_peak(&mut ev_buf, db_to_lin(target_db));
        let start = ((ev.timestamp_ms as f64 * sr) / 1000.0).round() as usize;
        let dst = if is_tactile { &mut tactile } else { &mut transition };
        for (k, &val) in ev_buf.iter().enumerate() {
            if let Some(slot) = dst.get_mut(start + k) {
                *slot += val;
            }
        }
    }

    let bed_stats = stats_of(&bed);
    let tactile_stats = stats_of(&tactile);
    let transition_stats = stats_of(&transition);

    let mut mix: Vec<f64> = (0..total_samples)
        .map(|i| bed[i] + tactile[i] + transition[i])
        .collect();
    apply_phone_speaker_lpf(&mut mix, config.sample_rate_hz, config.phone_lpf_hz);

    let ceiling_lin = db_to_lin(config.peak_ceiling_dbfs);
    let samples: Vec<f32> = mix
        .into_iter()
        .map(|x| x.clamp(-ceiling_lin, ceiling_lin) as f32)
        .collect();
    let mix_peak = samples.iter().fold(0.0_f32, |acc, &x| acc.max(x.abs()));
    let mix_peak_dbfs = if mix_peak <= 1e-6 { -120.0 } else { 20.0 * mix_peak.log10() };

    Ok(SRollFoleyReport {
        bed_stats,
        tactile_stats,
        transition_stats,
        mix_peak_dbfs,
        samples,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sroll_foley_layer_db_bounds_and_bit_determinism() {
        let events = vec![
            SRollFoleyEvent { timestamp_ms: 100, kind: SRollFoleyEventKind::Click, duration_ms: 8, gain_offset_db: 0.0 },
            SRollFoleyEvent { timestamp_ms: 300, kind: SRollFoleyEventKind::Pop, duration_ms: 35, gain_offset_db: 0.0 },
            SRollFoleyEvent { timestamp_ms: 500, kind: SRollFoleyEventKind::Keystroke, duration_ms: 18, gain_offset_db: 0.0 },
            SRollFoleyEvent { timestamp_ms: 700, kind: SRollFoleyEventKind::Whoosh, duration_ms: 260, gain_offset_db: 0.0 },
            SRollFoleyEvent { timestamp_ms: 1100, kind: SRollFoleyEventKind::Riser, duration_ms: 400, gain_offset_db: 0.0 },
            SRollFoleyEvent { timestamp_ms: 1600, kind: SRollFoleyEventKind::Impact, duration_ms: 220, gain_offset_db: 0.0 },
        ];
        let cfg = SRollFoleyConfig::default();
        let r1 = render_sroll_foley_mono(&events, &cfg);
        let r2 = render_sroll_foley_mono(&events, &cfg);
        assert!(r1.is_ok() && r2.is_ok());
        if let (Ok(a), Ok(b)) = (r1, r2) {
            assert_eq!(a.samples, b.samples);
            assert!((a.bed_stats.rms_dbfs - SROLL_BED_TARGET_DB).abs() <= 1.5);
            assert!((a.tactile_stats.peak_dbfs - SROLL_TACTILE_TARGET_DB).abs() <= 1.5);
            assert!((a.transition_stats.peak_dbfs - SROLL_TRANSITION_TARGET_DB).abs() <= 1.5);
            assert!(a.mix_peak_dbfs <= -0.99);
        }
    }

    #[test]
    fn sroll_foley_12khz_lpf_attenuates_16khz_sine() {
        let sr = 48_000_u32;
        let mut s1k: Vec<f64> = (0..4800).map(|i| (2.0 * PI * 1000.0 * i as f64 / f64::from(sr)).sin()).collect();
        let mut s16k: Vec<f64> = (0..4800).map(|i| (2.0 * PI * 16_000.0 * i as f64 / f64::from(sr)).sin()).collect();
        apply_phone_speaker_lpf(&mut s1k, sr, SROLL_PHONE_LPF_HZ);
        apply_phone_speaker_lpf(&mut s16k, sr, SROLL_PHONE_LPF_HZ);
        let rms = |v: &[f64]| (v[400..].iter().map(|x| x * x).sum::<f64>() / (v.len() - 400) as f64).sqrt();
        let atten_db = 20.0 * (rms(&s1k) / rms(&s16k).max(1e-9)).log10();
        assert!(atten_db >= 10.0, "expected >= 10 dB attenuation at 16 kHz, got {atten_db:.2} dB");
    }
}
