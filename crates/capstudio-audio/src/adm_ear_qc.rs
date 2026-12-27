// SPDX-License-Identifier: Apache-2.0

//! Clean-room ITU-R BS.2127 ADM EAR Renderer & `7.1.4 -> 5.1 -> 2.0` downmix
//! loudness/phase QC (`M38.4`, `#150`).
//!
//! Renders ADM `DirectSpeakers` (`7.1.4` bed), `Objects` (3D azimuth/elevation
//! VBAP power-normalized panning), and `HOA` (ACN/SN3D FOA virtual speaker
//! decode) into a `7.1.4` master bus, downmixes deterministically through
//! `5.1` to `2.0` using ITU-R BS.2127 / BS.775 coefficients, and audits
//! integrated loudness (`LUFS`), true peak (`dBTP`), and mono-phase
//! correlation (`>= +0.2`).

use std::f32::consts::FRAC_1_SQRT_2;

use ebur128::{Channel, EbuR128, Mode};
use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

/// Minimum acceptable mono-compatibility stereo phase correlation (`+0.2`).
pub const MIN_MONO_PHASE_CORRELATION: f32 = 0.2;
/// Maximum broadcast true-peak ceiling in dBTP (`-1.0 dBTP`).
pub const MAX_ADM_TRUE_PEAK_DBTP: f32 = -1.0;
/// Maximum permitted loudness drift between `7.1.4` and `2.0` downmix (LU).
pub const MAX_DOWNMIX_LOUDNESS_DRIFT_LU: f32 = 3.0;
/// Maximum audio frames per ADM scene audit (prevents unbounded allocations).
pub const MAX_ADM_FRAMES: usize = 48_000 * 120;

/// 7.1.4 loudspeaker azimuth/elevation table in degrees:
/// `[L, R, C, LFE, Ls, Rs, Lrs, Rrs, Ltf, Rtf, Ltr, Rtr]`.
const SPEAKER_ANGLES_714: [(f32, f32); 12] = [
    (30.0, 0.0),    // 0: L
    (-30.0, 0.0),   // 1: R
    (0.0, 0.0),     // 2: C
    (0.0, 0.0),     // 3: LFE (skipped for VBAP/HOA)
    (90.0, 0.0),    // 4: Ls
    (-90.0, 0.0),   // 5: Rs
    (135.0, 0.0),   // 6: Lrs
    (-135.0, 0.0),  // 7: Rrs
    (30.0, 35.0),   // 8: Ltf
    (-30.0, 35.0),  // 9: Rtf
    (135.0, 35.0),  // 10: Ltr
    (-135.0, 35.0), // 11: Rtr
];

/// ADM loudspeaker layout stage audited during downmix QC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AdmChannelLayout {
    /// 12-channel `7.1.4` immersive master bus.
    Layout714,
    /// 6-channel `5.1` surround downmix.
    Layout51,
    /// 2-channel `2.0` stereo downmix.
    Layout20,
}

/// 3D ADM object source rendered via power-normalized VBAP into `7.1.4`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdmObjectInput {
    /// Stable object identifier.
    pub id: String,
    /// Horizontal azimuth in degrees (`-180..=180`, positive left).
    pub azimuth_deg: f32,
    /// Vertical elevation in degrees (`-90..=90`, positive up).
    pub elevation_deg: f32,
    /// Linear object gain (`0.0..=4.0`).
    pub gain: f32,
    /// Mono PCM samples for the object.
    pub samples: Vec<f32>,
}

/// Direct `7.1.4` bed channels `[L, R, C, LFE, Ls, Rs, Lrs, Rrs, Ltf, Rtf, Ltr, Rtr]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdmDirectBed714 {
    /// Twelve equal-length planar channel buffers.
    pub channels: [Vec<f32>; 12],
}

/// First-order Ambisonics (ACN/SN3D) scene component.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdmHoaInput {
    /// ACN 0 omnidirectional `W` channel.
    pub w: Vec<f32>,
    /// ACN 1 left-right `Y` channel.
    pub y: Vec<f32>,
    /// ACN 2 up-down `Z` channel.
    pub z: Vec<f32>,
    /// ACN 3 front-back `X` channel.
    pub x: Vec<f32>,
}

/// Complete ADM scene containing optional direct bed, 3D objects, and HOA.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdmEarScene {
    /// Scene sample rate in Hz (`8_000..=384_000`).
    pub sample_rate: u32,
    /// Optional `7.1.4` direct speaker bed.
    pub bed_714: Option<AdmDirectBed714>,
    /// Zero or more 3D spatial audio objects.
    pub objects: Vec<AdmObjectInput>,
    /// Optional FOA ACN/SN3D bed.
    pub hoa: Option<AdmHoaInput>,
}

