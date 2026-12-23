// SPDX-License-Identifier: Apache-2.0

//! Periodic (`C^2` cyclic Sherman-Morrison) and clamped natural (`C^2` Thomas)
//! cubic spline solvers plus 256-sample LUT baking for Hue/Sat/Lum curves.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};

/// Number of samples per baked 1D grading curve LUT (matches WGSL uniform layout).
pub const HUE_CURVES_LUT_SIZE: usize = 256;

/// Minimum control knots required per grading curve.
pub const MIN_CURVE_KNOTS: usize = 2;

/// Maximum control knots allowed per grading curve.
pub const MAX_CURVE_KNOTS: usize = 64;

/// A single `(x, y)` control knot on a grading curve.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CurveKnot {
    /// Horizontal input position (`[0.0, 1.0)` for periodic, `[0.0, 1.0]` for clamped).
    pub x: f32,
    /// Vertical curve value at `x`.
    pub y: f32,
}

impl CurveKnot {
    /// Constructs a new `(x, y)` curve control knot.
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// Domain boundary behavior of a grading curve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CurveDomain {
    /// Cyclic domain `[0.0, 1.0)` with `C^2` continuity across `0.0 == 1.0`.
    Periodic,
    /// Bounded domain `[0.0, 1.0]` with natural (`S'' = 0`) endpoints and outer clamping.
    Clamped,
}

#[derive(Debug, Clone, Copy)]
struct SplineSegment {
    x0: f64,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
}

/// Fitted `C^2` cubic spline over either a periodic or clamped unit domain.
#[derive(Debug, Clone)]
pub(crate) struct CubicCurveSpline {
    domain: CurveDomain,
    segments: Vec<SplineSegment>,
    first_x: f64,
    first_y: f64,
    last_x: f64,
    last_y: f64,
    min_y: f64,
    max_y: f64,
}

impl CubicCurveSpline {
    /// Validates knots and solves the `C^2` cubic spline system.
    pub(crate) fn fit(
        field: &'static str,
        knots: &[CurveKnot],
        domain: CurveDomain,
        min_y: f32,
        max_y: f32,
    ) -> ShaderResult<Self> {
        validate_knots(field, knots, domain, min_y, max_y)?;
        let xs: Vec<f64> = knots.iter().map(|k| f64::from(k.x)).collect();
        let ys: Vec<f64> = knots.iter().map(|k| f64::from(k.y)).collect();
        let segments = match domain {
            CurveDomain::Periodic => solve_periodic_segments(&xs, &ys, field)?,
            CurveDomain::Clamped => solve_clamped_segments(&xs, &ys, field)?,
        };
        Ok(Self {
            domain,
            segments,
            first_x: xs[0],
            first_y: ys[0],
            last_x: xs[xs.len() - 1],
            last_y: ys[ys.len() - 1],
            min_y: f64::from(min_y),
            max_y: f64::from(max_y),
        })
    }

    /// Evaluates the unclamped spline value at `x`.
    #[must_use]
    pub(crate) fn eval_raw(&self, x: f64) -> f64 {
        match self.locate(x) {
            (Some(s), t) => ((s.d * t + s.c) * t + s.b) * t + s.a,
            (None, val) => val,
        }
    }

    /// Evaluates the first derivative `S'(x)` at `x`.
    #[must_use]
    pub(crate) fn eval_derivative(&self, x: f64) -> f64 {
        match self.locate(x) {
            (Some(s), t) => (3.0 * s.d * t + 2.0 * s.c) * t + s.b,
            (None, _) => 0.0,
        }
    }

    /// Evaluates the spline at `x` and clamps to `[min_y, max_y]`.
    #[must_use]
    pub(crate) fn eval_clamped(&self, x: f32) -> f32 {
        self.eval_raw(f64::from(x)).clamp(self.min_y, self.max_y) as f32
    }

    /// Bakes a 256-sample uniform 1D LUT matching the WGSL shader sampler.
    #[must_use]
    pub(crate) fn bake_lut(&self) -> [f32; HUE_CURVES_LUT_SIZE] {
        let mut lut = [0.0_f32; HUE_CURVES_LUT_SIZE];
        let denom = match self.domain {
            CurveDomain::Periodic => HUE_CURVES_LUT_SIZE as f64,
            CurveDomain::Clamped => (HUE_CURVES_LUT_SIZE - 1) as f64,
        };
        for (i, slot) in lut.iter_mut().enumerate() {
            *slot = self.eval_raw((i as f64) / denom).clamp(self.min_y, self.max_y) as f32;
        }
        lut
    }

    fn locate(&self, x: f64) -> (Option<&SplineSegment>, f64) {
        match self.domain {
            CurveDomain::Periodic => {
                let xw = x - x.floor();
                if xw < self.first_x {
                    let last = &self.segments[self.segments.len() - 1];
                    (Some(last), (xw + 1.0) - last.x0)
                } else {
                    let idx = self.segments.partition_point(|s| s.x0 <= xw).saturating_sub(1);
                    let seg = &self.segments[idx];
                    (Some(seg), xw - seg.x0)
                }
            }
            CurveDomain::Clamped => {
                if x <= self.first_x {
                    (None, self.first_y)
                } else if x >= self.last_x {
                    (None, self.last_y)
                } else {
                    let idx = self
                        .segments
                        .partition_point(|s| s.x0 <= x)
                        .saturating_sub(1)
                        .min(self.segments.len() - 1);
                    let seg = &self.segments[idx];
                    (Some(seg), x - seg.x0)
                }
            }
        }
    }
}

