// SPDX-License-Identifier: Apache-2.0

//! High-precision `f64` chromatic adaptation (Bradford & CAT16), Planckian/daylight
//! CCT→xy mapping, IEC 61966-2-1 sRGB EOTF/OETF, ACEScct helpers, and single-pixel
//! primary color wheels evaluation for CapStudio M26.1.

use serde::{Deserialize, Serialize};

use crate::color_wheels_grade::{ColorWheelsConfig, ContrastMode};

/// Standard CIE D65 white point chromaticity `(x, y)` (ASTM E308-01).
pub const D65_XY: [f64; 2] = [0.312_72, 0.329_03];

/// Nominal correlated color temperature (Kelvin) treated as neutral D65 white.
pub const D65_KELVIN: f64 = 6504.0;

/// Cone response / chromatic adaptation transform matrix selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdaptationMethod {
    /// Bradford sharpened cone response matrix (ASTM E308-01 / Bruce Lindbloom).
    #[default]
    Bradford,
    /// CAT16 cone response matrix (Li et al., 2017, *Color Research & Application*).
    Cat16,
}

/// Bradford 3×3 XYZ→LMS cone response matrix (row-major).
const M_BRADFORD: [[f64; 3]; 3] = [
    [0.895_1, 0.266_4, -0.161_4],
    [-0.750_2, 1.713_5, 0.036_7],
    [0.038_9, -0.068_5, 1.029_6],
];

/// CAT16 3×3 XYZ→LMS cone response matrix (row-major, Li et al. 2017).
const M_CAT16: [[f64; 3]; 3] = [
    [0.401_288, 0.650_173, -0.051_461],
    [-0.250_268, 1.204_414, 0.045_854],
    [-0.002_079, 0.048_952, 0.953_127],
];

/// Linear sRGB (Rec. 709, D65) → CIE XYZ 3×3 matrix (row-major).
const SRGB_TO_XYZ: [[f64; 3]; 3] = [
    [0.412_456_4, 0.357_576_1, 0.180_437_5],
    [0.212_672_9, 0.715_152_2, 0.072_175_0],
    [0.019_333_9, 0.119_192_0, 0.950_304_1],
];

/// CIE XYZ → linear sRGB (Rec. 709, D65) 3×3 matrix (row-major).
const XYZ_TO_SRGB: [[f64; 3]; 3] = [
    [3.240_454_2, -1.537_138_5, -0.498_531_4],
    [-0.969_266_0, 1.876_010_8, 0.041_556_0],
    [0.055_643_4, -0.204_025_9, 1.057_225_2],
];

/// Returns the 3×3 identity matrix.
#[must_use]
pub const fn identity_3x3() -> [[f64; 3]; 3] {
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
}

/// Multiplies two 3×3 `f64` matrices `a * b` (row-major).
#[must_use]
pub fn mat3_mul(a: [[f64; 3]; 3], b: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0_f64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    out
}