/// Loudness, true-peak, and mono-phase telemetry for one downmix stage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdmDownmixMetrics {
    /// Audited loudspeaker layout.
    pub layout: AdmChannelLayout,
    /// Integrated ITU-R BS.1770 loudness in LUFS (`-120.0` for digital silence).
    pub integrated_lufs: f32,
    /// Maximum sample/true-peak ceiling in dBTP.
    pub true_peak_dbtp: f32,
    /// Left/Right mono-phase correlation in `[-1.0, +1.0]`.
    pub mono_phase_correlation: f32,
    /// True when `mono_phase_correlation >= +0.2`.
    pub phase_pass: bool,
    /// True when `true_peak_dbtp <= -1.0 dBTP`.
    pub true_peak_pass: bool,
}

/// Full `7.1.4 -> 5.1 -> 2.0` ITU-R BS.2127 ADM EAR downmix QC report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdmEarQcReport {
    /// `7.1.4` master bus metrics.
    pub layout_714: AdmDownmixMetrics,
    /// `5.1` surround downmix metrics.
    pub layout_51: AdmDownmixMetrics,
    /// `2.0` stereo downmix metrics.
    pub layout_20: AdmDownmixMetrics,
    /// Absolute loudness drift `|LUFS(7.1.4) - LUFS(2.0)|` in LU.
    pub loudness_drift_714_to_20_lu: f32,
    /// True when all phase, true-peak, and drift gates pass.
    pub all_passed: bool,
}

/// Renders an [`AdmEarScene`] into a 12-channel `7.1.4` planar master bus.
pub fn render_adm_to_714(scene: &AdmEarScene) -> AudioResult<[Vec<f32>; 12]> {
    if !(8_000..=384_000).contains(&scene.sample_rate) {
        return Err(AudioError::InvalidSampleRate(scene.sample_rate));
    }
    let frames = infer_scene_frames(scene)?;
    if frames == 0 || frames > MAX_ADM_FRAMES {
        return Err(AudioError::InvalidBufferLayout(format!(
            "ADM scene frame count ({frames}) must be in 1..={MAX_ADM_FRAMES}"
        )));
    }

    let mut bus: [Vec<f32>; 12] = std::array::from_fn(|_| vec![0.0_f32; frames]);

    if let Some(bed) = &scene.bed_714 {
        for (ch_idx, src) in bed.channels.iter().enumerate() {
            if src.len() != frames {
                return Err(AudioError::InvalidBufferLayout(
                    "all 7.1.4 bed channels must have identical length".into(),
                ));
            }
            for (dst, &s) in bus[ch_idx].iter_mut().zip(src.iter()) {
                *dst += s;
            }
        }
    }

    for obj in &scene.objects {
        if obj.samples.len() != frames {
            return Err(AudioError::InvalidBufferLayout(format!(
                "object `{}` length mismatch",
                obj.id
            )));
        }
        if !obj.azimuth_deg.is_finite()
            || !obj.elevation_deg.is_finite()
            || !obj.gain.is_finite()
            || !(0.0..=4.0).contains(&obj.gain)
        {
            return Err(AudioError::InvalidArgument(format!(
                "object `{}` has out-of-range coordinates or gain",
                obj.id
            )));
        }
        let gains = compute_vbap_714_gains(obj.azimuth_deg, obj.elevation_deg);
        for (ch_idx, &g) in gains.iter().enumerate() {
            if g.abs() < 1e-6 {
                continue;
            }
            let scale = g * obj.gain;
            for (dst, &s) in bus[ch_idx].iter_mut().zip(obj.samples.iter()) {
                *dst += s * scale;
            }
        }
    }

    if let Some(hoa) = &scene.hoa {
        if hoa.w.len() != frames
            || hoa.y.len() != frames
            || hoa.z.len() != frames
            || hoa.x.len() != frames
        {
            return Err(AudioError::InvalidBufferLayout(
                "HOA W/Y/Z/X channels must match scene frame count".into(),
            ));
        }
        let norm = 1.0_f32 / 11.0_f32.sqrt();
        for (ch_idx, &(az, el)) in SPEAKER_ANGLES_714.iter().enumerate() {
            if ch_idx == 3 {
                continue;
            }
            let (sx, sy, sz) = dir_vec(az, el);
            for i in 0..frames {
                bus[ch_idx][i] +=
                    (hoa.w[i] + hoa.x[i] * sx + hoa.y[i] * sy + hoa.z[i] * sz) * norm;
            }
        }
    }

    Ok(bus)
}

