// SPDX-License-Identifier: Apache-2.0

//! Clean-room `VIDEO.md` Progressive-Disclosure IR emitter/validator, Two-Stage Hierarchical
//! Log-Pooling shot classifier, Agent-as-VLM review loop, and offline skill-bundle preflight
//! validator (`M37.1`).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{SkillsError, SkillsResult};
use crate::markdown_loader::{SkillDocumentKind, parse_skill_markdown, validate_permissive_license};

/// Default token budget for the progressive-disclosure `VIDEO.md` overview + timeline card.
pub const DEFAULT_VIDEO_MD_TOKEN_BUDGET: usize = 4_000;
/// Maximum allowed files in a single preflight-validated skill bundle.
pub const MAX_PREFLIGHT_SKILL_FILES: usize = 200;

/// Coarse 5-group hierarchy for shot classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShotGroup {
    LiveAction,
    Animation,
    ScreenUi,
    GraphicCard,
    AbstractVfx,
}

/// 11 fine-grained shot labels partitioned across [`ShotGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShotClass {
    LiveTalkingHead,
    LiveBroll,
    LiveFilmScene,
    AvatarDigitalHuman,
    Anim2dIllustration,
    Anim3dRender,
    ScreenRecording,
    CodeTerminal,
    TextTitleCard,
    DataChartSlide,
    AbstractMotionVfx,
}

impl ShotClass {
    const ALL: [Self; 11] = [
        Self::LiveTalkingHead, Self::LiveBroll, Self::LiveFilmScene, Self::AvatarDigitalHuman,
        Self::Anim2dIllustration, Self::Anim3dRender, Self::ScreenRecording, Self::CodeTerminal,
        Self::TextTitleCard, Self::DataChartSlide, Self::AbstractMotionVfx,
    ];

    /// Returns the parent [`ShotGroup`] for this shot class.
    pub const fn group(self) -> ShotGroup {
        match self {
            Self::LiveTalkingHead | Self::LiveBroll | Self::LiveFilmScene => ShotGroup::LiveAction,
            Self::AvatarDigitalHuman | Self::Anim2dIllustration | Self::Anim3dRender => {
                ShotGroup::Animation
            }
            Self::ScreenRecording | Self::CodeTerminal => ShotGroup::ScreenUi,
            Self::TextTitleCard | Self::DataChartSlide => ShotGroup::GraphicCard,
            Self::AbstractMotionVfx => ShotGroup::AbstractVfx,
        }
    }

    /// Returns `true` for dynamic live/animated classes suppressed by `frozen` temporal evidence.
    pub const fn is_dynamic(self) -> bool {
        matches!(self, Self::LiveTalkingHead | Self::LiveBroll | Self::LiveFilmScene
            | Self::AvatarDigitalHuman | Self::Anim2dIllustration | Self::Anim3dRender | Self::AbstractMotionVfx)
    }

    /// Returns `true` for 3D/live/avatar classes suppressed by `planar` flat-surface evidence.
    pub const fn is_non_planar(self) -> bool {
        matches!(self, Self::LiveTalkingHead | Self::LiveBroll | Self::LiveFilmScene
            | Self::AvatarDigitalHuman | Self::Anim3dRender)
    }

    /// Canonical snake_case label string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LiveTalkingHead => "live_talking_head",
            Self::LiveBroll => "live_broll",
            Self::LiveFilmScene => "live_film_scene",
            Self::AvatarDigitalHuman => "avatar_digital_human",
            Self::Anim2dIllustration => "anim_2d_illustration",
            Self::Anim3dRender => "anim_3d_render",
            Self::ScreenRecording => "screen_recording",
            Self::CodeTerminal => "code_terminal",
            Self::TextTitleCard => "text_title_card",
            Self::DataChartSlide => "data_chart_slide",
            Self::AbstractMotionVfx => "abstract_motion_vfx",
        }
    }
}

/// Hard physical/temporal evidence multipliers applied before log-pooling.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemporalHardConstraints {
    /// Static/frozen frame sequence (`* 0.05` on dynamic classes).
    pub frozen: bool,
    /// Planar 2D surface (`* 0.20` on live-action/avatar/3D film classes).
    pub planar: bool,
}

