// SPDX-License-Identifier: Apache-2.0

//! Clean-room ToonShorts & Series Horror multi-shot blueprint studio:
//! character bible validation, TTS-vs-caption DSL sanitization, ghost-voice cues,
//! consistency/pacing checks, and self-verified `SKILL.md`/`Motion.md` output.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::error::{SkillsError, SkillsResult};
use crate::markdown_loader::{SkillDocumentKind, parse_skill_markdown, validate_skill_id};
use crate::motion_spec::parse_motion_spec;
use crate::story_studio::{AmbienceCue, CameraMotionKind};

const MAX_WORDS_PER_CAPTION_LINE: usize = 5;
const MAX_LINES_PER_CAPTION_CHUNK: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StudioStyleMode {
    ToonShort,
    TechHorror,
    FolkArtMythology,
}

impl StudioStyleMode {
    fn slug(self) -> &'static str {
        match self {
            Self::ToonShort => "toon-short",
            Self::TechHorror => "tech-horror",
            Self::FolkArtMythology => "folk-art-mythology",
        }
    }

    fn default_ambience(self) -> AmbienceCue {
        match self {
            Self::ToonShort => AmbienceCue::PlayfulChime,
            Self::TechHorror => AmbienceCue::SubBassDrone,
            Self::FolkArtMythology => AmbienceCue::SoftPad,
        }
    }

    fn default_camera(self) -> CameraMotionKind {
        match self {
            Self::ToonShort => CameraMotionKind::PanLeftToRight,
            Self::TechHorror => CameraMotionKind::DutchTiltCreep,
            Self::FolkArtMythology => CameraMotionKind::KenBurnsZoomIn,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharacterSpec {
    pub character_id: String,
    pub display_name: String,
    pub seed: u64,
    pub palette_primary_hex: String,
    pub caption_color_hex: String,
    pub default_expression_id: u16,
    pub voice_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharacterBible {
    pub series_id: String,
    pub style_mode: StudioStyleMode,
    pub characters: Vec<CharacterSpec>,
}

fn is_valid_hex_color(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

/// Validates non-empty unique `character_id`s and valid `#RRGGBB` hex colors.
pub fn validate_character_bible(bible: &CharacterBible) -> SkillsResult<()> {
    if bible.series_id.trim().is_empty() {
        return Err(SkillsError::MissingField { field: "series_id" });
    }
    if bible.characters.is_empty() {
        return Err(SkillsError::MissingField { field: "characters" });
    }
    let mut seen = HashSet::new();
    for ch in &bible.characters {
        let id = ch.character_id.trim();
        if id.is_empty() {
            return Err(SkillsError::MissingField { field: "character_id" });
        }
        if !seen.insert(id) {
            return Err(SkillsError::DuplicateSkill { skill_id: id.to_owned() });
        }
        if !is_valid_hex_color(&ch.palette_primary_hex) {
            return Err(SkillsError::InvalidFrontmatter {
                reason: "palette_primary_hex must be #RRGGBB",
            });
        }
        if !is_valid_hex_color(&ch.caption_color_hex) {
            return Err(SkillsError::InvalidFrontmatter {
                reason: "caption_color_hex must be #RRGGBB",
            });
        }
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SanitizedCaptionResult {
    pub display_caption: String,
    pub stripped_emotion_tags: Vec<String>,
    pub line_count: usize,
    pub max_words_per_line: usize,
    pub dsl_valid: bool,
}

fn strip_bracket_tags(input: &str) -> (String, Vec<String>) {
    let mut out = String::with_capacity(input.len());
    let mut tags = Vec::new();
    let mut in_tag = false;
    let mut current_tag = String::new();
    for ch in input.chars() {
        match ch {
            '[' if !in_tag => {
                in_tag = true;
                current_tag.clear();
            }
            ']' if in_tag => {
                in_tag = false;
                let tag = current_tag.trim();
                if !tag.is_empty() {
                    tags.push(tag.to_owned());
                }
            }
            _ if in_tag => current_tag.push(ch),
            _ => out.push(ch),
        }
    }
    (out.split_whitespace().collect::<Vec<_>>().join(" "), tags)
}

/// Strips bracketed TTS emotion tags and validates `|`/`/`/`*word` caption DSL
/// (`<= 5` words/line and `<= 2` lines/chunk).
pub fn sanitize_tts_vs_caption(tts_text: &str, caption_dsl: &str) -> SanitizedCaptionResult {
    let (clean_tts, mut stripped_emotion_tags) = strip_bracket_tags(tts_text);
    let source = if caption_dsl.trim().is_empty() { clean_tts.as_str() } else { caption_dsl };
    let (clean_dsl, dsl_tags) = strip_bracket_tags(source);
    stripped_emotion_tags.extend(dsl_tags);

    let (mut dsl_valid, mut line_count, mut max_words_per_line) = (true, 0usize, 0usize);
    let mut chunks = Vec::new();
    for chunk in clean_dsl.split('|') {
        let lines: Vec<&str> = chunk.split('/').map(str::trim).filter(|l| !l.is_empty()).collect();
        if lines.len() > MAX_LINES_PER_CAPTION_CHUNK {
            dsl_valid = false;
        }
        line_count += lines.len();
        let mut rendered = Vec::new();
        for line in lines {
            let words: Vec<&str> = line.split_whitespace().collect();
            if words.len() > MAX_WORDS_PER_CAPTION_LINE {
                dsl_valid = false;
            }
            max_words_per_line = max_words_per_line.max(words.len());
            rendered.push(words.iter().map(|w| w.strip_prefix('*').unwrap_or(w)).collect::<Vec<_>>().join(" "));
        }
        if !rendered.is_empty() {
            chunks.push(rendered.join(" / "));
        }
    }
    let display_caption = chunks.join(" | ");
    if display_caption.is_empty() {
        dsl_valid = false;
    }
    SanitizedCaptionResult {
        display_caption, stripped_emotion_tags, line_count, max_words_per_line, dsl_valid,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GhostVoiceEffect {
    Whisper,
    Echo,
    Low,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GhostVoiceCue {
    pub src_start_ms: u64,
    pub src_end_ms: u64,
    pub dst_time_ms: u64,
    pub gain: f32,
    pub effect: GhostVoiceEffect,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioShotInput {
    pub speaker_id: String,
    pub visible_character_ids: Vec<String>,
    pub tts_text: String,
    pub caption_dsl: String,
    pub duration_ms: u64,
    pub tension_0_to_1: f32,
    pub is_clue_insert: bool,
    pub sfx_cues: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioSeriesRequest {
    pub bible: CharacterBible,
    pub part_number: u8,
    pub total_parts: u8,
    pub rule_statement: String,
    pub clue_object: String,
    pub shots: Vec<StudioShotInput>,
    pub ghost_voice_cues: Vec<GhostVoiceCue>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioSeriesBlueprint {
    pub series_id: String,
    pub part_number: u8,
    pub total_duration_ms: u64,
    pub end_card: String,
    pub consistency_violations: Vec<String>,
    pub pacing_warnings: Vec<String>,
    pub sanitized_captions: Vec<SanitizedCaptionResult>,
    pub skill_markdown: String,
    pub motion_markdown: String,
}

/// Compiles and validates a multi-shot ToonShorts or Series-Horror episode blueprint.
pub fn compile_studio_series_blueprint(
    req: &StudioSeriesRequest,
) -> SkillsResult<StudioSeriesBlueprint> {
    validate_character_bible(&req.bible)?;
    if req.part_number == 0 || req.part_number > req.total_parts {
        return Err(SkillsError::InvalidFrontmatter {
            reason: "part_number must satisfy 1 <= part_number <= total_parts",
        });
    }
    if req.shots.is_empty() {
        return Err(SkillsError::MissingField { field: "shots" });
    }
    let known_ids: HashSet<&str> = req.bible.characters.iter().map(|c| c.character_id.trim()).collect();
    let (mut consistency_violations, mut pacing_warnings) = (Vec::new(), Vec::new());
    let mut sanitized_captions = Vec::with_capacity(req.shots.len());
    let (mut total_duration_ms, mut pause_count) = (0u64, 0usize);
    let mut first_clue_ms: Option<u64> = None;

    for (idx, shot) in req.shots.iter().enumerate() {
        let speaker = shot.speaker_id.trim();
        if speaker.is_empty() {
            return Err(SkillsError::MissingField { field: "speaker_id" });
        }
        if !known_ids.contains(speaker) {
            consistency_violations.push(format!("shot {idx}: speaker_id '{speaker}' missing from CharacterBible"));
        }
        for vid in shot.visible_character_ids.iter().map(|v| v.trim()) {
            if !known_ids.contains(vid) {
                consistency_violations.push(format!("shot {idx}: visible_character_id '{vid}' missing from CharacterBible"));
            }
        }
        if shot.is_clue_insert && first_clue_ms.is_none() {
            first_clue_ms = Some(total_duration_ms);
        }
        pause_count += shot.tts_text.matches("...").count();
        let cap = sanitize_tts_vs_caption(&shot.tts_text, &shot.caption_dsl);
        if !cap.dsl_valid {
            pacing_warnings.push(format!("shot {idx}: caption DSL exceeds 5 words/line or 2 lines/chunk"));
        }
        sanitized_captions.push(cap);
        total_duration_ms = total_duration_ms.saturating_add(shot.duration_ms);
    }

    if let Some(first) = req.shots.first() {
        let hook_words = strip_bracket_tags(&first.tts_text).0.split_whitespace().count();
        if hook_words >= 8 {
            pacing_warnings.push(format!("shot 0 hook has {hook_words} words (target < 8 words)"));
        }
    }
    let midpoint_ms = total_duration_ms / 2;
    match first_clue_ms {
        None => pacing_warnings.push("no clue insert shot planted in episode".to_owned()),
        Some(clue_ms) if clue_ms >= midpoint_ms => {
            pacing_warnings.push(format!("clue insert planted at {clue_ms}ms (after midpoint {midpoint_ms}ms)"));
        }
        Some(_) => {}
    }
    if req.bible.style_mode == StudioStyleMode::TechHorror && pause_count < 4 {
        pacing_warnings.push(format!("TechHorror mode recommends >= 4 '...' pauses (found {pause_count})"));
    }

    let end_card = if req.part_number < req.total_parts {
        format!("PART {}", req.part_number + 1)
    } else {
        "*END".to_owned()
    };
    let raw_id = format!("{}-p{}", req.bible.series_id.to_ascii_lowercase(), req.part_number);
    let skill_id = if validate_skill_id(&raw_id).is_ok() { raw_id } else { format!("studio-series-p{}", req.part_number) };
    let skill_markdown = format!(
        "---\nname: {skill_id}\ndescription: Multi-shot {} episode {} of {} for {}.\nlicense: Apache-2.0\n---\n# {} (Part {})\n- Rule: {}\n- Clue object: {}\n- End card: {}\n- Ambience: {:?}\n- Ghost cues: {}\n",
        req.bible.style_mode.slug(), req.part_number, req.total_parts, req.bible.series_id,
        req.bible.series_id, req.part_number, req.rule_statement, req.clue_object, end_card,
        req.bible.style_mode.default_ambience(), req.ghost_voice_cues.len(),
    );
    let mut motion_markdown = format!(
        "---\nname: {skill_id}-motion\ndescription: Camera and caption motion directives for {}.\nlicense: Apache-2.0\nfps: 30\naspect_ratio: 9:16\n---\n# Motion Spec\nPrimary camera move: {:?}.\n",
        req.bible.series_id, req.bible.style_mode.default_camera(),
    );
    for (idx, shot) in req.shots.iter().enumerate() {
        let preset = if idx == 0 { "snappy-spring" } else { "bouncy-pop" };
        let dur = shot.duration_ms.clamp(150, 900);
        let sfx = shot.sfx_cues.first().map(String::as_str).unwrap_or("none");
        motion_markdown.push_str(&format!(
            "directive: target=shot-{idx} | preset={preset} | duration_ms={dur} | stagger_ms=60 | safe_zone_locked=true | sfx={sfx}\n"
        ));
    }
    let _ = parse_skill_markdown(&skill_markdown, SkillDocumentKind::Skill)?;
    let motion_doc = parse_skill_markdown(&motion_markdown, SkillDocumentKind::Motion)?;
    let _ = parse_motion_spec(&motion_doc)?;

    Ok(StudioSeriesBlueprint {
        series_id: req.bible.series_id.clone(), part_number: req.part_number, total_duration_ms,
        end_card, consistency_violations, pacing_warnings, sanitized_captions, skill_markdown, motion_markdown,
    })
}
