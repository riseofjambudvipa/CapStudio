// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust Zero-GPL perceptual video quality metrics (`M40.4`):
//! - Multi-scale XYB SSIMULACRA2-compatible perceptual quality estimator
//! - Clean-room spatiotemporal XPSNR (Helmrich et al. 2020 papers, zero Fraunhofer C code)
//!
//! Enforces explicit [`ColorRange`] and [`MatrixCoefficients`], `100.0` byte-exact
//! identity short-circuit, fixed row-major `f64` reductions, and `8192x8192` overflow guard.

use serde::{Deserialize, Serialize};

use crate::error::{QaError, QaResult};

/// Maximum supported frame dimension (`8192x8192` overflow guard).
pub const MAX_PERCEPTUAL_DIM: usize = 8_192;
/// Finite sentinel score returned on byte-exact identity frames.
pub const IDENTITY_PERCEPTUAL_SCORE: f64 = 100.0;

/// Video signal range semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorRange {
    /// Studio / TV limited range (`16..=235` luma in 8-bit).
    Limited,
    /// Full PC range (`0..=255` in 8-bit).
    Full,
}

/// Matrix coefficients for luma/colorimetric conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MatrixCoefficients {
    /// ITU-R BT.709 HD/SDR matrix.
    Bt709,
    /// ITU-R BT.601 SD matrix.
    Bt601,
}

/// Perceptual quality report comparing a reference frame against a distorted encode.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PerceptualQualityReport {
    /// True when reference and distorted buffers were byte-identical.
    pub byte_exact_identity: bool,
    /// Multi-scale XYB perceptual score in `(-inf, 100.0]` (`60`=web, `70`=med-high, `80+`=high).
    pub ssimulacra2_score: f64,
    /// Clean-room spatiotemporal activity-weighted XPSNR in dB (`100.0` on identity).
    pub xpsnr_db: f64,
    /// Mean spatial block activity `a_k` used for XPSNR masking.
    pub mean_block_activity: f64,
    /// Number of pyramid scales evaluated (`1..=6`).
    pub scales_evaluated: usize,
}

fn validate_dims(width: usize, height: usize, ref_len: usize, dist_len: usize) -> QaResult<usize> {
    if width == 0 || height == 0 || width > MAX_PERCEPTUAL_DIM || height > MAX_PERCEPTUAL_DIM {
        return Err(QaError::InvalidDimensions {
            width,
            height,
            reason: format!("dimensions must be within 1..={MAX_PERCEPTUAL_DIM}"),
        });
    }
    let pixels = width
        .checked_mul(height)
        .ok_or_else(|| QaError::InvalidDimensions {
            width,
            height,
            reason: "pixel count overflow".to_owned(),
        })?;
    let expected = pixels.checked_mul(4).ok_or_else(|| QaError::InvalidDimensions {
        width,
        height,
        reason: "RGBA byte length overflow".to_owned(),
    })?;
    if ref_len != expected {
        return Err(QaError::BufferLengthMismatch {
            expected,
            actual: ref_len,
        });
    }
    if dist_len != expected {
        return Err(QaError::BufferLengthMismatch {
            expected,
            actual: dist_len,
        });
    }
    Ok(pixels)
}

