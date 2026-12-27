// SPDX-License-Identifier: Apache-2.0

//! Viral short-form gameplay/3D story blueprint compiler and policy/anti-slop linter.

use serde::{Deserialize, Serialize};

use crate::error::{SkillsError, SkillsResult};
use crate::markdown_loader::{SkillDocumentKind, parse_skill_markdown, validate_skill_id};
use crate::motion_spec::{ParsedMotionSpec, parse_motion_spec};
use crate::story_studio::{AmbienceCue, CameraMotionKind, StorySceneBeat};

const ALLOWED_ASSET_LICENSES: &[&str] = &[
    "Apache-2.0", "MIT", "BSD-2-Clause", "BSD-3-Clause", "ISC", "CC0-1.0", "CC-BY-4.0",
];
const COLD_START_WORDS: &[&str] = &["and", "but", "so", "then", "he", "she", "they", "it"];

/// Preset short-form distribution format and pacing profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShortFormatPreset {
    /// Tight 20-second vertical 3D story short.
    Story3DVertical20s,
    /// Mid-length 44-second vertical 3D story short.
    Story3DVertical44s,
    /// 62-second vertical story built for TikTok Creator Rewards eligibility.
    TikTokRewards62s,
    /// Split-screen narration over bottom gameplay loop (60s+).
    GameplaySplitBottom,
    /// Six-beat kinetic typography explainer short (36s).
    ExplainerKinetic6Beat,
}

impl ShortFormatPreset {
    /// Returns the canonical lowercase kebab-case slug for this format.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Story3DVertical20s => "story-3d-vertical-20s",
            Self::Story3DVertical44s => "story-3d-vertical-44s",
            Self::TikTokRewards62s => "tiktok-rewards-62s",
            Self::GameplaySplitBottom => "gameplay-split-bottom",
            Self::ExplainerKinetic6Beat => "explainer-kinetic-6-beat",
        }
    }

    /// Returns the recommended target duration in milliseconds.
    pub fn target_duration_ms(self) -> u64 {
        match self {
            Self::Story3DVertical20s => 20_000,
            Self::Story3DVertical44s => 44_000,
            Self::TikTokRewards62s => 62_000,
            Self::GameplaySplitBottom => 60_000,
            Self::ExplainerKinetic6Beat => 36_000,
        }
    }

    /// Returns the maximum recommended interval between visual cuts in milliseconds.
    pub fn max_shot_interval_ms(self) -> u64 {
        match self {
            Self::Story3DVertical20s => 2_500,
            Self::Story3DVertical44s => 3_000,
            Self::TikTokRewards62s => 3_500,
            Self::GameplaySplitBottom => 4_000,
            Self::ExplainerKinetic6Beat => 3_000,
        }
    }

    /// Returns whether the format's default target qualifies for 60s+ TikTok Rewards.
    pub fn tiktok_rewards_eligible(self) -> bool {
        self.target_duration_ms() >= 60_000
    }
}

/// SPDX attribution record for an external or bundled 3D/audio asset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetAttribution {
    /// Human-readable asset name.
    pub asset_name: String,
    /// Original author or studio credit.
    pub author: String,
    /// Declared SPDX license identifier (Zero-GPL; allows `CC-BY-4.0`).
    pub license_spdx: String,
    /// Relative local path or `https://` reference (no traversal allowed).
    pub source_ref: String,
}

/// Single LLM-supplied narrative beat input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlmScriptBeatInput {
    /// Zero-based sequential beat index.
    pub beat_index: usize,
    /// Speaking or featured character name.
    pub character_name: String,
    /// Structural role label (e.g. `"hook"`, `"conflict"`, `"payoff"`).
    pub beat_role: String,
    /// Spoken narration copy for this beat.
    pub narration: String,
    /// Visual framing or animation direction note.
    pub visual_note: String,
    /// Facial expression rig identifier.
    pub face_expression_id: u16,
    /// Optional explicit beat duration weight in milliseconds.
    pub target_ms: Option<u64>,
    /// Optional sound-effect cue identifier.
    pub sfx_hint: Option<String>,
}

/// Severity classification for policy and anti-slop lint findings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyLintSeverity {
    /// Informational observation.
    Info,
    /// Non-blocking quality or monetization warning.
    Warning,
    /// Hard policy blocker that must be resolved before publishing.
    Blocker,
}

