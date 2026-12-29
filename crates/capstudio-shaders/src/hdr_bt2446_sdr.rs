// SPDX-License-Identifier: Apache-2.0

//! Clean-room ITU-R BT.2446-1 Method A / BT.2408-9 (`203 -> 100 cd/m²`)
//! HDR-to-SDR tone-mapping WGSL & CPU oracle (`M38.4`, `#150`).

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Embedded WebGPU WGSL source for ITU-R BT.2446-1 HDR-to-SDR tone mapping.
pub const HDR_BT2446_SDR_WGSL: &str = include_str!("wgsl/hdr_bt2446_sdr.wgsl");

/// ITU-R BT.2408-9 reference diffuse white luminance (`203 cd/m²`).
pub const BT2408_HDR_REF_WHITE_NITS: f32 = 203.0;
/// ITU-R BT.2408-9 SDR reference peak luminance (`100 cd/m²`).
pub const BT2408_SDR_PEAK_NITS: f32 = 100.0;

/// Uniform payload for [`HDR_BT2446_SDR_WGSL`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HdrBt2446Uniforms {
    /// Mastering HDR peak luminance in `cd/m²` (`203.0..=10000.0`).
    pub hdr_peak_nits: f32,
    /// HDR reference diffuse white in `cd/m²` (`100.0..=400.0`, default `203.0`).
    pub hdr_ref_white_nits: f32,
    /// Target SDR peak luminance in `cd/m²` (`80.0..=200.0`, default `100.0`).
    pub sdr_peak_nits: f32,
    /// Chroma/saturation preservation weight `[0.0, 1.0]`.
    pub saturation_preserve: f32,
    /// Explicit `0-LSB` bypass toggle.
    pub bypass: bool,
}

impl Default for HdrBt2446Uniforms {
    fn default() -> Self {
        Self {
            hdr_peak_nits: 1000.0,
            hdr_ref_white_nits: BT2408_HDR_REF_WHITE_NITS,
            sdr_peak_nits: BT2408_SDR_PEAK_NITS,
            saturation_preserve: 1.0,
            bypass: false,
        }
    }
}

impl HdrBt2446Uniforms {
    /// Validates finite ITU-R BT.2446-1 / BT.2408-9 uniform bounds fail-closed.
    pub fn validate(&self) -> ShaderResult<()> {
        if !self.hdr_peak_nits.is_finite() || !(203.0..=10_000.0).contains(&self.hdr_peak_nits) {
            return Err(ShaderError::InvalidUniform {
                field: "hdr_peak_nits",
                reason: "must be finite in [203.0, 10000.0] cd/m^2".into(),
            });
        }
        if !self.hdr_ref_white_nits.is_finite()
            || !(100.0..=400.0).contains(&self.hdr_ref_white_nits)
        {
            return Err(ShaderError::InvalidUniform {
                field: "hdr_ref_white_nits",
                reason: "must be finite in [100.0, 400.0] cd/m^2".into(),
            });
        }
        if !self.sdr_peak_nits.is_finite() || !(80.0..=200.0).contains(&self.sdr_peak_nits) {
            return Err(ShaderError::InvalidUniform {
                field: "sdr_peak_nits",
                reason: "must be finite in [80.0, 200.0] cd/m^2".into(),
            });
        }
        if !self.saturation_preserve.is_finite()
            || !(0.0..=1.0).contains(&self.saturation_preserve)
        {
            return Err(ShaderError::InvalidUniform {
                field: "saturation_preserve",
                reason: "must be finite in [0.0, 1.0]".into(),
            });
        }
        Ok(())
    }
}

/// Telemetry returned by [`apply_hdr_bt2446_sdr_rgba8`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HdrBt2446Report {
    /// Whether `naga` validated `hdr_bt2446_sdr.wgsl` cleanly.
    pub wgsl_valid: bool,
    /// Whether exact `0-LSB` bypass fast-path executed.
    pub bypassed: bool,
    /// Number of RGBA8 pixels mapped.
    pub mapped_pixels: usize,
    /// Maximum output SDR BT.709 luma `[0.0, 1.0]`.
    pub peak_sdr_luma: f32,
    /// Mapped SDR luma for the `203 cd/m²` reference diffuse white anchor.
    pub ref_white_sdr_luma: f32,
}