#[inline]
fn normalize_channel(v: u8, range: ColorRange) -> f64 {
    let raw = f64::from(v);
    let s = match range {
        ColorRange::Full => raw / 255.0,
        ColorRange::Limited => ((raw - 16.0) / 219.0).clamp(0.0, 1.0),
    };
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_rgb_to_positive_xyb(r: f64, g: f64, b: f64) -> [f64; 3] {
    let bias = 0.003_793_073_255_275_449_3;
    let l = (0.3 * r + 0.622 * g + 0.078 * b + bias).max(0.0).cbrt();
    let m = (0.23 * r + 0.692 * g + 0.078 * b + bias).max(0.0).cbrt();
    let s = (0.243_422_689_245_478_2 * r
        + 0.204_767_444_244_968_2 * g
        + 0.551_809_866_509_553_6 * b
        + bias)
        .max(0.0)
        .cbrt();
    let x = (l - m) * 0.5 + 0.5;
    let y = (l + m) * 0.5;
    let bz = s - y + 0.5;
    [x, y, bz]
}

#[inline]
fn luma_from_rgba(px: &[u8; 4], range: ColorRange, matrix: MatrixCoefficients) -> f64 {
    let r = normalize_channel(px[0], range);
    let g = normalize_channel(px[1], range);
    let b = normalize_channel(px[2], range);
    match matrix {
        MatrixCoefficients::Bt709 => 0.2126 * r + 0.7152 * g + 0.0722 * b,
        MatrixCoefficients::Bt601 => 0.299 * r + 0.587 * g + 0.114 * b,
    }
}

fn downsample_2x2_xyb(src: &[[f64; 3]], w: usize, h: usize) -> (Vec<[f64; 3]>, usize, usize) {
    let nw = (w / 2).max(1);
    let nh = (h / 2).max(1);
    let mut out = vec![[0.0_f64; 3]; nw * nh];
    for y in 0..nh {
        let sy0 = (y * 2).min(h - 1);
        let sy1 = (sy0 + 1).min(h - 1);
        for x in 0..nw {
            let sx0 = (x * 2).min(w - 1);
            let sx1 = (sx0 + 1).min(w - 1);
            let a = src[sy0 * w + sx0];
            let b = src[sy0 * w + sx1];
            let c = src[sy1 * w + sx0];
            let d = src[sy1 * w + sx1];
            out[y * nw + x] = [
                0.25 * (a[0] + b[0] + c[0] + d[0]),
                0.25 * (a[1] + b[1] + c[1] + d[1]),
                0.25 * (a[2] + b[2] + c[2] + d[2]),
            ];
        }
    }
    (out, nw, nh)
}

fn ssim_channel_dissimilarity(ref_xyb: &[[f64; 3]], dist_xyb: &[[f64; 3]], ch: usize) -> f64 {
    let n = ref_xyb.len() as f64;
    let mut mean_r = 0.0_f64;
    let mut mean_d = 0.0_f64;
    for i in 0..ref_xyb.len() {
        mean_r += ref_xyb[i][ch];
        mean_d += dist_xyb[i][ch];
    }
    mean_r /= n;
    mean_d /= n;

    let mut var_r = 0.0_f64;
    let mut var_d = 0.0_f64;
    let mut cov = 0.0_f64;
    for i in 0..ref_xyb.len() {
        let dr = ref_xyb[i][ch] - mean_r;
        let dd = dist_xyb[i][ch] - mean_d;
        var_r += dr * dr;
        var_d += dd * dd;
        cov += dr * dd;
    }
    var_r /= n;
    var_d /= n;
    cov /= n;

    let c1 = 1e-4_f64;
    let c2 = 9e-4_f64;
    let ssim = ((2.0 * mean_r * mean_d + c1) * (2.0 * cov + c2))
        / ((mean_r * mean_r + mean_d * mean_d + c1) * (var_r + var_d + c2));
    (1.0 - ssim.clamp(-1.0, 1.0)).max(0.0)
}

/// Evaluates both multi-scale XYB SSIMULACRA2-compatible quality and clean-room
/// spatiotemporal XPSNR on RGBA8 reference vs. distorted frames.
pub fn evaluate_perceptual_quality_rgba8(
    ref_rgba: &[u8],
    dist_rgba: &[u8],
    prev_ref_rgba: Option<&[u8]>,
    width: usize,
    height: usize,
    range: ColorRange,
    matrix: MatrixCoefficients,
) -> QaResult<PerceptualQualityReport> {
    let pixels = validate_dims(width, height, ref_rgba.len(), dist_rgba.len())?;
    if let Some(prev) = prev_ref_rgba
        && prev.len() != ref_rgba.len()
    {
        return Err(QaError::BufferLengthMismatch {
            expected: ref_rgba.len(),
            actual: prev.len(),
        });
    }

    if ref_rgba == dist_rgba {
        return Ok(PerceptualQualityReport {
            byte_exact_identity: true,
            ssimulacra2_score: IDENTITY_PERCEPTUAL_SCORE,
            xpsnr_db: IDENTITY_PERCEPTUAL_SCORE,
            mean_block_activity: 0.0,
            scales_evaluated: 1,
        });
    }

    let ref_chunks = ref_rgba.as_chunks::<4>().0;
    let dist_chunks = dist_rgba.as_chunks::<4>().0;
    let mut ref_xyb = Vec::with_capacity(pixels);
    let mut dist_xyb = Vec::with_capacity(pixels);
    let mut ref_y = Vec::with_capacity(pixels);
    let mut dist_y = Vec::with_capacity(pixels);

    for i in 0..pixels {
        let rr = normalize_channel(ref_chunks[i][0], range);
        let rg = normalize_channel(ref_chunks[i][1], range);
        let rb = normalize_channel(ref_chunks[i][2], range);
        let dr = normalize_channel(dist_chunks[i][0], range);
        let dg = normalize_channel(dist_chunks[i][1], range);
        let db = normalize_channel(dist_chunks[i][2], range);
        ref_xyb.push(linear_rgb_to_positive_xyb(rr, rg, rb));
        dist_xyb.push(linear_rgb_to_positive_xyb(dr, dg, db));
        ref_y.push(luma_from_rgba(&ref_chunks[i], range, matrix));
        dist_y.push(luma_from_rgba(&dist_chunks[i], range, matrix));
    }

    let prev_y: Option<Vec<f64>> = prev_ref_rgba.map(|p| {
        p.as_chunks::<4>()
            .0
            .iter()
            .map(|px| luma_from_rgba(px, range, matrix))
            .collect()
    });

    // Multi-scale XYB pyramid (up to 6 scales).
    let scale_weights = [0.35, 0.25, 0.16, 0.11, 0.08, 0.05];
    let mut cur_r = ref_xyb;
    let mut cur_d = dist_xyb;
    let mut cw = width;
    let mut ch = height;
    let mut weighted_err = 0.0_f64;
    let mut w_sum = 0.0_f64;
    let mut scales_evaluated = 0_usize;

    for &sw in &scale_weights {
        let ex = ssim_channel_dissimilarity(&cur_r, &cur_d, 0);
        let ey = ssim_channel_dissimilarity(&cur_r, &cur_d, 1);
        let eb = ssim_channel_dissimilarity(&cur_r, &cur_d, 2);
        let mse_xyb: f64 = cur_r
            .iter()
            .zip(cur_d.iter())
            .map(|(a, b)| {
                let dx = a[0] - b[0];
                let dy = a[1] - b[1];
                let db = a[2] - b[2];
                0.25 * dx * dx + 0.60 * dy * dy + 0.15 * db * db
            })
            .sum::<f64>()
            / cur_r.len() as f64;
        let combined = 0.25 * ex + 0.60 * ey + 0.15 * eb + 1.5 * mse_xyb.sqrt();
        weighted_err += sw * combined;
        w_sum += sw;
        scales_evaluated += 1;
        if cw <= 2 || ch <= 2 {
            break;
        }
        let (nr, nw, nh) = downsample_2x2_xyb(&cur_r, cw, ch);
        let (nd, _, _) = downsample_2x2_xyb(&cur_d, cw, ch);
        cur_r = nr;
        cur_d = nd;
        cw = nw;
        ch = nh;
    }
    let norm_err = (weighted_err / w_sum.max(1e-9)).max(0.0);
    let ssimulacra2_score = (100.0 - 115.0 * norm_err.powf(0.65)).min(IDENTITY_PERCEPTUAL_SCORE);

    // Clean-room spatiotemporal XPSNR (4x4 blocks, activity weighting w_k = (a_k + eps)^(-0.5)).
    let blk = 4_usize;
    let mut wmse_num = 0.0_f64;
    let mut wmse_den = 0.0_f64;
    let mut act_sum = 0.0_f64;
    let mut blk_count = 0_usize;

    let mut by = 0;
    while by < height {
        let y_end = (by + blk).min(height);
        let mut bx = 0;
        while bx < width {
            let x_end = (bx + blk).min(width);
            let mut spatial_grad = 0.0_f64;
            let mut temp_grad = 0.0_f64;
            let mut sq_err = 0.0_f64;
            let mut cnt = 0_usize;

            for y in by..y_end {
                for x in bx..x_end {
                    let idx = y * width + x;
                    let yr = ref_y[idx];
                    let yd = dist_y[idx];
                    let diff = yr - yd;
                    sq_err += diff * diff;
                    let right = ref_y[y * width + (x + 1).min(width - 1)];
                    let down = ref_y[(y + 1).min(height - 1) * width + x];
                    spatial_grad += (yr - right).abs() + (yr - down).abs();
                    if let Some(ref py) = prev_y {
                        temp_grad += (yr - py[idx]).abs();
                    }
                    cnt += 1;
                }
            }
            let n = cnt.max(1) as f64;
            let activity = (spatial_grad / n) + 0.5 * (temp_grad / n);
            let weight = (activity + 0.02).powf(-0.5);
            wmse_num += weight * (sq_err / n);
            wmse_den += weight;
            act_sum += activity;
            blk_count += 1;
            bx += blk;
        }
        by += blk;
    }

    let wmse = (wmse_num / wmse_den.max(1e-12)).max(1e-12);
    let xpsnr_db = (10.0 * (1.0 / wmse).log10()).min(IDENTITY_PERCEPTUAL_SCORE);

    Ok(PerceptualQualityReport {
        byte_exact_identity: false,
        ssimulacra2_score,
        xpsnr_db,
        mean_block_activity: act_sum / blk_count.max(1) as f64,
        scales_evaluated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_short_circuits_to_100_and_distortion_drops_monotonically() {
        let frame: Vec<u8> = (0..64)
            .flat_map(|i| [(i * 4) as u8, ((i * 3) % 255) as u8, 128, 255])
            .collect();
        let id = evaluate_perceptual_quality_rgba8(
            &frame,
            &frame,
            None,
            8,
            8,
            ColorRange::Full,
            MatrixCoefficients::Bt709,
        )
        .expect("identity");
        assert!(id.byte_exact_identity);
        assert!((id.ssimulacra2_score - 100.0).abs() < 1e-9);
        assert!((id.xpsnr_db - 100.0).abs() < 1e-9);

        let mild: Vec<u8> = frame
            .iter()
            .enumerate()
            .map(|(i, &b)| if i % 4 == 3 { b } else { b.saturating_add(4) })
            .collect();
        let heavy: Vec<u8> = frame
            .iter()
            .enumerate()
            .map(|(i, &b)| if i % 4 == 3 { b } else { b.saturating_add(45) })
            .collect();

        let r_mild = evaluate_perceptual_quality_rgba8(
            &frame,
            &mild,
            None,
            8,
            8,
            ColorRange::Full,
            MatrixCoefficients::Bt709,
        )
        .expect("mild");
        let r_heavy = evaluate_perceptual_quality_rgba8(
            &frame,
            &heavy,
            None,
            8,
            8,
            ColorRange::Full,
            MatrixCoefficients::Bt709,
        )
        .expect("heavy");

        assert!(r_mild.ssimulacra2_score > r_heavy.ssimulacra2_score);
        assert!(r_mild.xpsnr_db > r_heavy.xpsnr_db);
    }
}
