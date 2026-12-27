// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Milestone 36.1: Creator Writing Intelligence Suite and
//! ToonShorts / Series-Horror Multi-Shot Studio.

use capstudio_skills::{
    CharacterBible, CharacterSpec, GhostVoiceCue, GhostVoiceEffect, HookKiller, HookPlatform,
    ReadabilityTarget, SlopIssueKind, StudioSeriesRequest, StudioShotInput, StudioStyleMode,
    WritingModality, analyze_readability, audit_viral_hook, compile_studio_series_blueprint,
    enforce_voice_dna, extract_voice_dna, lint_anti_ai_writing, sanitize_tts_vs_caption,
    validate_character_bible,
};

fn sample_bible(style_mode: StudioStyleMode) -> CharacterBible {
    CharacterBible {
        series_id: "midnight-terminal".to_owned(),
        style_mode,
        characters: vec![
            CharacterSpec {
                character_id: "maya".to_owned(),
                display_name: "Maya".to_owned(),
                seed: 101,
                palette_primary_hex: "#1E293B".to_owned(),
                caption_color_hex: "#38BDF8".to_owned(),
                default_expression_id: 1,
                voice_id: "voice-maya".to_owned(),
            },
            CharacterSpec {
                character_id: "ghost-op".to_owned(),
                display_name: "Operator".to_owned(),
                seed: 202,
                palette_primary_hex: "#450A0A".to_owned(),
                caption_color_hex: "#F87171".to_owned(),
                default_expression_id: 4,
                voice_id: "voice-op".to_owned(),
            },
        ],
    }
}

#[test]
fn readability_analyzer_scores_targets_and_flags_complexity() {
    let simple = "Cut the intro. Show the result fast. Your clip wins in 3 seconds.";
    let ok = analyze_readability(simple, ReadabilityTarget::HookGrade6).expect("readability ok");
    assert!(ok.passes_target, "fk={}", ok.fk_grade_level);
    assert_eq!(ok.long_sentence_count, 0);

    let dense = "Additionally, the extraordinarily comprehensive algorithmic orchestration infrastructure automatically recalibrates multifaceted synchronization parameters across heterogeneous distributed computational environments every single millisecond while consistently maintaining strict deterministic reproducibility guarantees for every single production deployment pipeline across all regions.";
    let hard = analyze_readability(dense, ReadabilityTarget::HookGrade6).expect("dense ok");
    assert!(!hard.passes_target);
    assert!(hard.long_sentence_count >= 1);
    assert!(hard.polysyllabic_word_count >= 3);

    let tech = analyze_readability(dense, ReadabilityTarget::Technical).expect("tech ok");
    assert!(tech.passes_target);
}

#[test]
fn anti_ai_linter_distinguishes_modality_and_detects_slop_tells() {
    let sloppy = "Furthermore, we delve into a seamless tapestry — it is not a tool, it's a mindset. One two three four five. Six seven eight nine ten. Eleven twelve thirteen fourteen fifteen.";
    let written = lint_anti_ai_writing(sloppy, WritingModality::Written).expect("written lint");
    let kinds: Vec<SlopIssueKind> = written.findings.iter().map(|f| f.kind).collect();
    assert!(kinds.contains(&SlopIssueKind::EmDash));
    assert!(kinds.contains(&SlopIssueKind::ClichéVocab));
    assert!(kinds.contains(&SlopIssueKind::DeadTransition));
    assert!(kinds.contains(&SlopIssueKind::HollowReframe));
    assert!(kinds.contains(&SlopIssueKind::RoboticCadence));
    assert!(written.human_likeness_0_100 < 60);

    let spoken = lint_anti_ai_writing(sloppy, WritingModality::Spoken).expect("spoken lint");
    assert!(!spoken.findings.iter().any(|f| f.kind == SlopIssueKind::EmDash));
}

#[test]
fn viral_hook_auditor_catches_all_four_killers() {
    let bad = "Hey guys, today I want to explain my extraordinarily complicated workflow methodology to everyone.";
    let bad_report = audit_viral_hook(bad, HookPlatform::Carousel).expect("bad hook");
    assert!(bad_report.killers_triggered.contains(&HookKiller::Delay));
    assert!(bad_report.killers_triggered.contains(&HookKiller::Confusion));
    assert!(bad_report.killers_triggered.contains(&HookKiller::Irrelevance));
    assert!(bad_report.killers_triggered.contains(&HookKiller::Disinterest));
    assert_eq!(bad_report.score_0_100, 0);

    let good = "Stop losing 40% of your viewers before second 3.";
    let good_report = audit_viral_hook(good, HookPlatform::ReelTikTok).expect("good hook");
    assert!(good_report.killers_triggered.is_empty(), "{good_report:?}");
    assert!(good_report.has_you_pivot);
    assert!(good_report.has_specificity);
    assert_eq!(good_report.score_0_100, 100);
}

