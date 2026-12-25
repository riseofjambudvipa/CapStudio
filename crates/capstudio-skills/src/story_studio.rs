// SPDX-License-Identifier: Apache-2.0

//! Faceless Story & Genre AI Skill Studio blueprint compiler.
//!
//! Compiles a [`StoryBlueprintRequest`] into a deterministic [`StoryBlueprint`] containing
//! contiguous Room/Set + Puppet scene beats and paired `SKILL.md` / `Motion.md` specifications
//! compatible with [`parse_skill_markdown`].

use serde::{Deserialize, Serialize};

use crate::error::{SkillsError, SkillsResult};
use crate::markdown_loader::{SkillDocumentKind, parse_skill_markdown, validate_skill_id};

/// Minimum allowed story blueprint duration in milliseconds (10 seconds).
pub const MIN_STORY_DURATION_MS: u64 = 10_000;
/// Maximum allowed story blueprint duration in milliseconds (30 minutes).
pub const MAX_STORY_DURATION_MS: u64 = 1_800_000;
/// Minimum allowed scene count per story blueprint.
pub const MIN_SCENE_COUNT: usize = 3;
/// Maximum allowed scene count per story blueprint.
pub const MAX_SCENE_COUNT: usize = 24;

/// Supported faceless story genres with curated sets, rigs, pacing, and ambience.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StoryGenre {
    /// Atmospheric suspense and horror storytelling.
    Horror,
    /// Investigative or historical documentary narration.
    Documentary,
    /// Visual educational explainer with clear progression.
    Explainer,
    /// Uplifting motivational narrative and call to action.
    Motivation,
    /// Warm, playful children's story with gentle pacing.
    KidsStory,
}

impl StoryGenre {
    /// Returns the canonical lowercase kebab-case slug for this genre.
    pub fn slug(&self) -> &'static str {
        match self {
            Self::Horror => "horror",
            Self::Documentary => "documentary",
            Self::Explainer => "explainer",
            Self::Motivation => "motivation",
            Self::KidsStory => "kids-story",
        }
    }

    /// Parses a canonical genre slug (case-insensitive) into a [`StoryGenre`].
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug.trim().to_ascii_lowercase().as_str() {
            "horror" => Some(Self::Horror),
            "documentary" => Some(Self::Documentary),
            "explainer" => Some(Self::Explainer),
            "motivation" => Some(Self::Motivation),
            "kids-story" => Some(Self::KidsStory),
            _ => None,
        }
    }

    /// Returns the default caption preset slug paired with this genre.
    pub fn default_caption_preset_slug(&self) -> &'static str {
        match self {
            Self::Horror => "horror-tremor",
            Self::Documentary => "doc-lower-third",
            Self::Explainer => "clean-kinetic",
            Self::Motivation => "bold-punch",
            Self::KidsStory => "storybook-pop",
        }
    }
}

/// Procedural camera movement directive applied to a scene beat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CameraMotionKind {
    /// Slow push-in zoom toward the focal subject.
    KenBurnsZoomIn,
    /// Gradual pull-out revealing the surrounding set.
    KenBurnsZoomOut,
    /// Horizontal pan moving left to right.
    PanLeftToRight,
    /// Horizontal pan moving right to left.
    PanRightToLeft,
    /// Subtle tilted creep for suspenseful beats.
    DutchTiltCreep,
    /// Steady locked-off frame for emphasis or dialogue.
    StaticHold,
}

/// Background ambience bed assigned to a scene beat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AmbienceCue {
    /// Low-frequency ominous sub-bass bed.
    SubBassDrone,
    /// Distant rain with occasional thunder rolls.
    RainThunder,
    /// Rhythmic muffled heartbeat pulse.
    HeartbeatPulse,
    /// Crisp mechanical typewriter ticking.
    TypewriterTick,
    /// Soft analog vinyl surface crackle.
    VinylCrackle,
    /// Warm sustained atmospheric pad.
    SoftPad,
    /// Bright melodic chime texture.
    PlayfulChime,
}

/// A single contiguous scene beat in a compiled [`StoryBlueprint`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StorySceneBeat {
    /// Zero-based sequential index of this beat.
    pub scene_index: usize,
    /// Narrative role label (e.g. `"Hook"`, `"Setup"`, `"Escalation"`).
    pub label: String,
    /// Procedural room or backdrop identifier.
    pub room_set: String,
    /// Procedural character or narrator puppet rig identifier.
    pub puppet_rig: String,
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds.
    pub end_ms: u64,
    /// Spoken narration copy for the beat.
    pub narration_text: String,
    /// Visual direction prompt describing composition and lighting.
    pub visual_prompt: String,
    /// Camera movement preset for the beat.
    pub camera_motion: CameraMotionKind,
    /// Normalized dramatic tension level in `0.0..=1.0`.
    pub tension_level: f32,
    /// Discrete sound-effect cue identifiers triggered during the beat.
    pub sfx_cues: Vec<String>,
    /// Continuous ambience bed cue for the beat.
    pub ambience: AmbienceCue,
}

