// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Speed Ramping & Optical-Flow-Ready Time Remapping
// Module:      crates/capstudio-timeline/src/time_remap.rs
// Purpose:     Deterministic speed-ramp evaluation, composite 8-point
//              Gauss-Legendre source-time integration, frame-pair blend
//              planning, and piecewise audio tempo/pitch segment generation.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  Points are non-empty, strictly sorted by `output_time`, finite
//              `speed_multiplier` with `|speed| <= 32.0`, non-negative when
//              `!allow_reverse`, and valid outgoing `EasingCurve` parameters.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

//! Speed ramping, Gauss-Legendre source-time integration, and optical-flow-ready time remapping.

use capstudio_api::{ApiError, ApiResult, RationalTime};
use serde::{Deserialize, Serialize};

use crate::keyframes::{evaluate_cubic_bezier, evaluate_spring, EasingCurve};

/// Maximum permitted absolute speed multiplier (`32.0x`).
pub const MAX_ABS_SPEED: f64 = 32.0;
/// Minimum allowed sample count in `plan_time_remap`.
pub const MIN_SAMPLE_COUNT: usize = 2;
/// Maximum allowed sample count in `plan_time_remap`.
pub const MAX_SAMPLE_COUNT: usize = 4096;
/// Number of composite sub-intervals per segment for 8-point Gauss-Legendre quadrature.
const GL_SUBDIVISIONS: usize = 8;

/// 8-point Gauss-Legendre quadrature nodes on `[-1, 1]`.
const GL8_NODES: [f64; 8] = [
    -0.960_289_856_497_536_3,
    -0.796_666_477_413_626_7,
    -0.525_532_409_916_329,
    -0.183_434_642_495_649_8,
    0.183_434_642_495_649_8,
    0.525_532_409_916_329,
    0.796_666_477_413_626_7,
    0.960_289_856_497_536_3,
];

/// 8-point Gauss-Legendre quadrature weights on `[-1, 1]`.
const GL8_WEIGHTS: [f64; 8] = [
    0.101_228_536_290_376_3,
    0.222_381_034_453_374_5,
    0.313_706_645_877_887_3,
    0.362_683_783_378_362,
    0.362_683_783_378_362,
    0.313_706_645_877_887_3,
    0.222_381_034_453_374_5,
    0.101_228_536_290_376_3,
];

/// Frame sampling / interpolation strategy for time-remapped playback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeRemapMode {
    /// Selects the single nearest source frame without blending.
    Nearest,
    /// Linearly blends adjacent source frames `frame_a` and `frame_b`.
    FrameBlend,
    /// Emits frame-pair blend hints suitable for downstream optical-flow synthesis.
    OpticalFlowHint,
}

/// Control point defining playback speed at an output timeline timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpeedRampPoint {
    /// Exact rational output timestamp for this speed control point.
    pub output_time: RationalTime,
    /// Instantaneous playback speed multiplier (`0.0` = freeze-frame, `< 0.0` = reverse).
    pub speed_multiplier: f64,
    /// Outgoing easing curve from this control point to the next control point.
    pub easing: EasingCurve,
}

/// Complete speed-ramp curve and remapping configuration for a clip.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeedRampCurve {
    /// Ordered speed control points with strictly increasing `output_time`.
    pub points: Vec<SpeedRampPoint>,
    /// Frame interpolation mode used when generating render samples.
    pub mode: TimeRemapMode,
    /// When `true`, audio tempo changes preserve original pitch (`pitch_ratio = 1.0`).
    pub preserve_audio_pitch: bool,
    /// When `true`, negative speed multipliers (reverse playback) are permitted.
    pub allow_reverse: bool,
}

/// Sampled output-to-source timing record produced by `plan_time_remap`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SourceTimeSample {
    /// Output timeline timestamp in seconds.
    pub output_time_s: f64,
    /// Integrated source media timestamp in seconds.
    pub source_time_s: f64,
    /// Instantaneous speed multiplier at `output_time_s`.
    pub instantaneous_speed: f64,
    /// Lower (or nearest) source frame index.
    pub frame_a: u64,
    /// Upper adjacent source frame index (clamped to clip bounds).
    pub frame_b: u64,
    /// Blend weight in `[0.0, 1.0]` toward `frame_b`.
    pub blend_alpha: f32,
    /// Resulting audio pitch ratio (`1.0` when pitch is preserved or frozen).
    pub pitch_ratio: f64,
}

