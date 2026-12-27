// SPDX-License-Identifier: Apache-2.0

//! `.vskill` / `SKILL.md` / `Motion.md` runtime loader, strict Ed25519 verifier, and
//! sandboxed AI Code-to-Video skill registry for CapStudio.

pub mod error;
pub mod gameplay_story;
pub mod markdown_loader;
pub mod motion_spec;
pub mod registry;
pub mod story_studio;
pub mod toon_horror_studio;
pub mod video_md_ir;
pub mod vskill_verifier;
pub mod writing_intelligence;

pub use error::{SkillsError, SkillsResult};
pub use gameplay_story::{
    AssetAttribution, GameplayStoryBlueprint, GameplayStoryRequest, LlmScriptBeatInput,
    PolicyLintFinding, PolicyLintSeverity, PrototypeGateSpec, ShortFormatPreset,
    compile_gameplay_story_blueprint,
};
pub use markdown_loader::{
    ParsedSkillDocument, SkillDocumentKind, parse_skill_markdown, validate_permissive_license,
    validate_skill_id,
};
pub use motion_spec::{
    ChoreographyTiming, MAX_MOTION_DIRECTIVES, MAX_STAGGER_MS, MotionDirective, MotionPresetKind,
    ParsedMotionSpec, parse_motion_spec, validate_motion_spec,
};
pub use registry::{
    Code2VideoSkillContext, InstalledSkill, SandboxedSkillRegistry, SkillSandboxPolicy,
};
pub use story_studio::{
    AmbienceCue, CameraMotionKind, MAX_SCENE_COUNT, MAX_STORY_DURATION_MS, MIN_SCENE_COUNT,
    MIN_STORY_DURATION_MS, StoryBlueprint, StoryBlueprintRequest, StoryGenre, StorySceneBeat,
    compile_story_blueprint,
};
pub use toon_horror_studio::{
    CharacterBible, CharacterSpec, GhostVoiceCue, GhostVoiceEffect, SanitizedCaptionResult,
    StudioSeriesBlueprint, StudioSeriesRequest, StudioShotInput, StudioStyleMode,
    compile_studio_series_blueprint, sanitize_tts_vs_caption, validate_character_bible,
};
pub use video_md_ir::{
    DEFAULT_VIDEO_MD_TOKEN_BUDGET, MAX_PREFLIGHT_SKILL_FILES, PreflightFinding, PreflightSeverity,
    ShotClass, ShotFusionDecision, ShotGroup, SkillPreflightReport, TemporalHardConstraints,
    VideoMdBundle, VideoMdShotEntry, VlmReviewAnswer, VlmReviewTask, build_review_tasks,
    emit_video_md_bundle, fuse_shot_evidence, merge_review_answer, validate_skill_bundle_preflight,
};
pub use vskill_verifier::{
    SkillPermission, TrustedSkillKeyring, VskillBundle, VskillManifest, canonical_signing_message,
    compute_vskill_payload_sha256, sign_vskill_bundle,
};
pub use writing_intelligence::{
    AntiAiReport, HookAuditReport, HookKiller, HookPlatform, ReadabilityMetrics,
    ReadabilityTarget, SlopFinding, SlopIssueKind, VoiceDnaProfile, VoiceDriftReport,
    WritingModality, analyze_readability, audit_viral_hook, enforce_voice_dna, extract_voice_dna,
    lint_anti_ai_writing,
};

#[cfg(test)]
mod tests {
    use ed25519_dalek::SigningKey;

    use super::*;

    const SAMPLE_SKILL_MD: &str = "\
---
name: kinetic-caption-studio
description: Generates Captiono-style kinetic captions with sound-synced timing.
license: Apache-2.0
---
# Kinetic Caption Studio
Emit word-level spring keyframes synchronized to audio plosives.
";

    const SAMPLE_MOTION_MD: &str = "\
---
name: kinetic-caption-motion
description: Spring easing curves and safe-zone constraints.
license: MIT
---
# Motion Spec
Use damped spring stiffness=320 damping=24 inside vertical safe zone.
";

