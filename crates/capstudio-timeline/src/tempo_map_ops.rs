// SPDX-License-Identifier: Apache-2.0

//! Validation, grid/frame snapping, and atomic `TimelineEngine` Undo/Redo commands
//! for the M26.4 Variable-BPM Tempo Map Engine.

use capstudio_api::{ApiError, ApiResult, CommandReceipt, RationalTime};
use serde::{Deserialize, Serialize};

use crate::tempo_map::{
    GridDivision, MAX_BPM_MICRO, MAX_TEMPO_NODES, MAX_TIME_SIGNATURES, MIN_BPM_MICRO,
    MusicalPos, SnapMode, TempoMap, TempoNode, TimeSignature, rational_from_i128,
};
use crate::TimelineEngine;

/// Atomic command operating on `TimelineSnapshot::tempo_map`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TempoMapCommand {
    /// Inserts or replaces a tempo node at its exact timestamp.
    SetTempoNode(TempoNode),
    /// Removes the tempo node at `time` (cannot remove the `0/1` anchor node).
    RemoveTempoNode {
        /// Exact timestamp of the node to remove.
        time: RationalTime,
    },
    /// Inserts or replaces a time signature starting at `ts.bar`.
    SetTimeSignature(TimeSignature),
    /// Removes the time signature starting at `bar` (cannot remove bar `1`).
    RemoveTimeSignature {
        /// Starting bar index to remove.
        bar: u32,
    },
    /// Replaces the entire tempo map atomically after full validation.
    ReplaceTempoMap(TempoMap),
}

/// Validates a single `TempoNode` (`10.0..=999.0 BPM`, `time >= 0`).
pub fn validate_tempo_node(node: &TempoNode) -> ApiResult<()> {
    if node.time.is_negative() {
        return Err(ApiError::InvariantViolation(
            "tempo node time must be non-negative".into(),
        ));
    }
    if !(MIN_BPM_MICRO..=MAX_BPM_MICRO).contains(&node.bpm_micro) {
        return Err(ApiError::InvariantViolation(format!(
            "bpm_micro {} out of range [{MIN_BPM_MICRO}, {MAX_BPM_MICRO}]",
            node.bpm_micro
        )));
    }
    Ok(())
}

/// Validates a single `TimeSignature` (`bar >= 1`, `num in 1..=64`, `den in {1,2,4,8,16,32}`).
pub fn validate_time_signature(ts: &TimeSignature) -> ApiResult<()> {
    if ts.bar < 1 {
        return Err(ApiError::InvariantViolation(
            "time signature bar must be >= 1".into(),
        ));
    }
    if !(1..=64).contains(&ts.numerator) {
        return Err(ApiError::InvariantViolation(format!(
            "time signature numerator {} must be in 1..=64",
            ts.numerator
        )));
    }
    if !matches!(ts.denominator, 1 | 2 | 4 | 8 | 16 | 32) {
        return Err(ApiError::InvariantViolation(format!(
            "time signature denominator {} must be one of 1,2,4,8,16,32",
            ts.denominator
        )));
    }
    Ok(())
}

/// Validates an entire `TempoMap` (caps, monotonic timestamps/bars, valid anchors).
pub fn validate_tempo_map(map: &TempoMap) -> ApiResult<()> {
    if map.nodes.is_empty() {
        return Err(ApiError::InvariantViolation(
            "tempo map must have at least one tempo node".into(),
        ));
    }
    if map.nodes.len() > MAX_TEMPO_NODES {
        return Err(ApiError::InvariantViolation(format!(
            "tempo node count {} exceeds MAX_TEMPO_NODES ({MAX_TEMPO_NODES})",
            map.nodes.len()
        )));
    }
    if map.nodes[0].time != RationalTime::ZERO {
        return Err(ApiError::InvariantViolation(
            "first tempo node must be anchored at 0/1".into(),
        ));
    }
    for (i, node) in map.nodes.iter().enumerate() {
        validate_tempo_node(node)?;
        if i > 0 && node.time <= map.nodes[i - 1].time {
            return Err(ApiError::InvariantViolation(
                "tempo node timestamps must be strictly increasing".into(),
            ));
        }
    }

    if map.time_signatures.is_empty() {
        return Err(ApiError::InvariantViolation(
            "tempo map must have at least one time signature".into(),
        ));
    }
    if map.time_signatures.len() > MAX_TIME_SIGNATURES {
        return Err(ApiError::InvariantViolation(format!(
            "time signature count {} exceeds MAX_TIME_SIGNATURES ({MAX_TIME_SIGNATURES})",
            map.time_signatures.len()
        )));
    }
    if map.time_signatures[0].bar != 1 {
        return Err(ApiError::InvariantViolation(
            "first time signature must start at bar 1".into(),
        ));
    }
    for (i, ts) in map.time_signatures.iter().enumerate() {
        validate_time_signature(ts)?;
        if i > 0 && ts.bar <= map.time_signatures[i - 1].bar {
            return Err(ApiError::InvariantViolation(
                "time signature bars must be strictly increasing".into(),
            ));
        }
    }
    Ok(())
}