/// Input specification for compiling a faceless story blueprint.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoryBlueprintRequest {
    /// Target story genre controlling sets, rigs, pacing, and tone.
    pub genre: StoryGenre,
    /// Human-readable story title.
    pub title: String,
    /// Core story premise woven into the generated scene beats.
    pub premise: String,
    /// Desired total timeline duration in milliseconds (`10_000..=1_800_000`).
    pub target_duration_ms: u64,
    /// Desired number of contiguous scenes (`3..=24`).
    pub scene_count: usize,
    /// BCP-47 language code for narration metadata (e.g. `"en"`, `"hi"`).
    pub language_code: String,
}

/// Compiled story studio blueprint with scene beats and validated markdown specs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoryBlueprint {
    /// Kebab-case skill identifier passing [`validate_skill_id`].
    pub skill_id: String,
    /// Genre used to compile this blueprint.
    pub genre: StoryGenre,
    /// Trimmed title of the story.
    pub title: String,
    /// Trimmed language code of the story.
    pub language_code: String,
    /// Exact total duration covered by [`Self::scenes`] in milliseconds.
    pub target_duration_ms: u64,
    /// Default caption preset slug for the story genre.
    pub default_caption_preset: String,
    /// Contiguous scene beats covering `[0, target_duration_ms]`.
    pub scenes: Vec<StorySceneBeat>,
    /// Validated `SKILL.md` document with YAML frontmatter.
    pub skill_markdown: String,
    /// Validated `Motion.md` document with YAML frontmatter.
    pub motion_markdown: String,
}

struct GenrePalette {
    room_sets: &'static [&'static str],
    puppet_rigs: &'static [&'static str],
    ambiences: &'static [AmbienceCue],
    cameras: &'static [CameraMotionKind],
    sfx: &'static [&'static str],
    lighting: &'static str,
    tension_range: (f32, f32),
}

fn palette_for(genre: StoryGenre) -> GenrePalette {
    match genre {
        StoryGenre::Horror => GenrePalette {
            room_sets: &["haunted_corridor", "candlelit_attic", "foggy_pine_woods", "basement_stairwell"],
            puppet_rigs: &["shadow_narrator", "silhouette_wanderer", "lantern_keeper", "window_figure"],
            ambiences: &[AmbienceCue::SubBassDrone, AmbienceCue::RainThunder, AmbienceCue::HeartbeatPulse],
            cameras: &[CameraMotionKind::DutchTiltCreep, CameraMotionKind::KenBurnsZoomIn, CameraMotionKind::PanRightToLeft, CameraMotionKind::StaticHold],
            sfx: &["floorboard_creak", "door_latch", "distant_whisper", "low_boom"],
            lighting: "chiaroscuro flicker, cold moonlight rim, heavy vignette",
            tension_range: (0.45, 0.98),
        },
        StoryGenre::Documentary => GenrePalette {
            room_sets: &["newsroom_desk", "archive_vault", "city_aerial_grid", "evidence_board"],
            puppet_rigs: &["doc_host", "archivist_silhouette", "field_correspondent"],
            ambiences: &[AmbienceCue::TypewriterTick, AmbienceCue::VinylCrackle, AmbienceCue::SoftPad],
            cameras: &[CameraMotionKind::PanLeftToRight, CameraMotionKind::KenBurnsZoomOut, CameraMotionKind::StaticHold, CameraMotionKind::KenBurnsZoomIn],
            sfx: &["camera_shutter", "paper_slide", "map_pin_drop", "reel_click"],
            lighting: "neutral tungsten key, crisp archival grain, high contrast",
            tension_range: (0.25, 0.72),
        },
        StoryGenre::Explainer => GenrePalette {
            room_sets: &["chalkboard_studio", "blueprint_canvas", "isometric_lab", "minimal_stage"],
            puppet_rigs: &["stick_explainer", "diagram_pointer", "host_bust"],
            ambiences: &[AmbienceCue::SoftPad, AmbienceCue::TypewriterTick],
            cameras: &[CameraMotionKind::StaticHold, CameraMotionKind::PanLeftToRight, CameraMotionKind::KenBurnsZoomIn, CameraMotionKind::KenBurnsZoomOut],
            sfx: &["chalk_swipe", "ui_pop", "marker_tick", "chime_ping"],
            lighting: "even softbox studio, clean pastel accents, crisp outlines",
            tension_range: (0.15, 0.55),
        },
        StoryGenre::Motivation => GenrePalette {
            room_sets: &["sunrise_ridge", "minimal_desk_dawn", "running_track_mist", "empty_amphitheater"],
            puppet_rigs: &["silhouette_climber", "coach_narrator", "horizon_walker"],
            ambiences: &[AmbienceCue::SoftPad, AmbienceCue::HeartbeatPulse],
            cameras: &[CameraMotionKind::KenBurnsZoomIn, CameraMotionKind::PanLeftToRight, CameraMotionKind::KenBurnsZoomOut],
            sfx: &["riser_swell", "footstep_echo", "breath_inhale", "warm_hit"],
            lighting: "golden-hour backlight, dramatic lens haze, rising contrast",
            tension_range: (0.30, 0.88),
        },
        StoryGenre::KidsStory => GenrePalette {
            room_sets: &["storybook_meadow", "cozy_treehouse", "starlight_pond", "lantern_village"],
            puppet_rigs: &["friendly_owl", "curious_fox", "sleepy_bear", "tiny_firefly"],
            ambiences: &[AmbienceCue::PlayfulChime, AmbienceCue::SoftPad],
            cameras: &[CameraMotionKind::PanLeftToRight, CameraMotionKind::KenBurnsZoomOut, CameraMotionKind::StaticHold, CameraMotionKind::PanRightToLeft],
            sfx: &["bell_twinkle", "leaf_rustle", "giggle_pop", "harp_gliss"],
            lighting: "warm watercolor glow, soft rounded shadows, inviting palette",
            tension_range: (0.10, 0.45),
        },
    }
}