/// Result of two-stage hierarchical log-opinion pooling for a single shot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShotFusionDecision {
    pub winner_group: ShotGroup,
    pub winner_class: ShotClass,
    pub probability: f64,
    pub runner_up_class: Option<ShotClass>,
    pub runner_up_probability: f64,
    pub needs_vlm_review: bool,
    pub backed_by_source: bool,
}

fn top_two_classes(dist: &BTreeMap<ShotClass, f64>) -> Vec<ShotClass> {
    let mut pairs: Vec<(ShotClass, f64)> = dist.iter().map(|(&c, &p)| (c, p)).collect();
    pairs.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    pairs.into_iter().take(2).map(|(c, _)| c).collect()
}

/// Two-stage hierarchical log-opinion pooling fusion with hard temporal constraints
/// and anti-compromise `backed` gating.
pub fn fuse_shot_evidence(
    det_probs: &BTreeMap<ShotClass, f64>,
    vlm_probs: &BTreeMap<ShotClass, f64>,
    det_weight: f64,
    vlm_weight: f64,
    constraints: TemporalHardConstraints,
) -> SkillsResult<ShotFusionDecision> {
    if det_probs.is_empty() && vlm_probs.is_empty() {
        return Err(SkillsError::InvalidFrontmatter {
            reason: "shot fusion requires at least one detector or VLM distribution",
        });
    }
    let det_w = det_weight.clamp(0.0, 2.0);
    let vlm_w = vlm_weight.clamp(0.0, 2.0);
    let det_top2 = top_two_classes(det_probs);
    let vlm_top2 = top_two_classes(vlm_probs);

    let mut raw_scores: BTreeMap<ShotClass, f64> = BTreeMap::new();
    for class in ShotClass::ALL {
        let dp = det_probs.get(&class).copied().unwrap_or(0.0).clamp(0.0, 1.0);
        let vp = vlm_probs.get(&class).copied().unwrap_or(0.0).clamp(0.0, 1.0);
        if dp == 0.0 && vp == 0.0 {
            continue;
        }
        let mut score = (det_w * 0.6 * (dp + 1e-4).ln() + vlm_w * (vp + 1e-3).ln()).exp();
        if constraints.frozen && class.is_dynamic() {
            score *= 0.05;
        }
        if constraints.planar && class.is_non_planar() {
            score *= 0.20;
        }
        if !(det_top2.contains(&class) || vlm_top2.contains(&class)) {
            score *= 0.10;
        }
        raw_scores.insert(class, score);
    }

    let total: f64 = raw_scores.values().sum();
    if total <= 0.0 || !total.is_finite() {
        return Err(SkillsError::InvalidFrontmatter {
            reason: "shot fusion produced zero or non-finite normalization mass",
        });
    }

    let mut norm_scores: BTreeMap<ShotClass, f64> = BTreeMap::new();
    let mut group_mass: BTreeMap<ShotGroup, f64> = BTreeMap::new();
    for (&class, &score) in &raw_scores {
        let p = score / total;
        norm_scores.insert(class, p);
        *group_mass.entry(class.group()).or_insert(0.0) += p;
    }

    let mut ranked_groups: Vec<(ShotGroup, f64)> = group_mass.into_iter().collect();
    ranked_groups.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let winner_group = ranked_groups
        .first()
        .map(|(g, _)| *g)
        .ok_or(SkillsError::InvalidFrontmatter {
            reason: "no shot group resolved",
        })?;

    let mut group_members: Vec<(ShotClass, f64)> = norm_scores
        .iter()
        .filter(|(c, _)| c.group() == winner_group)
        .map(|(&c, &p)| (c, p))
        .collect();
    group_members.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let (winner_class, winner_prob) =
        group_members
            .first()
            .copied()
            .ok_or(SkillsError::InvalidFrontmatter {
                reason: "winning group had no member classes",
            })?;

    let mut global_ranked: Vec<(ShotClass, f64)> = norm_scores.into_iter().collect();
    global_ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let (runner_up_class, runner_up_probability) = global_ranked
        .into_iter()
        .find(|(c, _)| *c != winner_class)
        .map_or((None, 0.0), |(c, p)| (Some(c), p));

    let backed_by_source = det_top2.contains(&winner_class) || vlm_top2.contains(&winner_class);
    let needs_vlm_review =
        winner_prob < 0.60 || (winner_prob - runner_up_probability) < 0.15 || !backed_by_source;

    Ok(ShotFusionDecision {
        winner_group,
        winner_class,
        probability: (winner_prob * 10_000.0).round() / 10_000.0,
        runner_up_class,
        runner_up_probability: (runner_up_probability * 10_000.0).round() / 10_000.0,
        needs_vlm_review,
        backed_by_source,
    })
}

