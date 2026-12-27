// SPDX-License-Identifier: Apache-2.0

//! Milestone 36.3: Multi-Speaker Studio Shot Bridge, 9-Stage Approval Workflow
//! State Machine, Content-Addressed Restart-Safe Cache & Pre-Delivery Media QA Gate.

use serde::{Deserialize, Serialize};

use crate::error::{AutopilotError, AutopilotResult};
use crate::multi_roll_director::plan_multi_roll;
use crate::multi_roll_types::{
    MultiRollDirectorPlan, MultiRollRequest, RollCutStyle, RollKind, RollLayoutMode,
    RollPacingPreset, RollPlacement, RollScriptBeat,
};
use crate::short_blueprint_bridge::PrototypeWindowSlice;
use crate::word_sync_warp::BoundActionCue;

const FNV1A_64_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_64_PRIME: u64 = 0x0000_0100_0000_01b3;
const REQUIRED_WIDTH: u32 = 1080;
const REQUIRED_HEIGHT: u32 = 1920;
const MIN_LUFS: f32 = -16.0;
const MAX_LUFS: f32 = -12.0;
const MAX_TRUE_PEAK_DBTP: f32 = -1.5;
const DARK_FRAME_LUMA_THRESHOLD: f32 = 25.0;
const BRIGHTNESS_SPIKE_DELTA_THRESHOLD: f32 = 28.0;

/// Vertical 9:16 studio visual bridge layout preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StudioBridgeLayout {
    ToonVertical9x16,
    TechHorrorVertical9x16,
    FolkArtParallax9x16,
}

/// Single shot input emitted by the multi-speaker studio storyboard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShotBridgeInput {
    pub shot_index: usize,
    pub start_ms: u64,
    pub end_ms: u64,
    pub speaker_id: String,
    pub caption_text: String,
    pub tension_0_to_1: f32,
    pub is_clue_insert: bool,
    pub sfx_cues: Vec<String>,
    pub ghost_voice_active: bool,
    pub silence_drop_ms: u64,
}

/// BGM ducking envelope specification applied around spoken shots and SFX cues.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DuckingEnvelopeSpec {
    pub duck_db: f32,
    pub pre_roll_ms: u64,
    pub release_ms: u64,
}

impl Default for DuckingEnvelopeSpec {
    fn default() -> Self {
        Self { duck_db: -10.0, pre_roll_ms: 150, release_ms: 350 }
    }
}

/// Input payload for [`lower_studio_shots_to_multi_roll`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioBridgeRequest {
    pub title: String,
    pub total_duration_ms: u64,
    pub layout: StudioBridgeLayout,
    pub shots: Vec<ShotBridgeInput>,
    pub bound_cues: Vec<BoundActionCue>,
    pub prototype_preview_ms: u64,
    pub ducking: DuckingEnvelopeSpec,
}

/// Compiled multi-roll plan paired with studio-specific telemetry and ducking metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioMultiRollBundle {
    pub multi_roll_plan: MultiRollDirectorPlan,
    pub prototype_slice: PrototypeWindowSlice,
    pub speaker_switch_count: usize,
    pub s_roll_sfx_count: usize,
    pub ducking: DuckingEnvelopeSpec,
}

fn s_roll(id: String, start_ms: u64, end_ms: u64, trigger: &str, sfx_cue: String, duck_db: f32) -> RollPlacement {
    let (cut_style, audio_offset_ms) = if trigger == "ghost_voice" {
        (RollCutStyle::JCut, -120)
    } else {
        (RollCutStyle::HardCut, 0)
    };
    RollPlacement {
        id, roll_kind: RollKind::SRoll, track_index: RollKind::SRoll.track_index(),
        start_ms, end_ms, layout_mode: RollLayoutMode::AudioBed, cut_style,
        audio_offset_ms, trigger_keyword: trigger.to_owned(),
        visual_prompt: String::new(), sfx_cue, duck_bgm_db: duck_db,
    }
}