fn validate_request(req: &StoryBlueprintRequest) -> SkillsResult<()> {
    if req.title.trim().is_empty() {
        return Err(SkillsError::MissingField { field: "title" });
    }
    if req.premise.trim().is_empty() {
        return Err(SkillsError::MissingField { field: "premise" });
    }
    if req.language_code.trim().is_empty() {
        return Err(SkillsError::MissingField {
            field: "language_code",
        });
    }
    if !(MIN_STORY_DURATION_MS..=MAX_STORY_DURATION_MS).contains(&req.target_duration_ms) {
        return Err(SkillsError::InvalidFrontmatter {
            reason: "target_duration_ms must be within 10_000..=1_800_000",
        });
    }
    if !(MIN_SCENE_COUNT..=MAX_SCENE_COUNT).contains(&req.scene_count) {
        return Err(SkillsError::InvalidFrontmatter {
            reason: "scene_count must be within 3..=24",
        });
    }
    Ok(())
}

fn build_skill_id(genre: StoryGenre, title: &str) -> SkillsResult<String> {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !slug.is_empty() {
            slug.push('-');
            last_dash = true;
        }
    }
    let cleaned = slug.trim_matches('-');
    let base = if cleaned.is_empty() { "story" } else { cleaned };
    // Reserve room for "-motion" suffix so both SKILL.md and Motion.md stay <= 64 chars.
    let prefix = genre.slug();
    let max_total = 56_usize;
    let combined = format!("{prefix}-{base}");
    let trimmed = if combined.len() > max_total {
        combined[..max_total].trim_end_matches('-').to_owned()
    } else {
        combined
    };
    validate_skill_id(&trimmed)?;
    Ok(trimmed)
}

fn arc_label_and_progress(scene_index: usize, scene_count: usize) -> (&'static str, f32) {
    let last = scene_count.saturating_sub(1);
    if scene_index == 0 {
        ("Hook", 0.15)
    } else if scene_index == last {
        ("Resolution/CTA", 0.25)
    } else {
        let ratio = scene_index as f32 / last as f32;
        if ratio < 0.35 {
            ("Setup", 0.35)
        } else if ratio < 0.70 {
            ("Escalation", 0.65 + (ratio - 0.35) * 0.6)
        } else {
            ("Climax/Twist", 1.0)
        }
    }
}

fn sanitize_frontmatter_value(raw: &str) -> String {
    raw.replace(['\r', '\n'], " ").trim().to_owned()
}

fn build_skill_markdown(
    skill_id: &str,
    req: &StoryBlueprintRequest,
    scenes: &[StorySceneBeat],
) -> String {
    let description = sanitize_frontmatter_value(&format!(
        "Faceless {} story skill for '{}' ({})",
        req.genre.slug(),
        req.title.trim(),
        req.language_code.trim()
    ));
    let mut out = format!(
        "---\nname: {skill_id}\ndescription: {description}\nlicense: Apache-2.0\ngenre: {}\nscenes: {}\n---\n# {}\n\nPremise: {}\n\n## Scene Beats\n",
        req.genre.slug(),
        scenes.len(),
        req.title.trim(),
        req.premise.trim(),
    );
    for beat in scenes {
        out.push_str(&format!(
            "- [{}..{} ms] {} ({} / {}): {}\n",
            beat.start_ms,
            beat.end_ms,
            beat.label,
            beat.room_set,
            beat.puppet_rig,
            beat.narration_text
        ));
    }
    out
}

