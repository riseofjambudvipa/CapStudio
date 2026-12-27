// SPDX-License-Identifier: Apache-2.0

//! Clean-room ITU-R BT.2124 `ICtCp` `ΔE_ITP` perceptual color-difference &
//! skin-tone drift QC gate (`M38.4`, `#150`).
//!
//! Converts linear BT.2020 luminance (`cd/m²`) through the ITU-R BT.2100 LMS
//! matrix and ST.2084 inverse PQ nonlinearity into `ICtCp`, computes exact
//! `ΔE_ITP = 720 * sqrt(ΔI² + 0.25·ΔCt² + ΔCp²)`, and flags skin-tone drift
//! exceeding `3.0`.

use serde::{Deserialize, Serialize};

use crate::error::{QaError, QaResult};

/// ITU-R BT.2124 `ΔE_ITP` scale constant (`720.0`).
pub const DELTA_E_ITP_SCALE: f64 = 720.0;
/// Default maximum acceptable skin-tone perceptual drift (`ΔE_ITP <= 3.0`).
pub const SKIN_TONE_DELTA_E_ITP_MAX: f64 = 3.0;
/// Maximum audited image dimension per axis.
pub const MAX_ITP_DIMENSION: usize = 8192;

/// Perceptually uniform ITU-R BT.2100 `ICtCp` color coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct IctcpColor {
    /// Intensity (`I`) component.
    pub i: f64,
    /// Blue-yellow tritanopia (`Ct`) chroma component.
    pub ct: f64,
    /// Red-green protanopia (`Cp`) chroma component.
    pub cp: f64,
}

/// Summary report returned by [`audit_delta_e_itp_rgba8`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeltaEItpQcReport {
    /// Total pixels evaluated.
    pub pixel_count: usize,
    /// Number of pixels classified as skin tone in the reference frame.
    pub skin_pixel_count: usize,
    /// Mean `ΔE_ITP` across all pixels.
    pub mean_delta_e_itp: f64,
    /// Maximum `ΔE_ITP` across all pixels.
    pub max_delta_e_itp: f64,
    /// Maximum `ΔE_ITP` observed on skin-tone pixels.
    pub max_skin_delta_e_itp: f64,
    /// Count of skin-tone pixels exceeding `threshold_skin_delta_e_itp`.
    pub skin_drift_violations: usize,
    /// Applied skin-tone `ΔE_ITP` threshold (default `3.0`).
    pub threshold_skin_delta_e_itp: f64,
    /// True when `skin_drift_violations == 0`.
    pub passed: bool,
}

/// Converts linear BT.2020 RGB in `cd/m²` (`0..=10000`) to ITU-R BT.2100 `ICtCp`.
#[must_use]
pub fn linear_bt2020_to_ictcp(rgb_nits: [f64; 3]) -> IctcpColor {
    let r = rgb_nits[0].clamp(0.0, 10_000.0) / 10_000.0;
    let g = rgb_nits[1].clamp(0.0, 10_000.0) / 10_000.0;
    let b = rgb_nits[2].clamp(0.0, 10_000.0) / 10_000.0;

    let l = (1688.0 * r + 2146.0 * g + 262.0 * b) / 4096.0;
    let m = (683.0 * r + 2951.0 * g + 462.0 * b) / 4096.0;
    let s = (99.0 * r + 309.0 * g + 3688.0 * b) / 4096.0;

    let lp = pq_inv_eotf(l);
    let mp = pq_inv_eotf(m);
    let sp = pq_inv_eotf(s);

    let i = 0.5 * lp + 0.5 * mp;
    let ct = (6610.0 * lp - 13_613.0 * mp + 7003.0 * sp) / 4096.0;
    let cp = (17_933.0 * lp - 17_390.0 * mp - 543.0 * sp) / 4096.0;
    IctcpColor { i, ct, cp }
}

/// Computes exact ITU-R BT.2124 `ΔE_ITP` between two `ICtCp` colors.
#[must_use]
pub fn compute_delta_e_itp(a: IctcpColor, b: IctcpColor) -> f64 {
    let di = a.i - b.i;
    let dct = a.ct - b.ct;
    let dcp = a.cp - b.cp;
    DELTA_E_ITP_SCALE * (di * di + 0.25 * dct * dct + dcp * dcp).sqrt()
}

/// Deterministic YCbCr chrominance classifier for human skin tones (`RGB8`).
#[must_use]
pub fn is_skin_tone_srgb(rgb: [u8; 3]) -> bool {
    let r = f64::from(rgb[0]);
    let g = f64::from(rgb[1]);
    let b = f64::from(rgb[2]);
    let y = 16.0 + 0.257 * r + 0.504 * g + 0.098 * b;
    let cb = 128.0 - 0.148 * r - 0.291 * g + 0.439 * b;
    let cr = 128.0 + 0.439 * r - 0.368 * g - 0.071 * b;
    y > 40.0 && (77.0..=127.0).contains(&cb) && (133.0..=173.0).contains(&cr)
}

