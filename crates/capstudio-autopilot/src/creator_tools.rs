// SPDX-License-Identifier: Apache-2.0

//! Deterministic creator tools engine: 1-Click Viral Auto-Edit, SEO Metadata Pack,
//! Audiogram/Podcast Visualizer Recipe, and Script/URL/PDF-to-Video Recipe compiler.

use std::collections::BTreeSet;
use serde::{Deserialize, Serialize};
use crate::error::{AutopilotError, AutopilotResult};
use crate::pipeline::AutopilotJobSpec;

const FILLER_WORDS: &[&str] = &["um", "uh", "umm", "uhh", "like", "basically", "actually"];

fn invalid(reason: &'static str) -> AutopilotError {
    AutopilotError::InvalidJobSpec { reason }
}
/// A single timestamped transcript segment with measured audio loudness.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TranscriptSegment {
    /// Segment start time in milliseconds.
    pub start_ms: u64,
    /// Segment end time in milliseconds (must exceed `start_ms`).
    pub end_ms: u64,
    /// Spoken transcript text for this segment.
    pub text: String,
    /// Average segment loudness in decibels full scale (dBFS).
    pub rms_db: f32,
}
/// Reason a transcript segment was scheduled for removal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CutReason {
    /// Segment stayed at or below the silence threshold for at least `min_silence_ms`.
    Silence,
    /// Segment consisted solely of filler words or phrases.
    FillerWord,
    /// Segment was an earlier failed retake overlapping heavily with the following segment.
    RetakeDuplicate,
}
/// A time range marked for removal during auto-editing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CutRange {
    /// Cut start timestamp in milliseconds.
    pub start_ms: u64,
    /// Cut end timestamp in milliseconds.
    pub end_ms: u64,
    /// Classification describing why this range was cut.
    pub reason: CutReason,
    /// Human-readable explanation of the cut decision.
    pub detail: String,
}
/// A deterministic camera zoom keyframe for hook punch-ins and retention cadence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ZoomKeyframe {
    /// Timestamp where the zoom keyframe applies, in milliseconds.
    pub time_ms: u64,
    /// Uniform scale factor in `1.00..=1.18`.
    pub scale: f32,
    /// Human-readable reason for this zoom change.
    pub reason: String,
}
/// Configuration input for the 1-Click Viral Auto-Edit planner.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutoEditRequest {
    /// Ordered transcript segments to analyze.
    pub segments: Vec<TranscriptSegment>,
    /// Loudness threshold (dBFS) at or below which a segment counts as silence.
    pub silence_threshold_db: f32,
    /// Minimum duration (ms) required to cut a silent segment.
    pub min_silence_ms: u64,
    /// Whether to detect and remove filler-word segments.
    pub remove_fillers: bool,
    /// Whether to detect and cut earlier failed retake duplicates.
    pub remove_retakes: bool,
    /// Whether to emit a 3-second hook punch-in zoom keyframe sequence.
    pub enable_hook_zoom: bool,
}
/// Output edit plan containing cuts, retention zoom keyframes, and duration savings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutoEditPlan {
    /// Original span duration in milliseconds.
    pub original_duration_ms: u64,
    /// Remaining duration after applying all cuts, in milliseconds.
    pub edited_duration_ms: u64,
    /// Total duration removed by cuts, in milliseconds.
    pub time_saved_ms: u64,
    /// Ordered list of time ranges to cut.
    pub cuts: Vec<CutRange>,
    /// Deterministic zoom keyframes (`scale` within `1.00..=1.18`).
    pub zoom_keyframes: Vec<ZoomKeyframe>,
    /// Hook window duration in milliseconds (capped at `3_000`).
    pub hook_window_ms: u64,
}
/// Plans silence removal, filler cuts, retake deduplication, and deterministic zoom keyframes.
pub fn plan_viral_auto_edit(req: &AutoEditRequest) -> AutopilotResult<AutoEditPlan> {
    if req.segments.is_empty() {
        return Err(invalid("segments must not be empty"));
    }
    let (mut min_start, mut max_end) = (u64::MAX, 0_u64);
    for seg in &req.segments {
        if seg.end_ms <= seg.start_ms {
            return Err(invalid("segment end_ms must be greater than start_ms"));
        }
        min_start = min_start.min(seg.start_ms);
        max_end = max_end.max(seg.end_ms);
    }
    let original_duration_ms = max_end.saturating_sub(min_start);
    let mut cuts = Vec::new();
    let mut kept: Vec<&TranscriptSegment> = Vec::new();
    for seg in &req.segments {
        let dur_ms = seg.end_ms.saturating_sub(seg.start_ms);
        if seg.rms_db <= req.silence_threshold_db && dur_ms >= req.min_silence_ms {
            cuts.push(CutRange { start_ms: seg.start_ms, end_ms: seg.end_ms, reason: CutReason::Silence, detail: format!("silence ({:.1} dB, {} ms)", seg.rms_db, dur_ms) });
            continue;
        }
        if req.remove_fillers && is_filler_segment(&seg.text) {
            cuts.push(CutRange { start_ms: seg.start_ms, end_ms: seg.end_ms, reason: CutReason::FillerWord, detail: format!("filler phrase: {}", seg.text.trim()) });
            continue;
        }
        if req.remove_retakes
            && let Some(prev) = kept.last().copied()
            && word_overlap_pct(&prev.text, &seg.text) >= 75
        {
            kept.pop();
            cuts.push(CutRange { start_ms: prev.start_ms, end_ms: prev.end_ms, reason: CutReason::RetakeDuplicate, detail: "earlier retake superseded by next segment".to_owned() });
        }
        kept.push(seg);
    }
    cuts.sort_by_key(|c| (c.start_ms, c.end_ms));
    let time_saved_ms = cuts
        .iter()
        .fold(0_u64, |acc, c| acc.saturating_add(c.end_ms.saturating_sub(c.start_ms)))
        .min(original_duration_ms);
    let edited_duration_ms = original_duration_ms.saturating_sub(time_saved_ms);
    let hook_window_ms = original_duration_ms.min(3_000);
    let zoom_keyframes = build_zoom_keyframes(min_start, hook_window_ms, &kept, req.enable_hook_zoom);
    Ok(AutoEditPlan { original_duration_ms, edited_duration_ms, time_saved_ms, cuts, zoom_keyframes, hook_window_ms })
}
fn normalize_words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}
fn is_filler_segment(text: &str) -> bool {
    let words = normalize_words(text);
    if words.is_empty() {
        return false;
    }
    let mut i = 0;
    while i < words.len() {
        if i + 1 < words.len() && words[i] == "you" && words[i + 1] == "know" {
            i += 2;
        } else if FILLER_WORDS.contains(&words[i].as_str()) {
            i += 1;
        } else {
            return false;
        }
    }
    true
}
fn word_overlap_pct(a: &str, b: &str) -> u64 {
    let set_a: BTreeSet<String> = normalize_words(a).into_iter().collect();
    let set_b: BTreeSet<String> = normalize_words(b).into_iter().collect();
    let denom = set_a.len().max(set_b.len());
    if denom == 0 {
        return 0;
    }
    ((set_a.intersection(&set_b).count() as u64) * 100) / (denom as u64)
}
fn build_zoom_keyframes(
    origin_ms: u64,
    hook_window_ms: u64,
    kept: &[&TranscriptSegment],
    enable_hook_zoom: bool,
) -> Vec<ZoomKeyframe> {
    let mut keyframes = Vec::new();
    if enable_hook_zoom {
        keyframes.push(ZoomKeyframe { time_ms: origin_ms, scale: 1.12, reason: "hook punch-in (0-3s)".to_owned() });
        keyframes.push(ZoomKeyframe { time_ms: origin_ms.saturating_add(hook_window_ms), scale: 1.00, reason: "hook release".to_owned() });
    }
    let cadence_scales = [1.08_f32, 1.14, 1.18, 1.00];
    for (idx, seg) in kept.iter().enumerate() {
        let emphasis = seg.text.contains('!');
        if (emphasis || idx % 2 == 1) && seg.start_ms > origin_ms.saturating_add(hook_window_ms) {
            let reason = if emphasis { "emphasis beat zoom" } else { "cadence retention zoom" };
            keyframes.push(ZoomKeyframe { time_ms: seg.start_ms, scale: cadence_scales[idx % cadence_scales.len()].clamp(1.00, 1.18), reason: reason.to_owned() });
        }
    }
    keyframes.sort_by_key(|k| k.time_ms);
    keyframes
}
/// A single chapter marker formatted for video descriptions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterEntry {
    /// Chapter start timestamp in milliseconds.
    pub timestamp_ms: u64,
    /// Human-readable `MM:SS` formatted timestamp.
    pub formatted_time: String,
    /// Short chapter heading label.
    pub label: String,
}
/// Input parameters for generating platform-ready SEO metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeoPackRequest {
    /// Core video topic or title seed.
    pub topic: String,
    /// Highlight lines extracted from the transcript.
    pub transcript_highlights: Vec<String>,
    /// Total video duration in milliseconds (must be `> 0`).
    pub duration_ms: u64,
    /// Target publishing platform name.
    pub platform: String,
}
/// Generated SEO pack containing title, hook, description, hashtags, and chapters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeoMetadataPack {
    /// Optimized video title.
    pub title: String,
    /// High-retention opening hook line.
    pub hook_line: String,
    /// Description body including chapter timestamps.
    pub description: String,
    /// Lowercase deduplicated hashtags prefixed with `#`.
    pub hashtags: Vec<String>,
    /// Ordered chapter markers formatted as `MM:SS`.
    pub chapters: Vec<ChapterEntry>,
}
/// Generates a deterministic SEO metadata pack with clean `MM:SS` chapter markers.
pub fn generate_seo_pack(req: &SeoPackRequest) -> AutopilotResult<SeoMetadataPack> {
    let topic = req.topic.trim();
    if topic.is_empty() {
        return Err(invalid("topic must not be empty"));
    }
    if req.duration_ms == 0 {
        return Err(invalid("duration_ms must be > 0"));
    }
    let platform = if req.platform.trim().is_empty() { "Video" } else { req.platform.trim() };
    let clean: Vec<&str> = req.transcript_highlights.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    let mut chapters = vec![ChapterEntry { timestamp_ms: 0, formatted_time: format_mm_ss(0), label: "Intro".to_owned() }];
    let count = clean.len() as u64;
    for (idx, highlight) in clean.iter().enumerate() {
        let timestamp_ms = (req.duration_ms.saturating_mul((idx as u64) + 1)) / (count + 1);
        chapters.push(ChapterEntry { timestamp_ms, formatted_time: format_mm_ss(timestamp_ms), label: (*highlight).to_owned() });
    }
    let mut tag_set = BTreeSet::new();
    for seed in normalize_words(topic).into_iter().take(4).filter(|s| s.len() >= 3) {
        tag_set.insert(format!("#{seed}"));
    }
    for seed in normalize_words(platform).into_iter().take(2) {
        tag_set.insert(format!("#{seed}"));
    }
    tag_set.insert("#capstudio".to_owned());
    let chapter_lines: Vec<String> = chapters.iter().map(|c| format!("{} {}", c.formatted_time, c.label)).collect();
    let hook_line = format!("Stop scrolling: here is what actually matters about {topic}.");
    let description = format!("{hook_line}\n\nOptimized for {platform}.\n\nChapters:\n{}", chapter_lines.join("\n"));
    Ok(SeoMetadataPack {
        title: format!("{topic} | {platform}"),
        hook_line,
        description,
        hashtags: tag_set.into_iter().collect(),
        chapters,
    })
}
fn format_mm_ss(timestamp_ms: u64) -> String {
    let total_secs = timestamp_ms / 1_000;
    format!("{:02}:{:02}", total_secs / 60, total_secs % 60)
}
/// Visual rendering style for generated podcast audiograms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudiogramStyle {
    /// Classic vertical animated amplitude bars.
    WaveformBars,
    /// Radial circular pulse reacting to voice energy.
    CircularPulse,
    /// Minimal low-profile frequency spectrum line.
    MinimalSpectrum,
}
/// Request specification for building an audiogram visualizer recipe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudiogramRequest {
    /// Episode or clip title.
    pub title: String,
    /// Featured speaker name.
    pub speaker_name: String,
    /// Target frame aspect ratio: `"9:16"`, `"1:1"`, or `"16:9"`.
    pub aspect_ratio: String,
    /// Waveform visualizer style.
    pub style: AudiogramStyle,
    /// Accent color encoded strictly as `#RRGGBB`.
    pub accent_hex: String,
    /// Audio clip duration in milliseconds (must be `> 0`).
    pub duration_ms: u64,
}
/// Deterministic render recipe for a podcast/audio visualizer clip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudiogramRecipe {
    /// Output frame width in pixels.
    pub width: u32,
    /// Output frame height in pixels.
    pub height: u32,
    /// Chosen waveform visualizer style.
    pub style: AudiogramStyle,
    /// Validated uppercase `#RRGGBB` accent color.
    pub accent_hex: String,
    /// Formatted speaker overlay label.
    pub speaker_label: String,
    /// Caption preset identifier matched to the visualizer style.
    pub caption_preset_slug: String,
    /// Number of visualizer bars/segments to render.
    pub bar_count: u16,
    /// Safe-zone margin percentage for platform UI chrome.
    pub safe_zone_margin_pct: u8,
    /// Clip duration in milliseconds.
    pub duration_ms: u64,
}
/// Validates parameters and builds a deterministic audiogram render recipe.
pub fn build_audiogram_recipe(req: &AudiogramRequest) -> AutopilotResult<AudiogramRecipe> {
    if req.title.trim().is_empty() || req.speaker_name.trim().is_empty() || req.duration_ms == 0 {
        return Err(invalid("title, speaker_name must be non-empty and duration_ms > 0"));
    }
    let hex = req.accent_hex.trim();
    if hex.len() != 7 || !hex.starts_with('#') || !hex[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(invalid("accent_hex must be formatted as #RRGGBB"));
    }
    let (width, height, safe_zone_margin_pct) = match req.aspect_ratio.trim() {
        "9:16" => (1080, 1920, 12),
        "1:1" => (1080, 1080, 8),
        "16:9" => (1920, 1080, 6),
        _ => return Err(invalid("aspect_ratio must be 9:16, 1:1, or 16:9")),
    };
    let (caption_preset_slug, bar_count) = match req.style {
        AudiogramStyle::WaveformBars => ("submagic_bold_pop", 48),
        AudiogramStyle::CircularPulse => ("podcast_clean_glow", 64),
        AudiogramStyle::MinimalSpectrum => ("minimal_editorial_line", 32),
    };
    Ok(AudiogramRecipe {
        width,
        height,
        style: req.style,
        accent_hex: hex.to_ascii_uppercase(),
        speaker_label: req.speaker_name.trim().to_owned(),
        caption_preset_slug: caption_preset_slug.to_owned(),
        bar_count,
        safe_zone_margin_pct,
        duration_ms: req.duration_ms,
    })
}
/// Supported input source kinds for Script/URL/PDF-to-Video compilation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContentSourceKind {
    /// Raw creator script text.
    ScriptText,
    /// Remote HTTPS web article or reference URL (`https://` enforced).
    HttpsUrl,
    /// Relative local PDF document path (traversal rejected, `.pdf` enforced).
    PdfDocumentRef,
}
/// Request payload for compiling raw content into an executable autopilot video recipe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceToVideoRequest {
    /// Kind of input payload provided.
    pub source_kind: ContentSourceKind,
    /// Script body, `https://` URL, or safe relative `.pdf` reference.
    pub source_payload: String,
    /// Desired output duration in seconds (`1..=3600`).
    pub target_duration_sec: u32,
    /// Target publishing platforms.
    pub target_platforms: Vec<String>,
}
/// Compiled video production recipe paired with a validated `AutopilotJobSpec`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceToVideoRecipe {
    /// Input source kind used to compile this recipe.
    pub source_kind: ContentSourceKind,
    /// Selected visual template slug.
    pub template_slug: String,
    /// Ordered storyboard scene prompts.
    pub scene_prompts: Vec<String>,
    /// Estimated final duration in seconds.
    pub estimated_duration_sec: u32,
    /// Ready-to-run specification accepted by `AutopilotJobRunner`.
    pub autopilot_job: AutopilotJobSpec,
}
/// Validates input safety constraints and compiles a source into an autopilot video recipe.
pub fn compile_source_to_video_recipe(req: &SourceToVideoRequest) -> AutopilotResult<SourceToVideoRecipe> {
    let payload = req.source_payload.trim();
    if payload.is_empty() {
        return Err(invalid("source_payload must not be empty"));
    }
    let (template_slug, topic_title, job_id, scene_prompts) = match req.source_kind {
        ContentSourceKind::ScriptText => (
            "kinetic_script_story",
            "Script-to-Video Story".to_owned(),
            "s2v_script_01",
            vec!["Hook card introducing core thesis".to_owned(), format!("Animated kinetic typography: {}", payload.chars().take(80).collect::<String>()), "Call-to-action closing slate".to_owned()],
        ),
        ContentSourceKind::HttpsUrl => {
            if !payload.starts_with("https://") || payload.len() <= "https://".len() {
                return Err(invalid("HttpsUrl source_payload must start with https://"));
            }
            ("article_explainer_vertical", format!("Explainer: {}", payload.chars().take(48).collect::<String>()), "s2v_url_01", vec![format!("Headline card sourced from {payload}"), "Three key takeaway visual callouts".to_owned(), "Source attribution and CTA outro".to_owned()])
        }
        ContentSourceKind::PdfDocumentRef => {
            if payload.starts_with('/') || payload.starts_with('\\') || payload.contains("..") || !payload.to_ascii_lowercase().ends_with(".pdf") {
                return Err(invalid("PdfDocumentRef must be a relative .pdf path without traversal"));
            }
            ("pdf_brief_deck", format!("Brief: {payload}"), "s2v_pdf_01", vec![format!("Cover frame summarizing {payload}"), "Highlighted chart and stat breakdown".to_owned(), "Executive takeaway summary card".to_owned()])
        }
    };
    let autopilot_job = AutopilotJobSpec {
        job_id: job_id.to_owned(),
        topic_title,
        target_duration_sec: req.target_duration_sec,
        max_llm_tokens_budget: 2_000,
        require_human_approval: true,
        target_platforms: req.target_platforms.clone(),
    };
    autopilot_job.validate()?;
    Ok(SourceToVideoRecipe {
        source_kind: req.source_kind,
        template_slug: template_slug.to_owned(),
        scene_prompts,
        estimated_duration_sec: req.target_duration_sec,
        autopilot_job,
    })
}