/// Piecewise audio time-stretch descriptor spanning one speed-ramp segment.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AudioRateSegment {
    /// Segment start timestamp on the output timeline in seconds.
    pub output_start_s: f64,
    /// Segment end timestamp on the output timeline in seconds.
    pub output_end_s: f64,
    /// Signed average speed across `[output_start_s, output_end_s]`.
    pub avg_speed: f64,
    /// Absolute tempo ratio (`|avg_speed|`).
    pub tempo_ratio: f64,
    /// Whether pitch preservation is enabled for this audio segment.
    pub preserve_pitch: bool,
}

/// Full deterministic plan for rendering a time-remapped clip and its audio track.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimeRemapPlan {
    /// Frame interpolation mode used to generate `samples`.
    pub mode: TimeRemapMode,
    /// Source frame rate in frames per second.
    pub fps: f64,
    /// Total mapped output duration in seconds.
    pub total_output_s: f64,
    /// Total integrated source media duration traversed in seconds.
    pub total_source_s: f64,
    /// Uniformly sampled output-to-source timing entries.
    pub samples: Vec<SourceTimeSample>,
    /// Piecewise audio tempo/pitch descriptors aligned to curve segments.
    pub audio_segments: Vec<AudioRateSegment>,
}

impl SpeedRampCurve {
    /// Validates structural and numeric invariants of the speed-ramp curve.
    pub fn validate(&self) -> ApiResult<()> {
        if self.points.is_empty() {
            return Err(ApiError::InvariantViolation(
                "speed ramp curve must contain at least one point".into(),
            ));
        }

        for point in &self.points {
            if !point.speed_multiplier.is_finite() {
                return Err(ApiError::InvariantViolation(
                    "speed multiplier must be finite".into(),
                ));
            }
            if !self.allow_reverse && point.speed_multiplier < 0.0 {
                return Err(ApiError::InvariantViolation(
                    "negative speed multiplier is disallowed when allow_reverse is false".into(),
                ));
            }
            if point.speed_multiplier.abs() > MAX_ABS_SPEED {
                return Err(ApiError::InvariantViolation(format!(
                    "speed multiplier magnitude must not exceed {MAX_ABS_SPEED}"
                )));
            }
            point.easing.validate()?;
        }

        for pair in self.points.windows(2) {
            if pair[1].output_time <= pair[0].output_time {
                return Err(ApiError::InvariantViolation(
                    "speed ramp points must have strictly increasing unique output_time values"
                        .into(),
                ));
            }
        }

        Ok(())
    }

    /// Evaluates the instantaneous playback speed multiplier at `output_time_s`.
    pub fn evaluate_speed_at(&self, output_time_s: f64) -> Result<f64, ApiError> {
        self.validate()?;
        if !output_time_s.is_finite() {
            return Err(ApiError::InvariantViolation(
                "output_time_s must be finite".into(),
            ));
        }

        let first = &self.points[0];
        let first_t = first.output_time.to_display_seconds();
        if self.points.len() == 1 || output_time_s <= first_t {
            return Ok(first.speed_multiplier);
        }

        let last = &self.points[self.points.len() - 1];
        let last_t = last.output_time.to_display_seconds();
        if output_time_s >= last_t {
            return Ok(last.speed_multiplier);
        }

        for pair in self.points.windows(2) {
            let t0 = pair[0].output_time.to_display_seconds();
            let t1 = pair[1].output_time.to_display_seconds();
            if output_time_s < t1 {
                let speed = eval_segment_speed(&pair[0], &pair[1], output_time_s - t0, t1 - t0);
                return Ok(if self.allow_reverse {
                    speed
                } else {
                    speed.max(0.0)
                });
            }
        }

        Ok(last.speed_multiplier)
    }

