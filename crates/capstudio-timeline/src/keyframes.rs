// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Multi-Track Keyframe Animation Curves & Analytical Spring Physics
// Module:      crates/capstudio-timeline/src/keyframes.rs
// Purpose:     Deterministic keyframe tracks with kurbo Cubic Bézier inversion
//              and O(1) closed-form analytical damped harmonic oscillator
//              evaluation for instant random-access timeline scrubbing.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  Keyframes are sorted with strictly unique timestamps; all float
//              values and parameters are finite; CubicBezier x1/x2 in [0, 1];
//              Spring stiffness > 0, mass > 0, damping >= 0.
// Inputs:      `Keyframe`, `KeyframeCommand`, and rational evaluation times.
// Outputs:     Validated `KeyframeTrack` state and deterministic `f64` samples.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

//! Multi-track keyframe animation curves (Cubic Bézier + Analytical Spring Physics).

use capstudio_api::{ApiError, ApiResult, RationalTime};
use kurbo::{CubicBez, ParamCurve, ParamCurveDeriv, Point};
use serde::{Deserialize, Serialize};

/// Precision threshold for Cubic Bézier `t(x)` inversion (strictly tighter than `1e-6`).
const BEZIER_EPSILON: f64 = 1e-9;
/// Maximum safeguarded Newton-Raphson / bisection iterations for `t(x)`.
const BEZIER_MAX_ITERS: usize = 32;
/// Tolerance band around `zeta == 1.0` for selecting the critically damped closed form.
const CRITICAL_DAMPING_EPSILON: f64 = 1e-7;

/// Animatable property channels supported on timeline clips.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AnimatableProperty {
    /// Horizontal position offset in logical pixels.
    PosX,
    /// Vertical position offset in logical pixels.
    PosY,
    /// Horizontal scale factor (`1.0` = 100%).
    ScaleX,
    /// Vertical scale factor (`1.0` = 100%).
    ScaleY,
    /// Clockwise rotation angle in degrees.
    RotationDeg,
    /// Layer opacity in `[0.0, 1.0]` (clamping handled by renderer if desired).
    Opacity,
    /// Caption bounce pop amplitude for dynamic subtitle animations.
    CaptionBounce,
}

/// Interpolation curve governing the segment from a keyframe to the next keyframe.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum EasingCurve {
    /// Constant-rate linear interpolation between adjacent keyframes.
    Linear,
    /// Step-hold curve retaining the starting keyframe value until the next keyframe.
    Hold,
    /// Normalized Cubic Bézier curve from `(0, 0)` to `(1, 1)` with control points `(x1, y1)` and `(x2, y2)`.
    CubicBezier {
        /// First control point X coordinate, must be in `[0.0, 1.0]`.
        x1: f64,
        /// First control point Y coordinate (may overshoot outside `[0.0, 1.0]`).
        y1: f64,
        /// Second control point X coordinate, must be in `[0.0, 1.0]`.
        x2: f64,
        /// Second control point Y coordinate (may overshoot outside `[0.0, 1.0]`).
        y2: f64,
    },
    /// Closed-form analytical damped harmonic oscillator evaluated at elapsed seconds.
    Spring {
        /// Spring stiffness constant `k > 0`.
        stiffness: f64,
        /// Viscous damping coefficient `c >= 0`.
        damping: f64,
        /// Oscillating mass `m > 0`.
        mass: f64,
        /// Initial velocity at the starting keyframe in value-units per second.
        initial_velocity: f64,
    },
}

