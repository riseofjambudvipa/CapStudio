// SPDX-License-Identifier: Apache-2.0

//! M28.5 — Headless CLI Parity Subcommands (`story-blueprint`, `viral-auto-edit`,
//! `seo-pack`, `audiogram-recipe`, `source-to-video`).

use capstudio_autopilot::{
    AudiogramRequest, AudiogramStyle, AutoEditRequest, ContentSourceKind, SeoPackRequest,
    SourceToVideoRequest, TranscriptSegment, build_audiogram_recipe,
    compile_source_to_video_recipe, generate_seo_pack, plan_viral_auto_edit,
};
use capstudio_skills::{StoryBlueprintRequest, StoryGenre, compile_story_blueprint};
use serde_json::{Value, json};

const SCHEMA_VERSION: u32 = 1;

/// Dispatches M28 subcommands, returning `None` when `cmd` does not match an M28 command.
pub fn try_run_m28_command(cmd: &str, args: &[String]) -> Option<Result<(), String>> {
    match cmd {
        "story-blueprint" => Some(run_story_blueprint(args)),
        "viral-auto-edit" => Some(run_viral_auto_edit(args)),
        "seo-pack" => Some(run_seo_pack(args)),
        "audiogram-recipe" => Some(run_audiogram_recipe(args)),
        "source-to-video" => Some(run_source_to_video(args)),
        _ => None,
    }
}

fn emit_json(payload: &Value) {
    println!("{payload}");
}

fn next_arg<'a>(cmd: &str, flag: &str, args: &'a [String], i: &mut usize) -> Result<&'a str, String> {
    *i += 1;
    args.get(*i)
        .map(String::as_str)
        .ok_or_else(|| format!("{cmd}: missing value for {flag}"))
}

fn parse_genre(raw: &str) -> Result<StoryGenre, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "horror" => Ok(StoryGenre::Horror),
        "documentary" => Ok(StoryGenre::Documentary),
        "explainer" => Ok(StoryGenre::Explainer),
        "motivation" => Ok(StoryGenre::Motivation),
        "kids_story" | "kids-story" => Ok(StoryGenre::KidsStory),
        other => Err(format!(
            "invalid --genre '{other}'; expected horror|documentary|explainer|motivation|kids_story"
        )),
    }
}

fn parse_audiogram_style(raw: &str) -> Result<AudiogramStyle, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "waveform_bars" => Ok(AudiogramStyle::WaveformBars),
        "circular_pulse" => Ok(AudiogramStyle::CircularPulse),
        "minimal_spectrum" => Ok(AudiogramStyle::MinimalSpectrum),
        other => Err(format!(
            "invalid --style '{other}'; expected waveform_bars|circular_pulse|minimal_spectrum"
        )),
    }
}

fn parse_source_kind(raw: &str) -> Result<ContentSourceKind, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "script_text" => Ok(ContentSourceKind::ScriptText),
        "https_url" => Ok(ContentSourceKind::HttpsUrl),
        "pdf_document_ref" => Ok(ContentSourceKind::PdfDocumentRef),
        other => Err(format!(
            "invalid --kind '{other}'; expected script_text|https_url|pdf_document_ref"
        )),
    }
}

fn run_story_blueprint(args: &[String]) -> Result<(), String> {
    let (mut genre, mut title, mut scenes, mut i) =
        (StoryGenre::Horror, String::from("Midnight Corridor"), 6_usize, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--genre" => genre = parse_genre(next_arg("story-blueprint", "--genre", args, &mut i)?)?,
            "--title" => title = next_arg("story-blueprint", "--title", args, &mut i)?.to_owned(),
            "--scenes" => {
                let raw = next_arg("story-blueprint", "--scenes", args, &mut i)?;
                scenes = raw.parse::<usize>().map_err(|_| format!("invalid --scenes '{raw}'"))?;
            }
            "--json" => {}
            other => return Err(format!("unknown story-blueprint flag '{other}'")),
        }
        i += 1;
    }

    let bp = compile_story_blueprint(&StoryBlueprintRequest {
        genre,
        title,
        premise: "A deterministic faceless narrative compiled via capstudio-cli.".to_owned(),
        target_duration_ms: 60_000,
        scene_count: scenes,
        language_code: "en".to_owned(),
    })
    .map_err(|e| e.to_string())?;

    emit_json(&json!({
        "schema_version": SCHEMA_VERSION, "ok": true, "skill_id": bp.skill_id,
        "genre": bp.genre.slug(), "title": bp.title,
        "target_duration_ms": bp.target_duration_ms,
        "scene_count": bp.scenes.len(),
        "default_caption_preset": bp.default_caption_preset,
    }));
    Ok(())
}

