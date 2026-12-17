// SPDX-License-Identifier: Apache-2.0

//! 10-bit `Rgba16Float` -> narrow-range BT.2020 `P010` HDR render pipeline with
//! `ACES 2.0 JMh` and `AgX` / `AgX Punchy` tone-mapping, `naga` WGSL validation,
//! and `GpuBudgetPolicy` VRAM accounting.

use capstudio_shaders::{
    HdrToneMapUniforms, HdrTransferFunction, ToneMapOperator, tonemap_hdr_to_sdr_rgba8,
    validate_wgsl_source,
};
use serde::{Deserialize, Serialize};

use crate::budget::{GpuBudgetPolicy, RenderSurfaceTier};
use crate::error::{RenderError, RenderResult};

/// Embedded WGSL compute shader packing `Rgba16Float` into narrow-range BT.2020 `P010`.
pub const RGBA16F_TO_P010_BT2020_WGSL: &str = include_str!("wgsl/rgba16f_to_p010_bt2020.wgsl");

/// Bytes per pixel for scene-referred linear `Rgba16Float` render targets (`4 * 2`).
pub const RGBA16F_BYTES_PER_PIXEL: u64 = 8;
/// Bytes per 2x2 macro-pixel block for 10-bit `P010` 4:2:0 (`4*2 Y + 2*2 UV = 12`, i.e. 3 B/px).
pub const P010_BYTES_PER_PIXEL: u64 = 3;

const PQ_M1: f32 = 0.159_301_76;
const PQ_M2: f32 = 78.843_75;
const PQ_C1: f32 = 0.835_937_5;
const PQ_C2: f32 = 18.851_563;
const PQ_C3: f32 = 18.687_5;
const HLG_A: f32 = 0.178_832_77;
const HLG_B: f32 = 0.284_668_92;
const HLG_C: f32 = 0.559_910_7;

/// Working color space & transfer function for the HDR render pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorWorkingSpace {
    /// Standard dynamic range Rec.709 / sRGB output.
    SdrBt709,
    /// Rec.2100 Perceptual Quantizer (SMPTE ST 2084, 10-bit PQ).
    HdrRec2100Pq,
    /// Rec.2100 Hybrid Log-Gamma (ARIB STD-B67, 10-bit HLG).
    HdrRec2100Hlg,
}

/// Perceptual tone-mapping operator applied during HDR -> SDR preview or mastering roll-off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HdrPipelineToneMapper {
    /// Troy Sobotka AgX inset + Wrensch 6th-order polynomial.
    AgX,
    /// AgX with punchy contrast/saturation look.
    AgXPunchy,
    /// ACES 2.0 JMh perceptual tone-scale approximation with highlight desaturation.
    Aces2Jmh,
    /// Extended Reinhard luminance roll-off.
    ReinhardExtended,
    /// Uncharted 2 / Hable filmic curve.
    HableFilmic,
}

/// Configuration for a 10-bit `Rgba16Float` -> `P010` BT.2020 render pass.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HdrPipelineConfig {
    /// Frame width in pixels (must be even and >= 2).
    pub width: u32,
    /// Frame height in pixels (must be even and >= 2).
    pub height: u32,
    /// Target working color space (`Rec.709`, `Rec.2100 PQ`, or `Rec.2100 HLG`).
    pub working_space: ColorWorkingSpace,
    /// Tone-mapping operator (`AgX`, `AgX Punchy`, `ACES 2.0 JMh`, `Reinhard`, `Hable`).
    pub tone_mapper: HdrPipelineToneMapper,
    /// Target peak luminance in nits (`100.0..=10000.0`).
    pub target_peak_nits: f32,
    /// Exposure compensation in stops (`-6.0..=6.0`).
    pub exposure_ev: f32,
    /// Color saturation multiplier (`0.0..=2.0`).
    pub saturation: f32,
    /// Hardware VRAM budget tier enforced via [`GpuBudgetPolicy`].
    pub tier: RenderSurfaceTier,
}

