// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Viral Effects WGSL Pack CPU oracle and strict `naga` validator.

use crate::error::{ShaderError, ShaderResult};
use std::f32::consts::{PI, TAU};

use crate::registry::validate_wgsl_source;

pub use crate::viral_fx_types::{
    MAX_KALEIDOSCOPE_SECTORS, MAX_PIXELATE_BLOCK_PX, MAX_POSTERIZE_LEVELS, MAX_RGB_SPLIT_PX,
    MAX_VIRAL_FX_DIM, VIRAL_FX_PACK_WGSL, ViralFxPackConfig, ViralFxPackReport, ViralFxPreset,
};

/// Validates `VIRAL_FX_PACK_WGSL` using strict `naga` validation.
pub fn validate_viral_fx_pack_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("viral_fx_pack.wgsl", VIRAL_FX_PACK_WGSL)
}

/// Applies the 10-effect Viral FX Pack on an RGBA8 frame using the deterministic CPU oracle.
pub fn apply_viral_fx_pack_rgba8(
    width: u32,
    height: u32,
    src_rgba: &[u8],
    config: &ViralFxPackConfig,
) -> ShaderResult<(Vec<u8>, ViralFxPackReport)> {
    config.validate()?;
    if width == 0 || height == 0 || width > MAX_VIRAL_FX_DIM || height > MAX_VIRAL_FX_DIM {
        return Err(ShaderError::InvalidUniform {
                field: "viral_fx_pack",
            reason: "frame dimensions must be in 1..=8192".to_owned(),
        });
    }
    let n = (width as usize).saturating_mul(height as usize);
    if src_rgba.len() != n.saturating_mul(4) {
        return Err(ShaderError::InvalidUniform {
                field: "viral_fx_pack",
            reason: "src_rgba buffer length does not match width * height * 4".to_owned(),
        });
    }

    if config.is_identity() {
        return Ok((
            src_rgba.to_vec(),
            ViralFxPackReport {
                width,
                height,
                active_effect_count: 0,
                identity_bypass: true,
                mean_abs_delta_rgb: 0.0,
            },
        ));
    }

    let w = width as i32;
    let h = height as i32;
    let wf = width as f32;
    let hf = height as f32;
    let t = config.time_sec;
    let seed = config.seed;
    let mut out = vec![0_u8; src_rgba.len()];
    let mut abs_delta_sum = 0.0_f64;

    for gy in 0..height {
        for gx in 0..width {
            let mut uvx = (gx as f32 + 0.5) / wf;
            let mut uvy = (gy as f32 + 0.5) / hf;

            if config.shake_trauma > 0.0 {
                let shake = config.shake_trauma * config.shake_trauma;
                let tick = (t * 24.0).floor() as u32 + seed;
                let nx = pcg_hash_f32(tick, 11, seed) * 2.0 - 1.0;
                let ny = pcg_hash_f32(tick, 29, seed) * 2.0 - 1.0;
                let nr = pcg_hash_f32(tick, 53, seed) * 2.0 - 1.0;
                let ang = nr * 0.06 * shake;
                let (ca, sa) = (ang.cos(), ang.sin());
                let zoom = 1.0 + 0.08 * shake;
                let dx = (uvx - 0.5) / zoom;
                let dy = (uvy - 0.5) / zoom;
                uvx = 0.5 + dx * ca - dy * sa + nx * 0.03 * shake;
                uvy = 0.5 + dx * sa + dy * ca + ny * 0.03 * shake;
            }

            if config.kaleidoscope_sectors >= 2 {
                let dx = uvx - 0.5;
                let dy = uvy - 0.5;
                let r = (dx * dx + dy * dy).sqrt();
                let wedge = TAU / config.kaleidoscope_sectors as f32;
                let a0 = dy.atan2(dx) + t * 0.25;
                let a = (a0 - wedge * (a0 / wedge).floor() - 0.5 * wedge).abs();
                uvx = (0.5 + a.cos() * r).clamp(0.0, 1.0);
                uvy = (0.5 + a.sin() * r).clamp(0.0, 1.0);
            }

            let mut px = uvx * wf - 0.5;
            let mut py = uvy * hf - 0.5;
            if config.pixelate_block_px > 1.0 {
                let b = config.pixelate_block_px;
                px = ((px / b).floor() + 0.5) * b;
                py = ((py / b).floor() + 0.5) * b;
            }

            if config.glitch_amount > 0.0 {
                let cell_y = (py.max(0.0) / 8.0).floor() as u32;
                let tb = (t * 15.0).floor() as u32 + seed;
                if pcg_hash_f32(cell_y, tb, 7) > 1.0 - config.glitch_amount * 0.55 {
                    px += (pcg_hash_f32(cell_y, tb, 19) * 2.0 - 1.0) * 18.0 * config.glitch_amount;
                }
            }

            if config.vhs_amount > 0.0 {
                let wave = (uvy * 40.0 + t * 6.0).sin() * 3.0 * config.vhs_amount;
                let bar_pos = (uvy + t * 0.2).fract();
                let bar = smoothstep(0.0, 0.08, 1.0 - (bar_pos - 0.5).abs() * 2.0);
                let jit = (pcg_hash_f32(gy, (t * 30.0).floor() as u32, seed) * 2.0 - 1.0)
                    * 8.0
                    * bar
                    * config.vhs_amount;
                px += wave + jit;
            }

            let split = config.rgb_split_px + config.vhs_amount * 2.5 + config.glitch_amount * 3.0;
            let mut rgb = if split > 0.0 {
                let sdx = config.rgb_split_angle_rad.cos() * split;
                let sdy = config.rgb_split_angle_rad.sin() * split;
                [
                    sample_bilinear(src_rgba, w, h, px + sdx, py + sdy)[0],
                    sample_bilinear(src_rgba, w, h, px, py)[1],
                    sample_bilinear(src_rgba, w, h, px - sdx, py - sdy)[2],
                ]
            } else {
                let s = sample_bilinear(src_rgba, w, h, px, py);
                [s[0], s[1], s[2]]
            };

            if config.echo_amount > 0.0 {
                let mut acc = rgb;
                let mut wsum = 1.0_f32;
                let mut decay = 0.65 * config.echo_amount;
                for i in 1..=4 {
                    let tap = sample_bilinear(src_rgba, w, h, px - i as f32 * 5.0 * config.echo_amount, py);
                    for c in 0..3 {
                        acc[c] += tap[c] * decay;
                    }
                    wsum += decay;
                    decay *= 0.65;
                }
                for c in 0..3 {
                    rgb[c] = acc[c] / wsum;
                }
            }

            if config.dreamy_amount > 0.0 {
                let s0 = sample_bilinear(src_rgba, w, h, px - 2.0, py);
                let s1 = sample_bilinear(src_rgba, w, h, px + 2.0, py);
                let s2 = sample_bilinear(src_rgba, w, h, px, py - 2.0);
                let s3 = sample_bilinear(src_rgba, w, h, px, py + 2.0);
                for c in 0..3 {
                    let blur = (s0[c] + s1[c] + s2[c] + s3[c] + rgb[c]) * 0.2;
                    let scr = 1.0 - (1.0 - rgb[c]) * (1.0 - blur);
                    rgb[c] = rgb[c] * (1.0 - config.dreamy_amount) + scr * config.dreamy_amount;
                }
            }

            if config.neon_amount > 0.0 {
                let ix = px.round() as i32;
                let iy = py.round() as i32;
                let tl = luma709(load_clamped(src_rgba, w, h, ix - 1, iy - 1));
                let tc = luma709(load_clamped(src_rgba, w, h, ix, iy - 1));
                let tr = luma709(load_clamped(src_rgba, w, h, ix + 1, iy - 1));
                let ml = luma709(load_clamped(src_rgba, w, h, ix - 1, iy));
                let mr = luma709(load_clamped(src_rgba, w, h, ix + 1, iy));
                let bl = luma709(load_clamped(src_rgba, w, h, ix - 1, iy + 1));
                let bc = luma709(load_clamped(src_rgba, w, h, ix, iy + 1));
                let br = luma709(load_clamped(src_rgba, w, h, ix + 1, iy + 1));
                let gx_s = -tl + tr - 2.0 * ml + 2.0 * mr - bl + br;
                let gy_s = tl + 2.0 * tc + tr - bl - 2.0 * bc - br;
                let edge = smoothstep(0.15, 0.75, (gx_s * gx_s + gy_s * gy_s).sqrt());
                for c in 0..3 {
                    rgb[c] = (rgb[c] + config.neon_tint_rgb[c] * edge * config.neon_amount).clamp(0.0, 1.0);
                }
            }

            if config.vhs_amount > 0.0 {
                let scan = 1.0 - 0.28 * config.vhs_amount * (0.5 + 0.5 * (gy as f32 * PI).sin());
                for c in &mut rgb {
                    *c *= scan;
                }
            }

            if config.posterize_levels >= 2 {
                let lv = (config.posterize_levels - 1) as f32;
                let q = ((luma709(rgb) * lv + 0.5).floor() / lv).clamp(0.0, 1.0);
                for c in 0..3 {
                    rgb[c] = config.duotone_shadow_rgb[c] * (1.0 - q) + config.duotone_highlight_rgb[c] * q;
                }
            }

            if config.crt_grille_amount > 0.0 {
                let dim = 1.0 - 0.35 * config.crt_grille_amount;
                let mask = match gx % 3 {
                    0 => [1.0, dim, dim],
                    1 => [dim, 1.0, dim],
                    _ => [dim, dim, 1.0],
                };
                for c in 0..3 {
                    rgb[c] *= mask[c];
                }
            }

            let off = ((gy as usize) * (width as usize) + (gx as usize)) * 4;
            for c in 0..3 {
                let q = (rgb[c].clamp(0.0, 1.0) * 255.0).round() as u8;
                abs_delta_sum += (q as f64 - src_rgba[off + c] as f64).abs();
                out[off + c] = q;
            }
            out[off + 3] = src_rgba[off + 3];
        }
    }

    let mean_delta = (abs_delta_sum / (n * 3) as f64) as f32;
    Ok((
        out,
        ViralFxPackReport {
            width,
            height,
            active_effect_count: config.active_effect_count(),
            identity_bypass: false,
            mean_abs_delta_rgb: mean_delta,
        },
    ))
}