    fn test_signing_key() -> SigningKey {
        SigningKey::from_bytes(&[7_u8; 32])
    }

    #[test]
    fn markdown_loader_parses_skill_and_motion_and_enforces_zero_gpl() {
        let skill = parse_skill_markdown(SAMPLE_SKILL_MD, SkillDocumentKind::Skill)
            .expect("valid SKILL.md");
        assert_eq!(skill.name, "kinetic-caption-studio");
        assert_eq!(skill.license, "Apache-2.0");
        assert!(skill.body_markdown.contains("spring keyframes"));

        let motion = parse_skill_markdown(SAMPLE_MOTION_MD, SkillDocumentKind::Motion)
            .expect("valid Motion.md");
        assert_eq!(motion.kind, SkillDocumentKind::Motion);

        // Negative: GPL-3.0 license must be blocked by Zero-GPL firewall.
        let gpl_md = "\
---
name: forbidden-skill
description: Uses copyleft code.
license: GPL-3.0
---
# Forbidden
";
        assert!(matches!(
            parse_skill_markdown(gpl_md, SkillDocumentKind::Skill),
            Err(SkillsError::DisallowedLicense { .. })
        ));
    }

    #[test]
    fn vskill_ed25519_verification_accepts_signed_bundle_and_rejects_tampering() {
        let signing_key = test_signing_key();
        let mut keyring = TrustedSkillKeyring::new();
        keyring.add_publisher("capstudio-official", signing_key.verifying_key());

        let manifest = VskillManifest {
            skill_id: "kinetic-caption-studio".to_owned(),
            version: "0.1.0".to_owned(),
            license: "Apache-2.0".to_owned(),
            publisher_key_id: "capstudio-official".to_owned(),
            payload_sha256_hex: String::new(),
            requested_permissions: vec![
                SkillPermission::ReadTimeline,
                SkillPermission::EmitCode2VideoScene,
            ],
        };

        let bundle = sign_vskill_bundle(
            &signing_key,
            manifest,
            SAMPLE_SKILL_MD.to_owned(),
            Some(SAMPLE_MOTION_MD.to_owned()),
        );
        assert!(keyring.verify_bundle(&bundle).is_ok());

        // Negative 1: tampered markdown fails SHA-256 digest check.
        let mut tampered = bundle.clone();
        tampered.skill_markdown.push_str("\nInjected directive");
        assert!(matches!(
            keyring.verify_bundle(&tampered),
            Err(SkillsError::PayloadHashMismatch { .. })
        ));

        // Negative 2: forged signature fails strict Ed25519 check.
        let mut forged = bundle.clone();
        forged.signature_hex = "00".repeat(64);
        assert!(matches!(
            keyring.verify_bundle(&forged),
            Err(SkillsError::InvalidSignature { .. })
        ));

        // Negative 3: unknown publisher key is rejected.
        let empty_keyring = TrustedSkillKeyring::new();
        assert!(matches!(
            empty_keyring.verify_bundle(&bundle),
            Err(SkillsError::UntrustedPublisher { .. })
        ));
    }