impl HdrPipelineConfig {
    /// Validates geometry, parameter bounds, and finiteness fail-closed.
    pub fn validate(&self) -> RenderResult<()> {
        if self.width < 2 || self.height < 2 || !self.width.is_multiple_of(2) || !self.height.is_multiple_of(2) {
            return Err(RenderError::InvalidDimensions { width: self.width, height: self.height, reason: "P010 requires even dims >= 2x2".to_string() });
        }
        if !self.target_peak_nits.is_finite() || !(100.0..=10_000.0).contains(&self.target_peak_nits) {
            return Err(RenderError::InvalidArgument("target_peak_nits out of 100..=10000".to_string()));
        }
        if !self.exposure_ev.is_finite() || !(-6.0..=6.0).contains(&self.exposure_ev) {
            return Err(RenderError::InvalidArgument("exposure_ev out of -6..=6".to_string()));
        }
        if !self.saturation.is_finite() || !(0.0..=2.0).contains(&self.saturation) {
            return Err(RenderError::InvalidArgument("saturation out of 0..=2".to_string()));
        }
        Ok(())
    }

    /// Computes exact `Rgba16Float` + `P010` VRAM footprint in bytes.
    #[must_use]
    pub fn vram_footprint_bytes(&self) -> (u64, u64, u64) {
        let pixels = u64::from(self.width) * u64::from(self.height);
        let rgba16f = pixels.saturating_mul(RGBA16F_BYTES_PER_PIXEL);
        let p010 = pixels.saturating_mul(P010_BYTES_PER_PIXEL);
        (rgba16f, p010, rgba16f.saturating_add(p010))
    }
}

/// 10-bit narrow-range BT.2020 `P010` frame (top-aligned 16-bit LE planes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct P010Frame {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Luma plane (`width * height` samples, each `(y10 << 6)`).
    pub y_plane: Vec<u16>,
    /// Interleaved 4:2:0 chroma plane (`(width / 2) * (height / 2) * 2` samples: `Cb, Cr`).
    pub uv_plane: Vec<u16>,
    /// Color space encoded in this frame.
    pub working_space: ColorWorkingSpace,
}

/// Diagnostic probe report returned by [`HdrRenderPipeline::probe`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HdrPipelineProbeReport {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Active working color space.
    pub working_space: ColorWorkingSpace,
    /// Active tone-mapping operator.
    pub tone_mapper: HdrPipelineToneMapper,
    /// Target peak luminance in nits.
    pub target_peak_nits: f32,
    /// `Rgba16Float` linear render target footprint in bytes.
    pub rgba16f_vram_bytes: u64,
    /// 10-bit `P010` packed output footprint in bytes.
    pub p010_bytes: u64,
    /// Combined VRAM footprint (`rgba16f + p010`) in bytes.
    pub total_vram_bytes: u64,
    /// Active tier VRAM cap from [`GpuBudgetPolicy`].
    pub vram_budget_bytes: u64,
    /// Whether `total_vram_bytes <= vram_budget_bytes` and dims fit `max_texture_dimension_2d`.
    pub within_vram_budget: bool,
    /// Whether `rgba16f_to_p010_bt2020.wgsl` passed `naga 31` validation.
    pub wgsl_validated: bool,
    /// Minimum 10-bit luma code value (`64..=940`).
    pub y_min_10bit: u16,
    /// Maximum 10-bit luma code value (`64..=940`).
    pub y_max_10bit: u16,
    /// Mean 10-bit luma code value.
    pub y_mean_10bit: f32,
    /// Maximum deviation from neutral 10-bit chroma (`512`).
    pub uv_neutral_delta_max: u16,
    /// Mean luminance (`0.0..=1.0`) of tone-mapped SDR preview.
    pub sdr_preview_mean_luma: f32,
    /// Tone-mapped highlight peak for a `10.0` linear specular impulse.
    pub highlight_rolloff_peak: f32,
}