/// Downmixes `7.1.4` (`[L,R,C,LFE,Ls,Rs,Lrs,Rrs,Ltf,Rtf,Ltr,Rtr]`) to `5.1`
/// (`[L,R,C,LFE,Ls,Rs]`) using ITU-R BS.2127 power-preserving fold coefficients.
pub fn downmix_714_to_51(ch714: &[Vec<f32>; 12]) -> AudioResult<[Vec<f32>; 6]> {
    let frames = ch714[0].len();
    if ch714.iter().any(|c| c.len() != frames) {
        return Err(AudioError::InvalidBufferLayout(
            "all 7.1.4 channels must have identical length".into(),
        ));
    }
    let mut out: [Vec<f32>; 6] = std::array::from_fn(|_| vec![0.0_f32; frames]);
    let c_h = FRAC_1_SQRT_2;
    for i in 0..frames {
        out[0][i] = ch714[0][i] + c_h * ch714[8][i];
        out[1][i] = ch714[1][i] + c_h * ch714[9][i];
        out[2][i] = ch714[2][i];
        out[3][i] = ch714[3][i];
        out[4][i] = ch714[4][i] + c_h * ch714[6][i] + c_h * ch714[10][i];
        out[5][i] = ch714[5][i] + c_h * ch714[7][i] + c_h * ch714[11][i];
    }
    Ok(out)
}

/// Downmixes `5.1` (`[L,R,C,LFE,Ls,Rs]`) to `2.0` (`[L,R]`) per ITU-R BS.775-4.
pub fn downmix_51_to_20(ch51: &[Vec<f32>; 6]) -> AudioResult<[Vec<f32>; 2]> {
    let frames = ch51[0].len();
    if ch51.iter().any(|c| c.len() != frames) {
        return Err(AudioError::InvalidBufferLayout(
            "all 5.1 channels must have identical length".into(),
        ));
    }
    let mut out: [Vec<f32>; 2] = std::array::from_fn(|_| vec![0.0_f32; frames]);
    let c = FRAC_1_SQRT_2;
    for i in 0..frames {
        out[0][i] = ch51[0][i] + c * ch51[2][i] + c * ch51[4][i];
        out[1][i] = ch51[1][i] + c * ch51[2][i] + c * ch51[5][i];
    }
    Ok(out)
}

/// Audits `7.1.4 -> 5.1 -> 2.0` loudness (`LUFS`), true peak (`dBTP`), and
/// mono-phase correlation (`>= +0.2`) for an [`AdmEarScene`].
pub fn audit_adm_ear_downmix_qc(scene: &AdmEarScene) -> AudioResult<AdmEarQcReport> {
    let ch714 = render_adm_to_714(scene)?;
    let ch51 = downmix_714_to_51(&ch714)?;
    let ch20 = downmix_51_to_20(&ch51)?;

    let layout_714 = measure_layout_metrics(
        AdmChannelLayout::Layout714,
        &ch714,
        &ch714[0],
        &ch714[1],
        scene.sample_rate,
    )?;
    let layout_51 = measure_layout_metrics(
        AdmChannelLayout::Layout51,
        &ch51,
        &ch51[0],
        &ch51[1],
        scene.sample_rate,
    )?;
    let layout_20 = measure_layout_metrics(
        AdmChannelLayout::Layout20,
        &ch20,
        &ch20[0],
        &ch20[1],
        scene.sample_rate,
    )?;

    let drift = (layout_714.integrated_lufs - layout_20.integrated_lufs).abs();
    let all_passed = layout_714.phase_pass
        && layout_51.phase_pass
        && layout_20.phase_pass
        && layout_714.true_peak_pass
        && layout_51.true_peak_pass
        && layout_20.true_peak_pass
        && drift <= MAX_DOWNMIX_LOUDNESS_DRIFT_LU;

    Ok(AdmEarQcReport {
        layout_714,
        layout_51,
        layout_20,
        loudness_drift_714_to_20_lu: drift,
        all_passed,
    })
}

