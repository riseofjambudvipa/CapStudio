// SPDX-License-Identifier: Apache-2.0

//! Unit quaternion math and rotation-homography projection helpers for M23.3 gyro stabilization.

use serde::{Deserialize, Serialize};

pub(crate) const QUAT_EPS: f64 = 1e-12;
const SLERP_DOT_THRESHOLD: f64 = 0.999_95;

/// Unit quaternion `[w, x, y, z]` representing a 3D camera rotation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct UnitQuat {
    /// Scalar part.
    pub w: f64,
    /// Vector X component.
    pub x: f64,
    /// Vector Y component.
    pub y: f64,
    /// Vector Z component.
    pub z: f64,
}

impl Default for UnitQuat {
    fn default() -> Self {
        Self::identity()
    }
}

impl UnitQuat {
    /// Returns the identity unit quaternion.
    #[must_use]
    pub const fn identity() -> Self {
        Self { w: 1.0, x: 0.0, y: 0.0, z: 0.0 }
    }

    /// Returns the quaternion dot product.
    #[must_use]
    pub fn dot(self, other: Self) -> f64 {
        self.w * other.w + self.x * other.x + self.y * other.y + self.z * other.z
    }

    /// Returns the quaternion conjugate (inverse for unit quaternions).
    #[must_use]
    pub fn conjugate(self) -> Self {
        Self { w: self.w, x: -self.x, y: -self.y, z: -self.z }
    }

    /// Negates all four components (represents the same 3D rotation).
    #[must_use]
    pub fn negated(self) -> Self {
        Self { w: -self.w, x: -self.x, y: -self.y, z: -self.z }
    }

    /// Normalizes a quaternion to unit length, falling back to identity near zero.
    #[must_use]
    pub fn normalize(self) -> Self {
        let n = (self.w * self.w + self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if !n.is_finite() || n < QUAT_EPS {
            return Self::identity();
        }
        Self { w: self.w / n, x: self.x / n, y: self.y / n, z: self.z / n }
    }

    /// Hamilton quaternion product `self * other`.
    #[must_use]
    pub fn hamilton_mul(self, other: Self) -> Self {
        Self {
            w: self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
            x: self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y,
            y: self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x,
            z: self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w,
        }
    }

    /// Exponential map from angular velocity vector `omega * dt` (radians).
    #[must_use]
    pub fn from_rotvec(rx: f64, ry: f64, rz: f64) -> Self {
        let theta = (rx * rx + ry * ry + rz * rz).sqrt();
        if theta < 1e-8 {
            return Self { w: 1.0, x: 0.5 * rx, y: 0.5 * ry, z: 0.5 * rz }.normalize();
        }
        let half = 0.5 * theta;
        let s = half.sin() / theta;
        Self { w: half.cos(), x: rx * s, y: ry * s, z: rz * s }.normalize()
    }

    /// Aligns `self` into the same hemisphere as `reference` (`dot >= 0`).
    #[must_use]
    pub fn align_hemisphere(self, reference: Self) -> Self {
        if self.dot(reference) < 0.0 { self.negated() } else { self }
    }

    /// Shortest-arc spherical linear interpolation between two unit quaternions.
    #[must_use]
    pub fn slerp(self, other: Self, t: f64) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mut b = other;
        let mut cos_theta = self.dot(b);
        if cos_theta < 0.0 {
            b = b.negated();
            cos_theta = -cos_theta;
        }
        if cos_theta > SLERP_DOT_THRESHOLD {
            return Self {
                w: self.w + t * (b.w - self.w),
                x: self.x + t * (b.x - self.x),
                y: self.y + t * (b.y - self.y),
                z: self.z + t * (b.z - self.z),
            }
            .normalize();
        }
        let theta = cos_theta.clamp(-1.0, 1.0).acos();
        let sin_theta = theta.sin().max(QUAT_EPS);
        let wa = ((1.0 - t) * theta).sin() / sin_theta;
        let wb = (t * theta).sin() / sin_theta;
        Self {
            w: wa * self.w + wb * b.w,
            x: wa * self.x + wb * b.x,
            y: wa * self.y + wb * b.y,
            z: wa * self.z + wb * b.z,
        }
        .normalize()
    }

    /// Converts unit quaternion to a row-major `3x3` rotation matrix.
    #[must_use]
    pub fn to_matrix3(self) -> [f64; 9] {
        let q = self.normalize();
        let (w, x, y, z) = (q.w, q.x, q.y, q.z);
        [
            1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - w * z), 2.0 * (x * z + w * y),
            2.0 * (x * y + w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - w * x),
            2.0 * (x * z - w * y), 2.0 * (y * z + w * x), 1.0 - 2.0 * (x * x + y * y),
        ]
    }

    /// Returns quaternion components as `[w, x, y, z]`.
    #[must_use]
    pub const fn to_array(self) -> [f64; 4] {
        [self.w, self.x, self.y, self.z]
    }
}

pub(crate) fn rotation_homography(q: UnitQuat, width: f64, height: f64, focal: f64) -> [f64; 9] {
    let r = q.to_matrix3();
    let (cx, cy) = (0.5 * width, 0.5 * height);
    let mut h = [0.0_f64; 9];
    for row in 0..3 {
        let (kr0, kr1, kr2) = match row {
            0 => (focal * r[0] + cx * r[6], focal * r[1] + cx * r[7], focal * r[2] + cx * r[8]),
            1 => (focal * r[3] + cy * r[6], focal * r[4] + cy * r[7], focal * r[5] + cy * r[8]),
            _ => (r[6], r[7], r[8]),
        };
        h[row * 3] = kr0 / focal;
        h[row * 3 + 1] = kr1 / focal;
        h[row * 3 + 2] = kr2 - (cx * kr0 + cy * kr1) / focal;
    }
    let h22 = if h[8].abs() > QUAT_EPS { h[8] } else { 1.0 };
    for v in &mut h { *v /= h22; }
    h
}

pub(crate) fn corners_fit_with_zoom(q: UnitQuat, w: f64, h: f64, focal: f64, zoom: f64) -> bool {
    let hom = rotation_homography(q, w, h, focal);
    let (cx, cy) = (0.5 * w, 0.5 * h);
    for (x, y) in [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)] {
        let (sx, sy) = (cx + (x - cx) / zoom, cy + (y - cy) / zoom);
        let denom = hom[6] * sx + hom[7] * sy + hom[8];
        if denom.abs() < 1e-6 { return false; }
        let px = (hom[0] * sx + hom[1] * sy + hom[2]) / denom;
        let py = (hom[3] * sx + hom[4] * sy + hom[5]) / denom;
        if !(0.0..=w).contains(&px) || !(0.0..=h).contains(&py) { return false; }
    }
    true
}