/// Validates `hdr_bt2446_sdr.wgsl` through `naga`.
pub fn validate_hdr_bt2446_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("hdr_bt2446_sdr", HDR_BT2446_SDR_WGSL)
}

/// ST.2084 PQ EOTF decoding `[0, 1]` signal to linear `cd/m²` (`0..=10000`).
#[must_use]
pub fn pq_eotf_nits(v: f32) -> f32 {
    const M1: f64 = 0.159_301_757_812_5;
    const M2: f64 = 78.843_75;
    const C1: f64 = 0.835_937_5;
    const C2: f64 = 18.851_562_5;
    const C3: f64 = 18.687_5;
    let p = f64::from(v.clamp(0.0, 1.0)).powf(1.0 / M2);
    let num = (p - C1).max(0.0);
    let den = (C2 - C3 * p).max(1e-6);
    ((num / den).powf(1.0 / M1) * 10_000.0) as f32
}

/// ITU-R BT.2446-1 Method A luminance compression (`cd/m²` -> normalized SDR `[0, 1]`).
#[must_use]
pub fn bt2446_compress_luma(y_nits: f32, uniforms: &HdrBt2446Uniforms) -> f32 {
    let hdr_peak = uniforms.hdr_peak_nits.max(100.0);
    let y_norm = (y_nits / hdr_peak).clamp(0.0, 1.0);
    let p_hdr = 1.0 + 32.0 * (hdr_peak / 10_000.0).powf(1.0 / 2.4);
    let p_sdr = 1.0 + 32.0 * (uniforms.sdr_peak_nits / 10_000.0).powf(1.0 / 2.4);
    let y_p = (1.0 + (p_hdr - 1.0) * y_norm).ln() / p_hdr.ln();
    let y_c = if y_p <= 0.7399 {
        1.0770 * y_p
    } else if y_p < 0.9909 {
        -1.1510 * y_p * y_p + 2.7811 * y_p - 0.6302
    } else {
        0.5 * y_p + 0.5
    };
    ((p_sdr.powf(y_c) - 1.0) / (p_sdr - 1.0)).clamp(0.0, 1.0)
}

/// Maps linear BT.2020 HDR RGB in `cd/m²` to display-encoded BT.709 SDR RGB `[0, 1]`.
#[must_use]
pub fn map_hdr_bt2446_rgb(hdr_nits_bt2020: [f32; 3], u: &HdrBt2446Uniforms) -> [f32; 3] {
    let y_hdr =
        0.2627 * hdr_nits_bt2020[0] + 0.6780 * hdr_nits_bt2020[1] + 0.0593 * hdr_nits_bt2020[2];
    let y_sdr = bt2446_compress_luma(y_hdr, u);
    let ref_w = u.hdr_ref_white_nits.max(1.0);
    let scale = y_sdr / (y_hdr / ref_w).max(1e-5);
    let gain = 1.0 + (scale - 1.0) * u.saturation_preserve;
    let m0 = (hdr_nits_bt2020[0] / ref_w) * gain;
    let m1 = (hdr_nits_bt2020[1] / ref_w) * gain;
    let m2 = (hdr_nits_bt2020[2] / ref_w) * gain;

    let r709 = (1.660_491 * m0 - 0.587_641_1 * m1 - 0.072_849_9 * m2).max(0.0);
    let g709 = (-0.124_550_5 * m0 + 1.132_899_9 * m1 - 0.008_349_4 * m2).max(0.0);
    let b709 = (-0.018_150_8 * m0 - 0.100_578_9 * m1 + 1.118_729_7 * m2).max(0.0);

    [bt709_oetf(r709), bt709_oetf(g709), bt709_oetf(b709)]
}

