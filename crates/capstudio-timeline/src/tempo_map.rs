// SPDX-License-Identifier: Apache-2.0

//! Variable-BPM Tempo Map & Musical Grid Engine (M26.4).
//!
//! Uses exact integer `PPQN = 960` ticks per quarter note and `bpm_micro: u64`
//! (`BPM * 1_000_000`, `10.0..=999.0 BPM`) for zero-drift `i128` rational
//! conversions on NTSC (`24000/1001`, `30000/1001`, `60000/1001`) timelines,
//! plus analytic closed-form linear (Citardauq-stable) and exponential ramps.

use capstudio_api::{ApiError, ApiResult, RationalTime};
use serde::{Deserialize, Serialize};

/// Exact integer ticks per quarter note.
pub const PPQN: i64 = 960;
/// Minimum allowed tempo in micro-BPM (`10.0 BPM`).
pub const MIN_BPM_MICRO: u64 = 10_000_000;
/// Maximum allowed tempo in micro-BPM (`999.0 BPM`).
pub const MAX_BPM_MICRO: u64 = 999_000_000;
/// Default tempo in micro-BPM (`120.0 BPM`).
pub const DEFAULT_BPM_MICRO: u64 = 120_000_000;
/// Maximum number of tempo nodes permitted in a `TempoMap`.
pub const MAX_TEMPO_NODES: usize = 10_000;
/// Maximum number of time signatures permitted in a `TempoMap`.
pub const MAX_TIME_SIGNATURES: usize = 10_000;
/// Exact cancellation factor: `PPQN / (60 * 1_000_000) = 960 / 60_000_000 = 1 / 62_500`.
const TICKS_PER_SEC_DEN: i128 = 62_500;
/// Threshold below which an exponential ramp smoothly degenerates to constant BPM.
const EXP_EPS: f64 = 1e-9;

/// Interpolation curve between a `TempoNode` and its successor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TempoCurve {
    /// Constant BPM across the segment (exact `i128` rational conversion).
    #[default]
    Step,
    /// Linear BPM ramp using analytic quadratic integral & Citardauq inverse.
    Linear,
    /// Exponential BPM ramp using closed-form `exp_m1` / `ln_1p` integral.
    Exponential,
}

/// Tempo change marker anchored at an exact rational timeline instant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TempoNode {
    /// Exact rational timeline timestamp (`>= 0`).
    pub time: RationalTime,
    /// Tempo scaled by `1_000_000` (`10.0..=999.0 BPM`).
    pub bpm_micro: u64,
    /// Curve shape transitioning from this node to the next node.
    pub curve: TempoCurve,
}

/// Musical time signature effective starting at 1-indexed `bar`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeSignature {
    /// 1-indexed starting bar number (`>= 1`).
    pub bar: u32,
    /// Beats per bar (`1..=64`).
    pub numerator: u16,
    /// Beat unit denominator (`1, 2, 4, 8, 16, 32`).
    pub denominator: u16,
}

/// 1-indexed musical position (`bar:beat:tick`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MusicalPos {
    /// 1-indexed bar number.
    pub bar: u32,
    /// 1-indexed beat within the bar.
    pub beat: u16,
    /// 0-indexed tick offset within the beat.
    pub tick: u16,
}

/// Musical grid division used for snapping timeline instants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GridDivision {
    /// Full bar boundary (depends on active `TimeSignature`).
    Bar,
    /// Single beat boundary (depends on active `TimeSignature` denominator).
    Beat,
    /// Half note (`1920` ticks).
    Half,
    /// Quarter note (`960` ticks).
    Quarter,
    /// Eighth note (`480` ticks).
    Eighth,
    /// Sixteenth note (`240` ticks).
    Sixteenth,
    /// Triplet eighth note (`320` ticks).
    TripletEighth,
    /// Triplet sixteenth note (`160` ticks).
    TripletSixteenth,
}

impl GridDivision {
    /// Returns the division length in exact integer ticks for the given time signature.
    #[must_use]
    pub const fn ticks(self, ts: &TimeSignature) -> i64 {
        if ts.denominator == 0 {
            return 0;
        }
        let beat_ticks = (4 * PPQN) / (ts.denominator as i64);
        match self {
            Self::Bar => beat_ticks * (ts.numerator as i64),
            Self::Beat => beat_ticks,
            Self::Half => PPQN * 2,
            Self::Quarter => PPQN,
            Self::Eighth => PPQN / 2,
            Self::Sixteenth => PPQN / 4,
            Self::TripletEighth => PPQN / 3,
            Self::TripletSixteenth => PPQN / 6,
        }
    }
}

/// Rounding mode applied when snapping a time or tick position to a grid.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SnapMode {
    /// Round to nearest grid boundary (ties round up).
    #[default]
    Nearest,
    /// Round down to preceding (or equal) grid boundary.
    Floor,
    /// Round up to following (or equal) grid boundary.
    Ceil,
}