    /// Integrates instantaneous speed over `[0.0, output_time_s]` to obtain source time.
    ///
    /// Uses exact closed-form integration for `Hold` and `Linear` segments and
    /// composite 8-point Gauss-Legendre quadrature for curved segments.
    pub fn integrate_source_time(&self, output_time_s: f64) -> Result<f64, ApiError> {
        self.validate()?;
        if !output_time_s.is_finite() || output_time_s < 0.0 {
            return Err(ApiError::InvariantViolation(
                "output_time_s must be finite and non-negative".into(),
            ));
        }
        if output_time_s == 0.0 {
            return Ok(0.0);
        }

        let first = &self.points[0];
        let first_t = first.output_time.to_display_seconds();
        if output_time_s <= first_t {
            return Ok(first.speed_multiplier * output_time_s);
        }

        let mut total = first.speed_multiplier * first_t.max(0.0);
        for pair in self.points.windows(2) {
            let t0 = pair[0].output_time.to_display_seconds().max(0.0);
            let t1 = pair[1].output_time.to_display_seconds();
            if t0 >= output_time_s {
                return Ok(total);
            }
            let seg_end = t1.min(output_time_s);
            if seg_end > t0 {
                total += integrate_segment(&pair[0], &pair[1], t0, seg_end, self.allow_reverse);
            }
        }

        let last = &self.points[self.points.len() - 1];
        let last_t = last.output_time.to_display_seconds().max(0.0);
        if output_time_s > last_t {
            total += last.speed_multiplier * (output_time_s - last_t);
        }

        Ok(total)
    }

    /// Generates a deterministic time-remap plan across the curve's output duration.
    pub fn plan_time_remap(
        &self,
        fps: f64,
        source_duration_s: f64,
        sample_count: usize,
    ) -> Result<TimeRemapPlan, ApiError> {
        self.validate()?;
        if !fps.is_finite() || fps <= 0.0 {
            return Err(ApiError::InvariantViolation(
                "fps must be finite and strictly positive".into(),
            ));
        }
        if !source_duration_s.is_finite() || source_duration_s <= 0.0 {
            return Err(ApiError::InvariantViolation(
                "source_duration_s must be finite and strictly positive".into(),
            ));
        }
        if !(MIN_SAMPLE_COUNT..=MAX_SAMPLE_COUNT).contains(&sample_count) {
            return Err(ApiError::InvariantViolation(format!(
                "sample_count must be in [{MIN_SAMPLE_COUNT}, {MAX_SAMPLE_COUNT}]"
            )));
        }

        let last_t = self.points[self.points.len() - 1]
            .output_time
            .to_display_seconds();
        let total_output_s = if last_t > 0.0 {
            last_t
        } else {
            let speed = self.points[0].speed_multiplier.abs();
            if speed == 0.0 {
                return Err(ApiError::InvariantViolation(
                    "single 0.0x point has undefined output duration".into(),
                ));
            }
            source_duration_s / speed
        };

        let total_source_s = self.integrate_source_time(total_output_s)?;
        let max_frame = (source_duration_s * fps).floor().max(0.0) as u64;
        let samples = self.build_samples(fps, source_duration_s, total_output_s, max_frame, sample_count)?;
        let audio_segments = self.build_audio_segments(total_output_s);

        Ok(TimeRemapPlan {
            mode: self.mode,
            fps,
            total_output_s,
            total_source_s,
            samples,
            audio_segments,
        })
    }

    fn build_samples(
        &self,
        fps: f64,
        source_duration_s: f64,
        total_output_s: f64,
        max_frame: u64,
        sample_count: usize,
    ) -> ApiResult<Vec<SourceTimeSample>> {
        let mut samples = Vec::with_capacity(sample_count);
        let denom = (sample_count - 1) as f64;
        for i in 0..sample_count {
            let out_t = if i + 1 == sample_count {
                total_output_s
            } else {
                total_output_s * (i as f64 / denom)
            };
            let src_t = self.integrate_source_time(out_t)?;
            let inst_speed = self.evaluate_speed_at(out_t)?;
            let frame_pos = (src_t.clamp(0.0, source_duration_s) * fps).max(0.0);
            let frame_a = (frame_pos.floor() as u64).min(max_frame);
            let frame_b = (frame_a + 1).min(max_frame);
            let frac = (frame_pos - frame_pos.floor()).clamp(0.0, 1.0);
            let blend_alpha = match self.mode {
                TimeRemapMode::Nearest => f32::from(frac >= 0.5 && frame_b > frame_a),
                TimeRemapMode::FrameBlend | TimeRemapMode::OpticalFlowHint => {
                    if frame_b == frame_a { 0.0 } else { frac as f32 }
                }
            };
            let pitch_ratio = if self.preserve_audio_pitch || inst_speed == 0.0 {
                1.0
            } else {
                inst_speed.abs()
            };
            samples.push(SourceTimeSample {
                output_time_s: out_t,
                source_time_s: src_t,
                instantaneous_speed: inst_speed,
                frame_a,
                frame_b,
                blend_alpha,
                pitch_ratio,
            });
        }
        Ok(samples)
    }

