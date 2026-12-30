// SPDX-License-Identifier: Apache-2.0

//! Structured `Motion.md` directive parser and fail-closed validator.

use serde::{Deserialize, Serialize};

use crate::error::{SkillsError, SkillsResult};
use crate::markdown_loader::{ParsedSkillDocument, validate_permissive_license};

/// Maximum number of motion directives allowed in a single `Motion.md` spec.
pub const MAX_MOTION_DIRECTIVES: usize = 64;
/// Maximum allowed stagger delay in milliseconds between animated siblings.
pub const MAX_STAGGER_MS: u64 = 5_000;

/// Supported procedural motion curve presets for CapStudio choreography.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MotionPresetKind {
    /// Crisp, fast-settling damped spring for hooks and titles.
    SnappySpring,
    /// Playful overshoot pop for callouts, badges, and stickers.
    BouncyPop,
    /// Smooth low-energy settle for documentary or closing cards.
    GentleSettle,
    /// High-contrast reveal curve for twists and climax beats.
    DramaticReveal,
    /// Fast directional slide mimicking a camera whip transition.
    WhipSlide,
    /// Stepped character-by-character cadence for caption ticks.
    TypewriterTick,
}

impl MotionPresetKind {
    /// Returns the canonical lowercase kebab-case slug for this preset.
    pub fn slug(self) -> &'static str {
        match self {
            Self::SnappySpring => "snappy-spring",
            Self::BouncyPop => "bouncy-pop",
            Self::GentleSettle => "gentle-settle",
            Self::DramaticReveal => "dramatic-reveal",
            Self::WhipSlide => "whip-slide",
            Self::TypewriterTick => "typewriter-tick",
        }
    }

    /// Parses a preset slug (case-insensitive, kebab-case or snake_case).
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug.trim().to_ascii_lowercase().replace('_', "-").as_str() {
            "snappy-spring" => Some(Self::SnappySpring),
            "bouncy-pop" => Some(Self::BouncyPop),
            "gentle-settle" => Some(Self::GentleSettle),
            "dramatic-reveal" => Some(Self::DramaticReveal),
            "whip-slide" => Some(Self::WhipSlide),
            "typewriter-tick" => Some(Self::TypewriterTick),
            _ => None,
        }
    }

    /// Returns default `(stiffness, damping, mass)` spring parameters.
    pub fn default_spring(self) -> (f64, f64, f64) {
        match self {
            Self::SnappySpring => (320.0, 26.0, 1.0),
            Self::BouncyPop => (420.0, 18.0, 0.9),
            Self::GentleSettle => (140.0, 22.0, 1.2),
            Self::DramaticReveal => (220.0, 20.0, 1.3),
            Self::WhipSlide => (500.0, 32.0, 0.8),
            Self::TypewriterTick => (600.0, 40.0, 0.6),
        }
    }
}

/// Timing envelope for a single choreography directive.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ChoreographyTiming {
    /// Active entrance or emphasis duration in milliseconds.
    pub duration_ms: u64,
    /// Stagger delay between sequential child elements in milliseconds.
    pub stagger_ms: u64,
    /// Initial delay before starting the directive in milliseconds.
    pub delay_ms: u64,
    /// Exit transition duration in milliseconds.
    pub exit_duration_ms: u64,
    /// Anticipation recoil fraction in `0.0..=0.5`.
    pub anticipate_pct: f32,
}

/// Single parsed motion directive targeting a named composition slot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MotionDirective {
    /// Named layer or slot (e.g. `"hook-caption"`, `"hero-avatar"`).
    pub target_slot: String,
    /// Spring or easing preset governing the directive.
    pub preset: MotionPresetKind,
    /// Entrance animation identifier.
    pub enter: String,
    /// Exit animation identifier.
    pub exit: String,
    /// Choreography timing envelope.
    pub timing: ChoreographyTiming,
    /// Whether the target remains clamped inside platform safe zones.
    pub safe_zone_locked: bool,
    /// Optional sound-effect cue triggered alongside the animation.
    pub sfx_cue: Option<String>,
    /// Spring stiffness constant (must be finite and positive).
    pub stiffness: f64,
    /// Spring damping constant (must be finite and positive).
    pub damping: f64,
    /// Spring mass constant (must be finite and positive).
    pub mass: f64,
}

/// Fully parsed and validated `Motion.md` specification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParsedMotionSpec {
    /// Skill identifier copied from frontmatter `name`.
    pub skill_id: String,
    /// Hint frame rate (`1..=240`), defaulting to `30`.
    pub fps_hint: u32,
    /// Target aspect ratio string (e.g. `"9:16"`), defaulting to `"9:16"`.
    pub aspect_ratio: String,
    /// Ordered list of validated motion directives.
    pub directives: Vec<MotionDirective>,
}

/// Parses structured motion directives from a validated [`ParsedSkillDocument`].
pub fn parse_motion_spec(doc: &ParsedSkillDocument) -> SkillsResult<ParsedMotionSpec> {
    validate_permissive_license(&doc.license)?;
    let fps_hint = match doc.metadata.get("fps") {
        Some(raw) => raw.trim().parse::<u32>().map_err(|_| invalid("metadata 'fps' must be an integer"))?,
        None => 30,
    };
    let aspect_ratio = doc.metadata.get("aspect_ratio")
        .map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()).unwrap_or_else(|| "9:16".to_owned());

    let mut directives = Vec::new();
    for raw_line in doc.body_markdown.lines() {
        let trimmed = raw_line.trim();
        let cleaned = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")).unwrap_or(trimmed).trim();
        let payload = if let Some(rest) = strip_directive_prefix(cleaned) {
            rest.trim()
        } else if cleaned.contains('|') && (cleaned.contains("target=") || cleaned.contains("target_slot=")) {
            cleaned
        } else {
            continue;
        };
        if !payload.is_empty() {
            if directives.len() >= MAX_MOTION_DIRECTIVES {
                return Err(invalid("motion spec directive count must be within 1..=64"));
            }
            directives.push(parse_directive_line(payload)?);
        }
    }

    let spec = ParsedMotionSpec { skill_id: doc.name.clone(), fps_hint, aspect_ratio, directives };
    validate_motion_spec(&spec)?;
    Ok(spec)
}