/// Linearly samples a periodic 256-entry LUT on `u in [0.0, 1.0)` with wraparound.
#[inline]
#[must_use]
pub(crate) fn sample_lut_periodic(lut: &[f32; HUE_CURVES_LUT_SIZE], u: f32) -> f32 {
    let pos = (u - u.floor()) * (HUE_CURVES_LUT_SIZE as f32);
    let idx0 = (pos.floor() as usize) % HUE_CURVES_LUT_SIZE;
    let idx1 = (idx0 + 1) % HUE_CURVES_LUT_SIZE;
    lut[idx0] + (lut[idx1] - lut[idx0]) * (pos - pos.floor())
}

/// Linearly samples a clamped 256-entry LUT on `u in [0.0, 1.0]`.
#[inline]
#[must_use]
pub(crate) fn sample_lut_clamped(lut: &[f32; HUE_CURVES_LUT_SIZE], u: f32) -> f32 {
    let max_idx = HUE_CURVES_LUT_SIZE - 1;
    let pos = u.clamp(0.0, 1.0) * (max_idx as f32);
    let idx0 = (pos.floor() as usize).min(max_idx);
    let idx1 = (idx0 + 1).min(max_idx);
    lut[idx0] + (lut[idx1] - lut[idx0]) * (pos - pos.floor())
}

fn validate_knots(
    field: &'static str,
    knots: &[CurveKnot],
    domain: CurveDomain,
    min_y: f32,
    max_y: f32,
) -> ShaderResult<()> {
    if !(MIN_CURVE_KNOTS..=MAX_CURVE_KNOTS).contains(&knots.len()) {
        return Err(ShaderError::InvalidUniform {
            field,
            reason: format!("expected {MIN_CURVE_KNOTS}..={MAX_CURVE_KNOTS} knots, got {}", knots.len()),
        });
    }
    let mut prev_x: Option<f32> = None;
    for (idx, k) in knots.iter().enumerate() {
        if !k.x.is_finite() || !k.y.is_finite() {
            return Err(ShaderError::InvalidUniform {
                field,
                reason: format!("knot {idx} contains non-finite values"),
            });
        }
        let in_dom = match domain {
            CurveDomain::Periodic => (0.0..1.0).contains(&k.x),
            CurveDomain::Clamped => (0.0..=1.0).contains(&k.x),
        };
        if !in_dom {
            return Err(ShaderError::InvalidUniform {
                field,
                reason: format!("knot {idx} x={} out of domain", k.x),
            });
        }
        if k.y < min_y || k.y > max_y {
            return Err(ShaderError::InvalidUniform {
                field,
                reason: format!("knot {idx} y={} outside [{min_y}, {max_y}]", k.y),
            });
        }
        if prev_x.is_some_and(|px| k.x <= px) {
            return Err(ShaderError::InvalidUniform {
                field,
                reason: format!("knots must be strictly increasing at index {idx}"),
            });
        }
        prev_x = Some(k.x);
    }
    if domain == CurveDomain::Periodic
        && ((f64::from(knots[0].x) + 1.0) - f64::from(knots[knots.len() - 1].x)) <= 1.0e-7
    {
        return Err(ShaderError::InvalidUniform {
            field,
            reason: "degenerate periodic wrap interval".into(),
        });
    }
    Ok(())
}

fn solve_periodic_segments(xs: &[f64], ys: &[f64], field: &'static str) -> ShaderResult<Vec<SplineSegment>> {
    let n = xs.len();
    let mut h = Vec::with_capacity(n);
    for i in 0..n {
        let step = if i + 1 < n { xs[i + 1] - xs[i] } else { (xs[0] + 1.0) - xs[n - 1] };
        if step <= 1.0e-9 {
            return Err(ShaderError::InvalidUniform { field, reason: "degenerate periodic spacing".into() });
        }
        h.push(step);
    }
    let mut rhs = vec![0.0_f64; n];
    for i in 0..n {
        let (prev, next) = ((i + n - 1) % n, (i + 1) % n);
        rhs[i] = 6.0 * ((ys[next] - ys[i]) / h[i] - (ys[i] - ys[prev]) / h[prev]);
    }
    let m = if n == 2 {
        vec![rhs[0], -rhs[0]]
    } else {
        let mut lower = vec![0.0_f64; n];
        let mut diag = vec![0.0_f64; n];
        let mut upper = vec![0.0_f64; n];
        for i in 0..n {
            let prev = (i + n - 1) % n;
            lower[i] = h[prev];
            diag[i] = 2.0 * (h[prev] + h[i]);
            upper[i] = h[i];
        }
        solve_cyclic_tridiagonal(&lower, &diag, &upper, &rhs, field)?
    };
    Ok((0..n)
        .map(|i| {
            let next = (i + 1) % n;
            let hi = h[i];
            SplineSegment {
                x0: xs[i],
                a: ys[i],
                b: (ys[next] - ys[i]) / hi - hi * (2.0 * m[i] + m[next]) / 6.0,
                c: 0.5 * m[i],
                d: (m[next] - m[i]) / (6.0 * hi),
            }
        })
        .collect())
}

