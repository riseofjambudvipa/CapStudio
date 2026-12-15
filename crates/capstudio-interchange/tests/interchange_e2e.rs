// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for SMPTE ST 12-1 timecode, OpenTimelineIO (`.otio`), and FCPXML 1.11.

use capstudio_interchange::{
    AssetClip, AssetResource, AudioClip, AudioRole, ChapterMarker, Clip, Composable,
    ExternalReference, FcpxmlDocument, FcpxmlMarker, FcpxmlTime, FormatResource, Gap, GapClip,
    InterchangeError, Marker, MediaReference, MediaResource, MissingReference, RationalTime,
    RefClip, Resources, Sequence, SpineItem, Stack, TcFormat, TimeRange, Timebase, Timecode,
    Timeline, Track, TrackKind, Transition, TransitionClip,
};
use serde_json::json;

#[test]
fn smpte_2997_drop_frame_boundaries_and_rollover() {
    let tb = Timebase::FPS_29_97;
    assert!(tb.supports_drop_frame());
    assert_eq!(tb.frames_per_24h(true).unwrap(), 2_589_408);

    // 1 minute drop boundary: frame 1799 -> 00:00:59;29, frame 1800 -> 00:01:00;02
    let f1799 = Timecode::from_frames(1_799, tb, true).unwrap();
    assert_eq!(f1799.to_string(), "00:00:59;29");
    assert_eq!(f1799.to_frames(), 1_799);

    let f1800 = Timecode::from_frames(1_800, tb, true).unwrap();
    assert_eq!(f1800.to_string(), "00:01:00;02");
    assert_eq!(f1800.to_frames(), 1_800);
    assert_eq!(Timecode::parse("00:01:00;02", tb).unwrap().to_frames(), 1_800);

    // 10-minute non-drop boundary: frame 17981 -> 00:09:59;29, frame 17982 -> 00:10:00;00
    let f17981 = Timecode::from_frames(17_981, tb, true).unwrap();
    assert_eq!(f17981.to_string(), "00:09:59;29");
    assert_eq!(f17981.to_frames(), 17_981);

    let f17982 = Timecode::from_frames(17_982, tb, true).unwrap();
    assert_eq!(f17982.to_string(), "00:10:00;00");
    assert_eq!(f17982.to_frames(), 17_982);
    assert_eq!(
        Timecode::parse("00:10:00;00", tb).unwrap().to_frames(),
        17_982
    );

    // 24-hour rollover: frame 2589407 -> 23:59:59;29, frame 2589408 -> 00:00:00;00
    let last = Timecode::from_frames(2_589_407, tb, true).unwrap();
    assert_eq!(last.to_string(), "23:59:59;29");
    assert_eq!(last.to_frames(), 2_589_407);

    let rollover = Timecode::from_frames(2_589_408, tb, true).unwrap();
    assert_eq!(rollover.to_string(), "00:00:00;00");
    assert_eq!(rollover.to_frames(), 0);

    // Dropped frame labels must be rejected on parse/construct
    let err = Timecode::parse("00:01:00;00", tb).unwrap_err();
    assert!(matches!(err, InterchangeError::DroppedFrameNumber { .. }));
    let err = Timecode::parse("00:01:00;01", tb).unwrap_err();
    assert!(matches!(err, InterchangeError::DroppedFrameNumber { .. }));
}