/// Low-confidence shot review task emitted for the Agent-as-VLM review loop.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VlmReviewTask {
    pub shot_id: String,
    pub contact_sheet_path: String,
    pub candidate_a: ShotClass,
    pub candidate_b: Option<ShotClass>,
    pub current_probability: f64,
}

/// Agent-supplied VLM review answer merged back through `fuse_shot_evidence`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VlmReviewAnswer {
    pub shot_id: String,
    pub reviewed_probs: BTreeMap<ShotClass, f64>,
    pub rationale: String,
}

/// Builds review tasks for shots flagged as low-confidence or disputed.
pub fn build_review_tasks(
    decisions: &[(String, String, ShotFusionDecision)],
) -> Vec<VlmReviewTask> {
    decisions
        .iter()
        .filter(|(_, _, d)| d.needs_vlm_review)
        .map(|(shot_id, sheet, d)| VlmReviewTask {
            shot_id: shot_id.clone(),
            contact_sheet_path: sheet.clone(),
            candidate_a: d.winner_class,
            candidate_b: d.runner_up_class,
            current_probability: d.probability,
        })
        .collect()
}

/// Merges a VLM review answer back with deterministic detector evidence and hard constraints
/// so VLM answers cannot blindly override physical `frozen`/`planar` evidence.
pub fn merge_review_answer(
    det_probs: &BTreeMap<ShotClass, f64>,
    answer: &VlmReviewAnswer,
    constraints: TemporalHardConstraints,
) -> SkillsResult<ShotFusionDecision> {
    fuse_shot_evidence(det_probs, &answer.reviewed_probs, 1.0, 1.0, constraints)
}

/// Single shot entry for `VIDEO.md` progressive-disclosure IR.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoMdShotEntry {
    pub shot_id: String,
    pub start_ms: u64,
    pub end_ms: u64,
    pub seen: String,
    pub act: String,
    pub face: String,
    pub camera: String,
    pub overlay: String,
    pub made_tilde: ShotFusionDecision,
    pub material_tilde: String,
}

/// Progressive-disclosure `VIDEO.md` bundle (Overview Card + 1-line-per-shot `timeline.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoMdBundle {
    pub source_sha256: String,
    pub overview_markdown: String,
    pub timeline_markdown: String,
    pub estimated_tokens: usize,
    pub within_budget: bool,
}

/// Emits a deterministic `VIDEO.md` progressive-disclosure bundle separating observed
/// keys (`seen`, `act`, `face`, `camera`, `overlay`) from inferred `~` keys (`made~`, `material~`).
pub fn emit_video_md_bundle(
    title: &str,
    source_bytes: &[u8],
    shots: &[VideoMdShotEntry],
    token_budget: usize,
) -> SkillsResult<VideoMdBundle> {
    if title.trim().is_empty() {
        return Err(SkillsError::MissingField { field: "title" });
    }
    if shots.is_empty() {
        return Err(SkillsError::InvalidFrontmatter {
            reason: "VIDEO.md bundle requires at least one shot",
        });
    }
    let mut sha_hex = String::with_capacity(64);
    for b in Sha256::digest(source_bytes) {
        let _ = write!(sha_hex, "{b:02x}");
    }

    let total_ms = shots.iter().map(|s| s.end_ms).max().unwrap_or(0);
    let overview = format!(
        "---\nformat: video.md/1.0\ntitle: {}\nsource.sha256: {sha_hex}\nshots: {}\nduration_ms: {total_ms}\n---\n# Overview\n- `video/timeline.md`: 1-line-per-shot index (observed vs `~` inferred)\n- `video/review_tasks.json`: disputed shots awaiting VLM verification\n",
        title.trim(),
        shots.len()
    );

    let mut timeline = String::from("# video/timeline.md\n");
    for s in shots {
        if s.end_ms <= s.start_ms {
            return Err(SkillsError::InvalidFrontmatter {
                reason: "shot entry has invalid time range (end_ms <= start_ms)",
            });
        }
        let runner = s.made_tilde.runner_up_class.map_or("none", ShotClass::as_str);
        let _ = writeln!(timeline, "- {} [{}-{}ms] | seen=\"{}\" act=\"{}\" face=\"{}\" camera=\"{}\" overlay=\"{}\" | made~={}:{:.2} (alt={}:{:.2}) material~=\"{}\"",
            s.shot_id, s.start_ms, s.end_ms, s.seen.replace('\n', " "), s.act.replace('\n', " "),
            s.face.replace('\n', " "), s.camera.replace('\n', " "), s.overlay.replace('\n', " "),
            s.made_tilde.winner_class.as_str(), s.made_tilde.probability, runner, s.made_tilde.runner_up_probability,
            s.material_tilde.replace('\n', " "));
    }

    let estimated_tokens = (overview.len() + timeline.len()).div_ceil(4);
    let budget = if token_budget == 0 {
        DEFAULT_VIDEO_MD_TOKEN_BUDGET
    } else {
        token_budget
    };
    Ok(VideoMdBundle {
        source_sha256: sha_hex,
        overview_markdown: overview,
        timeline_markdown: timeline,
        estimated_tokens,
        within_budget: estimated_tokens <= budget,
    })
}

