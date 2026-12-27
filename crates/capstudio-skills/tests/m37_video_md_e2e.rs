// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use capstudio_skills::{
    DEFAULT_VIDEO_MD_TOKEN_BUDGET, PreflightSeverity, ShotClass, ShotGroup,
    TemporalHardConstraints, VideoMdShotEntry, VlmReviewAnswer, build_review_tasks,
    emit_video_md_bundle, fuse_shot_evidence, merge_review_answer, validate_skill_bundle_preflight,
};

#[test]
fn two_stage_log_pooling_enforces_frozen_and_planar_hard_constraints() {
    let mut det = BTreeMap::new();
    det.insert(ShotClass::LiveTalkingHead, 0.70);
    det.insert(ShotClass::TextTitleCard, 0.30);

    let mut vlm = BTreeMap::new();
    vlm.insert(ShotClass::LiveTalkingHead, 0.65);
    vlm.insert(ShotClass::TextTitleCard, 0.35);

    // Without hard constraints, live talking head wins cleanly.
    let dynamic_decision = fuse_shot_evidence(
        &det,
        &vlm,
        1.0,
        1.0,
        TemporalHardConstraints {
            frozen: false,
            planar: false,
        },
    )
    .expect("fusion succeeds");
    assert_eq!(dynamic_decision.winner_group, ShotGroup::LiveAction);
    assert_eq!(dynamic_decision.winner_class, ShotClass::LiveTalkingHead);
    assert!(dynamic_decision.backed_by_source);

    // With BOTH frozen + planar hard physical evidence, dynamic/non-planar live-action
    // is suppressed (*0.05 * 0.20 = 0.01) so TextTitleCard wins.
    let static_decision = fuse_shot_evidence(
        &det,
        &vlm,
        1.0,
        1.0,
        TemporalHardConstraints {
            frozen: true,
            planar: true,
        },
    )
    .expect("fusion succeeds under hard constraints");
    assert_eq!(static_decision.winner_group, ShotGroup::GraphicCard);
    assert_eq!(static_decision.winner_class, ShotClass::TextTitleCard);
}

#[test]
fn agent_as_vlm_review_loop_emits_disputed_tasks_and_merges_answers() {
    let mut det = BTreeMap::new();
    det.insert(ShotClass::ScreenRecording, 0.52);
    det.insert(ShotClass::CodeTerminal, 0.48);

    let mut vlm = BTreeMap::new();
    vlm.insert(ShotClass::CodeTerminal, 0.51);
    vlm.insert(ShotClass::ScreenRecording, 0.49);

    let uncertain =
        fuse_shot_evidence(&det, &vlm, 1.0, 1.0, TemporalHardConstraints::default())
            .expect("uncertain fusion");
    assert!(uncertain.needs_vlm_review);

    let tasks = build_review_tasks(&[(
        "shot_001".to_owned(),
        "sheets/shot_001.jpg".to_owned(),
        uncertain.clone(),
    )]);
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].shot_id, "shot_001");

    let mut reviewed_probs = BTreeMap::new();
    reviewed_probs.insert(ShotClass::CodeTerminal, 0.96);
    reviewed_probs.insert(ShotClass::ScreenRecording, 0.04);
    let answer = VlmReviewAnswer {
        shot_id: "shot_001".to_owned(),
        reviewed_probs,
        rationale: "Monospace prompt and syntax-highlighted Rust code visible.".to_owned(),
    };

    let merged = merge_review_answer(&det, &answer, TemporalHardConstraints::default())
        .expect("merged answer");
    assert_eq!(merged.winner_class, ShotClass::CodeTerminal);
    assert!(merged.probability > 0.80);
    assert!(!merged.needs_vlm_review);
}

#[test]
fn video_md_ir_emits_progressive_disclosure_card_and_separates_observed_vs_inferred() {
    let mut det = BTreeMap::new();
    det.insert(ShotClass::Anim2dIllustration, 0.88);
    det.insert(ShotClass::TextTitleCard, 0.12);
    let decision = fuse_shot_evidence(&det, &det, 1.0, 1.0, TemporalHardConstraints::default())
        .expect("decision");

    let shot = VideoMdShotEntry {
        shot_id: "S01".to_owned(),
        start_ms: 0,
        end_ms: 3_200,
        seen: "Two stylized characters at a wooden desk".to_owned(),
        act: "Pointing toward glowing monitor".to_owned(),
        face: "Wide-eyed surprise".to_owned(),
        camera: "slow zoom_in".to_owned(),
        overlay: "bottom kinetic caption".to_owned(),
        made_tilde: decision,
        material_tilde: "vector_2d_ink".to_owned(),
    };

    let bundle = emit_video_md_bundle(
        "Midnight Debug",
        b"fake-mp4-header-bytes",
        &[shot],
        DEFAULT_VIDEO_MD_TOKEN_BUDGET,
    )
    .expect("emit VIDEO.md");
    assert_eq!(bundle.source_sha256.len(), 64);
    assert!(bundle.within_budget);
    assert!(bundle.overview_markdown.contains("format: video.md/1.0"));
    assert!(bundle.overview_markdown.contains("source.sha256:"));
    assert!(bundle.timeline_markdown.contains("seen=\"Two stylized characters"));
    assert!(bundle.timeline_markdown.contains("made~=anim_2d_illustration:"));
    assert!(bundle.timeline_markdown.contains("material~=\"vector_2d_ink\""));
}

#[test]
fn skill_bundle_preflight_blocks_gpl_secrets_and_path_traversal() {
    let good_md = "\
---
name: canvas-short-film
description: Deterministic HTML5 canvas short-film renderer with loop seam check.
license: Apache-2.0
---
# Canvas Short Film
";
    let ok_report = validate_skill_bundle_preflight(
        good_md,
        &["SKILL.md".to_owned(), "scripts/render.py".to_owned()],
    );
    assert!(ok_report.passed);
    assert!(ok_report.findings.is_empty());

    let bad_md = "\
---
name: leaky-skill
description: Bad bundle with ghp_secret1234567890
license: GPL-3.0
---
# Bad
";
    let bad_report = validate_skill_bundle_preflight(
        bad_md,
        &["../etc/passwd".to_owned(), "/abs/path.py".to_owned()],
    );
    assert!(!bad_report.passed);
    assert!(bad_report.findings.iter().any(|f| f.code == "SECRET_LEAK"));
    assert!(bad_report.findings.iter().any(|f| f.code == "UNSAFE_PATH"));
    assert!(
        bad_report
            .findings
            .iter()
            .any(|f| f.severity == PreflightSeverity::Error)
    );
}