/// Multiplies a 3×3 `f64` matrix by a 3-element column vector.
#[must_use]
pub fn mat3_vec3(m: [[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

/// Analytically inverts a 3×3 `f64` matrix, returning `None` if near-singular.
#[must_use]
pub fn mat3_inv(m: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let c00 = m[1][1] * m[2][2] - m[1][2] * m[2][1];
    let c01 = m[1][2] * m[2][0] - m[1][0] * m[2][2];
    let c02 = m[1][0] * m[2][1] - m[1][1] * m[2][0];
    let det = m[0][0] * c00 + m[0][1] * c01 + m[0][2] * c02;
    if !det.is_finite() || det.abs() < 1.0e-15 {
        return None;
    }
    let inv_det = 1.0 / det;
    Some([
        [
            c00 * inv_det,
            (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * inv_det,
            (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * inv_det,
        ],
        [
            c01 * inv_det,
            (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * inv_det,
            (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * inv_det,
        ],
        [
            c02 * inv_det,
            (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * inv_det,
            (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * inv_det,
        ],
    ])
}

/// Converts CIE `xy` chromaticity to tristimulus `XYZ` normalized to `Y = 1.0`.
#[must_use]
pub fn xy_to_xyz(xy: [f64; 2]) -> [f64; 3] {
    let y = xy[1].max(1.0e-9);
    [xy[0] / y, 1.0, (1.0 - xy[0] - xy[1]) / y]
}

/// Computes CIE `xy` chromaticity from correlated color temperature `kelvin`
/// (`[1667, 25000]`) using Kang et al. (2002) for Planckian temperatures
/// (`< 4000 K`) and the CIE D-illuminant daylight locus (`>= 4000 K`).
#[must_use]
pub fn cct_to_xy_f64(kelvin: f64) -> [f64; 2] {
    let t = kelvin.clamp(1667.0, 25_000.0);
    if (t - D65_KELVIN).abs() < 1.0e-6 {
        return D65_XY;
    }
    let inv_t = 1.0 / t;
    let inv_t2 = inv_t * inv_t;
    let inv_t3 = inv_t2 * inv_t;
    if t < 4000.0 {
        let x = -0.266_123_9 * 1.0e9 * inv_t3 - 0.234_358_9 * 1.0e6 * inv_t2
            + 0.877_695_6 * 1.0e3 * inv_t
            + 0.179_910;
        let x2 = x * x;
        let x3 = x2 * x;
        let y = if t <= 2222.0 {
            -1.106_381_4 * x3 - 1.348_110_20 * x2 + 2.185_558_32 * x - 0.202_196_83
        } else {
            -0.954_947_6 * x3 - 1.374_185_93 * x2 + 2.091_370_15 * x - 0.167_488_67
        };
        [x, y]
    } else {
        let x = if t <= 7000.0 {
            -4.607_0 * 1.0e9 * inv_t3 + 2.967_8 * 1.0e6 * inv_t2 + 0.099_11 * 1.0e3 * inv_t
                + 0.244_063
        } else {
            -2.006_4 * 1.0e9 * inv_t3 + 1.901_8 * 1.0e6 * inv_t2 + 0.247_48 * 1.0e3 * inv_t
                + 0.237_040
        };
        let y = -3.000 * x * x + 2.870 * x - 0.275;
        [x, y]
    }
}

/// Applies a small perpendicular CIE 1960 UCS `δ_uv` tint offset to an `xy` chromaticity.
#[must_use]
pub fn apply_tint_duv_f64(xy: [f64; 2], tint_duv: f64) -> [f64; 2] {
    if tint_duv.abs() < 1.0e-12 {
        return xy;
    }
    let denom = (-2.0 * xy[0] + 12.0 * xy[1] + 3.0).max(1.0e-9);
    let u = 4.0 * xy[0] / denom;
    let v = (6.0 * xy[1] / denom) + tint_duv;
    let inv_d = (2.0 * u - 8.0 * v + 4.0).max(1.0e-9);
    let x = (3.0 * u / inv_d).clamp(0.05, 0.85);
    let y = (2.0 * v / inv_d).clamp(0.05, 0.85);
    [x, y]
}

/// Returns the 3×3 cone response matrix for the selected adaptation method.
#[must_use]
pub const fn cone_matrix_f64(method: AdaptationMethod) -> [[f64; 3]; 3] {
    match method {
        AdaptationMethod::Bradford => M_BRADFORD,
        AdaptationMethod::Cat16 => M_CAT16,
    }
}

/// Computes the 3×3 CIE XYZ chromatic adaptation matrix mapping `src_xy` to `dst_xy`
/// using the selected cone response matrix (`Bradford` or `CAT16`).
#[must_use]
pub fn chromatic_adaptation_xyz_f64(
    src_xy: [f64; 2],
    dst_xy: [f64; 2],
    method: AdaptationMethod,
) -> [[f64; 3]; 3] {
    let m = cone_matrix_f64(method);
    let Some(m_inv) = mat3_inv(m) else {
        return identity_3x3();
    };
    let lms_src = mat3_vec3(m, xy_to_xyz(src_xy));
    let lms_dst = mat3_vec3(m, xy_to_xyz(dst_xy));
    let scale = [
        if lms_src[0].abs() > 1.0e-12 {
            lms_dst[0] / lms_src[0]
        } else {
            1.0
        },
        if lms_src[1].abs() > 1.0e-12 {
            lms_dst[1] / lms_src[1]
        } else {
            1.0
        },
        if lms_src[2].abs() > 1.0e-12 {
            lms_dst[2] / lms_src[2]
        } else {
            1.0
        },
    ];
    let diag = [
        [scale[0], 0.0, 0.0],
        [0.0, scale[1], 0.0],
        [0.0, 0.0, scale[2]],
    ];
    mat3_mul(m_inv, mat3_mul(diag, m))
}

/// Computes the 3×3 linear sRGB white balance matrix for `(kelvin, tint_duv)` relative to D65.
#[must_use]
pub fn compute_white_balance_matrix_f64(
    kelvin: f64,
    tint_duv: f64,
    method: AdaptationMethod,
) -> [[f64; 3]; 3] {
    if (kelvin - D65_KELVIN).abs() < 1.0e-6 && tint_duv.abs() < 1.0e-12 {
        return identity_3x3();
    }
    let src_xy = apply_tint_duv_f64(cct_to_xy_f64(kelvin), tint_duv);
    let cat_xyz = chromatic_adaptation_xyz_f64(src_xy, D65_XY, method);
    mat3_mul(XYZ_TO_SRGB, mat3_mul(cat_xyz, SRGB_TO_XYZ))
}

/// IEC 61966-2-1 sRGB → linear transfer function (EOTF).
#[inline]
#[must_use]
pub fn srgb_to_linear_f32(c: f32) -> f32 {
    let x = c.clamp(0.0, 1.0);
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

/// IEC 61966-2-1 linear → sRGB transfer function (OETF).
#[inline]
#[must_use]
pub fn linear_to_srgb_f32(c: f32) -> f32 {
    let x = c.clamp(0.0, 1.0);
    if x <= 0.003_130_8 {
        x * 12.92
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    }
}

/// Academy S-2016-001 ACEScct forward encoding from linear scene value.
#[inline]
#[must_use]
pub fn linear_to_acescct_f32(x: f32) -> f32 {
    const CUT: f32 = 0.007_812_5;
    const A: f32 = 10.540_238;
    const B: f32 = 0.072_905_53;
    if x <= CUT {
        A * x + B
    } else {
        (x.log2() + 9.72) / 17.52
    }
}

/// Academy S-2016-001 ACEScct inverse decoding back to linear scene value.
#[inline]
#[must_use]
pub fn acescct_to_linear_f32(cct: f32) -> f32 {
    const CUT_CCT: f32 = 0.155_251_15;
    const A: f32 = 10.540_238;
    const B: f32 = 0.072_905_53;
    if cct <= CUT_CCT {
        (cct - B) / A
    } else {
        (cct * 17.52 - 9.72).exp2()
    }
}

/// Computes `C^1` smoothstep interpolation over `[edge0, edge1]`.
#[inline]
#[must_use]
pub fn smoothstep_01(edge0: f32, edge1: f32, x: f32) -> f32 {
    let span = (edge1 - edge0).max(1.0e-6);
    let t = ((x - edge0) / span).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Computes partition-of-unity log zone weights `[w_shadow, w_midtone, w_highlight]`.
#[inline]
#[must_use]
pub fn log_zone_weights(y: f32, low_range: f32, high_range: f32) -> [f32; 3] {
    let yc = y.clamp(0.0, 1.0);
    let w_shd = 1.0 - smoothstep_01(0.0, low_range, yc);
    let w_hlt = smoothstep_01(high_range, 1.0, yc);
    let w_mid = (1.0 - w_shd - w_hlt).max(0.0);
    [w_shd, w_mid, w_hlt]
}

/// Evaluates the full M26.1 primary color wheels pipeline on one linear RGB pixel.
#[must_use]
pub fn apply_color_wheels_pixel_f32(
    linear_rgb: [f32; 3],
    wb_matrix: [[f64; 3]; 3],
    cfg: &ColorWheelsConfig,
) -> [f32; 3] {
    let luma_709 = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];

    // 1. Bradford/CAT16 white balance matrix.
    let wb = [
        (wb_matrix[0][0] * f64::from(linear_rgb[0])
            + wb_matrix[0][1] * f64::from(linear_rgb[1])
            + wb_matrix[0][2] * f64::from(linear_rgb[2])) as f32,
        (wb_matrix[1][0] * f64::from(linear_rgb[0])
            + wb_matrix[1][1] * f64::from(linear_rgb[1])
            + wb_matrix[1][2] * f64::from(linear_rgb[2])) as f32,
        (wb_matrix[2][0] * f64::from(linear_rgb[0])
            + wb_matrix[2][1] * f64::from(linear_rgb[1])
            + wb_matrix[2][2] * f64::from(linear_rgb[2])) as f32,
    ];
    let mut c = [wb[0].max(0.0), wb[1].max(0.0), wb[2].max(0.0)];

    // 2. Primary 3-way Lift/Gamma/Gain/Offset.
    for (i, ch) in c.iter_mut().enumerate() {
        let c1 = (*ch + cfg.offset.as_array()[i]).max(0.0);
        let c2 = c1 + cfg.lift.as_array()[i] * (1.0 - c1);
        let c3 = (cfg.gain.as_array()[i] * c2).max(0.0);
        let inv_gamma = 1.0 / cfg.gamma.as_array()[i].max(1.0e-4);
        *ch = c3.powf(inv_gamma);
    }

    // 3. Pivot-centered Contrast (Power or Linear).
    let pivot = cfg.pivot.max(1.0e-4);
    for ch in &mut c {
        *ch = match cfg.contrast_mode {
            ContrastMode::Power => (*ch / pivot).max(0.0).powf(cfg.contrast) * pivot,
            ContrastMode::Linear => ((*ch - pivot) * cfg.contrast + pivot).max(0.0),
        };
    }

    // 4. Smoothstep partition-of-unity Log S/M/H wheels.
    let [w_shd, w_mid, w_hlt] = log_zone_weights(luma_709(c), cfg.low_range, cfg.high_range);
    let shd = cfg.log_shadow.as_array();
    let mid = cfg.log_midtone.as_array();
    let hlt = cfg.log_highlight.as_array();
    for i in 0..3 {
        let delta = shd[i] * w_shd + mid[i] * w_mid + hlt[i] * w_hlt;
        c[i] = (c[i] + delta).max(0.0);
    }

    // 5. Luma-preserving Saturation.
    let l = luma_709(c);
    for ch in &mut c {
        *ch = (l + (*ch - l) * cfg.saturation).max(0.0);
    }
    c
}