impl EasingCurve {
    /// Validates that all curve parameters are finite and satisfy domain invariants.
    pub fn validate(&self) -> ApiResult<()> {
        match *self {
            Self::Linear | Self::Hold => Ok(()),
            Self::CubicBezier { x1, y1, x2, y2 } => {
                if !x1.is_finite() || !y1.is_finite() || !x2.is_finite() || !y2.is_finite() {
                    return Err(ApiError::InvariantViolation(
                        "cubic bezier control points must be finite".into(),
                    ));
                }
                if !(0.0..=1.0).contains(&x1) || !(0.0..=1.0).contains(&x2) {
                    return Err(ApiError::InvariantViolation(
                        "cubic bezier x1 and x2 must lie in [0.0, 1.0]".into(),
                    ));
                }
                Ok(())
            }
            Self::Spring {
                stiffness,
                damping,
                mass,
                initial_velocity,
            } => {
                if !stiffness.is_finite()
                    || !damping.is_finite()
                    || !mass.is_finite()
                    || !initial_velocity.is_finite()
                {
                    return Err(ApiError::InvariantViolation(
                        "spring parameters must be finite".into(),
                    ));
                }
                if stiffness <= 0.0 {
                    return Err(ApiError::InvariantViolation(
                        "spring stiffness must be strictly positive".into(),
                    ));
                }
                if mass <= 0.0 {
                    return Err(ApiError::InvariantViolation(
                        "spring mass must be strictly positive".into(),
                    ));
                }
                if damping < 0.0 {
                    return Err(ApiError::InvariantViolation(
                        "spring damping must be non-negative".into(),
                    ));
                }
                Ok(())
            }
        }
    }

    fn canonicalize(self) -> Self {
        match self {
            Self::Linear | Self::Hold => self,
            Self::CubicBezier { x1, y1, x2, y2 } => Self::CubicBezier {
                x1: norm_zero(x1),
                y1: norm_zero(y1),
                x2: norm_zero(x2),
                y2: norm_zero(y2),
            },
            Self::Spring {
                stiffness,
                damping,
                mass,
                initial_velocity,
            } => Self::Spring {
                stiffness: norm_zero(stiffness),
                damping: norm_zero(damping),
                mass: norm_zero(mass),
                initial_velocity: norm_zero(initial_velocity),
            },
        }
    }
}

/// A single keyframe point on a property track.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Keyframe {
    /// Exact rational timestamp of this keyframe.
    pub time: RationalTime,
    /// Property value at `time` (must be finite).
    pub value: f64,
    /// Outgoing easing curve from this keyframe toward the next keyframe.
    pub easing: EasingCurve,
}

impl Keyframe {
    /// Constructs a validated keyframe, rejecting NaN/Inf values and invalid curves.
    pub fn new(time: RationalTime, value: f64, easing: EasingCurve) -> ApiResult<Self> {
        let kf = Self {
            time,
            value: norm_zero(value),
            easing: easing.canonicalize(),
        };
        kf.validate()?;
        Ok(kf)
    }

    /// Validates that the keyframe value is finite and its easing curve is valid.
    pub fn validate(&self) -> ApiResult<()> {
        if !self.value.is_finite() {
            return Err(ApiError::InvariantViolation(
                "keyframe value must be finite".into(),
            ));
        }
        self.easing.validate()
    }
}

/// Atomic timeline command variants for keyframe track mutations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum KeyframeCommand {
    /// Inserts or updates a keyframe on `(clip_id, property)` at `keyframe.time`.
    SetKeyframe {
        /// Target clip identifier.
        clip_id: String,
        /// Target animatable property channel.
        property: AnimatableProperty,
        /// Keyframe payload (validated before mutation).
        keyframe: Keyframe,
    },
    /// Removes the keyframe at exact timestamp `time` from `(clip_id, property)`.
    RemoveKeyframe {
        /// Target clip identifier.
        clip_id: String,
        /// Target animatable property channel.
        property: AnimatableProperty,
        /// Exact rational timestamp of the keyframe to remove.
        time: RationalTime,
    },
}

/// Sorted, unique-timestamp sequence of validated keyframes for a single property.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct KeyframeTrack {
    keyframes: Vec<Keyframe>,
}

// All keyframes inserted into `KeyframeTrack` are validated finite (no NaN),
// so `PartialEq` is reflexive, symmetric, and transitive.
impl Eq for KeyframeTrack {}

