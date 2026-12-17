// SPDX-License-Identifier: Apache-2.0

//! HDR-to-SDR color pipeline and WGSL compute shader supporting PQ (SMPTE ST 2084),
//! HLG (ITU-R BT.2100), BT.2020 -> BT.709 gamut conversion, AgX / Extended Reinhard /
//! Hable Filmic tone-mapping, and sRGB OETF encoding with exact CPU parity.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Minimum allowed HDR mastering peak luminance in nits (`cd/m^2`).
pub const MIN_PEAK_NITS: f32 = 100.0;
/// Maximum allowed HDR mastering peak luminance in nits (`cd/m^2`).
pub const MAX_PEAK_NITS: f32 = 10_000.0;
/// Minimum allowed SDR target reference white in nits (`cd/m^2`).
pub const MIN_TARGET_SDR_NITS: f32 = 80.0;
/// Maximum allowed SDR target reference white in nits (`cd/m^2`).
pub const MAX_TARGET_SDR_NITS: f32 = 400.0;
/// Minimum allowed exposure adjustment in EV stops.
pub const MIN_EXPOSURE_EV: f32 = -6.0;
/// Maximum allowed exposure adjustment in EV stops.
pub const MAX_EXPOSURE_EV: f32 = 6.0;
/// Minimum allowed post-tonemap saturation multiplier.
pub const MIN_SATURATION: f32 = 0.0;
/// Maximum allowed post-tonemap saturation multiplier.
pub const MAX_SATURATION: f32 = 2.0;

/// Production-grade WGSL compute shader (`8x8` workgroup) implementing PQ (ST 2084) /
/// HLG (BT.2100) EOTF decoding, BT.2020 -> BT.709 gamut conversion, AgX / Extended
/// Reinhard / Hable Filmic tone-mapping, and sRGB OETF encoding.
pub const HDR_TONEMAP_WGSL: &str = include_str!("wgsl/hdr_tonemap.wgsl");

/// Input HDR/SDR electro-optical transfer function.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HdrTransferFunction {
    /// Perceptual Quantizer (SMPTE ST 2084 / ITU-R BT.2100 PQ), `[0, 1] -> [0, 10000] nits`.
    PqSt2084,
    /// Hybrid Log-Gamma (ITU-R BT.2100 HLG) inverse OETF + OOTF scaled to `peak_nits`.
    HlgBt2100,
    /// Scene/display linear SDR-relative values where `1.0` equals SDR reference white.
    LinearSdr,
}

impl HdrTransferFunction {
    /// Returns the WGSL uniform discriminant for this transfer function.
    #[must_use]
    pub const fn as_u32(self) -> u32 {
        match self {
            Self::PqSt2084 => 0,
            Self::HlgBt2100 => 1,
            Self::LinearSdr => 2,
        }
    }
}

/// HDR-to-SDR tone-mapping operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToneMapOperator {
    /// AgX inset/outset log-encoded filmic curve with natural highlight desaturation.
    AgX,
    /// Luminance-preserving extended Reinhard operator with configurable white point.
    ReinhardExtended,
    /// John Hable (Uncharted 2) filmic curve normalized to the target white point.
    HableFilmic,
}

impl ToneMapOperator {
    /// Returns the WGSL uniform discriminant for this tone-mapping operator.
    #[must_use]
    pub const fn as_u32(self) -> u32 {
        match self {
            Self::AgX => 0,
            Self::ReinhardExtended => 1,
            Self::HableFilmic => 2,
        }
    }
}

/// Validated uniform parameters for the HDR-to-SDR tone-mapping WGSL and CPU pass.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HdrToneMapUniforms {
    /// Input transfer function used to decode encoded RGB samples.
    pub transfer: HdrTransferFunction,
    /// Tone-mapping operator compressing HDR dynamic range into SDR `[0, 1]`.
    pub operator: ToneMapOperator,
    /// Mastering peak luminance in nits (`100.0..=10000.0`).
    pub peak_nits: f32,
    /// Target SDR reference white in nits (`80.0..=400.0`, default ITU-R BT.2408 `203.0`).
    pub target_sdr_nits: f32,
    /// Exposure compensation in EV stops (`-6.0..=6.0`).
    pub exposure_ev: f32,
    /// Post-tonemap saturation multiplier (`0.0..=2.0`, `1.0` neutral).
    pub saturation: f32,
    /// Whether to apply the ITU-R BT.2020 -> BT.709 gamut conversion matrix.
    pub convert_bt2020_to_bt709: bool,
}