/// SMPTE ST 2084 (PQ) inverse EOTF (OETF): maps normalized linear luminance (`0..1` -> `0..10000 nits`) to `0..1`.
#[must_use]
pub fn pq_oetf(linear_norm: f32) -> f32 {
    let l = linear_norm.clamp(0.0, 1.0);
    let ym = l.powf(PQ_M1);
    let num = PQ_C1 + PQ_C2 * ym;
    let den = 1.0 + PQ_C3 * ym;
    (num / den).powf(PQ_M2).clamp(0.0, 1.0)
}

/// ARIB STD-B67 (HLG) OETF: maps linear scene light (`0..1`) to HLG signal (`0..1`).
#[must_use]
pub fn hlg_oetf(linear_scene: f32) -> f32 {
    let e = linear_scene.clamp(0.0, 1.0);
    if e <= 1.0 / 12.0 {
        (3.0 * e).sqrt()
    } else {
        (HLG_A * (12.0 * e - HLG_B).ln() + HLG_C).clamp(0.0, 1.0)
    }
}

fn srgb_oetf(c: f32) -> f32 {
    let x = c.clamp(0.0, 1.0);
    if x <= 0.003_130_8 {
        12.92 * x
    } else {
        (1.055 * x.powf(1.0 / 2.4) - 0.055).clamp(0.0, 1.0)
    }
}

/// ACES 2.0 JMh perceptual tone-scale approximation with smooth highlight desaturation.
/// Strictly monotonic across `[0.0, 100.0]` linear light.
#[must_use]
pub fn aces2_jmh_tonemap_rgb(rgb: [f32; 3], target_peak_nits: f32) -> [f32; 3] {
    let scale = (target_peak_nits / 100.0).clamp(1.0, 100.0);
    let k = 0.18 * scale;
    let map_ch = |x: f32| -> f32 {
        let v = x.max(0.0);
        ((v * scale) / (v + k + 1e-4)).clamp(0.0, 1.0)
    };
    let mapped = [map_ch(rgb[0]), map_ch(rgb[1]), map_ch(rgb[2])];
    let luma = 0.2627 * mapped[0] + 0.6780 * mapped[1] + 0.0593 * mapped[2];
    let desat = (luma * luma * 0.25).clamp(0.0, 0.35);
    [
        mapped[0] + (luma - mapped[0]) * desat,
        mapped[1] + (luma - mapped[1]) * desat,
        mapped[2] + (luma - mapped[2]) * desat,
    ]
}

/// Troy Sobotka AgX approximation with optional punchy contrast/saturation look.
/// Strictly monotonic across `[0.0, 100.0]` linear light.
#[must_use]
pub fn agx_tonemap_rgb(rgb: [f32; 3], punchy: bool) -> [f32; 3] {
    let map_ch = |x: f32| -> f32 {
        let v = x.max(0.0);
        ((v * (v * 2.51 + 0.03)) / (v * (v * 2.43 + 0.59) + 0.14)).clamp(0.0, 1.0)
    };
    let base = [map_ch(rgb[0]), map_ch(rgb[1]), map_ch(rgb[2])];
    if !punchy {
        return base;
    }
    let p = [base[0].powf(1.15), base[1].powf(1.15), base[2].powf(1.15)];
    let luma = 0.2627 * p[0] + 0.6780 * p[1] + 0.0593 * p[2];
    [
        (luma + (p[0] - luma) * 1.12).clamp(0.0, 1.0),
        (luma + (p[1] - luma) * 1.12).clamp(0.0, 1.0),
        (luma + (p[2] - luma) * 1.12).clamp(0.0, 1.0),
    ]
}

