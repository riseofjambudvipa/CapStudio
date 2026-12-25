// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI exports for Milestone 28.3 — Creator & Story Engines (`#107–#111`).

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_autopilot::{
    AudiogramRequest, AudiogramStyle, AutoEditRequest, AutopilotJobRunner, ContentSourceKind,
    DeterministicDryRunExecutor, SeoPackRequest, SourceToVideoRequest, TranscriptSegment,
    build_audiogram_recipe, compile_source_to_video_recipe, generate_seo_pack,
    plan_viral_auto_edit,
};
use capstudio_skills::{
    SkillDocumentKind, StoryBlueprintRequest, StoryGenre, compile_story_blueprint,
    parse_skill_markdown,
};
use capstudio_templates::{CaptionPresetId, builtin_caption_preset};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

fn d_true() -> bool { true }
fn d_genre() -> String { "horror".to_string() }
fn d_story_title() -> String { "Midnight Corridor".to_string() }
fn d_premise() -> String { "A lone archivist hears footsteps in an empty wing.".to_string() }
fn d_story_dur_ms() -> u64 { 60_000 }
fn d_scene_count() -> usize { 6 }
fn d_lang() -> String { "en".to_string() }
fn d_silence_db() -> f32 { -40.0 }
fn d_min_silence_ms() -> u64 { 350 }
fn d_topic() -> String { "AI Horror Story Workflow".to_string() }
fn d_seo_dur_ms() -> u64 { 180_000 }
fn d_platform() -> String { "youtube_shorts".to_string() }
fn d_ag_title() -> String { "Creator Podcast Clip".to_string() }
fn d_speaker() -> String { "Host".to_string() }
fn d_ratio() -> String { "9:16".to_string() }
fn d_ag_style() -> String { "waveform_bars".to_string() }
fn d_accent() -> String { "#FF3366".to_string() }
fn d_ag_dur_ms() -> u64 { 45_000 }
fn d_src_kind() -> String { "script_text".to_string() }
fn d_src_payload() -> String {
    "A lone archivist hears footsteps in an empty wing. The lights flicker across the cold marble floor. Tonight, the archive remembers everything.".to_string()
}
fn d_target_dur_sec() -> u32 { 60 }
fn d_platforms() -> Vec<String> {
    vec!["youtube_shorts".to_string(), "instagram_reels".to_string()]
}
fn d_highlights() -> Vec<String> {
    vec![
        "Choosing atmospheric room sets".to_string(),
        "Syncing sound-driven kinetic captions".to_string(),
        "Exporting Shorts-ready chapters".to_string(),
    ]
}
fn d_segments() -> Vec<TranscriptSegment> {
    vec![
        TranscriptSegment { start_ms: 0, end_ms: 700, text: "...".to_string(), rms_db: -48.0 },
        TranscriptSegment { start_ms: 700, end_ms: 1_200, text: "um".to_string(), rms_db: -18.0 },
        TranscriptSegment { start_ms: 1_200, end_ms: 3_000, text: "Today we build a fast editor".to_string(), rms_db: -16.0 },
        TranscriptSegment { start_ms: 3_000, end_ms: 5_000, text: "Today we build a really fast editor!".to_string(), rms_db: -15.0 },
        TranscriptSegment { start_ms: 5_000, end_ms: 7_200, text: "And export cleanly in one click".to_string(), rms_db: -15.5 },
    ]
}

#[derive(Debug, Deserialize)]
struct StoryBlueprintReq {
    #[serde(default = "d_genre")] genre: String,
    #[serde(default = "d_story_title")] title: String,
    #[serde(default = "d_premise")] premise: String,
    #[serde(default = "d_story_dur_ms")] target_duration_ms: u64,
    #[serde(default = "d_scene_count")] scene_count: usize,
    #[serde(default = "d_lang")] language_code: String,
}

#[derive(Debug, Deserialize)]
struct ViralAutoEditReq {
    #[serde(default = "d_segments")] segments: Vec<TranscriptSegment>,
    #[serde(default = "d_silence_db")] silence_threshold_db: f32,
    #[serde(default = "d_min_silence_ms")] min_silence_ms: u64,
    #[serde(default = "d_true")] remove_fillers: bool,
    #[serde(default = "d_true")] remove_retakes: bool,
    #[serde(default = "d_true")] enable_hook_zoom: bool,
}

#[derive(Debug, Deserialize)]
struct SeoPackReq {
    #[serde(default = "d_topic")] topic: String,
    #[serde(default = "d_highlights")] transcript_highlights: Vec<String>,
    #[serde(default = "d_seo_dur_ms")] duration_ms: u64,
    #[serde(default = "d_platform")] platform: String,
}