impl KeyframeTrack {
    /// Creates an empty keyframe track.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            keyframes: Vec::new(),
        }
    }

    /// Builds a validated `KeyframeTrack` from an arbitrary list of keyframes.
    ///
    /// Rejects duplicate timestamps, NaN/Inf values, and invalid easing curves.
    pub fn from_keyframes(mut keyframes: Vec<Keyframe>) -> ApiResult<Self> {
        for kf in &mut keyframes {
            kf.validate()?;
            kf.value = norm_zero(kf.value);
            kf.easing = kf.easing.canonicalize();
        }
        keyframes.sort_by_key(|k| k.time);
        for pair in keyframes.windows(2) {
            if pair[0].time == pair[1].time {
                return Err(ApiError::InvariantViolation(
                    "duplicate keyframe timestamps are not allowed".into(),
                ));
            }
        }
        Ok(Self { keyframes })
    }

    /// Returns the sorted slice of keyframes in this track.
    #[must_use]
    pub fn keyframes(&self) -> &[Keyframe] {
        &self.keyframes
    }

    /// Returns the number of keyframes in this track.
    #[must_use]
    pub fn len(&self) -> usize {
        self.keyframes.len()
    }

    /// Returns `true` if the track contains no keyframes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.keyframes.is_empty()
    }

    /// Inserts or replaces the keyframe at `keyframe.time`, preserving sorted unique order.
    pub fn set_keyframe(&mut self, mut keyframe: Keyframe) -> ApiResult<()> {
        keyframe.validate()?;
        keyframe.value = norm_zero(keyframe.value);
        keyframe.easing = keyframe.easing.canonicalize();

        match self.keyframes.binary_search_by_key(&keyframe.time, |k| k.time) {
            Ok(idx) => self.keyframes[idx] = keyframe,
            Err(idx) => self.keyframes.insert(idx, keyframe),
        }
        Ok(())
    }

    /// Removes and returns the keyframe at exact timestamp `time`, or `ApiError::NotFound`.
    pub fn remove_keyframe(&mut self, time: RationalTime) -> ApiResult<Keyframe> {
        match self.keyframes.binary_search_by_key(&time, |k| k.time) {
            Ok(idx) => Ok(self.keyframes.remove(idx)),
            Err(_) => Err(ApiError::NotFound(format!(
                "keyframe at {}/{}s does not exist",
                time.num(),
                time.den()
            ))),
        }
    }

    /// Evaluates the animated property value at exact rational timestamp `at`.
    ///
    /// - Returns `0.0` for an empty track.
    /// - Clamps exactly to the first keyframe value when `at <= first.time`.
    /// - Clamps exactly to the last keyframe value when `at >= last.time`.
    /// - Evaluates `Linear`, `Hold`, `CubicBezier` (`kurbo::CubicBez` with safeguarded
    ///   Newton-Raphson/bisection `t(x)` inversion `<= 1e-6`), or `Spring` (closed-form
    ///   $O(1)$ analytical damped harmonic oscillator) on the enclosing segment.
    #[must_use]
    pub fn evaluate(&self, at: RationalTime) -> f64 {
        let Some(first) = self.keyframes.first() else {
            return 0.0;
        };
        if at <= first.time {
            return first.value;
        }
        let Some(last) = self.keyframes.last() else {
            return 0.0;
        };
        if at >= last.time {
            return last.value;
        }

        // Find the segment [k0, k1] such that k0.time <= at < k1.time.
        let idx = match self.keyframes.binary_search_by_key(&at, |k| k.time) {
            Ok(exact) => return self.keyframes[exact].value,
            Err(insert_pos) => insert_pos - 1,
        };

        let k0 = &self.keyframes[idx];
        let k1 = &self.keyframes[idx + 1];

        let dt_secs = elapsed_seconds(at, k0.time);
        let span_secs = elapsed_seconds(k1.time, k0.time);
        if span_secs <= 0.0 {
            return k0.value;
        }
        let x = (dt_secs / span_secs).clamp(0.0, 1.0);

        match k0.easing {
            EasingCurve::Hold => k0.value,
            EasingCurve::Linear => k0.value + (k1.value - k0.value) * x,
            EasingCurve::CubicBezier { x1, y1, x2, y2 } => {
                let eased = evaluate_cubic_bezier(x, x1, y1, x2, y2);
                k0.value + (k1.value - k0.value) * eased
            }
            EasingCurve::Spring {
                stiffness,
                damping,
                mass,
                initial_velocity,
            } => evaluate_spring(
                k0.value,
                k1.value,
                dt_secs,
                stiffness,
                damping,
                mass,
                initial_velocity,
            ),
        }
    }
}