/// Applies a validated `TempoMapCommand` directly to a mutable `TempoMap`.
pub fn apply_tempo_command(map: &mut TempoMap, command: TempoMapCommand) -> ApiResult<()> {
    match command {
        TempoMapCommand::SetTempoNode(node) => {
            validate_tempo_node(&node)?;
            if let Some(existing) = map.nodes.iter_mut().find(|n| n.time == node.time) {
                *existing = node;
            } else {
                if map.nodes.len() >= MAX_TEMPO_NODES {
                    return Err(ApiError::InvariantViolation(format!(
                        "tempo node count exceeds MAX_TEMPO_NODES ({MAX_TEMPO_NODES})"
                    )));
                }
                let pos = map.nodes.partition_point(|n| n.time < node.time);
                map.nodes.insert(pos, node);
            }
            validate_tempo_map(map)
        }
        TempoMapCommand::RemoveTempoNode { time } => {
            if time == RationalTime::ZERO {
                return Err(ApiError::InvariantViolation(
                    "cannot remove anchor tempo node at 0/1".into(),
                ));
            }
            let pos = map
                .nodes
                .iter()
                .position(|n| n.time == time)
                .ok_or_else(|| ApiError::NotFound("tempo node not found".into()))?;
            map.nodes.remove(pos);
            Ok(())
        }
        TempoMapCommand::SetTimeSignature(ts) => {
            validate_time_signature(&ts)?;
            if let Some(existing) = map.time_signatures.iter_mut().find(|s| s.bar == ts.bar) {
                *existing = ts;
            } else {
                if map.time_signatures.len() >= MAX_TIME_SIGNATURES {
                    return Err(ApiError::InvariantViolation(format!(
                        "time signature count exceeds MAX_TIME_SIGNATURES ({MAX_TIME_SIGNATURES})"
                    )));
                }
                let pos = map.time_signatures.partition_point(|s| s.bar < ts.bar);
                map.time_signatures.insert(pos, ts);
            }
            validate_tempo_map(map)
        }
        TempoMapCommand::RemoveTimeSignature { bar } => {
            if bar == 1 {
                return Err(ApiError::InvariantViolation(
                    "cannot remove anchor time signature at bar 1".into(),
                ));
            }
            let pos = map
                .time_signatures
                .iter()
                .position(|s| s.bar == bar)
                .ok_or_else(|| ApiError::NotFound("time signature not found".into()))?;
            map.time_signatures.remove(pos);
            Ok(())
        }
        TempoMapCommand::ReplaceTempoMap(next) => {
            validate_tempo_map(&next)?;
            *map = next;
            Ok(())
        }
    }
}

/// Snaps an exact `RationalTime` timestamp to the nearest/floor/ceil musical grid line.
pub fn snap_time_to_grid(
    map: &TempoMap,
    time: RationalTime,
    division: GridDivision,
    mode: SnapMode,
) -> ApiResult<RationalTime> {
    let ticks = map.time_to_ticks(time)?;
    let pos = map.ticks_to_musical_pos(ticks)?;
    let ts = map.time_signature_at_bar(pos.bar);
    let step = division.ticks(ts);
    let bar_start = map.musical_pos_to_ticks(MusicalPos {
        bar: pos.bar,
        beat: 1,
        tick: 0,
    })?;
    let rel = ticks - bar_start;
    let snapped_rel = snap_int(rel, step, mode);
    let snapped_ticks = (bar_start + snapped_rel).max(0);
    map.ticks_to_time(snapped_ticks)
}

/// Quantizes an exact `RationalTime` timestamp to an NTSC/integer frame boundary.
pub fn quantize_time_to_frame(
    time: RationalTime,
    fps_num: i64,
    fps_den: i64,
    mode: SnapMode,
) -> ApiResult<RationalTime> {
    if time.is_negative() {
        return Err(ApiError::InvalidTime("time must be non-negative".into()));
    }
    if fps_num <= 0 || fps_den <= 0 {
        return Err(ApiError::InvalidTime(
            "frame rate numerator and denominator must be positive".into(),
        ));
    }
    // Exact frames = (time.num * fps_num) / (time.den * fps_den)
    let num = i128::from(time.num()) * i128::from(fps_num);
    let den = i128::from(time.den()) * i128::from(fps_den);
    let q = num / den;
    let rem = num % den;
    let frame = match mode {
        SnapMode::Floor => q,
        SnapMode::Ceil => {
            if rem > 0 {
                q + 1
            } else {
                q
            }
        }
        SnapMode::Nearest => {
            if rem * 2 >= den {
                q + 1
            } else {
                q
            }
        }
    };
    rational_from_i128(frame * i128::from(fps_den), i128::from(fps_num))
}

fn snap_int(val: i64, step: i64, mode: SnapMode) -> i64 {
    if step <= 0 {
        return val;
    }
    let q = val / step;
    let rem = val % step;
    match mode {
        SnapMode::Floor => q * step,
        SnapMode::Ceil => {
            if rem > 0 {
                (q + 1) * step
            } else {
                q * step
            }
        }
        SnapMode::Nearest => {
            if rem * 2 >= step {
                (q + 1) * step
            } else {
                q * step
            }
        }
    }
}

/// Executes an atomic `TempoMapCommand` on `TimelineEngine` with full Undo/Redo support.
pub fn execute_tempo_command(
    engine: &mut TimelineEngine,
    command: TempoMapCommand,
) -> ApiResult<CommandReceipt> {
    engine.apply_mutation("tempo_map", |snapshot| {
        apply_tempo_command(&mut snapshot.tempo_map, command)
    })
}
