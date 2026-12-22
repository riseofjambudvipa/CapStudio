// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust, Zero-GPL First-Order Ambisonics (FOA) AmbiX (ACN/SN3D) spatial
//! encoder, exact `SO(3)` 3D soundfield rotator, and stereo binaural decoder.
//!
//! Channel ordering follows the AmbiX convention `[W, Y, Z, X]` with SN3D
//! normalization (`W = 1`, `Y = sin(az) * cos(el)`, `Z = sin(el)`,
//! `X = cos(az) * cos(el)`), where `+azimuth` is left, `0°` is front (`+X`),
//! and `+elevation` is up (`+Z`).

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

/// Number of channels in First-Order Ambisonics (`W, Y, Z, X`).
pub const FOA_CHANNEL_COUNT: usize = 4;

/// Maximum supported frame count per FOA buffer (10 s at 48 kHz).
pub const MAX_FOA_FRAMES: usize = 480_000;

const MIN_SAMPLE_RATE_HZ: u32 = 8_000;
const MAX_SAMPLE_RATE_HZ: u32 = 384_000;
const MIN_DISTANCE_M: f64 = 0.1;
const ITD_DELAY_SECONDS: f64 = 0.00025;
const ILD_SHADOW_CUTOFF_HZ: f64 = 3_500.0;

/// Spatial encoding configuration for [`encode_mono_to_foa_ambix`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FoaSourceConfig {
    /// Horizontal source angle in degrees (`0.0` front, `+90.0` left, `-90.0` right).
    pub azimuth_deg: f32,
    /// Vertical source angle in degrees (`0.0` horizon, `+90.0` zenith, `-90.0` nadir).
    pub elevation_deg: f32,
    /// Source distance from listener origin in meters (`> 0.0`).
    pub distance_m: f32,
    /// Audio sample rate in Hz (`8_000..=384_000`).
    pub sample_rate: u32,
}

impl Default for FoaSourceConfig {
    fn default() -> Self {
        Self {
            azimuth_deg: 0.0,
            elevation_deg: 0.0,
            distance_m: 1.0,
            sample_rate: 48_000,
        }
    }
}

impl FoaSourceConfig {
    /// Validates sample rate and numeric bounds for FOA encoding.
    pub fn validate(&self) -> AudioResult<()> {
        validate_sample_rate(self.sample_rate)?;
        if !self.azimuth_deg.is_finite() {
            return Err(AudioError::InvalidArgument(format!(
                "azimuth_deg must be finite, got {}",
                self.azimuth_deg
            )));
        }
        if !self.elevation_deg.is_finite() {
            return Err(AudioError::InvalidArgument(format!(
                "elevation_deg must be finite, got {}",
                self.elevation_deg
            )));
        }
        if !self.distance_m.is_finite() || self.distance_m <= 0.0 {
            return Err(AudioError::InvalidArgument(format!(
                "distance_m must be finite and > 0.0, got {}",
                self.distance_m
            )));
        }
        Ok(())
    }
}

/// Euler rotation angles in degrees for [`rotate_foa_so3`].
///
/// Applied as `R = R_z(yaw) * R_y(pitch) * R_x(roll)` to the directional
/// `(X, Y, Z)` triplet while leaving the omnidirectional `W` channel invariant.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct FoaRotationDeg {
    /// Rotation around `+Z` axis (horizontal pan) in degrees.
    pub yaw_deg: f32,
    /// Rotation around `+Y` axis (vertical tilt) in degrees.
    pub pitch_deg: f32,
    /// Rotation around `+X` axis (bank/roll) in degrees.
    pub roll_deg: f32,
}

impl FoaRotationDeg {
    /// Validates that all Euler rotation angles are finite.
    pub fn validate(&self) -> AudioResult<()> {
        if !self.yaw_deg.is_finite() {
            return Err(AudioError::InvalidArgument(format!(
                "yaw_deg must be finite, got {}",
                self.yaw_deg
            )));
        }
        if !self.pitch_deg.is_finite() {
            return Err(AudioError::InvalidArgument(format!(
                "pitch_deg must be finite, got {}",
                self.pitch_deg
            )));
        }
        if !self.roll_deg.is_finite() {
            return Err(AudioError::InvalidArgument(format!(
                "roll_deg must be finite, got {}",
                self.roll_deg
            )));
        }
        Ok(())
    }
}

