// SPDX-License-Identifier: Apache-2.0

//! Broadcast Photosensitive Epilepsy (PSE — ITU-R BT.1702-3 / Ofcom Rule 2.12 / WCAG 2.2 SC 2.3.1)
//! and EBU R 103 v3.0 Video Gamut QC Analyzer + BT.1702 Annex 4 EMA Mitigation Filter (`M34.1`).

use serde::{Deserialize, Serialize};

use crate::error::{QaError, QaResult};

/// Maximum permitted general or red flashes per 1-second sliding window (ITU-R BT.1702-3 / Ofcom).
pub const MAX_FLASHES_PER_SECOND: usize = 3;
/// Minimum SDR luminance transition delta in cd/m^2 (`>= 20 cd/m^2`).
pub const MIN_FLASH_DELTA_NITS: f64 = 20.0;
/// Maximum darker-state luminance in cd/m^2 (`< 160 cd/m^2`).
pub const MAX_DARKER_STATE_NITS: f64 = 160.0;
/// Minimum affected screen area fraction (`> 25%` = `0.25`).
pub const MIN_FLASH_AREA_FRACTION: f64 = 0.25;
/// EBU R 103 v3.0 maximum allowed out-of-gamut pixel area fraction (`< 1%` = `0.01`).
pub const EBU_R103_MAX_BAD_PIXEL_FRACTION: f64 = 0.01;

/// Per-frame photometric & chromaticity summary supplied to the PSE analyzer.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PseFrameSample {
    /// Frame timestamp in milliseconds.
    pub timestamp_ms: u64,
    /// Mean frame luminance in cd/m^2 (SDR `0.0..=100.0`, HDR up to `1000.0+`).
    pub luminance_nits: f64,
    /// Normalized linear red channel `[0.0, 1.0]`.
    pub red_linear: f64,
    /// Normalized linear green channel `[0.0, 1.0]`.
    pub green_linear: f64,
    /// Normalized linear blue channel `[0.0, 1.0]`.
    pub blue_linear: f64,
    /// Fraction of screen area undergoing the transition (`0.0..=1.0`).
    pub affected_area_fraction: f64,
}

/// PSE violation category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PseViolationKind {
    /// More than 3 general luminance flashes in any 1-second window.
    GeneralFlashRate,
    /// More than 3 saturated red flashes (`R/(R+G+B) >= 0.8`) in any 1-second window.
    SaturatedRedFlashRate,
}

/// Specific 1-second window violating ITU-R BT.1702-3 / Ofcom / WCAG 2.2.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PseViolationWindow {
    /// Violation type.
    pub kind: PseViolationKind,
    /// Start timestamp of the offending 1-second window in ms.
    pub window_start_ms: u64,
    /// Number of flashes detected inside `[window_start_ms, window_start_ms + 1000]`.
    pub flash_count: usize,
}

/// Complete broadcast PSE compliance report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PseQcReport {
    /// `true` when zero general or saturated-red flash violations occur.
    pub passed: bool,
    /// Peak general flashes per 1-second window.
    pub peak_general_flashes_per_sec: usize,
    /// Peak saturated-red flashes per 1-second window.
    pub peak_red_flashes_per_sec: usize,
    /// Detailed offending 1-second windows.
    pub violations: Vec<PseViolationWindow>,
}

fn is_saturated_red(sample: &PseFrameSample) -> bool {
    let sum = sample.red_linear + sample.green_linear + sample.blue_linear;
    sum > 1e-6 && (sample.red_linear / sum) >= 0.80
}

fn max_window_flashes(flash_times_ms: &[u64], kind: PseViolationKind) -> (usize, Vec<PseViolationWindow>) {
    let mut peak = 0_usize;
    let mut violations = Vec::new();
    for (i, &start_ms) in flash_times_ms.iter().enumerate() {
        let count = flash_times_ms[i..]
            .iter()
            .take_while(|&&t| t <= start_ms.saturating_add(1_000))
            .count();
        if count > peak {
            peak = count;
        }
        if count > MAX_FLASHES_PER_SECOND {
            violations.push(PseViolationWindow {
                kind,
                window_start_ms: start_ms,
                flash_count: count,
            });
        }
    }
    (peak, violations)
}

