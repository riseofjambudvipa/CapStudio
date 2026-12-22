// SPDX-License-Identifier: Apache-2.0

//! CIE 1931 `xy` & CIE 1976 `u'v'` chromaticity projection, `64x64` density
//! histograms, and `Rec.709` / `Display-P3` / `Rec.2020` gamut violation checks.

use serde::{Deserialize, Serialize};

/// Width and height of the CIE chromaticity density histograms.
pub const CIE_HIST_DIM: usize = 64;

const GAMUT_EPS: f32 = 1e-4;

/// Target RGB color gamut for violation counting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GamutSpace {
    /// ITU-R BT.709 / sRGB primaries (D65).
    Rec709,
    /// Apple Display-P3 primaries (D65).
    DisplayP3,
    /// ITU-R BT.2020 primaries (D65).
    Rec2020,
}

/// 64x64 CIE 1931 `xy` & CIE 1976 `u'v'` chromaticity histogram + gamut violation counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CieHistogramReport {
    /// Grid resolution per axis (always `64`).
    pub bins: usize,
    /// Row-major `64x64` histogram over CIE 1931 `xy` in `[0.0, 0.85] x [0.0, 0.90]`.
    pub xy_bins: Vec<u32>,
    /// Row-major `64x64` histogram over CIE 1976 `u'v'` in `[0.0, 0.65] x [0.0, 0.65]`.
    pub uv_prime_bins: Vec<u32>,
    /// Total number of evaluated samples.
    pub total_samples: u64,
    /// Count of samples outside Rec.709 primaries.
    pub rec709_violations: u64,
    /// Count of samples outside Display-P3 primaries.
    pub display_p3_violations: u64,
    /// Count of samples outside Rec.2020 primaries.
    pub rec2020_violations: u64,
}

/// Converts an sRGB-encoded channel to linear light.
#[must_use]
pub fn srgb_to_linear_ch(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// Converts linear Rec.709/sRGB RGB to CIE XYZ (D65).
#[must_use]
pub fn linear_rec709_to_xyz(rgb: [f32; 3]) -> [f32; 3] {
    [
        0.4124564 * rgb[0] + 0.3575761 * rgb[1] + 0.1804375 * rgb[2],
        0.2126729 * rgb[0] + 0.7151522 * rgb[1] + 0.0721750 * rgb[2],
        0.0193339 * rgb[0] + 0.119_192 * rgb[1] + 0.9503041 * rgb[2],
    ]
}

/// Projects CIE XYZ into CIE 1931 `xy` chromaticity coordinates.
#[must_use]
pub fn xyz_to_cie_xy(xyz: [f32; 3]) -> [f32; 2] {
    let sum = xyz[0] + xyz[1] + xyz[2];
    if sum.abs() < 1e-8 {
        return [0.3127, 0.3290];
    }
    [xyz[0] / sum, xyz[1] / sum]
}

/// Projects CIE XYZ into CIE 1976 `u'v'` chromaticity coordinates.
#[must_use]
pub fn xyz_to_cie_uv_prime(xyz: [f32; 3]) -> [f32; 2] {
    let denom = xyz[0] + 15.0 * xyz[1] + 3.0 * xyz[2];
    if denom.abs() < 1e-8 {
        return [0.1978, 0.4683];
    }
    [(4.0 * xyz[0]) / denom, (9.0 * xyz[1]) / denom]
}

/// Converts CIE XYZ (D65) into linear RGB in the specified gamut space.
#[must_use]
pub fn xyz_to_linear_gamut(xyz: [f32; 3], target: GamutSpace) -> [f32; 3] {
    match target {
        GamutSpace::Rec709 => [
            3.2404542 * xyz[0] - 1.5371385 * xyz[1] - 0.4985314 * xyz[2],
            -0.969_266 * xyz[0] + 1.8760108 * xyz[1] + 0.0415560 * xyz[2],
            0.0556434 * xyz[0] - 0.2040259 * xyz[1] + 1.0572252 * xyz[2],
        ],
        GamutSpace::DisplayP3 => [
            2.493_497 * xyz[0] - 0.9313836 * xyz[1] - 0.4027108 * xyz[2],
            -0.829_489 * xyz[0] + 1.7626641 * xyz[1] + 0.0236247 * xyz[2],
            0.0358458 * xyz[0] - 0.0761724 * xyz[1] + 0.9568845 * xyz[2],
        ],
        GamutSpace::Rec2020 => [
            1.7166512 * xyz[0] - 0.3556708 * xyz[1] - 0.2533663 * xyz[2],
            -0.6666844 * xyz[0] + 1.6164812 * xyz[1] + 0.0157685 * xyz[2],
            0.0176399 * xyz[0] - 0.0427706 * xyz[1] + 0.9421031 * xyz[2],
        ],
    }
}

/// Returns `true` when an XYZ sample falls outside the target RGB gamut primaries.
#[must_use]
pub fn is_xyz_out_of_gamut(xyz: [f32; 3], target: GamutSpace) -> bool {
    let rgb = xyz_to_linear_gamut(xyz, target);
    rgb.iter().any(|&c| c < -GAMUT_EPS || c > 1.0 + GAMUT_EPS)
}

fn bin_index(val: f32, max_val: f32) -> usize {
    let norm = (val / max_val).clamp(0.0, 0.999_999);
    (norm * CIE_HIST_DIM as f32) as usize
}

/// Builds CIE 1931 `xy` & 1976 `u'v'` `64x64` histograms from linear or sRGB samples.
#[must_use]
pub fn compute_cie_histogram(samples: &[[f32; 3]], input_is_srgb: bool) -> CieHistogramReport {
    let cell_count = CIE_HIST_DIM * CIE_HIST_DIM;
    let mut xy_bins = vec![0_u32; cell_count];
    let mut uv_prime_bins = vec![0_u32; cell_count];
    let (mut r709, mut dp3, mut r2020) = (0_u64, 0_u64, 0_u64);

    for &sample in samples {
        let lin = if input_is_srgb {
            [
                srgb_to_linear_ch(sample[0]),
                srgb_to_linear_ch(sample[1]),
                srgb_to_linear_ch(sample[2]),
            ]
        } else {
            sample
        };
        let xyz = linear_rec709_to_xyz(lin);
        let xy = xyz_to_cie_xy(xyz);
        let uv = xyz_to_cie_uv_prime(xyz);

        let x_idx = bin_index(xy[0], 0.85);
        let y_idx = bin_index(xy[1], 0.90);
        xy_bins[y_idx * CIE_HIST_DIM + x_idx] =
            xy_bins[y_idx * CIE_HIST_DIM + x_idx].saturating_add(1);

        let u_idx = bin_index(uv[0], 0.65);
        let v_idx = bin_index(uv[1], 0.65);
        uv_prime_bins[v_idx * CIE_HIST_DIM + u_idx] =
            uv_prime_bins[v_idx * CIE_HIST_DIM + u_idx].saturating_add(1);

        if is_xyz_out_of_gamut(xyz, GamutSpace::Rec709) {
            r709 += 1;
        }
        if is_xyz_out_of_gamut(xyz, GamutSpace::DisplayP3) {
            dp3 += 1;
        }
        if is_xyz_out_of_gamut(xyz, GamutSpace::Rec2020) {
            r2020 += 1;
        }
    }

    CieHistogramReport {
        bins: CIE_HIST_DIM,
        xy_bins,
        uv_prime_bins,
        total_samples: samples.len() as u64,
        rec709_violations: r709,
        display_p3_violations: dp3,
        rec2020_violations: r2020,
    }
}