/// Planar First-Order Ambisonics buffer in AmbiX ACN/SN3D order `[W, Y, Z, X]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FoaBuffer {
    /// ACN 0 (`W`): omnidirectional pressure component.
    pub w: Vec<f32>,
    /// ACN 1 (`Y`): left-right dipole component (`+Y` left).
    pub y: Vec<f32>,
    /// ACN 2 (`Z`): up-down dipole component (`+Z` up).
    pub z: Vec<f32>,
    /// ACN 3 (`X`): front-back dipole component (`+X` front).
    pub x: Vec<f32>,
    /// Audio sample rate in Hz (`8_000..=384_000`).
    pub sample_rate: u32,
}

impl FoaBuffer {
    /// Validates sample rate, non-empty matched channel lengths, frame limits,
    /// and finiteness of every sample across all four FOA channels.
    pub fn validate(&self) -> AudioResult<()> {
        validate_sample_rate(self.sample_rate)?;
        let len = self.w.len();
        if len == 0 {
            return Err(AudioError::InvalidBufferLayout(
                "FOA buffer must not be empty".to_string(),
            ));
        }
        if len > MAX_FOA_FRAMES {
            return Err(AudioError::InvalidBufferLayout(format!(
                "FOA buffer length {len} exceeds MAX_FOA_FRAMES ({MAX_FOA_FRAMES})"
            )));
        }
        if self.y.len() != len || self.z.len() != len || self.x.len() != len {
            return Err(AudioError::InvalidBufferLayout(format!(
                "FOA channel length mismatch: w={len}, y={}, z={}, x={}",
                self.y.len(),
                self.z.len(),
                self.x.len()
            )));
        }
        check_finite_slice("w", &self.w)?;
        check_finite_slice("y", &self.y)?;
        check_finite_slice("z", &self.z)?;
        check_finite_slice("x", &self.x)?;
        Ok(())
    }

    /// Computes total soundfield energy `sum(W^2 + Y^2 + Z^2 + X^2)` in `f64`.
    pub fn total_energy(&self) -> f64 {
        let mut energy = 0.0_f64;
        for (((&w, &y), &z), &x) in self
            .w
            .iter()
            .zip(self.y.iter())
            .zip(self.z.iter())
            .zip(self.x.iter())
        {
            let wf = w as f64;
            let yf = y as f64;
            let zf = z as f64;
            let xf = x as f64;
            energy += wf * wf + yf * yf + zf * zf + xf * xf;
        }
        energy
    }
}

/// Decoded stereo binaural output and energy telemetry from [`decode_foa_to_stereo_binaural`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FoaStereoOutput {
    /// Left ear output samples clamped to `[-1.0, 1.0]`.
    pub left: Vec<f32>,
    /// Right ear output samples clamped to `[-1.0, 1.0]`.
    pub right: Vec<f32>,
    /// Total FOA input energy `sum(W^2 + Y^2 + Z^2 + X^2)`.
    pub energy_before: f64,
    /// Total stereo output energy `sum(L^2 + R^2)`.
    pub energy_after: f64,
    /// Maximum absolute amplitude across both output channels.
    pub peak_abs: f32,
}

#[inline]
fn validate_sample_rate(sample_rate: u32) -> AudioResult<()> {
    if !(MIN_SAMPLE_RATE_HZ..=MAX_SAMPLE_RATE_HZ).contains(&sample_rate) {
        return Err(AudioError::InvalidSampleRate(sample_rate));
    }
    Ok(())
}

fn check_finite_slice(label: &str, samples: &[f32]) -> AudioResult<()> {
    if let Some((idx, s)) = samples.iter().enumerate().find(|(_, s)| !s.is_finite()) {
        return Err(AudioError::InvalidArgument(format!(
            "non-finite sample in channel '{label}' at index {idx}: {s}"
        )));
    }
    Ok(())
}