fn build_motion_markdown(
    skill_id: &str,
    req: &StoryBlueprintRequest,
    scenes: &[StorySceneBeat],
) -> String {
    let motion_id = format!("{skill_id}-motion");
    let description = sanitize_frontmatter_value(&format!(
        "Camera, ambience, and puppet motion rules for {} story '{}'",
        req.genre.slug(),
        req.title.trim()
    ));
    let mut out = format!(
        "---\nname: {motion_id}\ndescription: {description}\nlicense: Apache-2.0\ngenre: {}\nscenes: {}\n---\n# Motion Spec: {}\n\nCaption preset: `{}`\n\n## Per-Scene Directives\n",
        req.genre.slug(),
        scenes.len(),
        req.title.trim(),
        req.genre.default_caption_preset_slug(),
    );
    for beat in scenes {
        out.push_str(&format!(
            "- Scene {} ({}): camera={:?}, ambience={:?}, tension={:.2}, sfx={}\n",
            beat.scene_index,
            beat.label,
            beat.camera_motion,
            beat.ambience,
            beat.tension_level,
            beat.sfx_cues.join(", ")
        ));
    }
    out
}

/// Compiles a [`StoryBlueprintRequest`] into a deterministic [`StoryBlueprint`].
///
/// Guarantees contiguous scene timing covering `[0, target_duration_ms]`, valid kebab-case
/// skill identifiers, and `SKILL.md` / `Motion.md` outputs verified by [`parse_skill_markdown`].
pub fn compile_story_blueprint(req: &StoryBlueprintRequest) -> SkillsResult<StoryBlueprint> {
    validate_request(req)?;
    let skill_id = build_skill_id(req.genre, &req.title)?;
    let palette = palette_for(req.genre);
    let count = req.scene_count;
    let base_dur = req.target_duration_ms / count as u64;
    let remainder = req.target_duration_ms % count as u64;

    let mut scenes = Vec::with_capacity(count);
    let mut cursor_ms = 0_u64;
    let (min_t, max_t) = palette.tension_range;

    for i in 0..count {
        let extra = u64::from((i as u64) < remainder);
        let end_ms = if i + 1 == count {
            req.target_duration_ms
        } else {
            cursor_ms + base_dur + extra
        };
        let (label, norm) = arc_label_and_progress(i, count);
        let tension_level = (min_t + (max_t - min_t) * norm).clamp(0.0, 1.0);
        let room_set = palette.room_sets[i % palette.room_sets.len()];
        let puppet_rig = palette.puppet_rigs[i % palette.puppet_rigs.len()];
        let camera_motion = palette.cameras[i % palette.cameras.len()];
        let ambience = palette.ambiences[i % palette.ambiences.len()];
        let sfx = palette.sfx[i % palette.sfx.len()];

        scenes.push(StorySceneBeat {
            scene_index: i,
            label: label.to_owned(),
            room_set: room_set.to_owned(),
            puppet_rig: puppet_rig.to_owned(),
            start_ms: cursor_ms,
            end_ms,
            narration_text: format!(
                "[{}] {} — beat {} of {}: {}",
                req.language_code.trim(),
                label,
                i + 1,
                count,
                req.premise.trim()
            ),
            visual_prompt: format!(
                "Set: {room_set}, Puppet: {puppet_rig}, Lighting: {}, Genre: {}",
                palette.lighting,
                req.genre.slug()
            ),
            camera_motion,
            tension_level,
            sfx_cues: vec![sfx.to_owned()],
            ambience,
        });
        cursor_ms = end_ms;
    }

    let skill_markdown = build_skill_markdown(&skill_id, req, &scenes);
    let motion_markdown = build_motion_markdown(&skill_id, req, &scenes);
    // Self-verify emitted specifications with the canonical frontmatter parser.
    parse_skill_markdown(&skill_markdown, SkillDocumentKind::Skill)?;
    parse_skill_markdown(&motion_markdown, SkillDocumentKind::Motion)?;

    Ok(StoryBlueprint {
        skill_id,
        genre: req.genre,
        title: req.title.trim().to_owned(),
        language_code: req.language_code.trim().to_owned(),
        target_duration_ms: req.target_duration_ms,
        default_caption_preset: req.genre.default_caption_preset_slug().to_owned(),
        scenes,
        skill_markdown,
        motion_markdown,
    })
}
