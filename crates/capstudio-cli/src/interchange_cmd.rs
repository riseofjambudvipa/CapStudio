// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Headless Interchange CLI Subcommands
// Module:      crates/capstudio-cli/src/interchange_cmd.rs
// Purpose:     Implements `interchange-export` and `interchange-verify` using
//              `capstudio-interchange` (OTIO, FCPXML 1.11, SMPTE ST 12-1 DF/NDF).
// Platforms:   Windows, macOS, Linux
// Invariants:  Fail-closed path traversal and extension guards; zero stubs.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

use capstudio_interchange::fcpxml::FCPXML_VERSION;
use capstudio_interchange::{
    AssetClip, AssetResource, AudioClip, AudioRole, Clip, Composable, ExternalReference,
    FcpxmlDocument, FcpxmlMarker, FcpxmlTime, FormatResource, Marker, MediaReference,
    RationalTime, Resources, Sequence, SpineItem, TcFormat, TimeRange, Timebase, Timecode,
    Timeline, Track, TrackKind, Transition,
};
use serde_json::{Value, json};

const DEMO_TIMELINE_NAME: &str = "CapStudio Demo Conform";
const DEMO_EVENT_NAME: &str = "CapStudio Conform Event";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InterchangeFormat {
    Otio,
    Fcpxml,
}

impl InterchangeFormat {
    fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "otio" => Ok(Self::Otio),
            "fcpxml" => Ok(Self::Fcpxml),
            other => Err(format!("unknown interchange format '{other}'. expected: otio | fcpxml")),
        }
    }

    const fn expected_ext(self) -> &'static str {
        match self {
            Self::Otio => "otio",
            Self::Fcpxml => "fcpxml",
        }
    }
}

fn validate_interchange_path(raw: &str, expected_ext: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("path must not be empty".to_owned());
    }
    if trimmed.contains('\0') {
        return Err("path must not contain NUL bytes".to_owned());
    }
    let path = PathBuf::from(trimmed);
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("path traversal ('..') is forbidden".to_owned());
    }
    if !path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case(expected_ext)) {
        return Err(format!("path must end with .{expected_ext}"));
    }
    Ok(path)
}

pub fn run_interchange_export(raw_fmt: &str, raw_out: &str) -> Result<Value, String> {
    let format = InterchangeFormat::parse(raw_fmt)?;
    let out_path = validate_interchange_path(raw_out, format.expected_ext())?;
    match format {
        InterchangeFormat::Otio => export_otio(&out_path),
        InterchangeFormat::Fcpxml => export_fcpxml(&out_path),
    }
}

pub fn run_interchange_verify(raw_fmt: &str, raw_in: &str) -> Result<Value, String> {
    let format = InterchangeFormat::parse(raw_fmt)?;
    let in_path = validate_interchange_path(raw_in, format.expected_ext())?;
    let raw = fs::read_to_string(&in_path)
        .map_err(|e| format!("failed to read {}: {e}", in_path.display()))?;
    if raw.trim().is_empty() {
        return Err(format!("interchange file is empty: {}", in_path.display()));
    }
    match format {
        InterchangeFormat::Otio => verify_otio(&in_path, &raw),
        InterchangeFormat::Fcpxml => verify_fcpxml(&in_path, &raw),
    }
}

fn otio_range(start: i64, dur: i64, tb: Timebase) -> TimeRange {
    TimeRange::new(RationalTime::from_frames(start, tb), RationalTime::from_frames(dur, tb))
}

fn otio_clip(name: &str, media_name: &str, url: &str, avail: TimeRange, src: TimeRange, meta: Value) -> Clip {
    let media = MediaReference::External(ExternalReference::new(media_name, url, Some(avail)));
    let mut clip = Clip::new(name, media, Some(src));
    clip.set_capstudio_metadata(meta);
    clip
}