/// Encodes a mono PCM slice into a 4-channel AmbiX (ACN/SN3D) [`FoaBuffer`].
///
/// Fails closed on empty audio, frame counts exceeding [`MAX_FOA_FRAMES`],
/// non-finite samples or angles, invalid sample rates, or `distance_m <= 0.0`.
pub fn encode_mono_to_foa_ambix(mono: &[f32], config: &FoaSourceConfig) -> AudioResult<FoaBuffer> {
    config.validate()?;
    if mono.is_empty() {
        return Err(AudioError::InvalidBufferLayout(
            "mono input buffer must not be empty".to_string(),
        ));
    }
    if mono.len() > MAX_FOA_FRAMES {
        return Err(AudioError::InvalidBufferLayout(format!(
            "mono input length {} exceeds MAX_FOA_FRAMES ({MAX_FOA_FRAMES})",
            mono.len()
        )));
    }
    check_finite_slice("mono", mono)?;

    let az = (config.azimuth_deg as f64).to_radians();
    let el = (config.elevation_deg as f64).to_radians();
    let cos_el = el.cos();
    let atten = 1.0 / (config.distance_m as f64).max(MIN_DISTANCE_M);

    let gw = atten;
    let gy = atten * az.sin() * cos_el;
    let gz = atten * el.sin();
    let gx = atten * az.cos() * cos_el;

    let n = mono.len();
    let mut w = Vec::with_capacity(n);
    let mut y = Vec::with_capacity(n);
    let mut z = Vec::with_capacity(n);
    let mut x = Vec::with_capacity(n);

    for &sample in mono {
        let s = sample as f64;
        w.push((s * gw) as f32);
        y.push((s * gy) as f32);
        z.push((s * gz) as f32);
        x.push((s * gx) as f32);
    }

    Ok(FoaBuffer { w, y, z, x, sample_rate: config.sample_rate })
}

/// Applies an exact `SO(3)` 3D rotation (`R = R_z(yaw) * R_y(pitch) * R_x(roll)`)
/// in `f64` to the `(X, Y, Z)` dipole channels while leaving `W` invariant.
///
/// Fails closed on invalid buffers or non-finite rotation angles.
pub fn rotate_foa_so3(buffer: &FoaBuffer, rotation: &FoaRotationDeg) -> AudioResult<FoaBuffer> {
    buffer.validate()?;
    rotation.validate()?;

    let (sz, cz) = (rotation.yaw_deg as f64).to_radians().sin_cos();
    let (sy, cy) = (rotation.pitch_deg as f64).to_radians().sin_cos();
    let (sx, cx) = (rotation.roll_deg as f64).to_radians().sin_cos();

    // R = R_z(yaw) * R_y(pitch) * R_x(roll)
    let (r00, r01, r02) = (cz * cy, cz * sy * sx - sz * cx, cz * sy * cx + sz * sx);
    let (r10, r11, r12) = (sz * cy, sz * sy * sx + cz * cx, sz * sy * cx - cz * sx);
    let (r20, r21, r22) = (-sy, cy * sx, cy * cx);

    let n = buffer.w.len();
    let mut out_y = Vec::with_capacity(n);
    let mut out_z = Vec::with_capacity(n);
    let mut out_x = Vec::with_capacity(n);

    for ((&yi, &zi), &xi) in buffer.y.iter().zip(buffer.z.iter()).zip(buffer.x.iter()) {
        let (xf, yf, zf) = (xi as f64, yi as f64, zi as f64);
        out_x.push((r00 * xf + r01 * yf + r02 * zf) as f32);
        out_y.push((r10 * xf + r11 * yf + r12 * zf) as f32);
        out_z.push((r20 * xf + r21 * yf + r22 * zf) as f32);
    }

    Ok(FoaBuffer { w: buffer.w.clone(), y: out_y, z: out_z, x: out_x, sample_rate: buffer.sample_rate })
}

struct SimpleFractionalDelay {
    buf: Vec<f64>,
    write_pos: usize,
}