fn pcg_hash_f32(x: u32, y: u32, s: u32) -> f32 {
    let state = x
        .wrapping_mul(747_796_405)
        .wrapping_add(y.wrapping_mul(2_891_336_453))
        .wrapping_add(s.wrapping_mul(1_664_525))
        .wrapping_add(2_891_336_453);
    let word = ((state >> ((state >> 28).wrapping_add(4))) ^ state).wrapping_mul(277_803_737);
    let h = (word >> 22) ^ word;
    (h & 0x00ff_ffff) as f32 / 16_777_215.0
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0).max(1e-6)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn luma709(rgb: [f32; 3]) -> f32 {
    0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
}

fn load_clamped(src: &[u8], w: i32, h: i32, x: i32, y: i32) -> [f32; 3] {
    let cx = x.clamp(0, w - 1) as usize;
    let cy = y.clamp(0, h - 1) as usize;
    let off = (cy * (w as usize) + cx) * 4;
    [
        src[off] as f32 / 255.0,
        src[off + 1] as f32 / 255.0,
        src[off + 2] as f32 / 255.0,
    ]
}

fn sample_bilinear(src: &[u8], w: i32, h: i32, px: f32, py: f32) -> [f32; 3] {
    let fx = px.clamp(0.0, (w - 1) as f32);
    let fy = py.clamp(0.0, (h - 1) as f32);
    let x0 = fx.floor() as i32;
    let y0 = fy.floor() as i32;
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let c00 = load_clamped(src, w, h, x0, y0);
    let c10 = load_clamped(src, w, h, x1, y0);
    let c01 = load_clamped(src, w, h, x0, y1);
    let c11 = load_clamped(src, w, h, x1, y1);
    let mut out = [0.0_f32; 3];
    for c in 0..3 {
        let top = c00[c] * (1.0 - tx) + c10[c] * tx;
        let bot = c01[c] * (1.0 - tx) + c11[c] * tx;
        out[c] = top * (1.0 - ty) + bot * ty;
    }
    out
}