#[test]
fn voice_dna_extracts_and_enforces_tolerance_and_forbidden_tokens() {
    assert!(extract_voice_dna("c1", &["   "], vec![]).is_err());

    let samples = [
        "Cut the fluff. You have 3 seconds... maybe less? Keep your hook tight.",
        "I tested 12 edits yesterday. Only 2 worked... why? Because pace wins.",
    ];
    let profile = extract_voice_dna("creator-a", &samples, vec!["synergy".to_owned()])
        .expect("voice profile");
    let matching = "Drop the intro. You get 2 seconds... ready? Let's test 5 cuts today.";
    let ok = enforce_voice_dna(&profile, matching, 60.0).expect("enforce ok");
    assert!(ok.within_tolerance, "{ok:?}");
    assert!(ok.forbidden_hits.is_empty());

    let drift = enforce_voice_dna(
        &profile,
        "We must build synergy across enterprise stakeholders.",
        20.0,
    )
    .expect("enforce drift");
    assert!(!drift.within_tolerance);
    assert_eq!(drift.forbidden_hits, vec!["synergy".to_owned()]);
}

#[test]
fn character_bible_validation_and_caption_dsl_sanitization() {
    let valid = sample_bible(StudioStyleMode::ToonShort);
    assert!(validate_character_bible(&valid).is_ok());

    let mut dup = valid.clone();
    dup.characters[1].character_id = "maya".to_owned();
    assert!(validate_character_bible(&dup).is_err());

    let mut bad_hex = valid;
    bad_hex.characters[0].caption_color_hex = "38BDF8".to_owned();
    assert!(validate_character_bible(&bad_hex).is_err());

    let clean = sanitize_tts_vs_caption(
        "[whispers] [slowly] Check the door... [short pause]",
        "Check the *door / *now!|Run *quietly",
    );
    assert!(clean.dsl_valid, "{clean:?}");
    assert_eq!(clean.stripped_emotion_tags, vec!["whispers", "slowly", "short pause"]);
    assert_eq!(clean.display_caption, "Check the door / now! | Run quietly");
    assert!(clean.max_words_per_line <= 5);

    let too_wide = sanitize_tts_vs_caption("ok", "one two three four five six");
    assert!(!too_wide.dsl_valid);
    assert_eq!(too_wide.max_words_per_line, 6);

    let too_tall = sanitize_tts_vs_caption("ok", "one / two / three");
    assert!(!too_tall.dsl_valid);
}

#[test]
fn horror_studio_blueprint_checks_clue_pauses_endcard_and_consistency() {
    let req = StudioSeriesRequest {
        bible: sample_bible(StudioStyleMode::TechHorror),
        part_number: 1,
        total_parts: 3,
        rule_statement: "Never answer extension 000 after midnight.".to_owned(),
        clue_object: "cracked pager".to_owned(),
        shots: vec![
            StudioShotInput {
                speaker_id: "maya".to_owned(),
                visible_character_ids: vec!["maya".to_owned()],
                tts_text: "[whispers] Extension zero... rang again...".to_owned(),
                caption_dsl: "Extension *zero / rang *again".to_owned(),
                duration_ms: 4_000,
                tension_0_to_1: 0.7,
                is_clue_insert: true,
                sfx_cues: vec!["ring-distorted".to_owned()],
            },
            StudioShotInput {
                speaker_id: "ghost-op".to_owned(),
                visible_character_ids: vec!["ghost-op".to_owned()],
                tts_text: "[slowly] Look under the desk... now...".to_owned(),
                caption_dsl: "Look under / the *desk".to_owned(),
                duration_ms: 6_000,
                tension_0_to_1: 0.9,
                is_clue_insert: false,
                sfx_cues: vec!["sub-drop".to_owned()],
            },
        ],
        ghost_voice_cues: vec![GhostVoiceCue {
            src_start_ms: 500,
            src_end_ms: 1_800,
            dst_time_ms: 5_200,
            gain: 0.35,
            effect: GhostVoiceEffect::Whisper,
        }],
    };
    let bp = compile_studio_series_blueprint(&req).expect("compile ok");
    assert_eq!(bp.total_duration_ms, 10_000);
    assert_eq!(bp.end_card, "PART 2");
    assert!(bp.consistency_violations.is_empty());
    assert!(bp.pacing_warnings.is_empty(), "{:?}", bp.pacing_warnings);
    assert!(bp.skill_markdown.contains("cracked pager"));
    assert!(bp.motion_markdown.contains("DutchTiltCreep"));

    let mut bad = req;
    bad.part_number = 3;
    bad.shots[0].is_clue_insert = false;
    bad.shots[0].duration_ms = 6_000;
    bad.shots[1].is_clue_insert = true;
    bad.shots[1].duration_ms = 4_000;
    bad.shots[1].speaker_id = "stranger".to_owned();
    let bad_bp = compile_studio_series_blueprint(&bad).expect("compile with violations");
    assert_eq!(bad_bp.end_card, "*END");
    assert!(!bad_bp.consistency_violations.is_empty());
    assert!(bad_bp.pacing_warnings.iter().any(|w| w.contains("after midpoint")));
}