fn export_otio(out_path: &Path) -> Result<Value, String> {
    let tb = Timebase::FPS_29_97;
    let start_tc = Timecode::new(1, 0, 0, 0, tb, true).map_err(|e| e.to_string())?;
    let mut timeline = Timeline::new(
        DEMO_TIMELINE_NAME,
        Some(RationalTime::from_frames(start_tc.to_frames() as i64, tb)),
    );
    timeline.set_capstudio_metadata(json!({
        "generator": "capstudio-cli", "timebase": tb.to_string(),
        "drop_frame": true, "start_timecode": start_tc.to_string(),
    }));

    let vmeta = json!({ "color_space": "Rec.709", "codec": "av01" });
    let mut clip1 = otio_clip(
        "Scene_01_Intro", "scene_01.mp4", "file:///media/scene_01.mp4",
        otio_range(0, 300, tb), otio_range(0, 150, tb), vmeta.clone(),
    );
    clip1.markers.push(Marker::new("Intro Beat", "GREEN", "Opening title reveal", otio_range(30, 1, tb)));

    let dissolve = Transition::new(
        "Cross Dissolve", "SMPTE_Dissolve",
        RationalTime::from_frames(15, tb), RationalTime::from_frames(15, tb),
    );

    let mut clip2 = otio_clip(
        "Scene_02_Main", "scene_02.mp4", "file:///media/scene_02.mp4",
        otio_range(0, 600, tb), otio_range(30, 150, tb), vmeta,
    );
    clip2.markers.push(Marker::new("Key Moment", "RED", "Primary callout", otio_range(90, 1, tb)));

    let mut v1 = Track::new("V1", TrackKind::Video);
    v1.children = vec![Composable::Clip(clip1), Composable::Transition(dissolve), Composable::Clip(clip2)];

    let mut a1 = Track::new("A1_Dialogue", TrackKind::Audio);
    a1.children.push(Composable::Clip(otio_clip(
        "VO_Track_01", "vo_01.wav", "file:///media/vo_01.wav",
        otio_range(0, 300, tb), otio_range(0, 300, tb),
        json!({ "audio_role": "dialogue", "channels": 2, "sample_rate": 48_000 }),
    )));
    timeline.tracks.children = vec![Composable::Track(v1), Composable::Track(a1)];

    let payload = timeline.to_json_pretty().map_err(|e| e.to_string())?;
    fs::write(out_path, payload.as_bytes())
        .map_err(|e| format!("failed to write {}: {e}", out_path.display()))?;

    Ok(json!({
        "format": "otio", "output_path": out_path.to_string_lossy(),
        "bytes_written": payload.len(), "timeline_name": timeline.name,
        "timebase": tb.to_string(), "drop_frame": true,
        "start_timecode": start_tc.to_string(), "track_count": 2,
        "video_track_count": 1, "audio_track_count": 1, "clip_count": 3, "marker_count": 2,
    }))
}

fn fcpxml_asset(id: &str, name: &str, dur: FcpxmlTime, video: bool, src: &str) -> AssetResource {
    AssetResource {
        id: id.to_owned(), name: name.to_owned(), start: FcpxmlTime::zero(), duration: dur,
        has_video: video, has_audio: !video, format_ref: video.then(|| "r1".to_owned()), src: src.to_owned(),
    }
}