/// Variable-BPM tempo map and piecewise time-signature table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TempoMap {
    /// Strictly ascending tempo nodes starting at `RationalTime::ZERO`.
    pub nodes: Vec<TempoNode>,
    /// Strictly ascending time signatures starting at bar `1`.
    pub time_signatures: Vec<TimeSignature>,
}

impl Default for TempoMap {
    fn default() -> Self {
        Self {
            nodes: vec![TempoNode { time: RationalTime::ZERO, bpm_micro: DEFAULT_BPM_MICRO, curve: TempoCurve::Step }],
            time_signatures: vec![TimeSignature { bar: 1, numerator: 4, denominator: 4 }],
        }
    }
}

pub(crate) fn gcd_i128(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    if a == 0 { 1 } else { a }
}

pub(crate) fn rational_from_i128(num: i128, den: i128) -> ApiResult<RationalTime> {
    if den == 0 {
        return Err(ApiError::InvalidTime("denominator cannot be zero".into()));
    }
    let g = gcd_i128(num.abs(), den.abs());
    let rn = i64::try_from(num / g)
        .map_err(|_| ApiError::InvalidTime("rational numerator overflow".into()))?;
    let rd = i64::try_from(den / g)
        .map_err(|_| ApiError::InvalidTime("rational denominator overflow".into()))?;
    RationalTime::new(rn, rd)
}

/// Exact `i128` step segment conversion: `delta_t -> ticks` (rounded to nearest).
fn step_dt_to_ticks(dt: RationalTime, bpm_micro: u64) -> ApiResult<i128> {
    let num = i128::from(dt.num()) * i128::from(bpm_micro);
    let den = i128::from(dt.den()) * TICKS_PER_SEC_DEN;
    if den <= 0 {
        return Err(ApiError::InvalidTime("invalid step denominator".into()));
    }
    // Round half away from zero for exact symmetry.
    let q = (num + den / 2) / den;
    Ok(q)
}

/// Exact `i128` step segment inverse: `ticks -> delta_t`.
fn step_ticks_to_dt(ticks: i128, bpm_micro: u64) -> ApiResult<RationalTime> {
    let num = ticks * TICKS_PER_SEC_DEN;
    let den = i128::from(bpm_micro);
    rational_from_i128(num, den)
}

fn segment_dt_to_ticks_f64(dt_s: f64, b0: f64, b1: f64, seg_len_s: f64, curve: TempoCurve) -> f64 {
    let scale = (PPQN as f64) / 60.0;
    match curve {
        TempoCurve::Step => scale * b0 * dt_s,
        TempoCurve::Linear => {
            let slope = if seg_len_s > 0.0 { (b1 - b0) / seg_len_s } else { 0.0 };
            scale * (b0 * dt_s + 0.5 * slope * dt_s * dt_s)
        }
        TempoCurve::Exponential => {
            if seg_len_s <= 0.0 || b0 <= 0.0 || b1 <= 0.0 { return scale * b0 * dt_s; }
            let log_ratio = (b1 / b0).ln();
            if log_ratio.abs() < EXP_EPS { return scale * b0 * dt_s; }
            let r = log_ratio / seg_len_s;
            scale * (b0 / r) * (r * dt_s).exp_m1()
        }
    }
}

fn segment_ticks_to_dt_f64(ticks: f64, b0: f64, b1: f64, seg_len_s: f64, curve: TempoCurve) -> f64 {
    let q_60 = 60.0 * (ticks / (PPQN as f64));
    match curve {
        TempoCurve::Step => q_60 / b0,
        TempoCurve::Linear => {
            let slope = if seg_len_s > 0.0 { (b1 - b0) / seg_len_s } else { 0.0 };
            let disc = (b0 * b0 + 2.0 * slope * q_60).max(0.0);
            (2.0 * q_60) / (b0 + disc.sqrt())
        }
        TempoCurve::Exponential => {
            if seg_len_s <= 0.0 || b0 <= 0.0 || b1 <= 0.0 { return q_60 / b0; }
            let log_ratio = (b1 / b0).ln();
            if log_ratio.abs() < EXP_EPS { return q_60 / b0; }
            let r = log_ratio / seg_len_s;
            (r * q_60 / b0).max(-0.999_999_999_999).ln_1p() / r
        }
    }
}

impl TempoMap {
    /// Returns the active `TimeSignature` for a 1-indexed `bar`.
    #[must_use]
    pub fn time_signature_at_bar(&self, bar: u32) -> &TimeSignature {
        static DEFAULT_TIME_SIGNATURE: TimeSignature = TimeSignature {
            bar: 1,
            numerator: 4,
            denominator: 4,
        };
        let Some(first) = self.time_signatures.first() else {
            return &DEFAULT_TIME_SIGNATURE;
        };
        let mut active = first;
        for ts in &self.time_signatures {
            if ts.bar <= bar {
                active = ts;
            } else {
                break;
            }
        }
        active
    }