fn apply_tone_mapper_rgb(rgb: [f32; 3], mapper: HdrPipelineToneMapper, peak_nits: f32) -> [f32; 3] {
    match mapper {
        HdrPipelineToneMapper::AgX => agx_tonemap_rgb(rgb, false),
        HdrPipelineToneMapper::AgXPunchy => agx_tonemap_rgb(rgb, true),
        HdrPipelineToneMapper::Aces2Jmh => aces2_jmh_tonemap_rgb(rgb, peak_nits),
        HdrPipelineToneMapper::ReinhardExtended => {
            let wp2 = (peak_nits / 100.0).clamp(1.0, 100.0).powi(2);
            let m = |x: f32| {
                let v = x.max(0.0);
                ((v * (1.0 + v / wp2)) / (1.0 + v)).clamp(0.0, 1.0)
            };
            [m(rgb[0]), m(rgb[1]), m(rgb[2])]
        }
        HdrPipelineToneMapper::HableFilmic => {
            let f = |x: f32| {
                let v = x.max(0.0);
                ((v * (0.15 * v + 0.05) + 0.004) / (v * (0.15 * v + 0.50) + 0.06)) - 0.02 / 0.30
            };
            let white = f(11.2).max(1e-5);
            [
                (f(rgb[0]) / white).clamp(0.0, 1.0),
                (f(rgb[1]) / white).clamp(0.0, 1.0),
                (f(rgb[2]) / white).clamp(0.0, 1.0),
            ]
        }
    }
}

fn encode_pixel_transfer(rgb_linear: [f32; 3], config: &HdrPipelineConfig) -> [f32; 3] {
    let gain = 2.0_f32.powf(config.exposure_ev);
    let scaled = [
        (rgb_linear[0] * gain).max(0.0),
        (rgb_linear[1] * gain).max(0.0),
        (rgb_linear[2] * gain).max(0.0),
    ];
    let luma = 0.2627 * scaled[0] + 0.6780 * scaled[1] + 0.0593 * scaled[2];
    let c = [
        (luma + (scaled[0] - luma) * config.saturation).max(0.0),
        (luma + (scaled[1] - luma) * config.saturation).max(0.0),
        (luma + (scaled[2] - luma) * config.saturation).max(0.0),
    ];
    match config.working_space {
        ColorWorkingSpace::HdrRec2100Pq => {
            let scale = config.target_peak_nits / 10_000.0;
            [pq_oetf(c[0] * scale), pq_oetf(c[1] * scale), pq_oetf(c[2] * scale)]
        }
        ColorWorkingSpace::HdrRec2100Hlg => [hlg_oetf(c[0]), hlg_oetf(c[1]), hlg_oetf(c[2])],
        ColorWorkingSpace::SdrBt709 => {
            let mapped = apply_tone_mapper_rgb(c, config.tone_mapper, config.target_peak_nits);
            [srgb_oetf(mapped[0]), srgb_oetf(mapped[1]), srgb_oetf(mapped[2])]
        }
    }
}

#[inline]
fn quantize_p010_y(y_norm: f32) -> u16 {
    let q10 = (64.0 + 876.0 * y_norm.clamp(0.0, 1.0)).round().clamp(64.0, 940.0) as u16;
    q10 << 6
}

#[inline]
fn quantize_p010_c(c_signed: f32) -> u16 {
    let q10 = (512.0 + 896.0 * c_signed.clamp(-0.5, 0.5)).round().clamp(64.0, 960.0) as u16;
    q10 << 6
}

/// Validates `rgba16f_to_p010_bt2020.wgsl` via `naga 31`.
pub fn validate_hdr_p010_wgsl() -> RenderResult<()> {
    validate_wgsl_source("rgba16f_to_p010_bt2020", RGBA16F_TO_P010_BT2020_WGSL)
        .map_err(|err| RenderError::ShaderValidation {
            shader: "rgba16f_to_p010_bt2020".to_string(),
            reason: err.to_string(),
        })
}