fn run_viral_auto_edit(args: &[String]) -> Result<(), String> {
    let (mut silence_db, mut i) = (-40.0_f32, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--silence-db" => {
                let raw = next_arg("viral-auto-edit", "--silence-db", args, &mut i)?;
                silence_db = raw.parse::<f32>().map_err(|_| format!("invalid --silence-db '{raw}'"))?;
            }
            "--json" => {}
            other => return Err(format!("unknown viral-auto-edit flag '{other}'")),
        }
        i += 1;
    }

    let plan = plan_viral_auto_edit(&AutoEditRequest {
        segments: vec![
            TranscriptSegment { start_ms: 0, end_ms: 2_500, text: "Here is the exact hook!".to_owned(), rms_db: -18.0 },
            TranscriptSegment { start_ms: 2_500, end_ms: 4_000, text: "...".to_owned(), rms_db: -55.0 },
            TranscriptSegment { start_ms: 4_000, end_ms: 5_000, text: "um like basically".to_owned(), rms_db: -22.0 },
            TranscriptSegment { start_ms: 5_000, end_ms: 8_000, text: "Pure Rust keeps frame times flat.".to_owned(), rms_db: -17.0 },
        ],
        silence_threshold_db: silence_db,
        min_silence_ms: 500,
        remove_fillers: true,
        remove_retakes: true,
        enable_hook_zoom: true,
    })
    .map_err(|e| e.to_string())?;

    emit_json(&json!({
        "schema_version": SCHEMA_VERSION, "ok": true, "silence_threshold_db": silence_db,
        "original_duration_ms": plan.original_duration_ms,
        "edited_duration_ms": plan.edited_duration_ms,
        "time_saved_ms": plan.time_saved_ms,
        "cut_count": plan.cuts.len(), "zoom_keyframe_count": plan.zoom_keyframes.len(),
    }));
    Ok(())
}

fn run_seo_pack(args: &[String]) -> Result<(), String> {
    let (mut topic, mut platform, mut i) =
        (String::from("Pure Rust Video Editing"), String::from("youtube_shorts"), 0);
    while i < args.len() {
        match args[i].as_str() {
            "--topic" => topic = next_arg("seo-pack", "--topic", args, &mut i)?.to_owned(),
            "--platform" => platform = next_arg("seo-pack", "--platform", args, &mut i)?.to_owned(),
            "--json" => {}
            other => return Err(format!("unknown seo-pack flag '{other}'")),
        }
        i += 1;
    }

    let pack = generate_seo_pack(&SeoPackRequest {
        topic,
        transcript_highlights: vec!["Zero-GPL Core".to_owned(), "Deterministic Export".to_owned()],
        duration_ms: 45_000,
        platform,
    })
    .map_err(|e| e.to_string())?;

    emit_json(&json!({
        "schema_version": SCHEMA_VERSION, "ok": true, "title": pack.title,
        "hook_line": pack.hook_line, "hashtag_count": pack.hashtags.len(),
        "hashtags": pack.hashtags, "chapter_count": pack.chapters.len(),
    }));
    Ok(())
}