/// Single policy or anti-slop lint finding emitted during compilation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyLintFinding {
    /// Stable uppercase finding identifier.
    pub code: String,
    /// Severity level.
    pub severity: PolicyLintSeverity,
    /// Human-readable explanation of the finding.
    pub message: String,
}

/// Automated preview gate specification for rapid prototype review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrototypeGateSpec {
    /// Preview render window from timeline start in milliseconds.
    pub preview_window_ms: u64,
    /// Hard visual QA checks required to pass the prototype gate.
    pub required_checks: Vec<String>,
}

/// Request payload for compiling a viral short-form gameplay/3D story blueprint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameplayStoryRequest {
    /// Short-form story title.
    pub title: String,
    /// Opening hook formula description.
    pub hook_formula: String,
    /// Target short-form preset.
    pub format: ShortFormatPreset,
    /// BCP-47 language code (e.g. `"en"`, `"hi"`).
    pub language_code: String,
    /// Total target duration in milliseconds (`10_000..=300_000`).
    pub target_duration_ms: u64,
    /// Target narration pace in words per minute.
    pub wpm_target: u16,
    /// Flags graphic gaming imagery inside the first 7 seconds.
    pub includes_graphic_gaming_opening: bool,
    /// Flags young-character distress content.
    pub young_character_distress: bool,
    /// Ordered script beats (`1..=24`).
    pub script_beats: Vec<LlmScriptBeatInput>,
    /// Asset attribution records validated against safe-path and Zero-GPL rules.
    pub attributions: Vec<AssetAttribution>,
}

/// Compiled short-form blueprint with lint findings, scenes, and validated markdown specs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameplayStoryBlueprint {
    /// Kebab-case skill identifier passing [`validate_skill_id`].
    pub skill_id: String,
    /// Format preset used to compile this blueprint.
    pub format: ShortFormatPreset,
    /// Exact total duration covered by [`Self::scenes`] in milliseconds.
    pub total_duration_ms: u64,
    /// Duration of the opening hook beat in milliseconds.
    pub hook_window_ms: u64,
    /// Heuristic hook quality score in `0..=100`.
    pub hook_score_0_100: u8,
    /// Estimated narration speaking rate in words per minute.
    pub estimated_wpm: u16,
    /// Prototype QA gate specification.
    pub prototype_gate: PrototypeGateSpec,
    /// Policy and anti-slop lint findings.
    pub lint_findings: Vec<PolicyLintFinding>,
    /// Validated asset attributions.
    pub attributions: Vec<AssetAttribution>,
    /// Contiguous scene beats covering `[0, total_duration_ms]`.
    pub scenes: Vec<StorySceneBeat>,
    /// Self-verified `SKILL.md` document.
    pub skill_markdown: String,
    /// Self-verified `Motion.md` document.
    pub motion_markdown: String,
    /// Parsed and validated structured motion specification.
    pub motion_spec: ParsedMotionSpec,
}

/// Compiles a [`GameplayStoryRequest`] into a validated [`GameplayStoryBlueprint`].
pub fn compile_gameplay_story_blueprint(
    req: &GameplayStoryRequest,
) -> SkillsResult<GameplayStoryBlueprint> {
    let title = req.title.trim();
    if title.is_empty() { return Err(SkillsError::MissingField { field: "title" }); }
    if req.language_code.trim().is_empty() { return Err(SkillsError::MissingField { field: "language_code" }); }
    if req.script_beats.is_empty() || req.script_beats.len() > 24 {
        return Err(invalid("script_beats count must be within 1..=24"));
    }
    if !(10_000..=300_000).contains(&req.target_duration_ms) {
        return Err(invalid("target_duration_ms must be within 10_000..=300_000"));
    }
    for attr in &req.attributions { validate_attribution(attr)?; }

    let skill_id = derive_skill_id(req.format, title);
    validate_skill_id(&skill_id)?;
    let scenes = allocate_scenes(&req.script_beats, req.target_duration_ms);
    let hook_window_ms = scenes.first().map(|s| s.end_ms.saturating_sub(s.start_ms)).unwrap_or(0);
    let estimated_wpm = estimate_wpm(&req.script_beats, req.target_duration_ms);
    let lint_findings = run_policy_lint(req, hook_window_ms, estimated_wpm);
    let hook_score_0_100 = compute_hook_score(req, hook_window_ms, &lint_findings);
    let prototype_gate = PrototypeGateSpec {
        preview_window_ms: if req.target_duration_ms <= 25_000 { 5_000 } else { 10_000 },
        required_checks: vec![
            "speaker_on_screen".to_owned(), "faces_unobstructed".to_owned(), "zero_mesh_clipping".to_owned(),
        ],
    };

    let (skill_markdown, motion_markdown) = build_markdown_pair(&skill_id, req, &scenes);
    let _ = parse_skill_markdown(&skill_markdown, SkillDocumentKind::Skill)?;
    let motion_doc = parse_skill_markdown(&motion_markdown, SkillDocumentKind::Motion)?;
    let motion_spec = parse_motion_spec(&motion_doc)?;

    Ok(GameplayStoryBlueprint {
        skill_id, format: req.format, total_duration_ms: req.target_duration_ms,
        hook_window_ms, hook_score_0_100, estimated_wpm, prototype_gate, lint_findings,
        attributions: req.attributions.clone(), scenes, skill_markdown, motion_markdown, motion_spec,
    })
}