    /// Evaluates the instantaneous BPM at exact rational time `time`.
    pub fn bpm_at_time(&self, time: RationalTime) -> ApiResult<f64> {
        if time.is_negative() {
            return Err(ApiError::InvalidTime("time must be non-negative".into()));
        }
        self.validate_nonempty()?;
        let last_idx = self.nodes.len() - 1;
        for i in 0..last_idx {
            let n0 = &self.nodes[i];
            let n1 = &self.nodes[i + 1];
            if time >= n0.time && time < n1.time {
                let b0 = n0.bpm_micro as f64 / 1_000_000.0;
                let b1 = n1.bpm_micro as f64 / 1_000_000.0;
                let seg_s = n1.time.checked_sub(n0.time)?.to_display_seconds();
                let u = time.checked_sub(n0.time)?.to_display_seconds();
                let frac = if seg_s > 0.0 { u / seg_s } else { 0.0 };
                return Ok(match n0.curve {
                    TempoCurve::Step => b0,
                    TempoCurve::Linear => b0 + (b1 - b0) * frac,
                    TempoCurve::Exponential => {
                        if b0 <= 0.0 || b1 <= 0.0 {
                            return Err(ApiError::InvalidTime(
                                "tempo bpm must be positive".into(),
                            ));
                        }
                        let lr = (b1 / b0).ln();
                        if lr.abs() < EXP_EPS {
                            b0
                        } else {
                            b0 * (lr * frac).exp()
                        }
                    }
                });
            }
        }
        Ok(self.nodes[last_idx].bpm_micro as f64 / 1_000_000.0)
    }

    /// Converts an exact rational timestamp (`>= 0`) to integer musical ticks.
    pub fn time_to_ticks(&self, time: RationalTime) -> ApiResult<i64> {
        if time.is_negative() {
            return Err(ApiError::InvalidTime("time must be non-negative".into()));
        }
        self.validate_nonempty()?;
        let mut total_exact: i128 = 0;
        let mut total_f64: f64 = 0.0;
        let mut has_ramp = false;
        let last_idx = self.nodes.len() - 1;

        for i in 0..=last_idx {
            let n0 = &self.nodes[i];
            let seg_end = if i < last_idx {
                self.nodes[i + 1].time
            } else {
                time
            };
            if time <= n0.time {
                break;
            }
            let target = time.min(seg_end);
            let dt = target.checked_sub(n0.time)?;
            if i == last_idx || n0.curve == TempoCurve::Step {
                let dt_ticks = step_dt_to_ticks(dt, n0.bpm_micro)?;
                total_exact += dt_ticks;
                total_f64 += (dt.to_display_seconds() * (n0.bpm_micro as f64) * (PPQN as f64))
                    / 60_000_000.0;
            } else {
                has_ramp = true;
                let n1 = &self.nodes[i + 1];
                let seg_len_s = seg_end.checked_sub(n0.time)?.to_display_seconds();
                let b0 = n0.bpm_micro as f64 / 1_000_000.0;
                let b1 = n1.bpm_micro as f64 / 1_000_000.0;
                total_f64 +=
                    segment_dt_to_ticks_f64(dt.to_display_seconds(), b0, b1, seg_len_s, n0.curve);
            }
            if time <= seg_end {
                break;
            }
        }

        let result = if has_ramp {
            total_f64.round() as i128
        } else {
            total_exact
        };
        i64::try_from(result)
            .map_err(|_| ApiError::InvalidTime("musical tick count overflow".into()))
    }

    /// Converts integer musical ticks (`>= 0`) back to a `RationalTime` timestamp.
    pub fn ticks_to_time(&self, ticks: i64) -> ApiResult<RationalTime> {
        if ticks < 0 {
            return Err(ApiError::InvalidTime("ticks must be non-negative".into()));
        }
        self.validate_nonempty()?;
        let mut remaining = i128::from(ticks);
        let last_idx = self.nodes.len() - 1;

        for i in 0..last_idx {
            let n0 = &self.nodes[i];
            let n1 = &self.nodes[i + 1];
            let seg_dt = n1.time.checked_sub(n0.time)?;
            if n0.curve == TempoCurve::Step {
                let seg_ticks = step_dt_to_ticks(seg_dt, n0.bpm_micro)?;
                if remaining < seg_ticks {
                    let dt = step_ticks_to_dt(remaining, n0.bpm_micro)?;
                    return n0.time.checked_add(dt);
                }
                remaining -= seg_ticks;
            } else {
                let seg_len_s = seg_dt.to_display_seconds();
                let b0 = n0.bpm_micro as f64 / 1_000_000.0;
                let b1 = n1.bpm_micro as f64 / 1_000_000.0;
                let seg_ticks_f =
                    segment_dt_to_ticks_f64(seg_len_s, b0, b1, seg_len_s, n0.curve);
                if (remaining as f64) < seg_ticks_f {
                    let u =
                        segment_ticks_to_dt_f64(remaining as f64, b0, b1, seg_len_s, n0.curve);
                    let dt = RationalTime::new((u * 1_000_000_000.0).round() as i64, 1_000_000_000)?;
                    return n0.time.checked_add(dt);
                }
                remaining = (remaining as f64 - seg_ticks_f).round().max(0.0) as i128;
            }
        }

        let tail = &self.nodes[last_idx];
        let dt = step_ticks_to_dt(remaining, tail.bpm_micro)?;
        tail.time.checked_add(dt)
    }