/// Lowers multi-speaker studio shots into a [`MultiRollDirectorPlan`] while preserving
/// per-shot speakers, counting speaker switches, and mapping clue inserts, SFX cues,
/// ghost-voice layers, and silence drops onto the C/S-Roll lanes.
pub fn lower_studio_shots_to_multi_roll(
    req: &StudioBridgeRequest,
) -> AutopilotResult<StudioMultiRollBundle> {
    if req.title.trim().is_empty() {
        return Err(AutopilotError::InvalidJobSpec { reason: "studio bridge title cannot be empty" });
    }
    if req.shots.is_empty() {
        return Err(AutopilotError::InvalidJobSpec { reason: "studio bridge shots cannot be empty" });
    }
    if req.total_duration_ms == 0 {
        return Err(AutopilotError::InvalidJobSpec { reason: "studio bridge total_duration_ms must be > 0" });
    }
    if !req.ducking.duck_db.is_finite() || req.ducking.duck_db > 0.0 {
        return Err(AutopilotError::InvalidJobSpec { reason: "ducking duck_db must be finite and <= 0.0" });
    }

    let mut roll_beats = Vec::with_capacity(req.shots.len());
    let mut speaker_switch_count = 0usize;
    let mut prev_speaker: Option<&str> = None;

    for shot in &req.shots {
        if shot.speaker_id.trim().is_empty() {
            return Err(AutopilotError::InvalidJobSpec { reason: "studio shot speaker_id cannot be empty" });
        }
        if shot.caption_text.trim().is_empty() {
            return Err(AutopilotError::InvalidJobSpec { reason: "studio shot caption_text cannot be empty" });
        }
        if shot.end_ms <= shot.start_ms {
            return Err(AutopilotError::InvalidJobSpec { reason: "studio shot end_ms must be > start_ms" });
        }
        if !shot.tension_0_to_1.is_finite() || !(0.0..=1.0).contains(&shot.tension_0_to_1) {
            return Err(AutopilotError::InvalidJobSpec { reason: "studio shot tension_0_to_1 must be within 0.0..=1.0" });
        }
        if prev_speaker.is_some_and(|prev| prev != shot.speaker_id) {
            speaker_switch_count += 1;
        }
        prev_speaker = Some(shot.speaker_id.as_str());
        roll_beats.push(RollScriptBeat {
            start_ms: shot.start_ms, end_ms: shot.end_ms,
            text: shot.caption_text.clone(), speaker_id: shot.speaker_id.clone(),
        });
    }

    let has_talking_head_a_roll = matches!(
        req.layout,
        StudioBridgeLayout::ToonVertical9x16 | StudioBridgeLayout::TechHorrorVertical9x16
    );
    let mut multi_roll_plan = plan_multi_roll(&MultiRollRequest {
        title: req.title.clone(), preset: RollPacingPreset::ViralShort,
        total_duration_ms: req.total_duration_ms, cadence_ms: None,
        has_talking_head_a_roll, enable_jl_cuts: true, enable_s_roll_sfx: true, beats: roll_beats,
    })?;

    for shot in &req.shots {
        if shot.is_clue_insert {
            multi_roll_plan.placements.push(RollPlacement {
                id: format!("studio_clue_{:02}", shot.shot_index),
                roll_kind: RollKind::CRoll, track_index: RollKind::CRoll.track_index(),
                start_ms: shot.start_ms, end_ms: shot.end_ms,
                layout_mode: RollLayoutMode::PipCorner, cut_style: RollCutStyle::MatchCut,
                audio_offset_ms: 0, trigger_keyword: "clue_insert".to_owned(),
                visual_prompt: format!("clue insert [{}]: {}", shot.speaker_id, shot.caption_text),
                sfx_cue: "clue_sting".to_owned(), duck_bgm_db: req.ducking.duck_db,
            });
        }
        for (cue_idx, sfx) in shot.sfx_cues.iter().enumerate() {
            let trimmed = sfx.trim();
            if !trimmed.is_empty() {
                let id = format!("studio_sfx_{:02}_{cue_idx:02}", shot.shot_index);
                multi_roll_plan.placements.push(s_roll(id, shot.start_ms, shot.end_ms, "studio_sfx", trimmed.to_owned(), req.ducking.duck_db));
            }
        }
        if shot.ghost_voice_active {
            let id = format!("studio_ghost_{:02}", shot.shot_index);
            multi_roll_plan.placements.push(s_roll(id, shot.start_ms, shot.end_ms, "ghost_voice", "ghost_voice_layer".to_owned(), req.ducking.duck_db));
        }
        if shot.silence_drop_ms > 0 {
            let drop_start = shot.end_ms.saturating_sub(shot.silence_drop_ms).max(shot.start_ms);
            let id = format!("studio_silence_{:02}", shot.shot_index);
            let cue = format!("silence_drop_{}ms", shot.silence_drop_ms);
            multi_roll_plan.placements.push(s_roll(id, drop_start, shot.end_ms, "silence_drop", cue, -18.0));
        }
    }

    let s_roll_sfx_count = multi_roll_plan.placements.iter().filter(|p| p.roll_kind == RollKind::SRoll).count();
    multi_roll_plan.stats.s_roll_cue_count = s_roll_sfx_count;

    let raw_preview_ms = if req.prototype_preview_ms == 0 { 5_000 } else { req.prototype_preview_ms };
    let preview_ms = raw_preview_ms.clamp(5_000, 10_000).min(req.total_duration_ms);
    let clip_count = multi_roll_plan.placements.iter().filter(|p| p.start_ms < preview_ms && p.end_ms > 0).count();
    let has_visual_clip = multi_roll_plan
        .placements
        .iter()
        .any(|p| p.roll_kind != RollKind::SRoll && p.start_ms < preview_ms && p.end_ms > 0);
    let cue_count = req.bound_cues.iter().filter(|c| c.time_ms < preview_ms).count();
    let has_hook_beat = req.shots.first().is_some_and(|s| s.start_ms == 0 && s.end_ms > 0);

    Ok(StudioMultiRollBundle {
        multi_roll_plan,
        prototype_slice: PrototypeWindowSlice {
            preview_ms,
            clip_count,
            cue_count,
            passes_hook_coverage: has_visual_clip && has_hook_beat,
        },
        speaker_switch_count,
        s_roll_sfx_count,
        ducking: req.ducking,
    })
}