fn run_audiogram_recipe(args: &[String]) -> Result<(), String> {
    let (mut ratio, mut style, mut i) = (String::from("9:16"), AudiogramStyle::WaveformBars, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--ratio" => ratio = next_arg("audiogram-recipe", "--ratio", args, &mut i)?.to_owned(),
            "--style" => {
                style = parse_audiogram_style(next_arg("audiogram-recipe", "--style", args, &mut i)?)?;
            }
            "--json" => {}
            other => return Err(format!("unknown audiogram-recipe flag '{other}'")),
        }
        i += 1;
    }

    let recipe = build_audiogram_recipe(&AudiogramRequest {
        title: "Creator Tech Brief".to_owned(),
        speaker_name: "CapStudio Host".to_owned(),
        aspect_ratio: ratio,
        style,
        accent_hex: "#00D4FF".to_owned(),
        duration_ms: 30_000,
    })
    .map_err(|e| e.to_string())?;

    emit_json(&json!({
        "schema_version": SCHEMA_VERSION, "ok": true, "width": recipe.width,
        "height": recipe.height, "style": recipe.style, "accent_hex": recipe.accent_hex,
        "bar_count": recipe.bar_count, "caption_preset_slug": recipe.caption_preset_slug,
        "safe_zone_margin_pct": recipe.safe_zone_margin_pct,
    }));
    Ok(())
}

fn run_source_to_video(args: &[String]) -> Result<(), String> {
    let (mut kind, mut payload, mut i) = (
        ContentSourceKind::ScriptText,
        String::from("Three reasons deterministic timelines save hours."),
        0,
    );
    while i < args.len() {
        match args[i].as_str() {
            "--kind" => kind = parse_source_kind(next_arg("source-to-video", "--kind", args, &mut i)?)?,
            "--payload" => payload = next_arg("source-to-video", "--payload", args, &mut i)?.to_owned(),
            "--json" => {}
            other => return Err(format!("unknown source-to-video flag '{other}'")),
        }
        i += 1;
    }

    let recipe = compile_source_to_video_recipe(&SourceToVideoRequest {
        source_kind: kind,
        source_payload: payload,
        target_duration_sec: 45,
        target_platforms: vec!["YouTube Shorts".to_owned()],
    })
    .map_err(|e| e.to_string())?;

    emit_json(&json!({
        "schema_version": SCHEMA_VERSION, "ok": true, "source_kind": recipe.source_kind,
        "template_slug": recipe.template_slug,
        "scene_prompt_count": recipe.scene_prompts.len(),
        "estimated_duration_sec": recipe.estimated_duration_sec,
        "job_id": recipe.autopilot_job.job_id,
    }));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|v| (*v).to_owned()).collect()
    }

    #[test]
    fn all_five_m28_subcommands_succeed_and_reject_invalid_inputs() {
        assert!(matches!(
            try_run_m28_command("story-blueprint", &s(&["--genre", "kids_story", "--title", "Owl", "--scenes", "6", "--json"])),
            Some(Ok(()))
        ));
        assert!(matches!(
            try_run_m28_command("viral-auto-edit", &s(&["--silence-db", "-40", "--json"])),
            Some(Ok(()))
        ));
        assert!(matches!(
            try_run_m28_command("seo-pack", &s(&["--topic", "Rust Video", "--platform", "youtube_shorts", "--json"])),
            Some(Ok(()))
        ));
        assert!(matches!(
            try_run_m28_command("audiogram-recipe", &s(&["--ratio", "9:16", "--style", "circular_pulse", "--json"])),
            Some(Ok(()))
        ));
        assert!(matches!(
            try_run_m28_command("source-to-video", &s(&["--kind", "https_url", "--payload", "https://example.com/post", "--json"])),
            Some(Ok(()))
        ));
        assert!(matches!(try_run_m28_command("story-blueprint", &s(&["--genre", "unknown"])), Some(Err(_))));
        assert!(matches!(try_run_m28_command("audiogram-recipe", &s(&["--ratio", "4:3"])), Some(Err(_))));
        assert!(matches!(try_run_m28_command("source-to-video", &s(&["--kind", "pdf_document_ref", "--payload", "../secret.pdf"])), Some(Err(_))));
        assert!(matches!(try_run_m28_command("viral-auto-edit", &s(&["--silence-db", "nan-val"])), Some(Err(_))));
        assert!(matches!(try_run_m28_command("seo-pack", &s(&["--topic", "   "])), Some(Err(_))));
        assert!(try_run_m28_command("not-an-m28-command", &[]).is_none());
    }
}
