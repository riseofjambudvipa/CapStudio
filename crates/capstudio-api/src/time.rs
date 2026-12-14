// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Exact Rational Timebase
// Module:      crates/capstudio-api/src/time.rs
// Purpose:     Drift-free exact rational timestamps and durations for NTSC
//              (29.97, 23.976, 59.94) and integer frame rates.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  Denominator is always strictly positive (`den > 0`) and reduced
//              by GCD so equal instants have identical serialized structure.
// Inputs:      Integer numerator/denominator pairs or frame counts + rates.
// Outputs:     Canonical `RationalTime` values with checked arithmetic.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use crate::error::{ApiError, ApiResult};

/// Exact drift-free rational time value (`num / den` seconds).
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct RationalTime {
    num: i64,
    den: i64,
}

impl RationalTime {
    /// Zero seconds (`0/1`).
    pub const ZERO: Self = Self { num: 0, den: 1 };

    /// Creates a reduced canonical `RationalTime` (`den > 0`).
    pub fn new(num: i64, den: i64) -> ApiResult<Self> {
        if den == 0 {
            return Err(ApiError::InvalidTime("denominator cannot be zero".into()));
        }
        let (n, d) = if den < 0 {
            let n = num
                .checked_neg()
                .ok_or_else(|| ApiError::InvalidTime("numerator overflow".into()))?;
            let d = den
                .checked_neg()
                .ok_or_else(|| ApiError::InvalidTime("denominator overflow".into()))?;
            (n, d)
        } else {
            (num, den)
        };
        let g = gcd_i128(i128::from(n).abs(), i128::from(d));
        Ok(Self {
            num: (i128::from(n) / g) as i64,
            den: (i128::from(d) / g) as i64,
        })
    }

    /// Creates an exact timestamp from a frame index and rational frame rate
    /// (e.g., `30000/1001` for 29.97 fps NTSC).
    pub fn from_frames(frames: i64, fps_num: i64, fps_den: i64) -> ApiResult<Self> {
        if fps_num <= 0 || fps_den <= 0 {
            return Err(ApiError::InvalidTime(
                "frame rate numerator and denominator must be positive".into(),
            ));
        }
        let num = frames
            .checked_mul(fps_den)
            .ok_or_else(|| ApiError::InvalidTime("frame conversion overflow".into()))?;
        Self::new(num, fps_num)
    }

    /// Returns the canonical numerator.
    #[must_use]
    pub const fn num(self) -> i64 {
        self.num
    }

    /// Returns the canonical positive denominator.
    #[must_use]
    pub const fn den(self) -> i64 {
        self.den
    }

    /// Returns true if this time value is strictly positive.
    #[must_use]
    pub const fn is_positive(self) -> bool {
        self.num > 0
    }

    /// Returns true if this time value is negative.
    #[must_use]
    pub const fn is_negative(self) -> bool {
        self.num < 0
    }

    /// Checked addition returning a reduced canonical `RationalTime`.
    pub fn checked_add(self, rhs: Self) -> ApiResult<Self> {
        let num = i128::from(self.num) * i128::from(rhs.den)
            + i128::from(rhs.num) * i128::from(self.den);
        let den = i128::from(self.den) * i128::from(rhs.den);
        from_i128_reduced(num, den)
    }

    /// Checked subtraction returning a reduced canonical `RationalTime`.
    pub fn checked_sub(self, rhs: Self) -> ApiResult<Self> {
        let num = i128::from(self.num) * i128::from(rhs.den)
            - i128::from(rhs.num) * i128::from(self.den);
        let den = i128::from(self.den) * i128::from(rhs.den);
        from_i128_reduced(num, den)
    }

    /// Approximate seconds as `f64` strictly for UI display (never for math).
    #[must_use]
    pub fn to_display_seconds(self) -> f64 {
        (self.num as f64) / (self.den as f64)
    }
}

impl Ord for RationalTime {
    fn cmp(&self, other: &Self) -> Ordering {
        let lhs = i128::from(self.num) * i128::from(other.den);
        let rhs = i128::from(other.num) * i128::from(self.den);
        lhs.cmp(&rhs)
    }
}

impl PartialOrd for RationalTime {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn gcd_i128(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    if a == 0 { 1 } else { a }
}

fn from_i128_reduced(num: i128, den: i128) -> ApiResult<RationalTime> {
    let g = gcd_i128(num.abs(), den.abs());
    let rn = i64::try_from(num / g)
        .map_err(|_| ApiError::InvalidTime("rational numerator overflow".into()))?;
    let rd = i64::try_from(den / g)
        .map_err(|_| ApiError::InvalidTime("rational denominator overflow".into()))?;
    RationalTime::new(rn, rd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ntsc_29_97_zero_drift_over_ten_thousand_frames() {
        let frame_dur = RationalTime::from_frames(1, 30_000, 1_001).unwrap();
        let mut cursor = RationalTime::ZERO;
        for _ in 0..10_000 {
            cursor = cursor.checked_add(frame_dur).unwrap();
        }
        let expected = RationalTime::from_frames(10_000, 30_000, 1_001).unwrap();
        assert_eq!(cursor, expected);
    }

    #[test]
    fn rejects_zero_denominator() {
        assert!(RationalTime::new(1, 0).is_err());
    }
}
