// SPDX-License-Identifier: Apache-2.0

//! Types, presets, and constants for the Multi-Roll Director Engine (`M29.1`).

use serde::{Deserialize, Serialize};

/// Maximum supported timeline duration (1 hour in milliseconds).
pub const MAX_MULTI_ROLL_DURATION_MS: u64 = 3_600_000;
/// Minimum pattern-interrupt cadence in milliseconds.
pub const MIN_ROLL_CADENCE_MS: u64 = 500;
/// Maximum pattern-interrupt cadence in milliseconds.
pub const MAX_ROLL_CADENCE_MS: u64 = 30_000;
/// Maximum number of transcript beats accepted per request.
pub const MAX_ROLL_BEATS: usize = 256;

/// Editorial roll lane classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RollKind {
    /// Primary narrative / talking-head / hero host or voiceover spine (Track V1 / A1).
    ARoll,
    /// Supplemental context footage / stock / AI cutaway overlay (Track V2).
    BRoll,
    /// Secondary camera angle / detail insert / reaction shot (Track V3).
    CRoll,
    /// Visual motion graphics, callouts, charts, lower-thirds, GIF/emoji overlays (Track V4).
    VRoll,
    /// Sound roll: SFX risers, whooshes, impacts, ambience & BGM ducking cues (Track A2/A3).
    SRoll,
}

impl RollKind {
    /// Canonical timeline track index for this roll lane.
    #[must_use]
    pub const fn track_index(self) -> u8 {
        match self {
            Self::ARoll => 1,
            Self::BRoll => 2,
            Self::CRoll => 3,
            Self::VRoll => 4,
            Self::SRoll => 5,
        }
    }
}

/// Editorial transition & audio/video overlap cut style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RollCutStyle {
    /// Straight frame-aligned cut.
    HardCut,
    /// Audio from the incoming roll starts before the video cut.
    JCut,
    /// Audio from the outgoing roll trails into the incoming video.
    LCut,
    /// Fast directional whip-pan pattern interrupt.
    WhipPan,
    /// Visual motion/shape match cut.
    MatchCut,
}

/// Visual framing / compositing layout for placed video/graphics rolls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RollLayoutMode {
    /// Full-frame replacement over the primary spine.
    FullFrame,
    /// 50/50 split-screen comparison (A-Roll + B/V-Roll).
    SplitScreen,
    /// Picture-in-picture corner inset over A-Roll.
    PipCorner,
    /// Transparent graphic/callout/lower-third overlay above video.
    OverlayHud,
    /// Audio-only sound-design lane.
    AudioBed,
}

/// High-level pacing & roll-mix preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RollPacingPreset {
    /// High-retention 9:16 Shorts/Reels/TikTok (fast B-Roll + V-Roll + J-Cut hooks).
    ViralShort,
    /// 16:9 YouTube documentary / essay (cinematic A/B/C-Roll + L-Cuts + S-Roll ambience).
    YouTubeDocumentary,
    /// Multi-cam interview/podcast (A-Roll host + C-Roll reaction switching + V-Roll lower-thirds).
    PodcastMultiCam,
    /// 100% faceless explainer/storytelling (continuous B-Roll + V-Roll infographics + S-Roll).
    FacelessExplainer,
}

impl RollPacingPreset {
    /// Default pattern-interrupt cadence in milliseconds for this preset.
    #[must_use]
    pub const fn default_cadence_ms(self) -> u64 {
        match self {
            Self::ViralShort => 2_800,
            Self::YouTubeDocumentary => 5_500,
            Self::PodcastMultiCam => 4_500,
            Self::FacelessExplainer => 3_500,
        }
    }