#[test]
fn smpte_23976_rejects_drop_frame_and_supports_ndf_and_other_rates() {
    let tb_23976 = Timebase::FPS_23_976;
    assert!(!tb_23976.supports_drop_frame());

    // Explicitly reject Drop-Frame on 23.976 (24000/1001)
    assert!(matches!(
        Timecode::from_frames(1_000, tb_23976, true),
        Err(InterchangeError::UnsupportedDropFrame { .. })
    ));
    assert!(matches!(
        Timecode::parse("00:01:00;00", tb_23976),
        Err(InterchangeError::UnsupportedDropFrame { .. })
    ));
    assert!(matches!(
        tb_23976.frames_per_24h(true),
        Err(InterchangeError::UnsupportedDropFrame { .. })
    ));

    // Non-drop-frame works cleanly on 23.976 and integer rates (24, 25, 30, 50, 60)
    let tc_23976 = Timecode::from_frames(1_440, tb_23976, false).unwrap();
    assert_eq!(tc_23976.to_string(), "00:01:00:00");
    assert_eq!(tc_23976.to_frames(), 1_440);

    for (tb, expected_fps) in [
        (Timebase::FPS_24, 24u64),
        (Timebase::FPS_25, 25),
        (Timebase::FPS_30, 30),
        (Timebase::FPS_50, 50),
        (Timebase::FPS_60, 60),
    ] {
        assert!(!tb.supports_drop_frame());
        let one_sec = Timecode::from_frames(expected_fps, tb, false).unwrap();
        assert_eq!(one_sec.to_string(), "00:00:01:00");
        assert_eq!(one_sec.to_frames(), expected_fps);
    }

    // 59.94 DF drops 4 frames at minute 1 (frame 3600 -> 00:01:00;04)
    let tc_5994 = Timecode::from_frames(3_600, Timebase::FPS_59_94, true).unwrap();
    assert_eq!(tc_5994.to_string(), "00:01:00;04");
    assert_eq!(tc_5994.to_frames(), 3_600);
}

#[test]
fn otio_bidirectional_roundtrip_with_compound_stacks_transitions_markers_and_metadata() {
    let tb = Timebase::FPS_29_97;
    let mut timeline = Timeline::new(
        "CapStudio Master Edit",
        Some(RationalTime::from_frames(0, tb)),
    );
    timeline.set_capstudio_metadata(json!({
        "project_id": "cs-2026-m8",
        "drop_frame": true,
        "color_pipeline": "ACEScct"
    }));

    let mut video_track = Track::new("V1", TrackKind::Video);

    let mut clip_a = Clip::new(
        "A_Cam_001",
        MediaReference::External(ExternalReference::new(
            "A_Cam_001.mov",
            "file:///media/A_Cam_001.mov",
            Some(TimeRange::new(
                RationalTime::from_frames(0, tb),
                RationalTime::from_frames(1_800, tb),
            )),
        )),
        Some(TimeRange::new(
            RationalTime::from_frames(120, tb),
            RationalTime::from_frames(300, tb),
        )),
    );
    clip_a.set_capstudio_metadata(json!({ "stabilized": true, "lut": "rec709_v2" }));
    clip_a.markers.push(Marker::new(
        "Hook Beat",
        "CYAN",
        "Cut on snare hit",
        TimeRange::new(
            RationalTime::from_frames(150, tb),
            RationalTime::from_frames(1, tb),
        ),
    ));

    let dissolve = Transition::new(
        "Cross Dissolve",
        "SMPTE_Dissolve",
        RationalTime::from_frames(12, tb),
        RationalTime::from_frames(12, tb),
    );

    let gap = Gap::new(
        "Slug",
        TimeRange::new(
            RationalTime::from_frames(0, tb),
            RationalTime::from_frames(30, tb),
        ),
    );

    // Nested compound Stack.1 inside the video track
    let mut compound_stack = Stack::new("Title_Compound");
    compound_stack.set_capstudio_metadata(json!({ "compound_kind": "lower_third" }));
    let mut nested_track = Track::new("Compound_V1", TrackKind::Video);
    nested_track.children.push(Composable::Clip(Clip::new(
        "Graphic_Overlay",
        MediaReference::Missing(MissingReference::new("Graphic_Overlay.mov")),
        Some(TimeRange::new(
            RationalTime::from_frames(0, tb),
            RationalTime::from_frames(90, tb),
        )),
    )));
    compound_stack.children.push(Composable::Track(nested_track));

    video_track.children.push(Composable::Clip(clip_a));
    video_track.children.push(Composable::Transition(dissolve));
    video_track.children.push(Composable::Gap(gap));
    video_track.children.push(Composable::Stack(compound_stack));

    timeline.tracks.children.push(Composable::Track(video_track));

    let json_text = timeline.to_json_pretty().unwrap();
    for required_schema in [
        "\"OTIO_SCHEMA\": \"Timeline.1\"",
        "\"OTIO_SCHEMA\": \"Stack.1\"",
        "\"OTIO_SCHEMA\": \"Track.1\"",
        "\"OTIO_SCHEMA\": \"Clip.2\"",
        "\"OTIO_SCHEMA\": \"Gap.1\"",
        "\"OTIO_SCHEMA\": \"Transition.1\"",
        "\"OTIO_SCHEMA\": \"Marker.2\"",
        "\"OTIO_SCHEMA\": \"TimeRange.1\"",
        "\"OTIO_SCHEMA\": \"RationalTime.1\"",
        "\"capstudio\":",
    ] {
        assert!(
            json_text.contains(required_schema),
            "missing expected OTIO token: {required_schema}"
        );
    }

    let decoded = Timeline::from_json(&json_text).unwrap();
    assert_eq!(decoded, timeline);
    assert_eq!(
        decoded.capstudio_metadata().unwrap()["project_id"],
        json!("cs-2026-m8")
    );
}