/// Analyzes a sequence of frames for ITU-R BT.1702-3 / Ofcom / WCAG 2.2 SC 2.3.1
/// general and saturated-red photosensitive epilepsy (PSE) flash violations.
pub fn analyze_broadcast_pse(frames: &[PseFrameSample]) -> QaResult<PseQcReport> {
    if frames.len() < 2 {
        return Err(QaError::InvalidThreshold {
            field: "frames",
            reason: "PSE analysis requires at least 2 frames".to_owned(),
        });
    }
    if frames.iter().any(|f| {
        !f.luminance_nits.is_finite()
            || !f.red_linear.is_finite()
            || !f.green_linear.is_finite()
            || !f.blue_linear.is_finite()
            || !f.affected_area_fraction.is_finite()
    }) {
        return Err(QaError::InvalidThreshold {
            field: "frames",
            reason: "PSE frame luminance, RGB, and area values must be finite".to_owned(),
        });
    }

    let mut general_transitions: Vec<(u64, i8)> = Vec::new();
    let mut red_transitions: Vec<(u64, i8)> = Vec::new();

    for pair in frames.windows(2) {
        let a = &pair[0];
        let b = &pair[1];
        if b.timestamp_ms < a.timestamp_ms {
            return Err(QaError::InvalidThreshold {
                field: "timestamp_ms",
                reason: "frame timestamps must be monotonically non-decreasing".to_owned(),
            });
        }
        let area = b.affected_area_fraction.clamp(0.0, 1.0);
        if area < MIN_FLASH_AREA_FRACTION {
            continue;
        }
        let delta = b.luminance_nits - a.luminance_nits;
        let darker = a.luminance_nits.min(b.luminance_nits);
        if delta.abs() >= MIN_FLASH_DELTA_NITS && darker < MAX_DARKER_STATE_NITS {
            let dir = if delta > 0.0 { 1 } else { -1 };
            general_transitions.push((b.timestamp_ms, dir));
        }
        let red_delta = (b.red_linear - a.red_linear).abs();
        if (is_saturated_red(a) || is_saturated_red(b)) && red_delta >= 0.20 {
            let dir = if b.red_linear > a.red_linear { 1 } else { -1 };
            red_transitions.push((b.timestamp_ms, dir));
        }
    }

    // Count opposing-direction flash pairs (1 flash = 2 opposing transitions).
    let extract_flashes = |transitions: &[(u64, i8)]| -> Vec<u64> {
        let mut flashes = Vec::new();
        let mut idx = 0;
        while idx + 1 < transitions.len() {
            if transitions[idx].1 != transitions[idx + 1].1 {
                flashes.push(transitions[idx + 1].0);
                idx += 2;
            } else {
                idx += 1;
            }
        }
        flashes
    };

    let general_flashes = extract_flashes(&general_transitions);
    let red_flashes = extract_flashes(&red_transitions);

    let (peak_general, mut violations) =
        max_window_flashes(&general_flashes, PseViolationKind::GeneralFlashRate);
    let (peak_red, red_violations) =
        max_window_flashes(&red_flashes, PseViolationKind::SaturatedRedFlashRate);
    violations.extend(red_violations);

    Ok(PseQcReport {
        passed: violations.is_empty(),
        peak_general_flashes_per_sec: peak_general,
        peak_red_flashes_per_sec: peak_red,
        violations,
    })
}