/// Nine sequential production stages for an approval-gated studio job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StudioWorkflowStage {
    Init,
    ResearchVerified,
    ScriptApproved,
    StyleSelected,
    StoryboardApproved,
    Built,
    ReviewPassed,
    MixedAndRendered,
    Delivered,
}

/// Advances the studio workflow strictly one step (`+1`), enforcing human approval and QA gates.
pub fn advance_studio_stage(
    current: StudioWorkflowStage,
    target: StudioWorkflowStage,
    user_approved: bool,
    qa_passed: bool,
) -> AutopilotResult<StudioWorkflowStage> {
    if (target as u8) != (current as u8).saturating_add(1) {
        return Err(AutopilotError::InvalidStageTransition {
            reason: "studio workflow stages must advance strictly sequentially (+1)",
        });
    }
    let needs_approval = matches!(
        target,
        StudioWorkflowStage::ScriptApproved
            | StudioWorkflowStage::StyleSelected
            | StudioWorkflowStage::StoryboardApproved
    );
    if needs_approval && !user_approved {
        return Err(AutopilotError::InvalidStageTransition {
            reason: "target studio stage requires explicit user approval",
        });
    }
    let needs_qa = matches!(target, StudioWorkflowStage::ReviewPassed | StudioWorkflowStage::MixedAndRendered);
    if needs_qa && !qa_passed {
        return Err(AutopilotError::InvalidStageTransition {
            reason: "target studio stage requires passing QA gate",
        });
    }
    Ok(target)
}

/// Deterministic manifest describing a content-addressed frame render cache.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderCacheManifest {
    pub spec_digest_hex: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub total_frames: u64,
}

fn fnv1a_update(hash: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *hash ^= u64::from(b);
        *hash = hash.wrapping_mul(FNV1A_64_PRIME);
    }
}

/// Computes a deterministic FNV-1a 64-bit hex manifest stamp for restart-safe caching.
pub fn compute_render_cache_stamp(
    spec_payload: &str,
    width: u32,
    height: u32,
    fps: u32,
    total_frames: u64,
) -> AutopilotResult<RenderCacheManifest> {
    if spec_payload.trim().is_empty() {
        return Err(AutopilotError::InvalidJobSpec { reason: "render cache spec_payload cannot be empty" });
    }
    if width == 0 || height == 0 || fps == 0 || total_frames == 0 {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "render cache dimensions, fps, and total_frames must be > 0",
        });
    }
    let mut hash = FNV1A_64_OFFSET_BASIS;
    fnv1a_update(&mut hash, spec_payload.as_bytes());
    fnv1a_update(&mut hash, &width.to_le_bytes());
    fnv1a_update(&mut hash, &height.to_le_bytes());
    fnv1a_update(&mut hash, &fps.to_le_bytes());
    fnv1a_update(&mut hash, &total_frames.to_le_bytes());
    Ok(RenderCacheManifest { spec_digest_hex: format!("{hash:016x}"), width, height, fps, total_frames })
}