fn export_fcpxml(out_path: &Path) -> Result<Value, String> {
    let tb = Timebase::FPS_29_97;
    let ft = |frames: i64| FcpxmlTime::from_frames(frames, tb);
    let start_tc = Timecode::new(1, 0, 0, 0, tb, true).map_err(|e| e.to_string())?;

    let resources = Resources {
        formats: vec![FormatResource {
            id: "r1".to_owned(), name: "FFVideoFormat1080p2997".to_owned(),
            frame_duration: ft(1), width: 1920, height: 1080,
        }],
        assets: vec![
            fcpxml_asset("r2", "Scene_01_Intro", ft(300), true, "file:///media/scene_01.mp4"),
            fcpxml_asset("r3", "Scene_02_Main", ft(600), true, "file:///media/scene_02.mp4"),
            fcpxml_asset("r4", "VO_Track_01", ft(300), false, "file:///media/vo_01.wav"),
        ],
        media: Vec::new(),
    };

    let vo_lane = SpineItem::Audio(AudioClip {
        asset_ref: "r4".to_owned(), name: "VO_Track_01".to_owned(),
        offset: FcpxmlTime::zero(), start: FcpxmlTime::zero(), duration: ft(300),
        lane: Some(-1), role: AudioRole::Dialogue, markers: Vec::new(), chapter_markers: Vec::new(),
    });
    let clip1 = SpineItem::AssetClip(AssetClip {
        asset_ref: "r2".to_owned(), name: "Scene_01_Intro".to_owned(),
        offset: FcpxmlTime::zero(), start: FcpxmlTime::zero(), duration: ft(150),
        lane: None, tc_format: Some(TcFormat::Df), lane_items: vec![vo_lane],
        markers: vec![FcpxmlMarker {
            start: ft(30), duration: ft(1), value: "Intro Beat".to_owned(),
            note: Some("Opening title reveal".to_owned()),
        }],
        chapter_markers: Vec::new(),
    });
    let clip2 = SpineItem::AssetClip(AssetClip {
        asset_ref: "r3".to_owned(), name: "Scene_02_Main".to_owned(),
        offset: ft(150), start: ft(30), duration: ft(150),
        lane: None, tc_format: Some(TcFormat::Df), lane_items: Vec::new(),
        markers: vec![FcpxmlMarker {
            start: ft(90), duration: ft(1), value: "Key Moment".to_owned(),
            note: Some("Primary callout".to_owned()),
        }],
        chapter_markers: Vec::new(),
    });

    let doc = FcpxmlDocument {
        version: FCPXML_VERSION.to_owned(), resources,
        event_name: DEMO_EVENT_NAME.to_owned(), project_name: DEMO_TIMELINE_NAME.to_owned(),
        sequence: Sequence {
            format_ref: "r1".to_owned(), duration: ft(300),
            tc_start: ft(start_tc.to_frames() as i64), tc_format: TcFormat::Df,
            audio_layout: Some("stereo".to_owned()), audio_rate: Some("48k".to_owned()),
            spine: vec![clip1, clip2],
        },
    };

    let xml = doc.to_xml().map_err(|e| e.to_string())?;
    fs::write(out_path, xml.as_bytes())
        .map_err(|e| format!("failed to write {}: {e}", out_path.display()))?;

    Ok(json!({
        "format": "fcpxml", "spec_version": doc.version, "output_path": out_path.to_string_lossy(),
        "bytes_written": xml.len(), "project_name": doc.project_name, "timebase": tb.to_string(),
        "tc_format": doc.sequence.tc_format.as_str(), "start_timecode": start_tc.to_string(),
        "format_count": doc.resources.formats.len(), "asset_count": doc.resources.assets.len(),
        "clip_count": 3, "video_clip_count": 2, "audio_clip_count": 1, "marker_count": 2,
    }))
}

#[derive(Default)]
struct OtioCounts {
    video_tracks: usize,
    audio_tracks: usize,
    clips: usize,
    gaps: usize,
    transitions: usize,
    markers: usize,
}

fn validate_otio_rate(rt: &RationalTime, label: &str) -> Result<(), String> {
    if !rt.rate.is_finite() || rt.rate <= 0.0 || !rt.value.is_finite() {
        return Err(format!("invalid rational time in {label}: {}/{}", rt.value, rt.rate));
    }
    Ok(())
}

fn walk_otio_composables(items: &[Composable], c: &mut OtioCounts) -> Result<(), String> {
    for item in items {
        match item {
            Composable::Track(track) => {
                match track.kind {
                    TrackKind::Video => c.video_tracks += 1,
                    TrackKind::Audio => c.audio_tracks += 1,
                }
                c.markers += track.markers.len();
                walk_otio_composables(&track.children, c)?;
            }
            Composable::Stack(stack) => {
                c.markers += stack.markers.len();
                walk_otio_composables(&stack.children, c)?;
            }
            Composable::Clip(clip) => {
                c.clips += 1;
                c.markers += clip.markers.len();
                if let Some(r) = &clip.source_range {
                    validate_otio_rate(&r.start_time, &clip.name)?;
                    validate_otio_rate(&r.duration, &clip.name)?;
                    if r.duration.value <= 0.0 {
                        return Err(format!("clip '{}' has non-positive duration", clip.name));
                    }
                }
            }
            Composable::Gap(gap) => {
                c.gaps += 1;
                c.markers += gap.markers.len();
                validate_otio_rate(&gap.source_range.start_time, &gap.name)?;
                validate_otio_rate(&gap.source_range.duration, &gap.name)?;
                if gap.source_range.duration.value < 0.0 {
                    return Err(format!("gap '{}' has negative duration", gap.name));
                }
            }
            Composable::Transition(tr) => {
                c.transitions += 1;
                validate_otio_rate(&tr.in_offset, &tr.name)?;
                validate_otio_rate(&tr.out_offset, &tr.name)?;
            }
        }
    }
    Ok(())
}

