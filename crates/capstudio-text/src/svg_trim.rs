// SPDX-License-Identifier: Apache-2.0

//! `kurbo` arclength-parameterized SVG stroke-draw (`trim_path`) engine.

use kurbo::{BezPath, ParamCurve, ParamCurveArclen, PathSeg};
use serde::{Deserialize, Serialize};

use crate::error::{TextError, TextResult};

/// Parameters controlling an animated SVG `trim_path` stroke reveal.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TrimPathSpec {
    /// Normalized start position along total path arclength (`0.0..=1.0`).
    pub start_fraction: f64,
    /// Normalized end position along total path arclength (`0.0..=1.0`, `>= start_fraction`).
    pub end_fraction: f64,
    /// Tolerance passed to `kurbo` arclength integration (e.g., `1e-3`).
    pub accuracy: f64,
}

impl TrimPathSpec {
    /// Validates normalized trim bounds and integration accuracy.
    pub fn validate(&self) -> TextResult<()> {
        if !self.start_fraction.is_finite()
            || !self.end_fraction.is_finite()
            || !(0.0..=1.0).contains(&self.start_fraction)
            || !(0.0..=1.0).contains(&self.end_fraction)
        {
            return Err(TextError::InvalidTrimRange(
                "start_fraction and end_fraction must be finite and within [0.0, 1.0]".to_string(),
            ));
        }
        if self.end_fraction < self.start_fraction {
            return Err(TextError::InvalidTrimRange(format!(
                "end_fraction ({}) must be >= start_fraction ({})",
                self.end_fraction, self.start_fraction
            )));
        }
        if !self.accuracy.is_finite() || self.accuracy < 1e-4 {
            return Err(TextError::InvalidTrimRange(
                "accuracy must be finite and >= 1e-4".to_string(),
            ));
        }
        Ok(())
    }
}

/// Result of slicing an SVG path to `[start_fraction, end_fraction]` by true arclength.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrimmedStrokeResult {
    /// Total arclength of the original SVG path.
    pub total_arclength: f64,
    /// Arclength of the emitted trimmed stroke.
    pub trimmed_arclength: f64,
    /// Serialized SVG `d` attribute for the trimmed path.
    pub svg_path_data: String,
    /// Number of trimmed curve/line segments emitted.
    pub segment_count: usize,
}

/// Parses an SVG path `d` string with `kurbo` and slices it by exact arclength for stroke-draw animations.
pub fn trim_svg_path(svg_d: &str, spec: TrimPathSpec) -> TextResult<TrimmedStrokeResult> {
    spec.validate()?;
    if svg_d.trim().is_empty() {
        return Err(TextError::InvalidSvgPath(
            "SVG path data must not be empty".to_string(),
        ));
    }

    if svg_d.len() > 262_144 {
        return Err(TextError::InvalidSvgPath("SVG path data exceeds 256 KiB cap".to_string()));
    }
    let path = BezPath::from_svg(svg_d)
        .map_err(|err| TextError::InvalidSvgPath(err.to_string()))?;
    let mut segments: Vec<(PathSeg, f64)> = Vec::new();
    for seg in path.segments() {
        if segments.len() >= 16_384 {
            return Err(TextError::InvalidSvgPath("SVG path exceeds 16384 segments cap".to_string()));
        }
        segments.push((seg, seg.arclen(spec.accuracy)));
    }

    let total_arclength: f64 = segments.iter().map(|(_, len)| *len).sum();
    if total_arclength <= 0.0 || (spec.end_fraction - spec.start_fraction) <= f64::EPSILON {
        return Ok(TrimmedStrokeResult {
            total_arclength,
            trimmed_arclength: 0.0,
            svg_path_data: String::new(),
            segment_count: 0,
        });
    }

    let target_start = total_arclength * spec.start_fraction;
    let target_end = total_arclength * spec.end_fraction;

    let mut trimmed = BezPath::new();
    let mut cursor_len = 0.0_f64;
    let mut trimmed_arclength = 0.0_f64;
    let mut segment_count = 0_usize;
    let mut last_end_pt = None;

    for (seg, seg_len) in segments {
        let seg_start_len = cursor_len;
        let seg_end_len = cursor_len + seg_len;
        cursor_len = seg_end_len;

        if seg_len <= 0.0 || seg_end_len <= target_start || seg_start_len >= target_end {
            continue;
        }

        let local_start = (target_start - seg_start_len).clamp(0.0, seg_len);
        let local_end = (target_end - seg_start_len).clamp(0.0, seg_len);
        if local_end <= local_start {
            continue;
        }

        let t0 = if local_start <= 0.0 {
            0.0
        } else {
            seg.inv_arclen(local_start, spec.accuracy)
        };
        let t1 = if local_end >= seg_len {
            1.0
        } else {
            seg.inv_arclen(local_end, spec.accuracy)
        };

        let sub = seg.subsegment(t0..t1);
        let start_pt = sub.start();
        let needs_move = last_end_pt.is_none_or(|prev: kurbo::Point| prev.distance(start_pt) > 1e-4);
        if needs_move {
            trimmed.move_to(start_pt);
        }

        match sub {
            PathSeg::Line(line) => trimmed.line_to(line.p1),
            PathSeg::Quad(quad) => trimmed.quad_to(quad.p1, quad.p2),
            PathSeg::Cubic(cubic) => trimmed.curve_to(cubic.p1, cubic.p2, cubic.p3),
        }

        last_end_pt = Some(sub.end());
        trimmed_arclength += sub.arclen(spec.accuracy);
        segment_count += 1;
    }

    Ok(TrimmedStrokeResult {
        total_arclength,
        trimmed_arclength,
        svg_path_data: trimmed.to_svg(),
        segment_count,
    })
}