/// Returns `true` only when an existing frame cache manifest matches the current build.
#[must_use]
pub fn can_resume_frame_cache(existing: &RenderCacheManifest, current: &RenderCacheManifest) -> bool {
    existing == current
}

/// Input metrics for the automated pre-delivery media QA gate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MediaQaInput {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub duration_ms: u64,
    pub actual_frames: u64,
    pub integrated_lufs: f32,
    pub true_peak_dbtp: f32,
    pub frame_mean_luma: Vec<f32>,
    pub allow_flash_frames: Vec<usize>,
}

/// Report emitted by [`evaluate_media_qa_gate`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaQaReport {
    pub passed: bool,
    pub dark_frame_indices: Vec<usize>,
    pub brightness_spike_indices: Vec<usize>,
    pub violations: Vec<String>,
}

/// Evaluates resolution, frame-count drift, loudness, true peak, dark frames, and brightness spikes.
pub fn evaluate_media_qa_gate(input: &MediaQaInput) -> AutopilotResult<MediaQaReport> {
    if input.fps == 0 || input.duration_ms == 0 {
        return Err(AutopilotError::InvalidJobSpec { reason: "media QA fps and duration_ms must be > 0" });
    }
    let mut violations = Vec::new();
    if input.width != REQUIRED_WIDTH || input.height != REQUIRED_HEIGHT {
        violations.push(format!("resolution {}x{} != {}x{}", input.width, input.height, REQUIRED_WIDTH, REQUIRED_HEIGHT));
    }
    let expected_frames = ((input.duration_ms as f64) * (input.fps as f64) / 1000.0).round() as u64;
    if input.actual_frames.abs_diff(expected_frames) > 1 {
        violations.push(format!("frame count mismatch: actual {} vs expected {}", input.actual_frames, expected_frames));
    }
    if !input.integrated_lufs.is_finite() || !(MIN_LUFS..=MAX_LUFS).contains(&input.integrated_lufs) {
        violations.push(format!("integrated loudness {:.2} LUFS outside [{MIN_LUFS:.1}, {MAX_LUFS:.1}]", input.integrated_lufs));
    }
    if !input.true_peak_dbtp.is_finite() || input.true_peak_dbtp > MAX_TRUE_PEAK_DBTP {
        violations.push(format!("true peak {:.2} dBTP exceeds {MAX_TRUE_PEAK_DBTP:.1}", input.true_peak_dbtp));
    }
    let dark_frame_indices: Vec<usize> = input
        .frame_mean_luma
        .iter()
        .enumerate()
        .filter(|(_, luma)| !luma.is_finite() || **luma < DARK_FRAME_LUMA_THRESHOLD)
        .map(|(idx, _)| idx)
        .collect();
    if !dark_frame_indices.is_empty() {
        violations.push(format!("detected {} dark frame(s) below luma {DARK_FRAME_LUMA_THRESHOLD:.1}", dark_frame_indices.len()));
    }
    let mut brightness_spike_indices = Vec::new();
    for idx in 1..input.frame_mean_luma.len().saturating_sub(1) {
        let (prev, curr, next) = (input.frame_mean_luma[idx - 1], input.frame_mean_luma[idx], input.frame_mean_luma[idx + 1]);
        if (curr - prev) > BRIGHTNESS_SPIKE_DELTA_THRESHOLD
            && (curr - next) > BRIGHTNESS_SPIKE_DELTA_THRESHOLD
            && !input.allow_flash_frames.contains(&idx)
        {
            brightness_spike_indices.push(idx);
        }
    }
    if !brightness_spike_indices.is_empty() {
        violations.push(format!("detected {} unapproved brightness spike frame(s)", brightness_spike_indices.len()));
    }
    Ok(MediaQaReport { passed: violations.is_empty(), dark_frame_indices, brightness_spike_indices, violations })
}
