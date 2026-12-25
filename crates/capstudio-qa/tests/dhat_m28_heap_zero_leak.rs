// SPDX-License-Identifier: Apache-2.0

//! Feature-gated `dhat` heap-leak CI gate for M28 creator tools & story studio
//! (`cargo test -p capstudio-qa --features dhat-heap --test dhat_m28_heap_zero_leak`).
//!
//! Exercises `compile_story_blueprint` across all 5 genres, `plan_viral_auto_edit`,
//! `generate_seo_pack`, `build_audiogram_recipe`, and `compile_source_to_video_recipe`
//! and asserts zero retained heap blocks/bytes (`curr_blocks == 0 && curr_bytes == 0`).

#![cfg(feature = "dhat-heap")]

use capstudio_autopilot::{
    AudiogramRequest, AudiogramStyle, AutoEditRequest, ContentSourceKind, SeoPackRequest,
    SourceToVideoRequest, TranscriptSegment, build_audiogram_recipe,
    compile_source_to_video_recipe, generate_seo_pack, plan_viral_auto_edit,
};
use capstudio_skills::{StoryBlueprintRequest, StoryGenre, compile_story_blueprint};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn run_m28_cycle() {
    let genres = [
        StoryGenre::Horror,
        StoryGenre::Documentary,
        StoryGenre::Explainer,
        StoryGenre::Motivation,
        StoryGenre::KidsStory,
    ];
    for genre in genres {
        let bp = compile_story_blueprint(&StoryBlueprintRequest {
            genre,
            title: format!("DHAT Story {}", genre.slug()),
            premise: "Deterministic zero-leak story studio verification cycle.".to_owned(),
            target_duration_ms: 60_000,
            scene_count: 6,
            language_code: "en".to_owned(),
        })
        .expect("compile_story_blueprint");
        assert_eq!(bp.scenes.len(), 6);
    }

    let plan = plan_viral_auto_edit(&AutoEditRequest {
        segments: vec![
            TranscriptSegment {
                start_ms: 0,
                end_ms: 2_000,
                text: "Here is the hook!".to_owned(),
                rms_db: -18.0,
            },
            TranscriptSegment {
                start_ms: 2_000,
                end_ms: 3_500,
                text: "...".to_owned(),
                rms_db: -55.0,
            },
            TranscriptSegment {
                start_ms: 3_500,
                end_ms: 4_500,
                text: "um like basically".to_owned(),
                rms_db: -22.0,
            },
            TranscriptSegment {
                start_ms: 4_500,
                end_ms: 8_000,
                text: "Pure Rust delivers deterministic edits.".to_owned(),
                rms_db: -17.0,
            },
        ],
        silence_threshold_db: -40.0,
        min_silence_ms: 500,
        remove_fillers: true,
        remove_retakes: true,
        enable_hook_zoom: true,
    })
    .expect("plan_viral_auto_edit");
    assert!(!plan.cuts.is_empty());

    let seo = generate_seo_pack(&SeoPackRequest {
        topic: "Pure Rust Video Editing".to_owned(),
        transcript_highlights: vec!["Zero-GPL Core".to_owned(), "Exact Frame Math".to_owned()],
        duration_ms: 45_000,
        platform: "youtube_shorts".to_owned(),
    })
    .expect("generate_seo_pack");
    assert!(!seo.hashtags.is_empty());

    let audiogram = build_audiogram_recipe(&AudiogramRequest {
        title: "Creator Tech Brief".to_owned(),
        speaker_name: "CapStudio Host".to_owned(),
        aspect_ratio: "9:16".to_owned(),
        style: AudiogramStyle::CircularPulse,
        accent_hex: "#00D4FF".to_owned(),
        duration_ms: 30_000,
    })
    .expect("build_audiogram_recipe");
    assert_eq!(audiogram.width, 1080);

    let s2v = compile_source_to_video_recipe(&SourceToVideoRequest {
        source_kind: ContentSourceKind::ScriptText,
        source_payload: "Three reasons deterministic timelines save hours.".to_owned(),
        target_duration_sec: 45,
        target_platforms: vec!["YouTube Shorts".to_owned()],
    })
    .expect("compile_source_to_video_recipe");
    assert_eq!(s2v.scene_prompts.len(), 3);
}

#[test]
fn m28_creator_tools_and_story_studio_have_zero_heap_leaks() {
    // Warm up one-time runtime/thread-local caches before profiling begins.
    run_m28_cycle();

    let report_path = std::env::temp_dir().join("capstudio-dhat-m28-heap.json");
    let _profiler = dhat::Profiler::builder()
        .testing()
        .file_name(report_path)
        .build();

    run_m28_cycle();

    let stats = dhat::HeapStats::get();
    dhat::assert_eq!(stats.curr_blocks, 0);
    dhat::assert_eq!(stats.curr_bytes, 0);
}
