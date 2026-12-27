// SPDX-License-Identifier: Apache-2.0

//! Clean-room DTO bridge lowering Viral Short Story beats into a compiled
//! [`MultiRollDirectorPlan`] paired with a [`PrototypeWindowSlice`] (`M35.3`).

use serde::{Deserialize, Serialize};

use crate::error::{AutopilotError, AutopilotResult};
use crate::multi_roll_director::plan_multi_roll;
use crate::multi_roll_types::{
    MultiRollDirectorPlan, MultiRollRequest, RollKind, RollLayoutMode, RollPacingPreset,
    RollScriptBeat,
};
use crate::word_sync_warp::BoundActionCue;

/// High-level vertical short visual layout preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShortLayoutMode {
    /// Full-bleed vertical 3D/host/scene framing.
    Full3DVertical,
    /// Split-screen short with gameplay or secondary loop anchored at bottom.
    GameplaySplitBottom,
    /// Faceless kinetic-typography / motion-graphic explainer layout.
    ExplainerKinetic,
}

/// Single narrative beat from a Viral Short Story blueprint.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShortBeatInput {
    /// Human-readable beat label (e.g., `"hook"`, `"escalation"`, `"payoff"`).
    pub label: String,
    /// Beat start timestamp in milliseconds.
    pub start_ms: u64,
    /// Beat end timestamp in milliseconds (`> start_ms`).
    pub end_ms: u64,
    /// Spoken narration line for this beat.
    pub narration: String,
    /// Normalized dramatic tension score in `0.0..=1.0`.
    pub tension_0_to_1: f32,
    /// Optional visual direction prompt.
    pub visual_cue: Option<String>,
    /// Optional sound-effect cue prompt.
    pub sfx_cue: Option<String>,
}

/// Input payload for [`lower_short_blueprint_to_multi_roll`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShortToMultiRollRequest {
    /// Short project title.
    pub title: String,
    /// Target vertical layout mode.
    pub layout: ShortLayoutMode,
    /// Total short duration in milliseconds.
    pub total_duration_ms: u64,
    /// Ordered short story beats.
    pub beats: Vec<ShortBeatInput>,
    /// Pre-bound word-level action/FX cues synchronized to the narration.
    pub bound_cues: Vec<BoundActionCue>,
    /// Prototype preview window length in milliseconds (typically `5_000` or `10_000`).
    pub prototype_preview_ms: u64,
}

/// Diagnostics for the leading prototype preview window (`[0, preview_ms)`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrototypeWindowSlice {
    /// Effective preview window length in milliseconds.
    pub preview_ms: u64,
    /// Number of multi-roll placements overlapping `[0, preview_ms)`.
    pub clip_count: usize,
    /// Number of bound word-level cues occurring within `[0, preview_ms)`.
    pub cue_count: usize,
    /// Whether at least one visual clip and an opening hook beat cover the preview window.
    pub passes_hook_coverage: bool,
}

/// Combined output bundle containing the compiled multi-roll plan and prototype slice metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShortMultiRollBundle {
    /// Compiled multi-roll director plan using [`RollPacingPreset::ViralShort`].
    pub multi_roll_plan: MultiRollDirectorPlan,
    /// Hook/opening prototype preview window diagnostics.
    pub prototype_slice: PrototypeWindowSlice,
    /// Average pattern-interrupt interval across the compiled timeline in milliseconds.
    pub pattern_interrupt_avg_ms: u64,
}

/// Lowers a Viral Short Story blueprint into a [`MultiRollDirectorPlan`] and computes
/// its leading [`PrototypeWindowSlice`] coverage metrics.
pub fn lower_short_blueprint_to_multi_roll(
    req: &ShortToMultiRollRequest,
) -> AutopilotResult<ShortMultiRollBundle> {
    if req.title.trim().is_empty() {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "short blueprint title cannot be empty",
        });
    }
    if req.beats.is_empty() {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "short blueprint beats cannot be empty",
        });
    }
    if req.total_duration_ms == 0 {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "short blueprint total_duration_ms must be > 0",
        });
    }

    let mut roll_beats = Vec::with_capacity(req.beats.len());
    for beat in &req.beats {
        if beat.narration.trim().is_empty() {
            return Err(AutopilotError::InvalidJobSpec {
                reason: "short beat narration cannot be empty",
            });
        }
        if !beat.tension_0_to_1.is_finite() || !(0.0..=1.0).contains(&beat.tension_0_to_1) {
            return Err(AutopilotError::InvalidJobSpec {
                reason: "short beat tension_0_to_1 must be within 0.0..=1.0",
            });
        }
        roll_beats.push(RollScriptBeat {
            start_ms: beat.start_ms,
            end_ms: beat.end_ms,
            text: beat.narration.clone(),
            speaker_id: "narrator".to_owned(),
        });
    }

    let has_talking_head_a_roll = matches!(
        req.layout,
        ShortLayoutMode::Full3DVertical | ShortLayoutMode::GameplaySplitBottom
    );
    let mr_request = MultiRollRequest {
        title: req.title.clone(),
        preset: RollPacingPreset::ViralShort,
        total_duration_ms: req.total_duration_ms,
        cadence_ms: None,
        has_talking_head_a_roll,
        enable_jl_cuts: true,
        enable_s_roll_sfx: true,
        beats: roll_beats,
    };

    let mut multi_roll_plan = plan_multi_roll(&mr_request)?;

    if req.layout == ShortLayoutMode::GameplaySplitBottom {
        for placement in &mut multi_roll_plan.placements {
            if placement.roll_kind != RollKind::SRoll {
                placement.layout_mode = RollLayoutMode::SplitScreen;
            }
        }
    }

    let raw_preview_ms = if req.prototype_preview_ms == 0 {
        5_000
    } else {
        req.prototype_preview_ms
    };
    let preview_ms = raw_preview_ms.clamp(5_000, 10_000).min(req.total_duration_ms);

    let clip_count = multi_roll_plan
        .placements
        .iter()
        .filter(|p| p.start_ms < preview_ms && p.end_ms > 0)
        .count();
    let has_visual_clip = multi_roll_plan
        .placements
        .iter()
        .any(|p| p.roll_kind != RollKind::SRoll && p.start_ms < preview_ms && p.end_ms > 0);
    let cue_count = req
        .bound_cues
        .iter()
        .filter(|c| c.time_ms < preview_ms)
        .count();
    let has_hook_beat = req
        .beats
        .first()
        .is_some_and(|b| b.start_ms == 0 && b.end_ms > 0);

    let pattern_interrupt_avg_ms = multi_roll_plan.stats.pattern_interrupt_avg_ms;
    let prototype_slice = PrototypeWindowSlice {
        preview_ms,
        clip_count,
        cue_count,
        passes_hook_coverage: has_visual_clip && has_hook_beat,
    };

    Ok(ShortMultiRollBundle {
        multi_roll_plan,
        prototype_slice,
        pattern_interrupt_avg_ms,
    })
}