/// Executes the deterministic CPU oracle for `hdr_bt2446_sdr.wgsl` over an
/// ST.2084 PQ RGBA8 buffer, honoring `0-LSB` bypass when `uniforms.bypass` is true.
pub fn apply_hdr_bt2446_sdr_rgba8(
    rgba: &mut [u8],
    width: u32,
    height: u32,
    uniforms: &HdrBt2446Uniforms,
) -> ShaderResult<HdrBt2446Report> {
    uniforms.validate()?;
    validate_hdr_bt2446_wgsl()?;
    if width == 0 || height == 0 || width > 8192 || height > 8192 {
        return Err(ShaderError::InvalidBuffer {
            reason: "dimensions must be in 1..=8192".into(),
        });
    }
    let expected = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(4);
    if rgba.len() != expected {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("expected {expected} RGBA8 bytes, got {}", rgba.len()),
        });
    }
    let ref_white_sdr_luma = bt709_oetf(bt2446_compress_luma(uniforms.hdr_ref_white_nits, uniforms));
    if uniforms.bypass {
        return Ok(HdrBt2446Report {
            wgsl_valid: true,
            bypassed: true,
            mapped_pixels: 0,
            peak_sdr_luma: 0.0,
            ref_white_sdr_luma,
        });
    }

    let pq_lut: [f32; 256] =
        std::array::from_fn(|v| pq_eotf_nits(f32::from(v as u8) / 255.0));
    let hdr_peak = uniforms.hdr_peak_nits.max(100.0);
    let p_hdr = 1.0 + 32.0 * (hdr_peak / 10_000.0).powf(1.0 / 2.4);
    let p_hdr_ln = p_hdr.ln();
    let p_sdr = 1.0 + 32.0 * (uniforms.sdr_peak_nits / 10_000.0).powf(1.0 / 2.4);
    let p_sdr_m1 = p_sdr - 1.0;
    let ref_w = uniforms.hdr_ref_white_nits.max(1.0);
    let sat = uniforms.saturation_preserve;

    let mut peak_luma = 0.0_f32;
    let pixels = (width as usize) * (height as usize);
    for chunk in rgba.as_chunks_mut::<4>().0 {
        let hdr_nits = [
            pq_lut[usize::from(chunk[0])],
            pq_lut[usize::from(chunk[1])],
            pq_lut[usize::from(chunk[2])],
        ];
        let y_hdr = 0.2627 * hdr_nits[0] + 0.6780 * hdr_nits[1] + 0.0593 * hdr_nits[2];
        let y_norm = (y_hdr / hdr_peak).clamp(0.0, 1.0);
        let y_p = (1.0 + (p_hdr - 1.0) * y_norm).ln() / p_hdr_ln;
        let y_c = if y_p <= 0.7399 {
            1.0770 * y_p
        } else if y_p < 0.9909 {
            -1.1510 * y_p * y_p + 2.7811 * y_p - 0.6302
        } else {
            0.5 * y_p + 0.5
        };
        let y_sdr = ((p_sdr.powf(y_c) - 1.0) / p_sdr_m1).clamp(0.0, 1.0);
        let scale = y_sdr / (y_hdr / ref_w).max(1e-5);
        let gain = 1.0 + (scale - 1.0) * sat;
        let m0 = (hdr_nits[0] / ref_w) * gain;
        let m1 = (hdr_nits[1] / ref_w) * gain;
        let m2 = (hdr_nits[2] / ref_w) * gain;
        let sdr = [
            bt709_oetf((1.660_491 * m0 - 0.587_641_1 * m1 - 0.072_849_9 * m2).max(0.0)),
            bt709_oetf((-0.124_550_5 * m0 + 1.132_899_9 * m1 - 0.008_349_4 * m2).max(0.0)),
            bt709_oetf((-0.018_150_8 * m0 - 0.100_578_9 * m1 + 1.118_729_7 * m2).max(0.0)),
        ];
        let luma = 0.2126 * sdr[0] + 0.7152 * sdr[1] + 0.0722 * sdr[2];
        peak_luma = peak_luma.max(luma);
        chunk[0] = (sdr[0].clamp(0.0, 1.0) * 255.0).round() as u8;
        chunk[1] = (sdr[1].clamp(0.0, 1.0) * 255.0).round() as u8;
        chunk[2] = (sdr[2].clamp(0.0, 1.0) * 255.0).round() as u8;
    }

    Ok(HdrBt2446Report {
        wgsl_valid: true,
        bypassed: false,
        mapped_pixels: pixels,
        peak_sdr_luma: peak_luma,
        ref_white_sdr_luma,
    })
}

fn bt709_oetf(linear: f32) -> f32 {
    let x = linear.clamp(0.0, 1.0);
    if x < 0.018 {
        4.5 * x
    } else {
        1.099 * x.powf(0.45) - 0.099
    }
}