impl SimpleFractionalDelay {
    fn new(max_delay_samples: usize) -> Self {
        Self { buf: vec![0.0; max_delay_samples.saturating_add(4)], write_pos: 0 }
    }

    #[inline]
    fn push_and_read(&mut self, sample: f64, delay_samples: f64) -> f64 {
        let len = self.buf.len();
        self.buf[self.write_pos] = sample;
        let d = delay_samples.max(0.0).min((len.saturating_sub(2)) as f64);
        let d_int = d.floor() as usize;
        let frac = d - d_int as f64;
        let idx0 = (self.write_pos + len - d_int) % len;
        let idx1 = (idx0 + len - 1) % len;
        let out = self.buf[idx0] * (1.0 - frac) + self.buf[idx1] * frac;
        self.write_pos = (self.write_pos + 1) % len;
        out
    }
}

struct OnePoleLowpass {
    alpha: f64,
    state: f64,
}

impl OnePoleLowpass {
    fn new(cutoff_hz: f64, sample_rate: f64) -> Self {
        let fc = cutoff_hz.clamp(20.0, sample_rate * 0.45);
        let dt = 1.0 / sample_rate;
        let rc = 1.0 / (std::f64::consts::TAU * fc);
        Self { alpha: dt / (rc + dt), state: 0.0 }
    }

    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        self.state += self.alpha * (x - self.state);
        self.state
    }
}

/// Decodes an AmbiX (ACN/SN3D) [`FoaBuffer`] into stereo binaural output using
/// virtual-cardioid decoding with subtle ~0.25 ms ITD fractional delay and
/// one-pole ILD head-shadow filtering on the contralateral component.
///
/// Output samples are guaranteed finite and clamped to `[-1.0, 1.0]`.
pub fn decode_foa_to_stereo_binaural(buffer: &FoaBuffer) -> AudioResult<FoaStereoOutput> {
    buffer.validate()?;

    let sr = buffer.sample_rate as f64;
    let itd_samples = ITD_DELAY_SECONDS * sr;
    let max_delay = itd_samples.ceil() as usize;
    let mut delay_l = SimpleFractionalDelay::new(max_delay);
    let mut delay_r = SimpleFractionalDelay::new(max_delay);
    let mut shadow_l = OnePoleLowpass::new(ILD_SHADOW_CUTOFF_HZ, sr);
    let mut shadow_r = OnePoleLowpass::new(ILD_SHADOW_CUTOFF_HZ, sr);

    let energy_before = buffer.total_energy();
    let n = buffer.w.len();
    let mut left = Vec::with_capacity(n);
    let mut right = Vec::with_capacity(n);
    let mut energy_after = 0.0_f64;
    let mut peak_abs = 0.0_f32;

    for (((&wi, &yi), &zi), &xi) in buffer.w.iter().zip(buffer.y.iter()).zip(buffer.z.iter()).zip(buffer.x.iter()) {
        let (w, y, z, x) = (wi as f64, yi as f64, zi as f64, xi as f64);

        // Linear virtual-cardioid decoding with subtle ITD delay + ILD shelf on the side cue.
        let omni_front = 0.5 * (w + 0.15 * x + 0.05 * z);
        let y_side_l = shadow_l.process(delay_l.push_and_read(y, itd_samples));
        let y_side_r = shadow_r.process(delay_r.push_and_read(y, itd_samples));

        let l_raw = omni_front + 0.35 * y + 0.075 * y_side_l;
        let r_raw = omni_front - 0.35 * y - 0.075 * y_side_r;

        let l_clamped = if l_raw.is_finite() { l_raw.clamp(-1.0, 1.0) } else { 0.0 };
        let r_clamped = if r_raw.is_finite() { r_raw.clamp(-1.0, 1.0) } else { 0.0 };

        energy_after += l_clamped * l_clamped + r_clamped * r_clamped;
        let (lf, rf) = (l_clamped as f32, r_clamped as f32);
        peak_abs = peak_abs.max(lf.abs()).max(rf.abs());
        left.push(lf);
        right.push(rf);
    }

    Ok(FoaStereoOutput { left, right, energy_before, energy_after, peak_abs })
}