impl Default for HdrToneMapUniforms {
    fn default() -> Self {
        Self {
            transfer: HdrTransferFunction::PqSt2084,
            operator: ToneMapOperator::AgX,
            peak_nits: 1000.0,
            target_sdr_nits: 203.0,
            exposure_ev: 0.0,
            saturation: 1.0,
            convert_bt2020_to_bt709: true,
        }
    }
}

impl HdrToneMapUniforms {
    /// Validates all uniform parameters fail-closed.
    pub fn validate(&self) -> ShaderResult<()> {
        if !self.peak_nits.is_finite()
            || !(MIN_PEAK_NITS..=MAX_PEAK_NITS).contains(&self.peak_nits)
        {
            return Err(ShaderError::InvalidUniform {
                field: "peak_nits",
                reason: "must be finite and within [100.0, 10000.0]".to_string(),
            });
        }
        if !self.target_sdr_nits.is_finite()
            || !(MIN_TARGET_SDR_NITS..=MAX_TARGET_SDR_NITS).contains(&self.target_sdr_nits)
        {
            return Err(ShaderError::InvalidUniform {
                field: "target_sdr_nits",
                reason: "must be finite and within [80.0, 400.0]".to_string(),
            });
        }
        if !self.exposure_ev.is_finite()
            || !(MIN_EXPOSURE_EV..=MAX_EXPOSURE_EV).contains(&self.exposure_ev)
        {
            return Err(ShaderError::InvalidUniform {
                field: "exposure_ev",
                reason: "must be finite and within [-6.0, 6.0]".to_string(),
            });
        }
        if !self.saturation.is_finite()
            || !(MIN_SATURATION..=MAX_SATURATION).contains(&self.saturation)
        {
            return Err(ShaderError::InvalidUniform {
                field: "saturation",
                reason: "must be finite and within [0.0, 2.0]".to_string(),
            });
        }
        Ok(())
    }
}

/// Statically parses and validates `HDR_TONEMAP_WGSL` using `naga`.
pub fn validate_hdr_tonemap_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("hdr_tonemap", HDR_TONEMAP_WGSL)
}

/// Evaluates the SMPTE ST 2084 (ITU-R BT.2100 PQ) EOTF, mapping a normalized
/// non-linear code value in `[0.0, 1.0]` to absolute display luminance in nits
/// (`[0.0, 10000.0]`). Non-finite inputs return `0.0`.
#[must_use]
pub fn pq_eotf(signal: f32) -> f32 {
    if !signal.is_finite() {
        return 0.0;
    }
    const M1: f32 = 0.159_301_76;
    const M2: f32 = 78.843_75;
    const C1: f32 = 0.835_937_5;
    const C2: f32 = 18.851_563;
    const C3: f32 = 18.687_5;

    let v = signal.clamp(0.0, 1.0);
    if v <= 0.0 {
        return 0.0;
    }
    let p = v.powf(1.0 / M2);
    let num = (p - C1).max(0.0);
    let den = (C2 - C3 * p).max(1e-6);
    (num / den).powf(1.0 / M1) * 10_000.0
}

fn hlg_oetf_inv_scalar(signal: f32) -> f32 {
    if !signal.is_finite() {
        return 0.0;
    }
    const A: f32 = 0.178_832_77;
    const B: f32 = 0.284_668_92;
    const C: f32 = 0.559_910_7;

    let v = signal.clamp(0.0, 1.0);
    if v <= 0.5 {
        (v * v) / 3.0
    } else {
        (((v - C) / A).exp() + B) / 12.0
    }
}

/// Evaluates the ITU-R BT.2100 HLG EOTF (inverse OETF followed by OOTF),
/// mapping non-linear HLG RGB signals in `[0.0, 1.0]` to absolute display
/// linear RGB in nits scaled to `peak_nits`.
#[must_use]
pub fn hlg_eotf(rgb: [f32; 3], peak_nits: f32) -> [f32; 3] {
    let peak = if peak_nits.is_finite() {
        peak_nits.max(1.0)
    } else {
        1000.0
    };
    let scene = [
        hlg_oetf_inv_scalar(rgb[0]),
        hlg_oetf_inv_scalar(rgb[1]),
        hlg_oetf_inv_scalar(rgb[2]),
    ];
    let ys = scene[0] * 0.2627 + scene[1] * 0.6780 + scene[2] * 0.0593;
    if ys <= 0.0 {
        return [0.0; 3];
    }
    let gamma = (1.2 + 0.42 * (peak / 1000.0).log10()).clamp(1.0, 2.0);
    let scale = peak * ys.max(1e-6).powf(gamma - 1.0);
    [scene[0] * scale, scene[1] * scale, scene[2] * scale]
}