    /// Default aspect ratio label for this preset.
    #[must_use]
    pub const fn aspect_ratio(self) -> &'static str {
        match self {
            Self::ViralShort => "9:16",
            Self::YouTubeDocumentary | Self::PodcastMultiCam | Self::FacelessExplainer => "16:9",
        }
    }

    /// Empirical J-Cut lead (`< 0`) and L-Cut trail (`> 0`) offsets in ms for this preset.
    #[must_use]
    pub const fn jl_offsets_ms(self) -> (i32, i32) {
        match self {
            Self::ViralShort => (-250, 260),
            Self::YouTubeDocumentary => (-650, 750),
            Self::PodcastMultiCam => (-550, 600),
            Self::FacelessExplainer => (-320, 350),
        }
    }
}

/// Input beat describing one spoken or narrative segment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RollScriptBeat {
    /// Beat start time in milliseconds.
    pub start_ms: u64,
    /// Beat end time in milliseconds (strictly greater than `start_ms`).
    pub end_ms: u64,
    /// Spoken line or narrative cue text.
    pub text: String,
    /// Optional speaker identifier (e.g., `"host"`, `"guest"`, `"narrator"`).
    pub speaker_id: String,
}

/// Request payload for `plan_multi_roll`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultiRollRequest {
    /// Project or video title.
    pub title: String,
    /// Target pacing preset.
    pub preset: RollPacingPreset,
    /// Total timeline duration in milliseconds.
    pub total_duration_ms: u64,
    /// Optional custom pattern-interrupt cadence in ms (falls back to preset default when `None`).
    pub cadence_ms: Option<u64>,
    /// Whether to include talking-head A-Roll spine (false for 100% faceless cuts).
    pub has_talking_head_a_roll: bool,
    /// Whether to synthesize J-Cuts & L-Cuts across roll boundaries.
    pub enable_jl_cuts: bool,
    /// Whether to synthesize S-Roll SFX/ambience + BGM auto-duck cues.
    pub enable_s_roll_sfx: bool,
    /// Ordered script/transcript beats driving keyword-aware roll decisions.
    pub beats: Vec<RollScriptBeat>,
}

/// Single deterministic placement on an A/B/C/V/S roll lane.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RollPlacement {
    /// Deterministic placement identifier (e.g., `"broll_01"`).
    pub id: String,
    /// Assigned roll lane.
    pub roll_kind: RollKind,
    /// Canonical timeline track index (`1..=5`).
    pub track_index: u8,
    /// Placement start timestamp in milliseconds.
    pub start_ms: u64,
    /// Placement end timestamp in milliseconds.
    pub end_ms: u64,
    /// Compositing layout mode.
    pub layout_mode: RollLayoutMode,
    /// Entry cut style.
    pub cut_style: RollCutStyle,
    /// Signed audio lead (`< 0` for J-Cut) or trail (`> 0` for L-Cut) in milliseconds.
    pub audio_offset_ms: i32,
    /// Matched keyword or beat trigger that caused this placement.
    pub trigger_keyword: String,
    /// Actionable visual/stock/motion-graphic prompt for offline or local asset lookup.
    pub visual_prompt: String,
    /// Optional SFX/ambience cue associated with this roll change.
    pub sfx_cue: String,
    /// Recommended BGM ducking level in dB (`-18.0..=0.0`).
    pub duck_bgm_db: f32,
}

/// Coverage & pacing telemetry for a compiled multi-roll timeline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MultiRollCoverageStats {
    pub a_roll_pct: f32,
    pub b_roll_pct: f32,
    pub c_roll_pct: f32,
    pub v_roll_pct: f32,
    pub s_roll_cue_count: usize,
    pub j_cut_count: usize,
    pub l_cut_count: usize,
    pub pattern_interrupt_avg_ms: u64,
    pub retention_score_0_100: u8,
}

/// Complete compiled Multi-Roll Director Plan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MultiRollDirectorPlan {
    pub title: String,
    pub preset: RollPacingPreset,
    pub aspect_ratio: String,
    pub total_duration_ms: u64,
    pub effective_cadence_ms: u64,
    pub placements: Vec<RollPlacement>,
    pub stats: MultiRollCoverageStats,
}