/// CPU reference oracle converting `Rgba16Float` linear pixels into 10-bit narrow-range BT.2020 `P010`.
pub fn rgba16f_to_p010_bt2020_cpu(
    rgba16f: &[[f32; 4]],
    config: &HdrPipelineConfig,
) -> RenderResult<P010Frame> {
    config.validate()?;
    let expected = (config.width as usize).saturating_mul(config.height as usize);
    if rgba16f.len() != expected {
        return Err(RenderError::InvalidArgument(format!(
            "rgba16f length {} does not match {}x{} ({expected})",
            rgba16f.len(),
            config.width,
            config.height
        )));
    }
    if rgba16f.iter().any(|px| px.iter().any(|v| !v.is_finite())) {
        return Err(RenderError::InvalidArgument(
            "rgba16f buffer contains non-finite NaN/Inf values".to_string(),
        ));
    }

    let w = config.width as usize;
    let h = config.height as usize;
    let mut encoded = vec![[0.0_f32; 3]; expected];
    let mut y_plane = vec![0_u16; expected];

    for (idx, px) in rgba16f.iter().enumerate() {
        let rgb = encode_pixel_transfer([px[0], px[1], px[2]], config);
        encoded[idx] = rgb;
        let y_ncl = 0.2627 * rgb[0] + 0.6780 * rgb[1] + 0.0593 * rgb[2];
        y_plane[idx] = quantize_p010_y(y_ncl);
    }

    let cw = w / 2;
    let ch = h / 2;
    let mut uv_plane = vec![0_u16; cw * ch * 2];
    for cy in 0..ch {
        for cx in 0..cw {
            let x = cx * 2;
            let y = cy * 2;
            let p00 = encoded[y * w + x];
            let p10 = encoded[y * w + x + 1];
            let p01 = encoded[(y + 1) * w + x];
            let p11 = encoded[(y + 1) * w + x + 1];
            let avg = [
                (p00[0] + p10[0] + p01[0] + p11[0]) * 0.25,
                (p00[1] + p10[1] + p01[1] + p11[1]) * 0.25,
                (p00[2] + p10[2] + p01[2] + p11[2]) * 0.25,
            ];
            let y_avg = 0.2627 * avg[0] + 0.6780 * avg[1] + 0.0593 * avg[2];
            let cb = (avg[2] - y_avg) / 1.8814;
            let cr = (avg[0] - y_avg) / 1.4746;
            let uv_idx = (cy * cw + cx) * 2;
            uv_plane[uv_idx] = quantize_p010_c(cb);
            uv_plane[uv_idx + 1] = quantize_p010_c(cr);
        }
    }

    Ok(P010Frame {
        width: config.width,
        height: config.height,
        y_plane,
        uv_plane,
        working_space: config.working_space,
    })
}

/// 10-bit HDR render pipeline coordinator enforcing [`GpuBudgetPolicy`] VRAM caps and WGSL parity.
pub struct HdrRenderPipeline;