    fn build_audio_segments(&self, total_output_s: f64) -> Vec<AudioRateSegment> {
        if self.points.len() == 1 {
            let avg_speed = self.points[0].speed_multiplier;
            return vec![AudioRateSegment {
                output_start_s: 0.0,
                output_end_s: total_output_s,
                avg_speed,
                tempo_ratio: avg_speed.abs(),
                preserve_pitch: self.preserve_audio_pitch,
            }];
        }
        self.points
            .windows(2)
            .map(|pair| {
                let t0 = pair[0].output_time.to_display_seconds();
                let t1 = pair[1].output_time.to_display_seconds();
                let dt = t1 - t0;
                let src_delta = integrate_segment(&pair[0], &pair[1], t0, t1, self.allow_reverse);
                let avg_speed = if dt > 0.0 { src_delta / dt } else { pair[0].speed_multiplier };
                AudioRateSegment {
                    output_start_s: t0,
                    output_end_s: t1,
                    avg_speed,
                    tempo_ratio: avg_speed.abs(),
                    preserve_pitch: self.preserve_audio_pitch,
                }
            })
            .collect()
    }
}

fn integrate_segment(
    p0: &SpeedRampPoint,
    p1: &SpeedRampPoint,
    a: f64,
    b: f64,
    allow_reverse: bool,
) -> f64 {
    let t0 = p0.output_time.to_display_seconds();
    let span = p1.output_time.to_display_seconds() - t0;
    if span <= 0.0 || b <= a {
        return 0.0;
    }

    match p0.easing {
        EasingCurve::Hold => p0.speed_multiplier * (b - a),
        EasingCurve::Linear => {
            let s_a = eval_segment_speed(p0, p1, a - t0, span);
            let s_b = eval_segment_speed(p0, p1, b - t0, span);
            0.5 * (s_a + s_b) * (b - a)
        }
        EasingCurve::CubicBezier { .. } | EasingCurve::Spring { .. } => {
            let sub_dt = (b - a) / GL_SUBDIVISIONS as f64;
            let half = 0.5 * sub_dt;
            let mut sum = 0.0;
            for k in 0..GL_SUBDIVISIONS {
                let mid = a + (k as f64 + 0.5) * sub_dt;
                for i in 0..8 {
                    let t = mid + half * GL8_NODES[i];
                    let raw = eval_segment_speed(p0, p1, t - t0, span);
                    let speed = if allow_reverse { raw } else { raw.max(0.0) };
                    sum += GL8_WEIGHTS[i] * speed;
                }
            }
            sum * half
        }
    }
}

fn eval_segment_speed(p0: &SpeedRampPoint, p1: &SpeedRampPoint, dt: f64, span: f64) -> f64 {
    let x = (dt / span).clamp(0.0, 1.0);
    match p0.easing {
        EasingCurve::Hold => p0.speed_multiplier,
        EasingCurve::Linear => p0.speed_multiplier + (p1.speed_multiplier - p0.speed_multiplier) * x,
        EasingCurve::CubicBezier { x1, y1, x2, y2 } => {
            let eased = evaluate_cubic_bezier(x, x1, y1, x2, y2);
            p0.speed_multiplier + (p1.speed_multiplier - p0.speed_multiplier) * eased
        }
        EasingCurve::Spring {
            stiffness,
            damping,
            mass,
            initial_velocity,
        } => evaluate_spring(
            p0.speed_multiplier,
            p1.speed_multiplier,
            dt,
            stiffness,
            damping,
            mass,
            initial_velocity,
        ),
    }
}