/// Converts linear ITU-R BT.2020 RGB to linear ITU-R BT.709 / sRGB, clamping
/// negative out-of-gamut channels to `0.0`.
#[must_use]
pub fn bt2020_to_bt709(rgb: [f32; 3]) -> [f32; 3] {
    let r = (1.660_491 * rgb[0] - 0.587_641_1 * rgb[1] - 0.072_849_9 * rgb[2]).max(0.0);
    let g = (-0.124_550_5 * rgb[0] + 1.132_899_9 * rgb[1] - 0.008_349_4 * rgb[2]).max(0.0);
    let b = (-0.018_150_8 * rgb[0] - 0.100_578_9 * rgb[1] + 1.118_729_7 * rgb[2]).max(0.0);
    [r, g, b]
}

fn agx_default_contrast_scalar(x: f32) -> f32 {
    let x2 = x * x;
    let x4 = x2 * x2;
    15.5 * x4 * x2 - 40.14 * x4 * x + 31.96 * x4 - 6.868 * x2 * x + 0.4298 * x2 + 0.1191 * x
        - 0.00232
}

fn tonemap_agx_cpu(rgb: [f32; 3]) -> [f32; 3] {
    const MIN_EV: f32 = -12.473_93;
    const MAX_EV: f32 = 4.026_069;

    let inset = [
        0.842_479_06 * rgb[0] + 0.078_433_6 * rgb[1] + 0.079_223_75 * rgb[2],
        0.042_328_24 * rgb[0] + 0.878_468_64 * rgb[1] + 0.079_166_13 * rgb[2],
        0.042_375_65 * rgb[0] + 0.078_433_6 * rgb[1] + 0.879_143 * rgb[2],
    ];
    let mut curved = [0.0_f32; 3];
    for c in 0..3 {
        let log_v = ((inset[c].max(1e-10).log2() - MIN_EV) / (MAX_EV - MIN_EV)).clamp(0.0, 1.0);
        curved[c] = agx_default_contrast_scalar(log_v).clamp(0.0, 1.0);
    }
    let outset = [
        1.196_879 * curved[0] - 0.098_020_88 * curved[1] - 0.099_029_74 * curved[2],
        -0.052_896_85 * curved[0] + 1.151_903_1 * curved[1] - 0.098_961_18 * curved[2],
        -0.052_971_63 * curved[0] - 0.098_043_45 * curved[1] + 1.151_073_7 * curved[2],
    ];
    [
        outset[0].clamp(0.0, 1.0).powf(2.2),
        outset[1].clamp(0.0, 1.0).powf(2.2),
        outset[2].clamp(0.0, 1.0).powf(2.2),
    ]
}

fn tonemap_reinhard_extended_cpu(rgb: [f32; 3], white_rel: f32) -> [f32; 3] {
    let l_in = rgb[0] * 0.2126 + rgb[1] * 0.7152 + rgb[2] * 0.0722;
    if l_in <= 1e-7 {
        return [0.0; 3];
    }
    let w2 = (white_rel * white_rel).max(1.0);
    let l_out = (l_in * (1.0 + l_in / w2)) / (1.0 + l_in);
    let scale = l_out / l_in;
    [
        (rgb[0] * scale).clamp(0.0, 1.0),
        (rgb[1] * scale).clamp(0.0, 1.0),
        (rgb[2] * scale).clamp(0.0, 1.0),
    ]
}

fn hable_partial_scalar(x: f32) -> f32 {
    const A: f32 = 0.15;
    const B: f32 = 0.50;
    const C: f32 = 0.10;
    const D: f32 = 0.20;
    const E: f32 = 0.02;
    const F: f32 = 0.30;
    ((x * (A * x + C * B) + D * E) / (x * (A * x + B) + D * F)) - (E / F)
}

