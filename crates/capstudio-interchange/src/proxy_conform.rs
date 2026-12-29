// SPDX-License-Identifier: Apache-2.0

//! Deterministic Frame-Exact Proxy-to-Master Conform & Automated Timecode/Drop-Frame
//! Diff Auditor (`M34.4`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{InterchangeError, Result};
use crate::timecode::{Timebase, Timecode};

/// Proxy clip entry on the offline edit timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProxyClipRecord {
    /// Timeline clip identifier.
    pub clip_id: String,
    /// Camera reel / tape identifier used for deterministic relinking.
    pub reel_name: String,
    /// Source in-point timecode (`HH:MM:SS:FF` or `HH:MM:SS;FF`).
    pub source_in_tc: String,
    /// Exact frame duration on the edit timeline.
    pub duration_frames: u64,
    /// Edit timebase numerator/denominator (e.g. `24/1`, `30000/1001`).
    pub fps_num: u32,
    /// Edit timebase denominator.
    pub fps_den: u32,
    /// Whether drop-frame timecode counting is active.
    pub drop_frame: bool,
}

/// Camera-original master asset available for conform relinking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MasterMediaRecord {
    /// Unique master asset identifier or relative path.
    pub master_uri: String,
    /// Camera reel / tape identifier.
    pub reel_name: String,
    /// Master media start timecode.
    pub start_tc: String,
    /// Total available frames in the camera original.
    pub total_frames: u64,
    /// Master frame rate numerator.
    pub fps_num: u32,
    /// Master frame rate denominator.
    pub fps_den: u32,
    /// Whether master timecode is drop-frame.
    pub drop_frame: bool,
}

/// Conform relink status for an individual clip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConformMatchStatus {
    /// Exact reel, timebase, drop-frame, and frame-range match.
    FrameExactRelinked,
    /// Reel matched but timecode/drop-frame or frame bounds diverged.
    DriftOrMismatch,
    /// No camera-original master found for this reel.
    MissingMaster,
}

/// Per-clip conform verification entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConformClipDiff {
    /// Timeline clip identifier.
    pub clip_id: String,
    /// Relinked master URI when found.
    pub master_uri: Option<String>,
    /// Match status.
    pub status: ConformMatchStatus,
    /// Signed source frame offset inside the master (`source_in - master_start`).
    pub master_offset_frames: Option<i64>,
    /// Human-readable diagnostic when status is not `FrameExactRelinked`.
    pub diagnostic: Option<String>,
}

/// Full Proxy-to-Master conform audit report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProxyConformReport {
    /// `true` only when every proxy clip relinked with zero frame or timecode drift.
    pub all_frame_exact: bool,
    /// Number of frame-exact relinked clips.
    pub relinked_count: usize,
    /// Number of clips with drift/drop-frame/bounds mismatches.
    pub mismatch_count: usize,
    /// Number of clips missing a matching master reel.
    pub missing_count: usize,
    /// Detailed per-clip audit ledger.
    pub diffs: Vec<ConformClipDiff>,
}

fn parse_tc_frames(tc_str: &str, fps_num: u32, fps_den: u32, drop_frame: bool) -> Result<u64> {
    let tb = Timebase::new(fps_num, fps_den)?;
    let tc = Timecode::parse(tc_str, tb)?;
    if tc.drop_frame != drop_frame {
        return Err(InterchangeError::InvalidTimecodeFormat(format!(
            "timecode `{tc_str}` drop_frame flag ({}) disagrees with declared drop_frame ({drop_frame})",
            tc.drop_frame
        )));
    }
    Ok(tc.to_frames())
}

/// Performs deterministic frame-exact Proxy-to-Master relinking and SMPTE ST 12-1
/// timecode/drop-frame diff auditing.
pub fn audit_proxy_to_master_conform(
    proxies: &[ProxyClipRecord],
    masters: &[MasterMediaRecord],
) -> Result<ProxyConformReport> {
    let mut by_reel: BTreeMap<&str, &MasterMediaRecord> = BTreeMap::new();
    for m in masters {
        by_reel.insert(m.reel_name.as_str(), m);
    }

    let mut diffs = Vec::with_capacity(proxies.len());
    let mut relinked_count = 0_usize;
    let mut mismatch_count = 0_usize;
    let mut missing_count = 0_usize;

    for p in proxies {
        let Some(master) = by_reel.get(p.reel_name.as_str()).copied() else {
            missing_count += 1;
            diffs.push(ConformClipDiff {
                clip_id: p.clip_id.clone(),
                master_uri: None,
                status: ConformMatchStatus::MissingMaster,
                master_offset_frames: None,
                diagnostic: Some(format!("no master media found for reel `{}`", p.reel_name)),
            });
            continue;
        };

        if p.fps_num != master.fps_num || p.fps_den != master.fps_den || p.drop_frame != master.drop_frame {
            mismatch_count += 1;
            diffs.push(ConformClipDiff {
                clip_id: p.clip_id.clone(),
                master_uri: Some(master.master_uri.clone()),
                status: ConformMatchStatus::DriftOrMismatch,
                master_offset_frames: None,
                diagnostic: Some(format!(
                    "timebase/drop-frame mismatch: proxy {}/{} df={} vs master {}/{} df={}",
                    p.fps_num, p.fps_den, p.drop_frame, master.fps_num, master.fps_den, master.drop_frame
                )),
            });
            continue;
        }

        let proxy_in = parse_tc_frames(&p.source_in_tc, p.fps_num, p.fps_den, p.drop_frame)?;
        let master_start =
            parse_tc_frames(&master.start_tc, master.fps_num, master.fps_den, master.drop_frame)?;
        let offset_i128 = i128::from(proxy_in) - i128::from(master_start);
        let offset = i64::try_from(offset_i128).unwrap_or(i64::MIN);
        let out_of_bounds = proxy_in < master_start
            || (proxy_in - master_start)
                .checked_add(p.duration_frames)
                .is_none_or(|end| end > master.total_frames);

        if out_of_bounds {
            mismatch_count += 1;
            let end_i128 = offset_i128.saturating_add(i128::from(p.duration_frames));
            diffs.push(ConformClipDiff {
                clip_id: p.clip_id.clone(),
                master_uri: Some(master.master_uri.clone()),
                status: ConformMatchStatus::DriftOrMismatch,
                master_offset_frames: Some(offset),
                diagnostic: Some(format!(
                    "frame range [{offset_i128}, {end_i128}) exceeds master bounds [0, {})",
                    master.total_frames
                )),
            });
        } else {
            relinked_count += 1;
            diffs.push(ConformClipDiff {
                clip_id: p.clip_id.clone(),
                master_uri: Some(master.master_uri.clone()),
                status: ConformMatchStatus::FrameExactRelinked,
                master_offset_frames: Some(offset),
                diagnostic: None,
            });
        }
    }

    Ok(ProxyConformReport {
        all_frame_exact: mismatch_count == 0 && missing_count == 0,
        relinked_count,
        mismatch_count,
        missing_count,
        diffs,
    })
}