    /// Converts integer ticks (`>= 0`) into a 1-indexed `MusicalPos` (`bar:beat:tick`).
    pub fn ticks_to_musical_pos(&self, ticks: i64) -> ApiResult<MusicalPos> {
        if ticks < 0 {
            return Err(ApiError::InvalidTime("ticks must be non-negative".into()));
        }
        self.validate_nonempty()?;
        let mut remaining = ticks;
        let mut cur_bar = 1u32;

        for idx in 0..self.time_signatures.len() {
            let ts = &self.time_signatures[idx];
            let bar_ticks = GridDivision::Bar.ticks(ts);
            let beat_ticks = GridDivision::Beat.ticks(ts);
            if bar_ticks <= 0 || beat_ticks <= 0 {
                return Err(ApiError::InvalidTime("invalid time signature".into()));
            }
            let next_bar = self.time_signatures.get(idx + 1).map(|s| s.bar);

            if let Some(nb) = next_bar {
                let bars_in_span = nb.saturating_sub(cur_bar) as i64;
                let span_ticks = bars_in_span.saturating_mul(bar_ticks);
                if remaining >= span_ticks {
                    remaining -= span_ticks;
                    cur_bar = nb;
                    continue;
                }
            }
            let bar_offset = u32::try_from(remaining / bar_ticks)
                .map_err(|_| ApiError::InvalidTime("musical bar offset overflow".into()))?;
            let bar = cur_bar
                .checked_add(bar_offset)
                .ok_or_else(|| ApiError::InvalidTime("musical bar index overflow".into()))?;
            let rem_in_bar = remaining % bar_ticks;
            let beat = (rem_in_bar / beat_ticks) as u16 + 1;
            let tick = (rem_in_bar % beat_ticks) as u16;
            return Ok(MusicalPos { bar, beat, tick });
        }
        Err(ApiError::InvalidTime("empty time signature table".into()))
    }

    /// Converts a 1-indexed `MusicalPos` back into exact integer ticks.
    pub fn musical_pos_to_ticks(&self, pos: MusicalPos) -> ApiResult<i64> {
        if pos.bar < 1 || pos.beat < 1 {
            return Err(ApiError::InvalidTime(
                "musical bar and beat must be >= 1".into(),
            ));
        }
        self.validate_nonempty()?;
        let mut total = 0i64;
        let mut cur_bar = 1u32;

        for idx in 0..self.time_signatures.len() {
            let ts = &self.time_signatures[idx];
            let bar_ticks = GridDivision::Bar.ticks(ts);
            let beat_ticks = GridDivision::Beat.ticks(ts);
            let next_bar = self.time_signatures.get(idx + 1).map(|s| s.bar);

            let end_bar = next_bar.map_or(pos.bar, |nb| nb.min(pos.bar));
            if end_bar > cur_bar {
                total = total.saturating_add(
                    ((end_bar - cur_bar) as i64).saturating_mul(bar_ticks),
                );
                cur_bar = end_bar;
            }
            if cur_bar == pos.bar {
                if pos.beat > ts.numerator {
                    return Err(ApiError::InvalidTime(format!(
                        "beat {} exceeds numerator {} at bar {}",
                        pos.beat, ts.numerator, pos.bar
                    )));
                }
                total = total
                    .saturating_add(((pos.beat - 1) as i64).saturating_mul(beat_ticks))
                    .saturating_add(pos.tick as i64);
                return Ok(total);
            }
        }
        Err(ApiError::InvalidTime("bar out of range".into()))
    }

    pub(crate) fn validate_nonempty(&self) -> ApiResult<()> {
        if self.nodes.is_empty() || self.time_signatures.is_empty() {
            return Err(ApiError::InvariantViolation(
                "tempo map must contain at least one tempo node and time signature".into(),
            ));
        }
        Ok(())
    }
}