/// Evaluates `y(x)` on the unit Cubic Bézier `(0,0) -> (x1,y1) -> (x2,y2) -> (1,1)`
/// using `kurbo::CubicBez` and safeguarded Newton-Raphson + bisection inversion `t(x)`.
pub(crate) fn evaluate_cubic_bezier(x: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }

    let bez = CubicBez::new(
        Point::new(0.0, 0.0),
        Point::new(x1, y1),
        Point::new(x2, y2),
        Point::new(1.0, 1.0),
    );
    let deriv = bez.deriv();

    let mut lo = 0.0_f64;
    let mut hi = 1.0_f64;
    let mut u = x;

    for _ in 0..BEZIER_MAX_ITERS {
        let pt = bez.eval(u);
        let err = pt.x - x;
        if err.abs() <= BEZIER_EPSILON {
            return pt.y;
        }
        if err < 0.0 {
            lo = u;
        } else {
            hi = u;
        }

        let dx = deriv.eval(u).x;
        let next = if dx.abs() > 1e-12 {
            let candidate = u - err / dx;
            if candidate > lo && candidate < hi {
                candidate
            } else {
                0.5 * (lo + hi)
            }
        } else {
            0.5 * (lo + hi)
        };
        u = next;
    }

    bez.eval(u).y
}

/// Exact O(1) closed-form analytical damped harmonic oscillator evaluated at `dt >= 0`.
///
/// Solves `m * y'' + c * y' + k * y = 0` for displacement `y(t) = v(t) - v_target`
/// with `y(0) = v0 - v1` and `y'(0) = initial_velocity`.
pub(crate) fn evaluate_spring(
    v0: f64,
    v1: f64,
    dt: f64,
    stiffness: f64,
    damping: f64,
    mass: f64,
    initial_velocity: f64,
) -> f64 {
    if dt <= 0.0 {
        return v0;
    }

    let y0 = v0 - v1;
    let v0_init = initial_velocity;
    let omega0 = (stiffness / mass).sqrt();
    let zeta = damping / (2.0 * (stiffness * mass).sqrt());

    let displacement = if (zeta - 1.0).abs() <= CRITICAL_DAMPING_EPSILON {
        // Critically damped (zeta == 1)
        let decay = (-omega0 * dt).exp();
        decay * (y0 + (v0_init + omega0 * y0) * dt)
    } else if zeta < 1.0 {
        // Underdamped (0 <= zeta < 1)
        let omega_d = omega0 * (1.0 - zeta * zeta).sqrt();
        let decay = (-zeta * omega0 * dt).exp();
        let a = y0;
        let b = (v0_init + zeta * omega0 * y0) / omega_d;
        decay * (a * (omega_d * dt).cos() + b * (omega_d * dt).sin())
    } else {
        // Overdamped (zeta > 1)
        let alpha = omega0 * (zeta * zeta - 1.0).sqrt();
        let r1 = -zeta * omega0 + alpha;
        let r2 = -zeta * omega0 - alpha;
        let c1 = (v0_init - r2 * y0) / (r1 - r2);
        let c2 = y0 - c1;
        c1 * (r1 * dt).exp() + c2 * (r2 * dt).exp()
    };

    v1 + displacement
}

fn elapsed_seconds(later: RationalTime, earlier: RationalTime) -> f64 {
    later
        .checked_sub(earlier)
        .map_or_else(
            |_| later.to_display_seconds() - earlier.to_display_seconds(),
            RationalTime::to_display_seconds,
        )
}

#[inline]
fn norm_zero(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}