fn invalid(reason: &'static str) -> SkillsError { SkillsError::InvalidFrontmatter { reason } }

fn validate_attribution(attr: &AssetAttribution) -> SkillsResult<()> {
    if !ALLOWED_ASSET_LICENSES.contains(&attr.license_spdx.trim()) {
        return Err(SkillsError::DisallowedLicense { license: attr.license_spdx.clone() });
    }
    let src = attr.source_ref.trim();
    let is_remote = src.starts_with("https://") || src.starts_with("http://");
    if src.is_empty() || src.contains("..") {
        return Err(invalid("attribution source_ref contains disallowed path traversal or is empty"));
    }
    if !is_remote && (src.starts_with('/') || src.starts_with('\\')) {
        return Err(invalid("local attribution source_ref must not start with '/' or '\\'"));
    }
    Ok(())
}

fn derive_skill_id(format: ShortFormatPreset, title: &str) -> String {
    let (mut slug, mut last_dash) = (String::from("short-"), true);
    for ch in title.chars() {
        if slug.len() >= 44 { break; }
        if ch.is_ascii_alphanumeric() { slug.push(ch.to_ascii_lowercase()); last_dash = false; }
        else if !last_dash { slug.push('-'); last_dash = true; }
    }
    let cleaned = slug.trim_end_matches('-');
    if cleaned == "short" || cleaned.is_empty() { format!("short-{}-gen", format.slug()).chars().take(56).collect() }
    else { cleaned.to_owned() }
}

fn allocate_scenes(beats: &[LlmScriptBeatInput], total_ms: u64) -> Vec<StorySceneBeat> {
    let weights: Vec<u64> = beats.iter().map(|b| b.target_ms.unwrap_or(1_000).max(1)).collect();
    let weight_sum: u128 = weights.iter().map(|&w| u128::from(w)).sum();
    let (count, mut cursor, mut scenes) = (beats.len(), 0_u64, Vec::with_capacity(beats.len()));
    for (idx, beat) in beats.iter().enumerate() {
        let end_ms = if idx + 1 == count { total_ms } else {
            let raw = (u128::from(total_ms) * u128::from(weights[idx])) / weight_sum.max(1);
            cursor.saturating_add(raw.max(1) as u64).min(total_ms.saturating_sub((count - idx - 1) as u64))
        };
        scenes.push(StorySceneBeat {
            scene_index: beat.beat_index, label: beat.beat_role.clone(), room_set: "vertical-3d-stage".to_owned(),
            puppet_rig: format!("{}-expr-{}", beat.character_name, beat.face_expression_id),
            start_ms: cursor, end_ms, narration_text: beat.narration.clone(), visual_prompt: beat.visual_note.clone(),
            camera_motion: if idx == 0 { CameraMotionKind::KenBurnsZoomIn } else { CameraMotionKind::StaticHold },
            tension_level: ((idx + 1) as f32 / count as f32).clamp(0.1, 1.0),
            sfx_cues: beat.sfx_hint.iter().cloned().collect(), ambience: AmbienceCue::SoftPad,
        });
        cursor = end_ms;
    }
    scenes
}

fn estimate_wpm(beats: &[LlmScriptBeatInput], total_ms: u64) -> u16 {
    let words: usize = beats.iter().map(|b| b.narration.split_whitespace().count()).sum();
    ((words as f64) * 60_000.0 / (total_ms.max(1) as f64)).round().clamp(0.0, f64::from(u16::MAX)) as u16
}

fn run_policy_lint(req: &GameplayStoryRequest, hook_ms: u64, wpm: u16) -> Vec<PolicyLintFinding> {
    let mut out = Vec::new();
    let mut push = |code: &str, severity: PolicyLintSeverity, msg: String| {
        out.push(PolicyLintFinding { code: code.to_owned(), severity, message: msg });
    };
    let first_word = req.script_beats.first().and_then(|b| b.narration.split_whitespace().next()).unwrap_or("")
        .trim_matches(|c: char| !c.is_alphanumeric()).to_ascii_lowercase();
    if hook_ms > 2_500 || COLD_START_WORDS.contains(&first_word.as_str()) {
        push("HOOK_TOO_LONG", PolicyLintSeverity::Warning, "Opening beat >2.5s or cold-start word.".into());
    }
    if req.target_duration_ms < 60_000 { push("TIKTOK_UNDER_60S", PolicyLintSeverity::Warning, "Under 60s; ineligible for TikTok Rewards.".into()); }
    if req.includes_graphic_gaming_opening { push("YT_FIRST_7S_GRAPHIC_GAMING", PolicyLintSeverity::Blocker, "Graphic gaming in first 7s.".into()); }
    if req.young_character_distress { push("YT_YOUNG_CHARACTER_DISTRESS", PolicyLintSeverity::Blocker, "Young-character distress flagged.".into()); }
    if req.script_beats.iter().any(|b| b.narration.contains('\u{2014}')) { push("ANTI_SLOP_EM_DASH", PolicyLintSeverity::Warning, "Narration contains em-dash (U+2014).".into()); }
    if !(120..=310).contains(&wpm) { push("WPM_OUT_OF_BAND", PolicyLintSeverity::Warning, format!("WPM ({wpm}) outside 120..=310.")); }
    out
}

fn compute_hook_score(req: &GameplayStoryRequest, hook_ms: u64, findings: &[PolicyLintFinding]) -> u8 {
    let mut score: i32 = if req.hook_formula.trim().is_empty() { 80 } else { 92 } + i32::from(hook_ms <= 2_000) * 5;
    for f in findings { score -= match f.severity { PolicyLintSeverity::Blocker => 35, PolicyLintSeverity::Warning => 10, PolicyLintSeverity::Info => 0 }; }
    score.clamp(0, 100) as u8
}

fn sanitize_fm(raw: &str) -> String { raw.replace(['\r', '\n'], " ").trim().to_owned() }

fn build_markdown_pair(skill_id: &str, req: &GameplayStoryRequest, scenes: &[StorySceneBeat]) -> (String, String) {
    let desc = sanitize_fm(&format!("Short-form {} blueprint for '{}'", req.format.slug(), req.title.trim()));
    let mut skill_md = format!("---\nname: {skill_id}\ndescription: {desc}\nlicense: Apache-2.0\nformat: {}\nlanguage: {}\n---\n# {}\n\nHook Formula: {}\n",
        req.format.slug(), sanitize_fm(&req.language_code), req.title.trim(), req.hook_formula.trim());
    let mdesc = sanitize_fm(&format!("Structured motion directives for {}", req.format.slug()));
    let mut motion_md = format!("---\nname: {skill_id}-motion\ndescription: {mdesc}\nlicense: Apache-2.0\nfps: 30\naspect_ratio: 9:16\n---\n# Motion Directives\n");
    for (idx, s) in scenes.iter().enumerate() {
        skill_md.push_str(&format!("- [{}..{} ms] {}: {}\n", s.start_ms, s.end_ms, s.label, s.narration_text));
        let (preset, dur) = (if idx == 0 { "snappy-spring" } else { "bouncy-pop" }, s.end_ms.saturating_sub(s.start_ms).clamp(150, 900));
        let sfx = s.sfx_cues.first().map(String::as_str).unwrap_or("none");
        motion_md.push_str(&format!("directive: target=beat-{idx} | preset={preset} | duration_ms={dur} | stagger_ms=60 | safe_zone_locked=true | sfx={sfx}\n"));
    }
    (skill_md, motion_md)
}