/// Applies an ITU-R BT.1702 Annex 4 exponential moving average (EMA) temporal luminance
/// mitigation filter (`alpha` in `(0.0, 1.0]`) to attenuate hazardous flash excursions.
pub fn mitigate_pse_luminance_ema(frames: &[PseFrameSample], alpha: f64) -> QaResult<Vec<PseFrameSample>> {
    if !(0.0..=1.0).contains(&alpha) || alpha == 0.0 {
        return Err(QaError::InvalidThreshold {
            field: "alpha",
            reason: "EMA alpha must be in (0.0, 1.0]".to_owned(),
        });
    }
    if frames.iter().any(|f| !f.luminance_nits.is_finite()) {
        return Err(QaError::InvalidThreshold {
            field: "luminance_nits",
            reason: "frame luminance_nits must be finite".to_owned(),
        });
    }
    let mut out = Vec::with_capacity(frames.len());
    let mut prev_luma = frames.first().map_or(0.0, |f| f.luminance_nits);
    for (idx, f) in frames.iter().enumerate() {
        let mut mitigated = *f;
        if idx > 0 {
            prev_luma = alpha * f.luminance_nits + (1.0 - alpha) * prev_luma;
            mitigated.luminance_nits = prev_luma;
        }
        out.push(mitigated);
    }
    Ok(out)
}

/// EBU R 103 v3.0 broadcast video gamut audit report (`-5%..105%` RGB, `-1%..103%` luma).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EbuR103GamutReport {
    /// `true` when both RGB and luma out-of-gamut pixel fractions are `< 1%`.
    pub passed: bool,
    /// Total pixels inspected.
    pub total_pixels: usize,
    /// Number of pixels outside EBU R 103 RGB `[-0.05, 1.05]` tolerance.
    pub rgb_out_of_gamut_pixels: usize,
    /// Number of pixels outside EBU R 103 luma `[-0.01, 1.03]` tolerance.
    pub luma_out_of_gamut_pixels: usize,
    /// Fraction of RGB out-of-gamut pixels.
    pub rgb_bad_fraction: f64,
    /// Fraction of luma out-of-gamut pixels.
    pub luma_bad_fraction: f64,
}

/// Audits floating-point RGB pixels (`[r, g, b]` normalized `0.0..=1.0` nominal) against
/// EBU R 103 v3.0 broadcast gamut tolerances (`RGB -5%..105%`, `Y -1%..103%`, `< 1%` area).
pub fn audit_ebu_r103_gamut(rgb_pixels: &[[f32; 3]]) -> QaResult<EbuR103GamutReport> {
    if rgb_pixels.is_empty() {
        return Err(QaError::InvalidDimensions {
            width: 0,
            height: 0,
            reason: "EBU R 103 audit requires at least one pixel".to_owned(),
        });
    }
    let mut rgb_bad = 0_usize;
    let mut luma_bad = 0_usize;
    for &[r, g, b] in rgb_pixels {
        let rgb_ok = (-0.05..=1.05).contains(&r)
            && (-0.05..=1.05).contains(&g)
            && (-0.05..=1.05).contains(&b);
        if !rgb_ok {
            rgb_bad += 1;
        }
        let y = 0.2126 * f64::from(r) + 0.7152 * f64::from(g) + 0.0722 * f64::from(b);
        if !(-0.01..=1.03).contains(&y) {
            luma_bad += 1;
        }
    }
    let total = rgb_pixels.len();
    let rgb_bad_fraction = rgb_bad as f64 / total as f64;
    let luma_bad_fraction = luma_bad as f64 / total as f64;
    let passed = rgb_bad_fraction < EBU_R103_MAX_BAD_PIXEL_FRACTION
        && luma_bad_fraction < EBU_R103_MAX_BAD_PIXEL_FRACTION;
    Ok(EbuR103GamutReport {
        passed,
        total_pixels: total,
        rgb_out_of_gamut_pixels: rgb_bad,
        luma_out_of_gamut_pixels: luma_bad,
        rgb_bad_fraction,
        luma_bad_fraction,
    })
}