/// Audits `ΔE_ITP` perceptual color difference between reference and candidate
/// sRGB/BT.709 RGBA8 frames at a specified display peak luminance (`cd/m²`),
/// flagging skin-tone drift exceeding `skin_threshold` (typically `3.0`).
pub fn audit_delta_e_itp_rgba8(
    reference_rgba: &[u8],
    candidate_rgba: &[u8],
    width: usize,
    height: usize,
    peak_nits: f64,
    skin_threshold: f64,
) -> QaResult<DeltaEItpQcReport> {
    if width == 0 || height == 0 || width > MAX_ITP_DIMENSION || height > MAX_ITP_DIMENSION {
        return Err(QaError::InvalidDimensions {
            width,
            height,
            reason: format!("dimensions must be in 1..={MAX_ITP_DIMENSION}"),
        });
    }
    if !peak_nits.is_finite() || !(50.0..=10_000.0).contains(&peak_nits) {
        return Err(QaError::InvalidThreshold {
            field: "peak_nits",
            reason: "must be finite in [50.0, 10000.0] cd/m^2".into(),
        });
    }
    if !skin_threshold.is_finite() || !(0.1..=50.0).contains(&skin_threshold) {
        return Err(QaError::InvalidThreshold {
            field: "skin_threshold",
            reason: "must be finite in [0.1, 50.0]".into(),
        });
    }
    let expected = width.saturating_mul(height).saturating_mul(4);
    if reference_rgba.len() != expected {
        return Err(QaError::BufferLengthMismatch {
            expected,
            actual: reference_rgba.len(),
        });
    }
    if candidate_rgba.len() != expected {
        return Err(QaError::BufferLengthMismatch {
            expected,
            actual: candidate_rgba.len(),
        });
    }

    let pixel_count = width * height;
    let mut sum_de = 0.0_f64;
    let mut max_de = 0.0_f64;
    let mut max_skin_de = 0.0_f64;
    let mut skin_pixel_count = 0usize;
    let mut skin_drift_violations = 0usize;

    for (ref_px, cand_px) in reference_rgba
        .as_chunks::<4>()
        .0
        .iter()
        .zip(candidate_rgba.as_chunks::<4>().0.iter())
    {
        let ref_rgb = [ref_px[0], ref_px[1], ref_px[2]];
        let cand_rgb = [cand_px[0], cand_px[1], cand_px[2]];
        let ref_itp = linear_bt2020_to_ictcp(srgb8_to_bt2020_nits(ref_rgb, peak_nits));
        let cand_itp = linear_bt2020_to_ictcp(srgb8_to_bt2020_nits(cand_rgb, peak_nits));
        let de = compute_delta_e_itp(ref_itp, cand_itp);
        sum_de += de;
        max_de = max_de.max(de);

        if is_skin_tone_srgb(ref_rgb) {
            skin_pixel_count += 1;
            max_skin_de = max_skin_de.max(de);
            if de > skin_threshold {
                skin_drift_violations += 1;
            }
        }
    }

    Ok(DeltaEItpQcReport {
        pixel_count,
        skin_pixel_count,
        mean_delta_e_itp: sum_de / pixel_count as f64,
        max_delta_e_itp: max_de,
        max_skin_delta_e_itp: max_skin_de,
        skin_drift_violations,
        threshold_skin_delta_e_itp: skin_threshold,
        passed: skin_drift_violations == 0,
    })
}

fn srgb8_to_bt2020_nits(rgb: [u8; 3], peak_nits: f64) -> [f64; 3] {
    let r = srgb_to_linear(f64::from(rgb[0]) / 255.0);
    let g = srgb_to_linear(f64::from(rgb[1]) / 255.0);
    let b = srgb_to_linear(f64::from(rgb[2]) / 255.0);
    let r2020 = 0.627_404 * r + 0.329_283 * g + 0.043_313 * b;
    let g2020 = 0.069_097 * r + 0.919_540 * g + 0.011_362 * b;
    let b2020 = 0.016_391 * r + 0.088_013 * g + 0.895_595 * b;
    [r2020 * peak_nits, g2020 * peak_nits, b2020 * peak_nits]
}

fn srgb_to_linear(v: f64) -> f64 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn pq_inv_eotf(l: f64) -> f64 {
    const M1: f64 = 0.159_301_757_812_5;
    const M2: f64 = 78.843_75;
    const C1: f64 = 0.835_937_5;
    const C2: f64 = 18.851_562_5;
    const C3: f64 = 18.687_5;
    let ym1 = l.clamp(0.0, 1.0).powf(M1);
    ((C1 + C2 * ym1) / (1.0 + C3 * ym1)).powf(M2)
}