/// Severity level for offline skill-bundle preflight findings (`skill_check` clean-room).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreflightSeverity {
    Error,
    Warning,
}

/// Single finding produced by [`validate_skill_bundle_preflight`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreflightFinding {
    pub severity: PreflightSeverity,
    pub code: String,
    pub message: String,
}

/// Summary report from offline skill-bundle preflight validation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillPreflightReport {
    pub passed: bool,
    pub file_count: usize,
    pub findings: Vec<PreflightFinding>,
}

/// Validates a skill bundle (`SKILL.md` + relative file paths) against offline pre-publish
/// hygiene rules: SPDX Zero-GPL, valid frontmatter, path-traversal block, secret leak block,
/// and bounded file count.
pub fn validate_skill_bundle_preflight(
    skill_markdown: &str,
    relative_files: &[String],
) -> SkillPreflightReport {
    let mut findings = Vec::new();
    match parse_skill_markdown(skill_markdown, SkillDocumentKind::Skill) {
        Ok(doc) => {
            if let Err(err) = validate_permissive_license(&doc.license) {
                findings.push(PreflightFinding {
                    severity: PreflightSeverity::Error,
                    code: "ZERO_GPL_VIOLATION".to_owned(),
                    message: err.to_string(),
                });
            }
            if doc.description.len() < 12 {
                findings.push(PreflightFinding {
                    severity: PreflightSeverity::Warning,
                    code: "SHORT_DESCRIPTION".to_owned(),
                    message: "SKILL.md description should be at least 12 characters".to_owned(),
                });
            }
        }
        Err(err) => findings.push(PreflightFinding {
            severity: PreflightSeverity::Error,
            code: "INVALID_SKILL_MD".to_owned(),
            message: err.to_string(),
        }),
    }

    if relative_files.len() > MAX_PREFLIGHT_SKILL_FILES {
        findings.push(PreflightFinding {
            severity: PreflightSeverity::Error,
            code: "TOO_MANY_FILES".to_owned(),
            message: format!(
                "bundle has {} files (max {})",
                relative_files.len(),
                MAX_PREFLIGHT_SKILL_FILES
            ),
        });
    }
    for marker in ["ghp_", "AIza", "sk-live-", "-----BEGIN PRIVATE KEY-----"] {
        if skill_markdown.contains(marker) {
            findings.push(PreflightFinding { severity: PreflightSeverity::Error, code: "SECRET_LEAK".to_owned(), message: format!("SKILL.md contains forbidden credential marker `{marker}`") });
        }
    }
    for path in relative_files {
        if path.starts_with('/') || path.contains("..") || path.contains('\\') || path.contains('\0') || path.contains(':') {
            findings.push(PreflightFinding { severity: PreflightSeverity::Error, code: "UNSAFE_PATH".to_owned(), message: format!("disallowed relative path `{path}`") });
        }
    }

    let passed = !findings.iter().any(|f| f.severity == PreflightSeverity::Error);
    SkillPreflightReport {
        passed,
        file_count: relative_files.len(),
        findings,
    }
}
