// SPDX-License-Identifier: Apache-2.0

//! Private Myers `O((N+M)D)` shortest-edit-script solver and clip canonicalizer for `reconform_diff`.

use crate::reconform_diff::{ClipFingerprint, ReconformClip, ReconformError};

#[derive(Debug, Clone, Copy)]
pub(crate) enum RawOp {
    Equal(usize, usize),
    Delete(usize),
    Insert(usize),
}

pub(crate) fn validate_and_canonicalize(
    clips: &[ReconformClip],
) -> Result<Vec<ReconformClip>, ReconformError> {
    let mut out = Vec::with_capacity(clips.len());
    for clip in clips {
        if clip.clip_id.trim().is_empty() {
            return Err(ReconformError::InvalidClip {
                clip_id: "<empty>".to_string(),
                reason: "clip_id must not be empty".to_string(),
            });
        }
        if clip.source_id.trim().is_empty() || clip.track.trim().is_empty() {
            return Err(ReconformError::InvalidClip {
                clip_id: clip.clip_id.clone(),
                reason: "source_id and track must not be empty".to_string(),
            });
        }
        if clip.src_in < 0 || clip.src_out <= clip.src_in {
            return Err(ReconformError::InvalidClip {
                clip_id: clip.clip_id.clone(),
                reason: "requires 0 <= src_in < src_out".to_string(),
            });
        }
        if clip.timeline_in < 0 || clip.timeline_out <= clip.timeline_in {
            return Err(ReconformError::InvalidClip {
                clip_id: clip.clip_id.clone(),
                reason: "requires 0 <= timeline_in < timeline_out".to_string(),
            });
        }
        if !clip.speed_ratio.is_finite() || clip.speed_ratio <= 0.0 {
            return Err(ReconformError::InvalidClip {
                clip_id: clip.clip_id.clone(),
                reason: "speed_ratio must be finite and > 0.0".to_string(),
            });
        }
        out.push(clip.clone());
    }
    out.sort_by(|a, b| {
        (
            &a.track,
            a.timeline_in,
            a.timeline_out,
            &a.source_id,
            a.src_in,
            a.src_out,
            &a.clip_id,
        )
            .cmp(&(
                &b.track,
                b.timeline_in,
                b.timeline_out,
                &b.source_id,
                b.src_in,
                b.src_out,
                &b.clip_id,
            ))
    });
    Ok(out)
}

pub(crate) fn sum_clip_durations(
    clips: &[ReconformClip],
    label: &str,
) -> Result<i64, ReconformError> {
    let mut total = 0_i64;
    for clip in clips {
        let dur = clip.timeline_duration()?;
        total = total
            .checked_add(dur)
            .ok_or_else(|| ReconformError::FrameArithmeticOverflow {
                reason: format!("{label} duration sum overflow"),
            })?;
    }
    Ok(total)
}

pub(crate) const MAX_RECONFORM_EDIT_DISTANCE: usize = 2_048;

pub(crate) fn myers_ses(
    old_fp: &[ClipFingerprint],
    new_fp: &[ClipFingerprint],
    max_edit_distance: usize,
) -> Result<(usize, Vec<RawOp>), ReconformError> {
    let n = old_fp.len();
    let m = new_fp.len();
    if n == 0 && m == 0 {
        return Ok((0, Vec::new()));
    }
    if max_edit_distance > MAX_RECONFORM_EDIT_DISTANCE {
        return Err(ReconformError::InvalidConfig {
            reason: format!(
                "max_edit_distance {max_edit_distance} exceeds safety ceiling {MAX_RECONFORM_EDIT_DISTANCE}"
            ),
        });
    }
    let max_d = max_edit_distance.min(n.saturating_add(m));
    if max_d == 0 {
        if n == m && old_fp == new_fp {
            return Ok((0, (0..n).map(|i| RawOp::Equal(i, i)).collect()));
        }
        return Err(ReconformError::EditDistanceLimitExceeded {
            limit: max_edit_distance,
        });
    }
    let offset = max_d as isize;
    let width = max_d
        .checked_mul(2)
        .and_then(|w| w.checked_add(1))
        .ok_or_else(|| ReconformError::InvalidConfig {
            reason: "myers search width overflow".to_string(),
        })?;
    let mut v = vec![0usize; width];
    let mut trace: Vec<Vec<usize>> = Vec::with_capacity(max_d.min(256));
    let mut found_d: Option<usize> = None;

    for d in 0..=max_d {
        trace.push(v.clone());
        let d_isize = d as isize;
        let mut k = -d_isize;
        while k <= d_isize {
            let idx = (k + offset) as usize;
            let mut x = if k == -d_isize || (k != d_isize && v[idx - 1] < v[idx + 1]) {
                v[idx + 1]
            } else {
                v[idx - 1] + 1
            };
            let mut y = (x as isize - k) as usize;
            while x < n && y < m && old_fp[x] == new_fp[y] {
                x += 1;
                y += 1;
            }
            v[idx] = x;
            if x >= n && y >= m {
                found_d = Some(d);
                break;
            }
            k += 2;
        }
        if found_d.is_some() {
            break;
        }
    }

    let Some(final_d) = found_d else {
        return Err(ReconformError::EditDistanceLimitExceeded {
            limit: max_edit_distance,
        });
    };

    let mut x = n;
    let mut y = m;
    let mut ops_rev = Vec::with_capacity(n.max(m) + final_d);
    for d in (1..=final_d).rev() {
        let prev_v = &trace[d];
        let k = x as isize - y as isize;
        let d_isize = d as isize;
        let idx = (k + offset) as usize;
        let prev_k = if k == -d_isize || (k != d_isize && prev_v[idx - 1] < prev_v[idx + 1]) {
            k + 1
        } else {
            k - 1
        };
        let prev_x = prev_v[(prev_k + offset) as usize];
        let prev_y = (prev_x as isize - prev_k) as usize;

        while x > prev_x && y > prev_y {
            x -= 1;
            y -= 1;
            ops_rev.push(RawOp::Equal(x, y));
        }
        if x == prev_x {
            y -= 1;
            ops_rev.push(RawOp::Insert(y));
        } else {
            x -= 1;
            ops_rev.push(RawOp::Delete(x));
        }
    }
    while x > 0 && y > 0 {
        x -= 1;
        y -= 1;
        ops_rev.push(RawOp::Equal(x, y));
    }
    ops_rev.reverse();
    Ok((final_d, ops_rev))
}