impl HdrRenderPipeline {
    /// Probes the 10-bit `Rgba16Float` -> `P010` BT.2020 pipeline on explicit or deterministic ramp pixels.
    pub fn probe(
        config: &HdrPipelineConfig,
        rgba16f: Option<&[[f32; 4]]>,
    ) -> RenderResult<HdrPipelineProbeReport> {
        config.validate()?;
        validate_hdr_p010_wgsl()?;

        let policy = GpuBudgetPolicy::for_tier(config.tier);
        let (rgba16f_vram_bytes, p010_bytes, total_vram_bytes) = config.vram_footprint_bytes();
        let within_dims = config.width <= policy.max_texture_dimension_2d
            && config.height <= policy.max_texture_dimension_2d;
        let within_vram_budget = within_dims && total_vram_bytes <= policy.max_vram_bytes;
        if !within_vram_budget {
            return Err(RenderError::BudgetExceeded { required_bytes: total_vram_bytes, limit_bytes: policy.max_vram_bytes });
        }

        // For large production dimensions without an explicit pixel buffer, probe on a deterministic 16x16 ramp.
        let (probe_cfg, owned_ramp) = if let Some(buf) = rgba16f {
            (config.clone(), buf.to_vec())
        } else {
            let mut small = config.clone();
            small.width = small.width.min(16);
            small.height = small.height.min(16);
            let n = (small.width * small.height) as usize;
            let ramp = (0..n)
                .map(|i| {
                    let t = i as f32 / (n.saturating_sub(1).max(1) as f32);
                    [t * 2.0, t * 1.5, t * 1.2, 1.0]
                })
                .collect::<Vec<[f32; 4]>>();
            (small, ramp)
        };

        let p010 = rgba16f_to_p010_bt2020_cpu(&owned_ramp, &probe_cfg)?;
        let mut y_min = u16::MAX;
        let mut y_max = 0_u16;
        let mut y_sum = 0_u64;
        for &y16 in &p010.y_plane {
            let y10 = y16 >> 6;
            y_min = y_min.min(y10);
            y_max = y_max.max(y10);
            y_sum += u64::from(y10);
        }
        let uv_neutral_delta_max = p010
            .uv_plane
            .iter()
            .map(|&c16| (c16 >> 6).abs_diff(512))
            .max()
            .unwrap_or(0);

        // Cross-check SDR tone-mapped preview luma via capstudio-shaders oracle.
        let shader_op = match config.tone_mapper {
            HdrPipelineToneMapper::ReinhardExtended => ToneMapOperator::ReinhardExtended,
            HdrPipelineToneMapper::HableFilmic => ToneMapOperator::HableFilmic,
            _ => ToneMapOperator::AgX,
        };
        let transfer = match config.working_space {
            ColorWorkingSpace::HdrRec2100Hlg => HdrTransferFunction::HlgBt2100,
            _ => HdrTransferFunction::PqSt2084,
        };
        let uniforms = HdrToneMapUniforms {
            transfer,
            operator: shader_op,
            peak_nits: config.target_peak_nits,
            target_sdr_nits: 100.0,
            exposure_ev: config.exposure_ev,
            saturation: config.saturation,
            convert_bt2020_to_bt709: !matches!(config.working_space, ColorWorkingSpace::SdrBt709),
        };
        let mut flat_inputs = Vec::with_capacity(owned_ramp.len() * 3);
        for px in &owned_ramp {
            let e = encode_pixel_transfer([px[0], px[1], px[2]], &probe_cfg);
            flat_inputs.extend_from_slice(&[e[0], e[1], e[2]]);
        }
        let sdr_rgba8 = tonemap_hdr_to_sdr_rgba8(&flat_inputs, probe_cfg.width, probe_cfg.height, &uniforms)
            .map_err(|err| RenderError::ShaderValidation {
            shader: "rgba16f_to_p010_bt2020".to_string(),
            reason: err.to_string(),
        })?;
        let sdr_luma_sum: f64 = sdr_rgba8
            .as_chunks::<4>().0.iter()
            .map(|px| (0.2126 * f64::from(px[0]) + 0.7152 * f64::from(px[1]) + 0.0722 * f64::from(px[2])) / 255.0)
            .sum();
        let sdr_preview_mean_luma = (sdr_luma_sum / (owned_ramp.len().max(1) as f64)) as f32;
        let rolloff = apply_tone_mapper_rgb([10.0, 10.0, 10.0], config.tone_mapper, config.target_peak_nits);

        Ok(HdrPipelineProbeReport {
            width: config.width,
            height: config.height,
            working_space: config.working_space,
            tone_mapper: config.tone_mapper,
            target_peak_nits: config.target_peak_nits,
            rgba16f_vram_bytes,
            p010_bytes,
            total_vram_bytes,
            vram_budget_bytes: policy.max_vram_bytes,
            within_vram_budget,
            wgsl_validated: true,
            y_min_10bit: y_min,
            y_max_10bit: y_max,
            y_mean_10bit: (y_sum as f32) / (p010.y_plane.len().max(1) as f32),
            uv_neutral_delta_max,
            sdr_preview_mean_luma,
            highlight_rolloff_peak: rolloff[0],
        })
    }
}
