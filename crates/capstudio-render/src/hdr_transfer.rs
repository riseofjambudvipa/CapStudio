// SPDX-License-Identifier: Apache-2.0

//! Transfer functions (PQ, HLG, sRGB), tone-mapping operators (`AgX`, `ACES 2.0 JMh`,
//! `Reinhard`, `Hable`), and 10-bit narrow-range `P010` quantization helpers.

use crate::hdr_pipeline::{ColorWorkingSpace, HdrPipelineConfig, HdrPipelineToneMapper};

const PQ_M1: f32 = 0.159_301_76;
const PQ_M2: f32 = 78.843_75;
const PQ_C1: f32 = 0.835_937_5;
const PQ_C2: f32 = 18.851_563;
const PQ_C3: f32 = 18.687_5;
const HLG_A: f32 = 0.178_832_77;
const HLG_B: f32 = 0.284_668_92;
const HLG_C: f32 = 0.559_910_7;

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

pub(crate) fn apply_tone_mapper_rgb(
    rgb: [f32; 3],
    mapper: HdrPipelineToneMapper,
    peak_nits: f32,
) -> [f32; 3] {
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

pub(crate) fn encode_pixel_transfer(rgb_linear: [f32; 3], config: &HdrPipelineConfig) -> [f32; 3] {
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
pub(crate) fn quantize_p010_y(y_norm: f32) -> u16 {
    let q10 = (64.0 + 876.0 * y_norm.clamp(0.0, 1.0)).round().clamp(64.0, 940.0) as u16;
    q10 << 6
}

#[inline]
pub(crate) fn quantize_p010_c(c_signed: f32) -> u16 {
    let q10 = (512.0 + 896.0 * c_signed.clamp(-0.5, 0.5)).round().clamp(64.0, 960.0) as u16;
    q10 << 6
}
