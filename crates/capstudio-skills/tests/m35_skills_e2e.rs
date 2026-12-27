// SPDX-License-Identifier: Apache-2.0

//! Integration tests for Milestone 35.1 (`motion_spec` and `gameplay_story`).

use std::collections::BTreeMap;

use capstudio_skills::{
    AssetAttribution, ChoreographyTiming, GameplayStoryRequest, LlmScriptBeatInput,
    MAX_MOTION_DIRECTIVES, MAX_STAGGER_MS, MotionDirective, MotionPresetKind, ParsedMotionSpec,
    ParsedSkillDocument, PolicyLintSeverity, ShortFormatPreset, SkillDocumentKind, SkillsError,
    compile_gameplay_story_blueprint, parse_motion_spec, parse_skill_markdown,
    validate_motion_spec,
};

fn sample_beat(idx: usize, narration: &str, target_ms: Option<u64>) -> LlmScriptBeatInput {
    LlmScriptBeatInput {
        beat_index: idx,
        character_name: "hero".to_owned(),
        beat_role: if idx == 0 { "hook" } else { "beat" }.to_owned(),
        narration: narration.to_owned(),
        visual_note: "Close up vertical shot".to_owned(),
        face_expression_id: 2,
        target_ms,
        sfx_hint: Some("whoosh".to_owned()),
    }
}

fn base_request(format: ShortFormatPreset, target_duration_ms: u64) -> GameplayStoryRequest {
    GameplayStoryRequest {
        title: "Vault Breach Mystery".to_owned(),
        hook_formula: "Immediate paradox in 2 seconds".to_owned(),
        format,
        language_code: "en".to_owned(),
        target_duration_ms,
        wpm_target: 180,
        includes_graphic_gaming_opening: false,
        young_character_distress: false,
        script_beats: vec![
            sample_beat(0, "Nobody opened that vault in fifty years.", Some(2_000)),
            sample_beat(
                1,
                "Guards checked the brass seal every single hour while monitors stayed dark inside the lower corridor.",
                Some(8_000),
            ),
            sample_beat(
                2,
                "Midnight alarms triggered when thermal sensors caught footsteps moving straight toward the hidden archive door.",
                Some(10_000),
            ),
        ],
        attributions: vec![AssetAttribution {
            asset_name: "VaultDoorRig".to_owned(),
            author: "CapStudio 3D".to_owned(),
            license_spdx: "CC-BY-4.0".to_owned(),
            source_ref: "assets/vault_door.glb".to_owned(),
        }],
    }
}

#[test]
fn parses_valid_motion_md_and_preset_slugs() {
    let presets = [
        (MotionPresetKind::SnappySpring, "snappy-spring"),
        (MotionPresetKind::BouncyPop, "bouncy-pop"),
        (MotionPresetKind::GentleSettle, "gentle-settle"),
        (MotionPresetKind::DramaticReveal, "dramatic-reveal"),
        (MotionPresetKind::WhipSlide, "whip-slide"),
        (MotionPresetKind::TypewriterTick, "typewriter-tick"),
    ];
    for (preset, slug) in presets {
        assert_eq!(preset.slug(), slug);
        assert_eq!(MotionPresetKind::from_slug(slug), Some(preset));
        assert_eq!(
            MotionPresetKind::from_slug(&slug.replace('-', "_").to_ascii_uppercase()),
            Some(preset)
        );
    }

    let md = "\
---
name: kinetic-hook-motion
description: Hook spring choreography
license: Apache-2.0
fps: 60
aspect_ratio: 9:16
---
# Motion
directive: target=hook-title | preset=snappy-spring | enter=zoom-in | exit=fade-out | duration_ms=350 | stagger_ms=40 | delay_ms=10 | exit_duration_ms=200 | anticipate_pct=0.15 | safe_zone_locked=true | sfx=pop | stiffness=380 | damping=24 | mass=1.0
target=sub-badge | preset=bouncy-pop | duration_ms=480 | sfx=none
";
    let doc = parse_skill_markdown(md, SkillDocumentKind::Motion).unwrap();
    let spec = parse_motion_spec(&doc).unwrap();
    assert_eq!(spec.skill_id, "kinetic-hook-motion");
    assert_eq!(spec.fps_hint, 60);
    assert_eq!(spec.aspect_ratio, "9:16");
    assert_eq!(spec.directives.len(), 2);
    assert_eq!(spec.directives[0].preset, MotionPresetKind::SnappySpring);
    assert_eq!(spec.directives[0].sfx_cue.as_deref(), Some("pop"));
    assert!(spec.directives[1].sfx_cue.is_none());
}

