// SPDX-License-Identifier: Apache-2.0

//! Mathematical helpers for Cubic Bézier curve inversion, analytical damped harmonic
//! oscillator spring evaluation, and rational-time delta calculations.

use capstudio_api::RationalTime;
use kurbo::{CubicBez, ParamCurve, ParamCurveDeriv, Point};

/// Precision threshold for Cubic Bézier `t(x)` inversion (strictly tighter than `1e-6`).
pub(crate) const BEZIER_EPSILON: f64 = 1e-9;
/// Maximum safeguarded Newton-Raphson / bisection iterations for `t(x)`.
pub(crate) const BEZIER_MAX_ITERS: usize = 32;
/// Tolerance band around `zeta == 1.0` for selecting the critically damped closed form.
pub(crate) const CRITICAL_DAMPING_EPSILON: f64 = 1e-7;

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

pub(crate) fn elapsed_seconds(later: RationalTime, earlier: RationalTime) -> f64 {
    later
        .checked_sub(earlier)
        .map_or_else(
            |_| later.to_display_seconds() - earlier.to_display_seconds(),
            RationalTime::to_display_seconds,
        )
}

#[inline]
pub(crate) fn norm_zero(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}