fn infer_timebase_from_rate(rate: f64) -> Option<Timebase> {
    [
        Timebase::FPS_23_976, Timebase::FPS_24, Timebase::FPS_25, Timebase::FPS_29_97,
        Timebase::FPS_30, Timebase::FPS_50, Timebase::FPS_59_94, Timebase::FPS_60,
    ]
    .into_iter()
    .find(|tb| (tb.as_f64() - rate).abs() < 1e-3)
}

fn verify_otio(in_path: &Path, raw: &str) -> Result<Value, String> {
    let timeline = Timeline::from_json(raw).map_err(|e| format!("invalid OTIO: {e}"))?;
    let mut c = OtioCounts { markers: timeline.tracks.markers.len(), ..Default::default() };
    walk_otio_composables(&timeline.tracks.children, &mut c)?;
    let track_count = c.video_tracks + c.audio_tracks;
    if track_count == 0 || c.clips == 0 {
        return Err("OTIO timeline must contain at least one track and one clip".to_owned());
    }

    let meta = timeline.capstudio_metadata();
    let drop_frame = meta.and_then(|m| m.get("drop_frame")).and_then(Value::as_bool).unwrap_or(false);
    let start_timecode = if let Some(start) = &timeline.global_start_time {
        validate_otio_rate(start, "global_start_time")?;
        if start.value < 0.0 {
            return Err("OTIO global_start_time must be non-negative".to_owned());
        }
        let tb = infer_timebase_from_rate(start.rate)
            .ok_or_else(|| format!("unsupported OTIO global_start_time rate: {}", start.rate))?;
        let tc = Timecode::from_frames(start.value.round() as u64, tb, drop_frame)
            .map_err(|e| format!("invalid OTIO start timecode: {e}"))?;
        if let Some(declared) = meta.and_then(|m| m.get("start_timecode")).and_then(Value::as_str) {
            let parsed = Timecode::parse(declared, tb)
                .map_err(|e| format!("invalid metadata start_timecode: {e}"))?;
            if parsed != tc {
                return Err(format!("OTIO start_timecode mismatch: {tc} vs {parsed}"));
            }
        }
        Some(tc.to_string())
    } else {
        None
    };

    Ok(json!({
        "valid": true, "format": "otio", "input_path": in_path.to_string_lossy(),
        "bytes_read": raw.len(), "timeline_name": timeline.name, "schema": timeline.otio_schema,
        "track_count": track_count, "video_track_count": c.video_tracks,
        "audio_track_count": c.audio_tracks, "clip_count": c.clips, "gap_count": c.gaps,
        "transition_count": c.transitions, "marker_count": c.markers,
        "start_timecode": start_timecode, "has_capstudio_metadata": meta.is_some(),
    }))
}

#[derive(Default)]
struct FcpxmlCounts {
    video_clips: usize,
    audio_clips: usize,
    ref_clips: usize,
    gaps: usize,
    transitions: usize,
    markers: usize,
}