#[derive(Debug, Deserialize)]
struct AudiogramReq {
    #[serde(default = "d_ag_title")] title: String,
    #[serde(default = "d_speaker")] speaker_name: String,
    #[serde(default = "d_ratio")] aspect_ratio: String,
    #[serde(default = "d_ag_style")] style: String,
    #[serde(default = "d_accent")] accent_hex: String,
    #[serde(default = "d_ag_dur_ms")] duration_ms: u64,
}

#[derive(Debug, Deserialize)]
struct SourceToVideoReq {
    #[serde(default = "d_src_kind")] source_kind: String,
    #[serde(default = "d_src_payload")] source_payload: String,
    #[serde(default = "d_target_dur_sec")] target_duration_sec: u32,
    #[serde(default = "d_platforms")] target_platforms: Vec<String>,
}

fn parse_req<T: for<'de> Deserialize<'de>>(raw: &str, label: &str) -> Result<T, String> {
    if raw.trim().is_empty() {
        return Err(format!("{label} request JSON must not be empty"));
    }
    serde_json::from_str(raw).map_err(|err| format!("invalid {label} JSON: {err}"))
}

fn handle_story_blueprint(request_json: &str) -> Result<String, String> {
    let req: StoryBlueprintReq = parse_req(request_json, "story blueprint")?;
    let genre = StoryGenre::from_slug(&req.genre)
        .ok_or_else(|| format!("unsupported genre '{}'", req.genre))?;
    let bp = compile_story_blueprint(&StoryBlueprintRequest {
        genre,
        title: req.title,
        premise: req.premise,
        target_duration_ms: req.target_duration_ms,
        scene_count: req.scene_count,
        language_code: req.language_code,
    })
    .map_err(|e| e.to_string())?;
    let skill_markdown_valid = parse_skill_markdown(&bp.skill_markdown, SkillDocumentKind::Skill).is_ok();
    let motion_markdown_valid = parse_skill_markdown(&bp.motion_markdown, SkillDocumentKind::Motion).is_ok();
    Ok(json!({
        "ok": true,
        "data": {
            "skill_id": bp.skill_id,
            "genre": bp.genre.slug(),
            "title": bp.title,
            "language_code": bp.language_code,
            "target_duration_ms": bp.target_duration_ms,
            "default_caption_preset": bp.default_caption_preset,
            "scene_count": bp.scenes.len(),
            "scenes": bp.scenes,
            "skill_markdown_valid": skill_markdown_valid,
            "motion_markdown_valid": motion_markdown_valid,
            "skill_markdown": bp.skill_markdown,
            "motion_markdown": bp.motion_markdown,
        }
    })
    .to_string())
}

fn handle_viral_auto_edit(request_json: &str) -> Result<String, String> {
    let req: ViralAutoEditReq = parse_req(request_json, "viral auto edit")?;
    if !req.silence_threshold_db.is_finite() {
        return Err("silence_threshold_db must be finite".to_string());
    }
    let plan = plan_viral_auto_edit(&AutoEditRequest {
        segments: req.segments,
        silence_threshold_db: req.silence_threshold_db,
        min_silence_ms: req.min_silence_ms,
        remove_fillers: req.remove_fillers,
        remove_retakes: req.remove_retakes,
        enable_hook_zoom: req.enable_hook_zoom,
    })
    .map_err(|e| e.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "original_duration_ms": plan.original_duration_ms,
            "edited_duration_ms": plan.edited_duration_ms,
            "time_saved_ms": plan.time_saved_ms,
            "cut_count": plan.cuts.len(),
            "zoom_keyframe_count": plan.zoom_keyframes.len(),
            "hook_window_ms": plan.hook_window_ms,
            "cuts": plan.cuts,
            "zoom_keyframes": plan.zoom_keyframes,
        }
    })
    .to_string())
}

fn handle_seo_pack(request_json: &str) -> Result<String, String> {
    let req: SeoPackReq = parse_req(request_json, "seo pack")?;
    let pack = generate_seo_pack(&SeoPackRequest {
        topic: req.topic,
        transcript_highlights: req.transcript_highlights,
        duration_ms: req.duration_ms,
        platform: req.platform,
    })
    .map_err(|e| e.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "title": pack.title,
            "hook_line": pack.hook_line,
            "description": pack.description,
            "hashtags": pack.hashtags,
            "chapters": pack.chapters,
        }
    })
    .to_string())
}