    #[test]
    fn sandboxed_registry_blocks_unapproved_permissions_and_builds_code2video_context() {
        let signing_key = test_signing_key();
        let mut keyring = TrustedSkillKeyring::new();
        keyring.add_publisher("capstudio-official", signing_key.verifying_key());
        let policy = SkillSandboxPolicy::default();

        // Negative: requesting NetworkAccess under default offline sandbox policy must fail.
        let net_bundle = sign_vskill_bundle(
            &signing_key,
            VskillManifest {
                skill_id: "network-scraper".to_owned(),
                version: "0.1.0".to_owned(),
                license: "Apache-2.0".to_owned(),
                publisher_key_id: "capstudio-official".to_owned(),
                payload_sha256_hex: String::new(),
                requested_permissions: vec![SkillPermission::NetworkAccess],
            },
            SAMPLE_SKILL_MD.to_owned(),
            None,
        );
        let mut registry = SandboxedSkillRegistry::new();
        assert!(matches!(
            registry.install_verified_bundle(&net_bundle, &keyring, &policy),
            Err(SkillsError::PermissionDenied { .. })
        ));
        assert!(registry.is_empty());

        // Positive: compliant bundle installs and builds Code-to-Video context.
        let ok_bundle = sign_vskill_bundle(
            &signing_key,
            VskillManifest {
                skill_id: "kinetic-caption-studio".to_owned(),
                version: "0.1.0".to_owned(),
                license: "Apache-2.0".to_owned(),
                publisher_key_id: "capstudio-official".to_owned(),
                payload_sha256_hex: String::new(),
                requested_permissions: vec![SkillPermission::EmitCode2VideoScene],
            },
            SAMPLE_SKILL_MD.to_owned(),
            Some(SAMPLE_MOTION_MD.to_owned()),
        );
        registry
            .install_verified_bundle(&ok_bundle, &keyring, &policy)
            .expect("install succeeds");
        assert_eq!(registry.len(), 1);

        let ctx = registry
            .build_code2video_context("kinetic-caption-studio", "Create a 15s product hook")
            .expect("context builds");
        assert_eq!(ctx.skill_id, "kinetic-caption-studio");
        assert!(ctx.motion_directives.is_some());
        assert_eq!(ctx.user_brief, "Create a 15s product hook");
    }

    #[test]
    fn story_studio_compiles_all_genres_with_contiguous_timing_and_valid_markdown() {
        let genres = [
            (StoryGenre::Horror, "horror", "horror-tremor"),
            (StoryGenre::Documentary, "documentary", "doc-lower-third"),
            (StoryGenre::Explainer, "explainer", "clean-kinetic"),
            (StoryGenre::Motivation, "motivation", "bold-punch"),
            (StoryGenre::KidsStory, "kids-story", "storybook-pop"),
        ];

        for (genre, slug, preset) in genres {
            assert_eq!(genre.slug(), slug);
            assert_eq!(StoryGenre::from_slug(slug), Some(genre));
            assert_eq!(
                StoryGenre::from_slug(&slug.to_ascii_uppercase()),
                Some(genre)
            );
            assert_eq!(genre.default_caption_preset_slug(), preset);

            let req = StoryBlueprintRequest {
                genre,
                title: "The Midnight Signal".to_owned(),
                premise: "A strange pulse echoes from the abandoned tower.".to_owned(),
                target_duration_ms: 47_003,
                scene_count: 6,
                language_code: "en".to_owned(),
            };
            let bp = compile_story_blueprint(&req).expect("blueprint compiles");
            let bp_repeat = compile_story_blueprint(&req).expect("deterministic repeat");
            assert_eq!(bp, bp_repeat);
            assert!(validate_skill_id(&bp.skill_id).is_ok());
            assert_eq!(bp.default_caption_preset, preset);
            assert_eq!(bp.scenes.len(), 6);

            let mut expected_start = 0_u64;
            for (idx, beat) in bp.scenes.iter().enumerate() {
                assert_eq!(beat.scene_index, idx);
                assert_eq!(beat.start_ms, expected_start);
                assert!(beat.end_ms > beat.start_ms);
                assert!((0.0..=1.0).contains(&beat.tension_level));
                assert!(!beat.sfx_cues.is_empty());
                assert!(!beat.room_set.is_empty());
                assert!(!beat.puppet_rig.is_empty());
                expected_start = beat.end_ms;
            }
            assert_eq!(expected_start, 47_003);
            assert_eq!(bp.scenes[0].label, "Hook");
            assert_eq!(bp.scenes[5].label, "Resolution/CTA");

            let skill_doc = parse_skill_markdown(&bp.skill_markdown, SkillDocumentKind::Skill)
                .expect("SKILL.md round-trips");
            assert_eq!(skill_doc.name, bp.skill_id);
            assert_eq!(skill_doc.license, "Apache-2.0");
            assert_eq!(skill_doc.metadata.get("genre").map(String::as_str), Some(slug));
            assert_eq!(skill_doc.metadata.get("scenes").map(String::as_str), Some("6"));

            let motion_doc = parse_skill_markdown(&bp.motion_markdown, SkillDocumentKind::Motion)
                .expect("Motion.md round-trips");
            assert_eq!(motion_doc.name, format!("{}-motion", bp.skill_id));
            assert_eq!(motion_doc.license, "Apache-2.0");
        }
        assert_eq!(StoryGenre::from_slug("unknown"), None);
    }