#[test]
fn fcpxml_111_bidirectional_roundtrip_2997_df_and_24p() {
    let tb_df = Timebase::FPS_29_97;
    let doc_df = FcpxmlDocument {
        version: "1.11".to_owned(),
        resources: Resources {
            formats: vec![FormatResource {
                id: "r1".to_owned(),
                name: "FFVideoFormat1080p2997".to_owned(),
                frame_duration: FcpxmlTime::from_frames(1, tb_df),
                width: 1920,
                height: 1080,
            }],
            assets: vec![
                AssetResource {
                    id: "r2".to_owned(),
                    name: "Interview_A".to_owned(),
                    start: FcpxmlTime::zero(),
                    duration: FcpxmlTime::from_frames(3_600, tb_df),
                    has_video: true,
                    has_audio: true,
                    format_ref: Some("r1".to_owned()),
                    src: "file:///media/Interview_A.mov".to_owned(),
                },
                AssetResource {
                    id: "r3".to_owned(),
                    name: "Score_Bed".to_owned(),
                    start: FcpxmlTime::zero(),
                    duration: FcpxmlTime::from_frames(3_600, tb_df),
                    has_video: false,
                    has_audio: true,
                    format_ref: None,
                    src: "file:///media/Score_Bed.wav".to_owned(),
                },
                AssetResource {
                    id: "r4".to_owned(),
                    name: "Whoosh_SFX".to_owned(),
                    start: FcpxmlTime::zero(),
                    duration: FcpxmlTime::from_frames(60, tb_df),
                    has_video: false,
                    has_audio: true,
                    format_ref: None,
                    src: "file:///media/Whoosh_SFX.wav".to_owned(),
                },
            ],
            media: vec![MediaResource {
                id: "r5".to_owned(),
                name: "Intro_Compound".to_owned(),
                sequence: Sequence {
                    format_ref: "r1".to_owned(),
                    duration: FcpxmlTime::from_frames(150, tb_df),
                    tc_start: FcpxmlTime::zero(),
                    tc_format: TcFormat::Df,
                    audio_layout: Some("stereo".to_owned()),
                    audio_rate: Some("48k".to_owned()),
                    spine: vec![SpineItem::AssetClip(AssetClip {
                        asset_ref: "r2".to_owned(),
                        name: "Compound_Inner".to_owned(),
                        offset: FcpxmlTime::zero(),
                        start: FcpxmlTime::zero(),
                        duration: FcpxmlTime::from_frames(150, tb_df),
                        lane: None,
                        tc_format: Some(TcFormat::Df),
                        lane_items: Vec::new(),
                        markers: Vec::new(),
                        chapter_markers: Vec::new(),
                    })],
                },
            }],
        },
        event_name: "Resolve Conform".to_owned(),
        project_name: "Episode_01_2997DF".to_owned(),
        sequence: Sequence {
            format_ref: "r1".to_owned(),
            duration: FcpxmlTime::from_frames(450, tb_df),
            tc_start: FcpxmlTime::zero(),
            tc_format: TcFormat::Df,
            audio_layout: Some("stereo".to_owned()),
            audio_rate: Some("48k".to_owned()),
            spine: vec![
                SpineItem::AssetClip(AssetClip {
                    asset_ref: "r2".to_owned(),
                    name: "Main_Shot".to_owned(),
                    offset: FcpxmlTime::zero(),
                    start: FcpxmlTime::from_frames(30, tb_df),
                    duration: FcpxmlTime::from_frames(240, tb_df),
                    lane: None,
                    tc_format: Some(TcFormat::Df),
                    lane_items: vec![
                        SpineItem::AssetClip(AssetClip {
                            asset_ref: "r2".to_owned(),
                            name: "B_Roll_Overlay".to_owned(),
                            offset: FcpxmlTime::from_frames(60, tb_df),
                            start: FcpxmlTime::from_frames(100, tb_df),
                            duration: FcpxmlTime::from_frames(90, tb_df),
                            lane: Some(1),
                            tc_format: None,
                            lane_items: Vec::new(),
                            markers: Vec::new(),
                            chapter_markers: Vec::new(),
                        }),
                        SpineItem::Audio(AudioClip {
                            asset_ref: "r2".to_owned(),
                            name: "DX_Main".to_owned(),
                            offset: FcpxmlTime::zero(),
                            start: FcpxmlTime::zero(),
                            duration: FcpxmlTime::from_frames(240, tb_df),
                            lane: Some(-1),
                            role: AudioRole::Dialogue,
                            markers: Vec::new(),
                            chapter_markers: Vec::new(),
                        }),
                        SpineItem::Audio(AudioClip {
                            asset_ref: "r3".to_owned(),
                            name: "MX_Bed".to_owned(),
                            offset: FcpxmlTime::zero(),
                            start: FcpxmlTime::zero(),
                            duration: FcpxmlTime::from_frames(240, tb_df),
                            lane: Some(-2),
                            role: AudioRole::Music,
                            markers: Vec::new(),
                            chapter_markers: Vec::new(),
                        }),
                        SpineItem::Audio(AudioClip {
                            asset_ref: "r4".to_owned(),
                            name: "SFX_Whoosh".to_owned(),
                            offset: FcpxmlTime::from_frames(180, tb_df),
                            start: FcpxmlTime::zero(),
                            duration: FcpxmlTime::from_frames(60, tb_df),
                            lane: Some(-3),
                            role: AudioRole::Effects,
                            markers: Vec::new(),
                            chapter_markers: Vec::new(),
                        }),
                    ],
                    markers: vec![FcpxmlMarker {
                        start: FcpxmlTime::from_frames(90, tb_df),
                        duration: FcpxmlTime::from_frames(1, tb_df),
                        value: "VFX Note".to_owned(),
                        note: Some("Track screen replacement".to_owned()),
                    }],
                    chapter_markers: vec![ChapterMarker {
                        start: FcpxmlTime::from_frames(30, tb_df),
                        duration: FcpxmlTime::from_frames(1, tb_df),
                        value: "Chapter 1: Opening".to_owned(),
                        poster_offset: FcpxmlTime::from_frames(15, tb_df),
                        note: Some("Intro chapter".to_owned()),
                    }],
                }),
                SpineItem::Transition(TransitionClip {
                    name: "Cross Dissolve".to_owned(),
                    offset: FcpxmlTime::from_frames(240, tb_df),
                    duration: FcpxmlTime::from_frames(30, tb_df),
                }),
                SpineItem::Gap(GapClip {
                    name: "Gap".to_owned(),
                    offset: FcpxmlTime::from_frames(240, tb_df),
                    start: FcpxmlTime::zero(),
                    duration: FcpxmlTime::from_frames(60, tb_df),
                    lane_items: Vec::new(),
                    markers: Vec::new(),
                    chapter_markers: Vec::new(),
                }),
                SpineItem::RefClip(RefClip {
                    media_ref: "r5".to_owned(),
                    name: "Intro_Compound".to_owned(),
                    offset: FcpxmlTime::from_frames(300, tb_df),
                    start: FcpxmlTime::zero(),
                    duration: FcpxmlTime::from_frames(150, tb_df),
                    lane: None,
                    lane_items: Vec::new(),
                    markers: Vec::new(),
                    chapter_markers: Vec::new(),
                }),
            ],
        },
    };

    let xml_df = doc_df.to_xml().unwrap();
    assert!(xml_df.contains("<fcpxml version=\"1.11\">"));
    assert!(xml_df.contains("tcFormat=\"DF\""));
    assert!(xml_df.contains("lane=\"1\""));
    assert!(xml_df.contains("lane=\"-1\""));
    assert!(xml_df.contains("role=\"dialogue\""));
    assert!(xml_df.contains("role=\"music\""));
    assert!(xml_df.contains("role=\"effects\""));
    assert!(xml_df.contains("<ref-clip"));
    assert!(xml_df.contains("<chapter-marker"));

    let parsed_df = FcpxmlDocument::from_xml(&xml_df).unwrap();
    assert_eq!(parsed_df, doc_df);

    // 24p NDF sequence roundtrip
    let tb_24 = Timebase::FPS_24;
    let doc_24p = FcpxmlDocument {
        version: "1.11".to_owned(),
        resources: Resources {
            formats: vec![FormatResource {
                id: "r1".to_owned(),
                name: "FFVideoFormat1080p24".to_owned(),
                frame_duration: FcpxmlTime::from_frames(1, tb_24),
                width: 1920,
                height: 1080,
            }],
            assets: vec![AssetResource {
                id: "r2".to_owned(),
                name: "Cinema_24p".to_owned(),
                start: FcpxmlTime::zero(),
                duration: FcpxmlTime::from_frames(240, tb_24),
                has_video: true,
                has_audio: true,
                format_ref: Some("r1".to_owned()),
                src: "file:///media/Cinema_24p.mov".to_owned(),
            }],
            media: Vec::new(),
        },
        event_name: "Feature".to_owned(),
        project_name: "Reel_01_24p".to_owned(),
        sequence: Sequence {
            format_ref: "r1".to_owned(),
            duration: FcpxmlTime::from_frames(240, tb_24),
            tc_start: FcpxmlTime::zero(),
            tc_format: TcFormat::Ndf,
            audio_layout: Some("stereo".to_owned()),
            audio_rate: Some("48k".to_owned()),
            spine: vec![SpineItem::AssetClip(AssetClip {
                asset_ref: "r2".to_owned(),
                name: "Reel_01_Shot_01".to_owned(),
                offset: FcpxmlTime::zero(),
                start: FcpxmlTime::zero(),
                duration: FcpxmlTime::from_frames(240, tb_24),
                lane: None,
                tc_format: Some(TcFormat::Ndf),
                lane_items: Vec::new(),
                markers: Vec::new(),
                chapter_markers: Vec::new(),
            })],
        },
    };

    let xml_24p = doc_24p.to_xml().unwrap();
    assert!(xml_24p.contains("frameDuration=\"1/24s\""));
    assert!(xml_24p.contains("tcFormat=\"NDF\""));
    let parsed_24p = FcpxmlDocument::from_xml(&xml_24p).unwrap();
    assert_eq!(parsed_24p, doc_24p);
}