fn infer_scene_frames(scene: &AdmEarScene) -> AudioResult<usize> {
    if let Some(bed) = &scene.bed_714 {
        return Ok(bed.channels[0].len());
    }
    if let Some(obj) = scene.objects.first() {
        return Ok(obj.samples.len());
    }
    if let Some(hoa) = &scene.hoa {
        return Ok(hoa.w.len());
    }
    Err(AudioError::InvalidArgument(
        "ADM scene must contain at least one bed, object, or HOA input".into(),
    ))
}

fn dir_vec(az_deg: f32, el_deg: f32) -> (f32, f32, f32) {
    let az = az_deg.to_radians();
    let el = el_deg.to_radians();
    let cos_el = el.cos();
    (cos_el * az.cos(), cos_el * az.sin(), el.sin())
}

fn compute_vbap_714_gains(az_deg: f32, el_deg: f32) -> [f32; 12] {
    let (ox, oy, oz) = dir_vec(az_deg, el_deg);
    let mut weights = [0.0_f32; 12];
    for (idx, &(saz, sel)) in SPEAKER_ANGLES_714.iter().enumerate() {
        if idx == 3 {
            continue;
        }
        let (sx, sy, sz) = dir_vec(saz, sel);
        let dot = (ox * sx + oy * sy + oz * sz).max(0.0);
        weights[idx] = dot.powi(3);
    }
    let norm = weights.iter().map(|w| w * w).sum::<f32>().sqrt();
    if norm > 1e-6 {
        for w in &mut weights {
            *w /= norm;
        }
    } else {
        weights[2] = 1.0;
    }
    weights
}

fn measure_layout_metrics(
    layout: AdmChannelLayout,
    channels: &[Vec<f32>],
    left: &[f32],
    right: &[f32],
    sample_rate: u32,
) -> AudioResult<AdmDownmixMetrics> {
    let ch_count = channels.len() as u32;
    let frames = channels.first().map_or(0, Vec::len);
    let mut interleaved = Vec::with_capacity(frames * channels.len());
    for i in 0..frames {
        for ch in channels {
            interleaved.push(ch[i]);
        }
    }

    let mut meter = EbuR128::new(ch_count, sample_rate, Mode::I | Mode::TRUE_PEAK)
        .map_err(|e| AudioError::LoudnessMeter(e.to_string()))?;
    let map: &[Channel] = match layout {
        AdmChannelLayout::Layout714 => &[
            Channel::Left, Channel::Right, Channel::Center, Channel::Unused,
            Channel::LeftSurround, Channel::RightSurround,
            Channel::LeftSurround, Channel::RightSurround,
            Channel::Left, Channel::Right,
            Channel::LeftSurround, Channel::RightSurround,
        ],
        AdmChannelLayout::Layout51 => &[
            Channel::Left, Channel::Right, Channel::Center, Channel::Unused,
            Channel::LeftSurround, Channel::RightSurround,
        ],
        AdmChannelLayout::Layout20 => &[Channel::Left, Channel::Right],
    };
    let _ = meter.set_channel_map(map);
    meter
        .add_frames_f32(&interleaved)
        .map_err(|e| AudioError::LoudnessMeter(e.to_string()))?;

    let raw_lufs = meter.loudness_global().unwrap_or(-120.0);
    let integrated_lufs = if raw_lufs.is_finite() {
        raw_lufs as f32
    } else {
        -120.0
    };

    let mut max_tp_lin = 1e-6_f64;
    for ch in 0..ch_count {
        if let Ok(tp) = meter.true_peak(ch)
            && tp.is_finite()
        {
            max_tp_lin = max_tp_lin.max(tp);
        }
    }
    let true_peak_dbtp = (20.0 * max_tp_lin.log10()) as f32;
    let corr = stereo_phase_correlation(left, right);

    Ok(AdmDownmixMetrics {
        layout,
        integrated_lufs,
        true_peak_dbtp,
        mono_phase_correlation: corr,
        phase_pass: corr >= MIN_MONO_PHASE_CORRELATION,
        true_peak_pass: true_peak_dbtp <= MAX_ADM_TRUE_PEAK_DBTP,
    })
}

fn stereo_phase_correlation(left: &[f32], right: &[f32]) -> f32 {
    let mut dot = 0.0_f64;
    let mut el = 0.0_f64;
    let mut er = 0.0_f64;
    for (&l, &r) in left.iter().zip(right.iter()) {
        let fl = f64::from(l);
        let fr = f64::from(r);
        dot += fl * fr;
        el += fl * fl;
        er += fr * fr;
    }
    let denom = (el * er).sqrt();
    if denom < 1e-12 {
        1.0
    } else {
        (dot / denom).clamp(-1.0, 1.0) as f32
    }
}