    #[test]
    fn story_studio_handles_non_ascii_and_long_titles() {
        let req_hi = StoryBlueprintRequest {
            genre: StoryGenre::KidsStory,
            title: "रात का तारा".to_owned(),
            premise: "एक नन्हे उल्लू की जादुई यात्रा".to_owned(),
            target_duration_ms: MIN_STORY_DURATION_MS,
            scene_count: MIN_SCENE_COUNT,
            language_code: "hi".to_owned(),
        };
        let bp_hi = compile_story_blueprint(&req_hi).expect("hindi blueprint compiles");
        assert!(validate_skill_id(&bp_hi.skill_id).is_ok());

        let req_long = StoryBlueprintRequest {
            genre: StoryGenre::Documentary,
            title: "A Very Long Documentary Title About Ancient Architecture And Hidden Vaults Worldwide"
                .to_owned(),
            premise: "Exploring forgotten structures.".to_owned(),
            target_duration_ms: MAX_STORY_DURATION_MS,
            scene_count: MAX_SCENE_COUNT,
            language_code: "en".to_owned(),
        };
        let bp_long = compile_story_blueprint(&req_long).expect("long title compiles");
        assert!(bp_long.skill_id.len() <= 56);
        assert!(validate_skill_id(&bp_long.skill_id).is_ok());
        assert!(validate_skill_id(&format!("{}-motion", bp_long.skill_id)).is_ok());
        assert_eq!(bp_long.scenes.len(), MAX_SCENE_COUNT);
        assert_eq!(
            bp_long.scenes.last().map(|s| s.end_ms),
            Some(MAX_STORY_DURATION_MS)
        );
    }

    #[test]
    fn story_studio_rejects_invalid_requests() {
        let base = StoryBlueprintRequest {
            genre: StoryGenre::Horror,
            title: "Valid Title".to_owned(),
            premise: "Valid Premise".to_owned(),
            target_duration_ms: 30_000,
            scene_count: 5,
            language_code: "en".to_owned(),
        };

        let mut bad = base.clone();
        bad.title = "   ".to_owned();
        assert!(matches!(
            compile_story_blueprint(&bad),
            Err(SkillsError::MissingField { field: "title" })
        ));

        let mut bad = base.clone();
        bad.premise = String::new();
        assert!(matches!(
            compile_story_blueprint(&bad),
            Err(SkillsError::MissingField { field: "premise" })
        ));

        let mut bad = base.clone();
        bad.language_code = " ".to_owned();
        assert!(matches!(
            compile_story_blueprint(&bad),
            Err(SkillsError::MissingField {
                field: "language_code"
            })
        ));

        let mut bad = base.clone();
        bad.target_duration_ms = 9_999;
        assert!(compile_story_blueprint(&bad).is_err());

        let mut bad = base.clone();
        bad.target_duration_ms = 1_800_001;
        assert!(compile_story_blueprint(&bad).is_err());

        let mut bad = base.clone();
        bad.scene_count = 2;
        assert!(compile_story_blueprint(&bad).is_err());

        let mut bad = base;
        bad.scene_count = 25;
        assert!(compile_story_blueprint(&bad).is_err());
    }
}