fn handle_audiogram_recipe(request_json: &str) -> Result<String, String> {
    let req: AudiogramReq = parse_req(request_json, "audiogram recipe")?;
    let style_key = req.style.trim().to_ascii_lowercase();
    let (style, preset_id, caption_font_scale) = match style_key.as_str() {
        "waveform_bars" => (AudiogramStyle::WaveformBars, CaptionPresetId::HormoziPop, 1.25_f32),
        "circular_pulse" => (AudiogramStyle::CircularPulse, CaptionPresetId::NeonKaraokePulse, 1.10_f32),
        "minimal_spectrum" => (AudiogramStyle::MinimalSpectrum, CaptionPresetId::DocumentaryLowerThird, 0.95_f32),
        other => return Err(format!("unsupported audiogram style '{other}'")),
    };
    let recipe = build_audiogram_recipe(&AudiogramRequest {
        title: req.title,
        speaker_name: req.speaker_name,
        aspect_ratio: req.aspect_ratio,
        style,
        accent_hex: req.accent_hex,
        duration_ms: req.duration_ms,
    })
    .map_err(|e| e.to_string())?;
    let _preset = builtin_caption_preset(preset_id);
    Ok(json!({
        "ok": true,
        "data": {
            "width": recipe.width,
            "height": recipe.height,
            "style": style_key,
            "accent_hex": recipe.accent_hex,
            "speaker_label": recipe.speaker_label,
            "caption_preset_slug": recipe.caption_preset_slug,
            "caption_font_scale": caption_font_scale,
            "bar_count": recipe.bar_count,
            "safe_zone_margin_pct": recipe.safe_zone_margin_pct,
            "duration_ms": recipe.duration_ms,
        }
    })
    .to_string())
}

fn handle_source_to_video(request_json: &str) -> Result<String, String> {
    let req: SourceToVideoReq = parse_req(request_json, "source to video")?;
    let kind_key = req.source_kind.trim().to_ascii_lowercase();
    let source_kind = match kind_key.as_str() {
        "script_text" => ContentSourceKind::ScriptText,
        "https_url" => ContentSourceKind::HttpsUrl,
        "pdf_document_ref" => ContentSourceKind::PdfDocumentRef,
        other => return Err(format!("unsupported source_kind '{other}'")),
    };
    let recipe = compile_source_to_video_recipe(&SourceToVideoRequest {
        source_kind,
        source_payload: req.source_payload,
        target_duration_sec: req.target_duration_sec,
        target_platforms: req.target_platforms,
    })
    .map_err(|e| e.to_string())?;
    let mut runner = AutopilotJobRunner::new(recipe.autopilot_job).map_err(|e| e.to_string())?;
    let mut executor = DeterministicDryRunExecutor::default();
    let state = runner.run_until_gate(&mut executor).map_err(|e| e.to_string())?;
    let lifecycle_state = format!("{state:?}");
    Ok(json!({
        "ok": true,
        "data": {
            "source_kind": kind_key,
            "template_slug": recipe.template_slug,
            "scene_count": recipe.scene_prompts.len(),
            "scene_prompts": recipe.scene_prompts,
            "estimated_duration_sec": recipe.estimated_duration_sec,
            "checkpoint_count": runner.checkpoints().len(),
            "lifecycle_state": lifecycle_state,
        }
    })
    .to_string())
}

fn invoke_m28_json_ffi(
    symbol: &str,
    req_json: *const c_char,
    handler: fn(&str) -> Result<String, String>,
) -> *mut c_char {
    catch_unwind(AssertUnwindSafe(|| {
        if req_json.is_null() {
            return error_json("req_json pointer must not be null");
        }
        // SAFETY: Caller guarantees a valid NUL-terminated C string when non-null.
        let raw = unsafe { CStr::from_ptr(req_json) };
        if raw.to_bytes().len() > MAX_FFI_PAYLOAD_BYTES {
            return error_json(&format!(
                "req_json payload length {} exceeds MAX_FFI_PAYLOAD_BYTES ({MAX_FFI_PAYLOAD_BYTES})",
                raw.to_bytes().len()
            ));
        }
        let Ok(spec) = raw.to_str() else {
            return error_json("req_json must be valid UTF-8");
        };
        match handler(spec) {
            Ok(payload) => into_c_string(&payload),
            Err(msg) => error_json(&msg),
        }
    }))
    .unwrap_or_else(|_| error_json(&format!("panic caught inside {symbol}")))
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_story_blueprint_json(req_json: *const c_char) -> *mut c_char {
    invoke_m28_json_ffi("capstudio_story_blueprint_json", req_json, handle_story_blueprint)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_viral_auto_edit_json(req_json: *const c_char) -> *mut c_char {
    invoke_m28_json_ffi("capstudio_viral_auto_edit_json", req_json, handle_viral_auto_edit)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_seo_pack_json(req_json: *const c_char) -> *mut c_char {
    invoke_m28_json_ffi("capstudio_seo_pack_json", req_json, handle_seo_pack)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_audiogram_recipe_json(req_json: *const c_char) -> *mut c_char {
    invoke_m28_json_ffi("capstudio_audiogram_recipe_json", req_json, handle_audiogram_recipe)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_source_to_video_json(req_json: *const c_char) -> *mut c_char {
    invoke_m28_json_ffi("capstudio_source_to_video_json", req_json, handle_source_to_video)
}