fn solve_clamped_segments(xs: &[f64], ys: &[f64], field: &'static str) -> ShaderResult<Vec<SplineSegment>> {
    let n = xs.len();
    let mut h = Vec::with_capacity(n - 1);
    for i in 0..(n - 1) {
        let step = xs[i + 1] - xs[i];
        if step <= 1.0e-9 {
            return Err(ShaderError::InvalidUniform { field, reason: "degenerate clamped spacing".into() });
        }
        h.push(step);
    }
    let mut m = vec![0.0_f64; n];
    if n >= 3 {
        let inner = n - 2;
        let (mut lower, mut diag, mut upper, mut rhs) =
            (vec![0.0; inner], vec![0.0; inner], vec![0.0; inner], vec![0.0; inner]);
        for k in 0..inner {
            let i = k + 1;
            lower[k] = h[i - 1];
            diag[k] = 2.0 * (h[i - 1] + h[i]);
            upper[k] = h[i];
            rhs[k] = 6.0 * ((ys[i + 1] - ys[i]) / h[i] - (ys[i] - ys[i - 1]) / h[i - 1]);
        }
        m[1..(n - 1)].copy_from_slice(&solve_tridiagonal(&lower, &diag, &upper, &rhs, field)?);
    }
    Ok((0..(n - 1))
        .map(|i| {
            let hi = h[i];
            SplineSegment {
                x0: xs[i],
                a: ys[i],
                b: (ys[i + 1] - ys[i]) / hi - hi * (2.0 * m[i] + m[i + 1]) / 6.0,
                c: 0.5 * m[i],
                d: (m[i + 1] - m[i]) / (6.0 * hi),
            }
        })
        .collect())
}

/// Solves a cyclic tridiagonal system via Sherman-Morrison rank-1 reduction.
fn solve_cyclic_tridiagonal(
    lower: &[f64],
    diag: &[f64],
    upper: &[f64],
    rhs: &[f64],
    field: &'static str,
) -> ShaderResult<Vec<f64>> {
    let n = diag.len();
    let (alpha, beta, gamma) = (lower[0], upper[n - 1], -diag[0]);
    if gamma.abs() < 1.0e-12 {
        return Err(ShaderError::InvalidUniform { field, reason: "singular periodic diagonal".into() });
    }
    let mut mod_diag = diag.to_vec();
    mod_diag[0] = diag[0] - gamma;
    mod_diag[n - 1] = diag[n - 1] - (alpha * beta) / gamma;

    let y = solve_tridiagonal(lower, &mod_diag, upper, rhs, field)?;
    let mut u = vec![0.0_f64; n];
    u[0] = gamma;
    u[n - 1] = beta;
    let z = solve_tridiagonal(lower, &mod_diag, upper, &u, field)?;

    let denom = 1.0 + z[0] + (alpha / gamma) * z[n - 1];
    if denom.abs() < 1.0e-12 {
        return Err(ShaderError::InvalidUniform { field, reason: "singular Sherman-Morrison update".into() });
    }
    let factor = (y[0] + (alpha / gamma) * y[n - 1]) / denom;
    Ok((0..n).map(|i| y[i] - factor * z[i]).collect())
}

/// Solves a standard tridiagonal system via the Thomas algorithm.
fn solve_tridiagonal(
    lower: &[f64],
    diag: &[f64],
    upper: &[f64],
    rhs: &[f64],
    field: &'static str,
) -> ShaderResult<Vec<f64>> {
    let n = diag.len();
    let (mut c_prime, mut d_prime) = (vec![0.0_f64; n], vec![0.0_f64; n]);
    if diag[0].abs() < 1.0e-12 {
        return Err(ShaderError::InvalidUniform { field, reason: "singular pivot at 0".into() });
    }
    c_prime[0] = upper[0] / diag[0];
    d_prime[0] = rhs[0] / diag[0];
    for i in 1..n {
        let denom = diag[i] - lower[i] * c_prime[i - 1];
        if denom.abs() < 1.0e-12 {
            return Err(ShaderError::InvalidUniform { field, reason: format!("singular pivot at {i}") });
        }
        c_prime[i] = if i + 1 < n { upper[i] / denom } else { 0.0 };
        d_prime[i] = (rhs[i] - lower[i] * d_prime[i - 1]) / denom;
    }
    let mut x = vec![0.0_f64; n];
    x[n - 1] = d_prime[n - 1];
    for i in (0..(n - 1)).rev() {
        x[i] = d_prime[i] - c_prime[i] * x[i + 1];
    }
    Ok(x)
}