fn walk_fcpxml_items(
    items: &[SpineItem], assets: &HashSet<&str>, media: &HashSet<&str>, c: &mut FcpxmlCounts,
) -> Result<(), String> {
    for item in items {
        match item {
            SpineItem::AssetClip(clip) => {
                if !assets.contains(clip.asset_ref.as_str()) || clip.duration.numerator <= 0 {
                    return Err(format!("invalid asset-clip '{}'", clip.name));
                }
                c.video_clips += 1;
                c.markers += clip.markers.len() + clip.chapter_markers.len();
                walk_fcpxml_items(&clip.lane_items, assets, media, c)?;
            }
            SpineItem::Audio(a) => {
                if !assets.contains(a.asset_ref.as_str()) || a.duration.numerator <= 0 {
                    return Err(format!("invalid audio clip '{}'", a.name));
                }
                c.audio_clips += 1;
                c.markers += a.markers.len() + a.chapter_markers.len();
            }
            SpineItem::RefClip(r) => {
                if !media.contains(r.media_ref.as_str()) || r.duration.numerator <= 0 {
                    return Err(format!("invalid ref-clip '{}'", r.name));
                }
                c.ref_clips += 1;
                c.markers += r.markers.len() + r.chapter_markers.len();
                walk_fcpxml_items(&r.lane_items, assets, media, c)?;
            }
            SpineItem::Gap(g) => {
                if g.duration.numerator < 0 {
                    return Err(format!("gap '{}' has negative duration", g.name));
                }
                c.gaps += 1;
                c.markers += g.markers.len() + g.chapter_markers.len();
                walk_fcpxml_items(&g.lane_items, assets, media, c)?;
            }
            SpineItem::Transition(t) => {
                if t.duration.numerator <= 0 {
                    return Err(format!("transition '{}' has non-positive duration", t.name));
                }
                c.transitions += 1;
            }
        }
    }
    Ok(())
}

fn verify_fcpxml(in_path: &Path, raw: &str) -> Result<Value, String> {
    let doc = FcpxmlDocument::from_xml(raw).map_err(|e| format!("invalid FCPXML: {e}"))?;
    if doc.version != FCPXML_VERSION {
        return Err(format!("unsupported FCPXML version '{}': expected '{FCPXML_VERSION}'", doc.version));
    }
    let seq_fmt = doc.resources.formats.iter().find(|f| f.id == doc.sequence.format_ref)
        .ok_or_else(|| format!("missing sequence format '{}'", doc.sequence.format_ref))?;
    let tb = Timebase::from_fcpxml_frame_duration(&seq_fmt.frame_duration.to_string())
        .map_err(|e| format!("invalid format frameDuration: {e}"))?;
    let drop_frame = doc.sequence.tc_format == TcFormat::Df;
    if drop_frame && !tb.supports_drop_frame() {
        return Err(format!("sequence declares DF tcFormat with non-DF timebase {tb}"));
    }
    if doc.sequence.duration.numerator <= 0 || doc.sequence.tc_start.numerator < 0 {
        return Err("invalid sequence duration or tcStart".to_owned());
    }
    let r = tb.reduced();
    let num = i128::from(doc.sequence.tc_start.numerator) * i128::from(r.numerator);
    let den = i128::from(doc.sequence.tc_start.denominator) * i128::from(r.denominator);
    let start_frames = u64::try_from(num / den).map_err(|_| "tcStart overflow".to_owned())?;
    let start_tc = Timecode::from_frames(start_frames, tb, drop_frame)
        .map_err(|e| format!("invalid sequence tcStart timecode: {e}"))?;

    let assets: HashSet<&str> = doc.resources.assets.iter().map(|a| a.id.as_str()).collect();
    let media: HashSet<&str> = doc.resources.media.iter().map(|m| m.id.as_str()).collect();
    let mut c = FcpxmlCounts::default();
    walk_fcpxml_items(&doc.sequence.spine, &assets, &media, &mut c)?;
    let clip_count = c.video_clips + c.audio_clips + c.ref_clips;
    if clip_count == 0 {
        return Err("FCPXML sequence contains zero clips".to_owned());
    }

    Ok(json!({
        "valid": true, "format": "fcpxml", "spec_version": doc.version,
        "input_path": in_path.to_string_lossy(), "bytes_read": raw.len(),
        "project_name": doc.project_name, "event_name": doc.event_name,
        "timebase": tb.to_string(), "tc_format": doc.sequence.tc_format.as_str(),
        "start_timecode": start_tc.to_string(), "format_count": doc.resources.formats.len(),
        "asset_count": doc.resources.assets.len(), "clip_count": clip_count,
        "video_clip_count": c.video_clips, "audio_clip_count": c.audio_clips,
        "gap_count": c.gaps, "transition_count": c.transitions, "marker_count": c.markers,
    }))
}