#[test]
fn rejects_gpl_bad_springs_stagger_and_limits() {
    let gpl_doc = ParsedSkillDocument {
        name: "bad-license".to_owned(),
        description: "desc".to_owned(),
        license: "GPL-3.0".to_owned(),
        kind: SkillDocumentKind::Motion,
        metadata: BTreeMap::new(),
        body_markdown: "directive: target=a | preset=snappy-spring".to_owned(),
    };
    assert!(matches!(
        parse_motion_spec(&gpl_doc),
        Err(SkillsError::DisallowedLicense { .. })
    ));

    let valid_dir = MotionDirective {
        target_slot: "slot-0".to_owned(),
        preset: MotionPresetKind::GentleSettle,
        enter: "fade".to_owned(),
        exit: "fade".to_owned(),
        timing: ChoreographyTiming {
            duration_ms: 300,
            stagger_ms: 50,
            delay_ms: 0,
            exit_duration_ms: 150,
            anticipate_pct: 0.1,
        },
        safe_zone_locked: true,
        sfx_cue: None,
        stiffness: 200.0,
        damping: 20.0,
        mass: 1.0,
    };

    let mut bad_stiffness = valid_dir.clone();
    bad_stiffness.stiffness = f64::NAN;
    let spec = ParsedMotionSpec {
        skill_id: "s".to_owned(),
        fps_hint: 30,
        aspect_ratio: "9:16".to_owned(),
        directives: vec![bad_stiffness],
    };
    assert!(validate_motion_spec(&spec).is_err());

    let mut bad_stagger = valid_dir.clone();
    bad_stagger.timing.stagger_ms = MAX_STAGGER_MS + 1;
    assert!(
        validate_motion_spec(&ParsedMotionSpec {
            skill_id: "s".to_owned(),
            fps_hint: 30,
            aspect_ratio: "9:16".to_owned(),
            directives: vec![bad_stagger],
        })
        .is_err()
    );

    assert!(
        validate_motion_spec(&ParsedMotionSpec {
            skill_id: "s".to_owned(),
            fps_hint: 30,
            aspect_ratio: "9:16".to_owned(),
            directives: vec![valid_dir; MAX_MOTION_DIRECTIVES + 1],
        })
        .is_err()
    );
}

#[test]
fn compiles_all_five_short_format_presets() {
    let cases = [
        (ShortFormatPreset::Story3DVertical20s, false, 5_000),
        (ShortFormatPreset::Story3DVertical44s, false, 10_000),
        (ShortFormatPreset::TikTokRewards62s, true, 10_000),
        (ShortFormatPreset::GameplaySplitBottom, true, 10_000),
        (ShortFormatPreset::ExplainerKinetic6Beat, false, 10_000),
    ];
    for (preset, eligible, expected_gate_ms) in cases {
        assert_eq!(preset.tiktok_rewards_eligible(), eligible);
        assert!(preset.max_shot_interval_ms() > 0);
        let req = base_request(preset, preset.target_duration_ms());
        let bp = compile_gameplay_story_blueprint(&req).unwrap();
        assert_eq!(bp.total_duration_ms, preset.target_duration_ms());
        assert_eq!(bp.prototype_gate.preview_window_ms, expected_gate_ms);
        assert_eq!(bp.prototype_gate.required_checks.len(), 3);
        assert_eq!(bp.scenes.first().map(|s| s.start_ms), Some(0));
        assert_eq!(
            bp.scenes.last().map(|s| s.end_ms),
            Some(preset.target_duration_ms())
        );
        assert_eq!(bp.motion_spec.directives.len(), bp.scenes.len());
    }
}

#[test]
fn emits_policy_blockers_warnings_and_anti_slop_lints() {
    let mut req = base_request(ShortFormatPreset::Story3DVertical20s, 20_000);
    req.includes_graphic_gaming_opening = true;
    req.young_character_distress = true;
    req.script_beats[0].narration = "And then — the room froze.".to_owned();
    req.script_beats[0].target_ms = Some(6_000);

    let bp = compile_gameplay_story_blueprint(&req).unwrap();
    let has = |code: &str, sev: PolicyLintSeverity| {
        bp.lint_findings
            .iter()
            .any(|f| f.code == code && f.severity == sev)
    };
    assert!(has("HOOK_TOO_LONG", PolicyLintSeverity::Warning));
    assert!(has("TIKTOK_UNDER_60S", PolicyLintSeverity::Warning));
    assert!(has("YT_FIRST_7S_GRAPHIC_GAMING", PolicyLintSeverity::Blocker));
    assert!(has("YT_YOUNG_CHARACTER_DISTRESS", PolicyLintSeverity::Blocker));
    assert!(has("ANTI_SLOP_EM_DASH", PolicyLintSeverity::Warning));
    assert!(has("WPM_OUT_OF_BAND", PolicyLintSeverity::Warning));
}

#[test]
fn rejects_attribution_path_traversal_and_gpl_license() {
    let mut traversal = base_request(ShortFormatPreset::Story3DVertical20s, 20_000);
    traversal.attributions[0].source_ref = "../secret.glb".to_owned();
    assert!(compile_gameplay_story_blueprint(&traversal).is_err());

    let mut abs_path = base_request(ShortFormatPreset::Story3DVertical20s, 20_000);
    abs_path.attributions[0].source_ref = "/etc/passwd".to_owned();
    assert!(compile_gameplay_story_blueprint(&abs_path).is_err());

    let mut gpl = base_request(ShortFormatPreset::Story3DVertical20s, 20_000);
    gpl.attributions[0].license_spdx = "GPL-3.0".to_owned();
    assert!(matches!(
        compile_gameplay_story_blueprint(&gpl),
        Err(SkillsError::DisallowedLicense { .. })
    ));
}