/// Enforces fail-closed bounds on a [`ParsedMotionSpec`].
pub fn validate_motion_spec(spec: &ParsedMotionSpec) -> SkillsResult<()> {
    if spec.directives.is_empty() || spec.directives.len() > MAX_MOTION_DIRECTIVES {
        return Err(invalid("motion spec directive count must be within 1..=64"));
    }
    if spec.fps_hint == 0 || spec.fps_hint > 240 {
        return Err(invalid("motion spec fps_hint must be within 1..=240"));
    }
    if spec.aspect_ratio.trim().is_empty() {
        return Err(invalid("motion spec aspect_ratio must not be empty"));
    }
    for dir in &spec.directives {
        if dir.target_slot.trim().is_empty() {
            return Err(invalid("motion directive target_slot must not be empty"));
        }
        if !dir.stiffness.is_finite() || dir.stiffness <= 0.0
            || !dir.damping.is_finite() || dir.damping <= 0.0
            || !dir.mass.is_finite() || dir.mass <= 0.0
        {
            return Err(invalid("spring stiffness, damping, and mass must be finite and > 0"));
        }
        if dir.timing.duration_ms == 0 {
            return Err(invalid("motion directive duration_ms must be > 0"));
        }
        if dir.timing.stagger_ms > MAX_STAGGER_MS {
            return Err(invalid("motion directive stagger_ms exceeds MAX_STAGGER_MS"));
        }
        if !dir.timing.anticipate_pct.is_finite() || !(0.0..=0.5).contains(&dir.timing.anticipate_pct) {
            return Err(invalid("motion directive anticipate_pct must be within 0.0..=0.5"));
        }
    }
    Ok(())
}

fn invalid(reason: &'static str) -> SkillsError {
    SkillsError::InvalidFrontmatter { reason }
}

fn strip_directive_prefix(line: &str) -> Option<&str> {
    const PREFIX: &str = "directive:";
    line.get(..PREFIX.len()).filter(|h| h.eq_ignore_ascii_case(PREFIX)).and_then(|_| line.get(PREFIX.len()..))
}

fn parse_directive_line(payload: &str) -> SkillsResult<MotionDirective> {
    let (mut target_slot, mut preset) = (String::new(), MotionPresetKind::SnappySpring);
    let (mut enter, mut exit) = ("fade-up".to_owned(), "fade-out".to_owned());
    let mut timing = ChoreographyTiming {
        duration_ms: 420, stagger_ms: 60, delay_ms: 0, exit_duration_ms: 260, anticipate_pct: 0.1,
    };
    let (mut safe_zone_locked, mut sfx_cue) = (true, None);
    let (mut stiffness, mut damping, mut mass) = (None, None, None);

    for pair in payload.split('|').map(str::trim).filter(|s| !s.is_empty()) {
        let (key, val) = pair.split_once('=').ok_or_else(|| invalid("directive entries must be key=value pairs"))?;
        let v = val.trim();
        match key.trim().to_ascii_lowercase().as_str() {
            "target" | "target_slot" => target_slot = v.to_owned(),
            "preset" => preset = MotionPresetKind::from_slug(v).ok_or_else(|| invalid("unknown motion preset slug"))?,
            "enter" => enter = v.to_owned(),
            "exit" => exit = v.to_owned(),
            "duration_ms" => timing.duration_ms = v.parse().map_err(|_| invalid("duration_ms must be an integer"))?,
            "stagger_ms" => timing.stagger_ms = v.parse().map_err(|_| invalid("stagger_ms must be an integer"))?,
            "delay_ms" => timing.delay_ms = v.parse().map_err(|_| invalid("delay_ms must be an integer"))?,
            "exit_duration_ms" => timing.exit_duration_ms = v.parse().map_err(|_| invalid("exit_duration_ms must be an integer"))?,
            "anticipate_pct" => timing.anticipate_pct = v.parse().map_err(|_| invalid("anticipate_pct must be a number"))?,
            "safe_zone_locked" => safe_zone_locked = v.parse().map_err(|_| invalid("safe_zone_locked must be bool"))?,
            "sfx" | "sfx_cue" => sfx_cue = (!v.is_empty() && !v.eq_ignore_ascii_case("none")).then(|| v.to_owned()),
            "stiffness" => stiffness = Some(v.parse().map_err(|_| invalid("stiffness must be a number"))?),
            "damping" => damping = Some(v.parse().map_err(|_| invalid("damping must be a number"))?),
            "mass" => mass = Some(v.parse().map_err(|_| invalid("mass must be a number"))?),
            _ => {}
        }
    }

    let (dk, dd, dm) = preset.default_spring();
    Ok(MotionDirective {
        target_slot, preset, enter, exit, timing, safe_zone_locked, sfx_cue,
        stiffness: stiffness.unwrap_or(dk), damping: damping.unwrap_or(dd), mass: mass.unwrap_or(dm),
    })
}