fn tonemap_hable_cpu(rgb: [f32; 3], white_rel: f32) -> [f32; 3] {
    const BIAS: f32 = 2.0;
    let inv_w = 1.0 / hable_partial_scalar(white_rel.max(1.0) * BIAS).max(1e-6);
    [
        (hable_partial_scalar(rgb[0] * BIAS) * inv_w).clamp(0.0, 1.0),
        (hable_partial_scalar(rgb[1] * BIAS) * inv_w).clamp(0.0, 1.0),
        (hable_partial_scalar(rgb[2] * BIAS) * inv_w).clamp(0.0, 1.0),
    ]
}

fn linear_to_srgb_scalar(c: f32) -> f32 {
    let v = c.clamp(0.0, 1.0);
    if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

/// Deterministic CPU reference implementation matching `HDR_TONEMAP_WGSL`.
///
/// Processes a tightly packed float RGB buffer (`width * height * 3` elements)
/// in the transfer function specified by `uniforms` into bounded `RGBA8` SDR
/// pixels (`width * height * 4` bytes) with alpha `255`.
pub fn tonemap_hdr_to_sdr_rgba8(
    hdr_rgb: &[f32],
    width: u32,
    height: u32,
    uniforms: &HdrToneMapUniforms,
) -> ShaderResult<Vec<u8>> {
    uniforms.validate()?;
    if width == 0 || height == 0 {
        return Err(ShaderError::InvalidBuffer {
            reason: "frame dimensions must be non-zero".to_string(),
        });
    }
    let pixel_count = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| ShaderError::InvalidBuffer {
            reason: "frame pixel count overflowed usize".to_string(),
        })?;
    let expected_rgb =
        pixel_count
            .checked_mul(3)
            .ok_or_else(|| ShaderError::InvalidBuffer {
                reason: "RGB buffer length overflowed usize".to_string(),
            })?;
    if hdr_rgb.len() != expected_rgb {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "expected {} float RGB samples for {}x{}, got {}",
                expected_rgb,
                width,
                height,
                hdr_rgb.len()
            ),
        });
    }

    let exposure_scale = uniforms.exposure_ev.exp2();
    let white_rel = (uniforms.peak_nits / uniforms.target_sdr_nits).max(1.0);
    let mut out = vec![0_u8; pixel_count * 4];

    for idx in 0..pixel_count {
        let s_base = idx * 3;
        let raw = [
            if hdr_rgb[s_base].is_finite() { hdr_rgb[s_base] } else { 0.0 },
            if hdr_rgb[s_base + 1].is_finite() { hdr_rgb[s_base + 1] } else { 0.0 },
            if hdr_rgb[s_base + 2].is_finite() { hdr_rgb[s_base + 2] } else { 0.0 },
        ];

        let mut lin = match uniforms.transfer {
            HdrTransferFunction::PqSt2084 => [
                pq_eotf(raw[0]) / uniforms.target_sdr_nits,
                pq_eotf(raw[1]) / uniforms.target_sdr_nits,
                pq_eotf(raw[2]) / uniforms.target_sdr_nits,
            ],
            HdrTransferFunction::HlgBt2100 => {
                let nits = hlg_eotf(raw, uniforms.peak_nits);
                [
                    nits[0] / uniforms.target_sdr_nits,
                    nits[1] / uniforms.target_sdr_nits,
                    nits[2] / uniforms.target_sdr_nits,
                ]
            }
            HdrTransferFunction::LinearSdr => [raw[0].max(0.0), raw[1].max(0.0), raw[2].max(0.0)],
        };

        if uniforms.convert_bt2020_to_bt709 {
            lin = bt2020_to_bt709(lin);
        }

        lin = [
            (lin[0] * exposure_scale).max(0.0),
            (lin[1] * exposure_scale).max(0.0),
            (lin[2] * exposure_scale).max(0.0),
        ];

        let mapped = match uniforms.operator {
            ToneMapOperator::AgX => tonemap_agx_cpu(lin),
            ToneMapOperator::ReinhardExtended => tonemap_reinhard_extended_cpu(lin, white_rel),
            ToneMapOperator::HableFilmic => tonemap_hable_cpu(lin, white_rel),
        };

        let luma = mapped[0] * 0.2126 + mapped[1] * 0.7152 + mapped[2] * 0.0722;
        let d_base = idx * 4;
        for c in 0..3 {
            let sat = (luma + (mapped[c] - luma) * uniforms.saturation).clamp(0.0, 1.0);
            let srgb = linear_to_srgb_scalar(sat);
            out[d_base + c] = (srgb * 255.0).round().clamp(0.0, 255.0) as u8;
        }
        out[d_base + 3] = 255;
    }

    Ok(out)
}
