// SPDX-License-Identifier: Apache-2.0

//! Feature-gated `dhat` heap-leak CI gate (`cargo test -p capstudio-qa --features dhat-heap --test heap_leak_dhat`).
//!
//! Verifies that repeated timeline, shader, and A/V sync QA cycles drop all heap allocations
//! cleanly with zero retained leak blocks (`curr_blocks == 0`).

#![cfg(feature = "dhat-heap")]

use capstudio_api::{Clip, CommandBus, RationalTime, TimelineCommand, Track, TrackKind};
use capstudio_audio::audio_reactive_fft::{AudioReactiveFftConfig, analyze_audio_reactive_fft};
use capstudio_audio::loudness_compliance::{
    BroadcastLoudnessProfile, LoudnessComplianceConfig, audit_broadcast_loudness,
};
use capstudio_audio::{
    BinauralPanConfig, MultibandDynamicsConfig, analyze_stereo_field,
    apply_binaural_pan_mono_to_stereo, process_multiband_dynamics_mono,
};
use capstudio_container::proxy_pipeline::{
    ProxyPlanRequest, ProxyTier, RelinkCandidate, RelinkOriginalMedia, RelinkRequest,
    plan_smart_proxy, score_deterministic_relink,
};
use capstudio_qa::{
    AvSyncTestSpec, analyze_av_sync, generate_flash_beep_signal, generate_gradient_rgba8,
    render_transition_golden_rgba8,
};
use capstudio_render::{
    AssistOverlayMode, CacheSegmentSpec, FocusPeakingConfig, ParallaxCamera25D, ParallaxLayerSpec,
    ZebraConfig, composite_parallax_25d_rgba8, plan_smart_render_cache,
    render_assist_overlay_rgba8,
};
use capstudio_shaders::camera_idt_lut::{CameraLogProfile, apply_camera_idt_lut_rgba8};
use capstudio_shaders::optical_flow::{OpticalFlowConfig, interpolate_optical_flow_rgba8};
use capstudio_shaders::{
    CubeLut3D, FilmEmulationUniforms, TransitionKind, apply_film_emulation_rgba8,
};
use capstudio_timeline::TimelineEngine;
use capstudio_timeline::trim_engine::{
    TrimClip, TrimConfig, TrimEdge, TrimOperation, apply_trim_operation,
};
use capstudio_audio::ambisonics_foa::{
    FoaRotationDeg, FoaSourceConfig, decode_foa_to_stereo_binaural, encode_mono_to_foa_ambix,
    rotate_foa_so3,
};
use capstudio_container::hdr10plus_meta::Hdr10PlusMetadata;
use capstudio_interchange::cmx3600_edl::{
    Cmx3600Edl, EdlEvent, EdlTransition, edl_to_fcpxml_114_metadata_note, emit_cmx3600_edl,
    parse_cmx3600_edl,
};
use capstudio_interchange::timecode::Timebase;
use capstudio_shaders::asc_cdl_rgc::{
    AcesRgcParams, AscCdlParams, AscCdlRgcConfig, RgcDirection, apply_asc_cdl_rgc_rgba8,
};
use capstudio_timeline::script_align::{
    ScriptAlignConfig, ScriptLine, TakeTranscript, TranscriptToken, align_script_to_timeline,
};
use capstudio_vfx::planar_homography::{
    PlanarHomographyConfig, Point2D, PointCorrespondence, estimate_planar_homography_ransac,
};
use capstudio_vfx::{SceneCutConfig, detect_scene_cuts_luma_rgba8};
use capstudio_audio::dynamic_eq_isolate::{DialogueIsolateConfig, DynamicEqBandConfig, DynamicEqIsolateRequest, SplitDeEsserConfig, process_dynamic_eq_isolate};
use capstudio_audio::multicam_sync::{MulticamSyncConfig, MulticamSyncRequest, sync_multicam_audio};
use capstudio_interchange::caption_compliance::{CaptionComplianceRequest, CaptionCue, CaptionStandard, validate_and_fix_captions};
use capstudio_shaders::lut_cube_cie::{LutCubeCieRequest, run_lut_cube_cie};
use capstudio_vfx::gyro_stabilize::{GyroSample, GyroSmootherKind, GyroStabilizeConfig, run_gyro_stabilize};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn run_engine_cycle() {
    // 1. Timeline add/undo/redo cycle
    let mut engine = TimelineEngine::new();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "v1".into(),
            name: "Video 1".into(),
            kind: TrackKind::Video,
        }))
        .expect("add track");
    let zero = RationalTime::new(0, 1).expect("zero");
    for i in 0..8_i64 {
        let start = RationalTime::new(i * 1001, 30_000).expect("start");
        let dur = RationalTime::new(1001, 30_000).expect("dur");
        engine
            .execute(TimelineCommand::AddClip(Clip {
                id: format!("c{i}"),
                track_id: "v1".into(),
                asset_ref: "asset://clip.mp4".into(),
                start,
                duration: dur,
                source_in: zero,
            }))
            .expect("add clip");
    }
    for _ in 0..8 {
        engine.execute(TimelineCommand::Undo).expect("undo");
    }
    for _ in 0..8 {
        engine.execute(TimelineCommand::Redo).expect("redo");
    }

    // 2. WGSL transition render pass
    let frame = render_transition_golden_rgba8(TransitionKind::Crossfade, 0.5, 32, 32)
        .expect("render transition");
    assert_eq!(frame.len(), 32 * 32 * 4);

    // 3. Synthetic flash + 1 kHz beep A/V sync pass
    let spec = AvSyncTestSpec {
        duration_secs: 4.0,
        pulse_count: 3,
        ..AvSyncTestSpec::default()
    };
    let sig = generate_flash_beep_signal(spec, 0.0, 0.0).expect("gen signal");
    let report = analyze_av_sync(spec, &sig.video_luma_frames, &sig.audio_mono_pcm)
        .expect("analyze sync");
    assert!(report.passed);

    // 4. M19/M20 shader, render, audio, and VFX allocation cycle
    let grad = generate_gradient_rgba8(16, 16, 11).expect("grad");
    let film = apply_film_emulation_rgba8(16, 16, &grad, &FilmEmulationUniforms::default())
        .expect("film emulation");
    assert_eq!(film.len(), grad.len());

    let mut idt_buf = grad.clone();
    let lut = CubeLut3D::identity(5).expect("identity LUT");
    apply_camera_idt_lut_rgba8(&mut idt_buf, CameraLogProfile::SonySLog3, None, Some(&lut), 0.0, 1.0)
        .expect("camera IDT+LUT");

    let (overlay, _) = render_assist_overlay_rgba8(
        16,
        16,
        &grad,
        AssistOverlayMode::Zebra,
        &ZebraConfig::default(),
        &FocusPeakingConfig::default(),
    )
    .expect("assist overlay");
    assert_eq!(overlay.len(), grad.len());

    let seg = CacheSegmentSpec {
        segment_id: "s1".into(),
        start_frame: 0,
        end_frame: 30,
        content_fingerprint: "fp1".into(),
        estimated_bytes: 512,
        priority: 5,
    };
    let plan = plan_smart_render_cache(&[seg.clone()], &[seg], 1024).expect("cache plan");
    assert_eq!(plan.cache_hits.len(), 1);

    let mono = vec![0.25_f32; 1_024];
    let (dyn_out, _) =
        process_multiband_dynamics_mono(&mono, &MultibandDynamicsConfig::default())
            .expect("multiband dynamics");
    assert_eq!(dyn_out.len(), mono.len());

    let stereo = apply_binaural_pan_mono_to_stereo(&mono, &BinauralPanConfig::default())
        .expect("binaural pan");
    let _field = analyze_stereo_field(&stereo, 48_000).expect("stereo field");

    let _cuts = detect_scene_cuts_luma_rgba8(&[&grad, &film], 16, 16, &SceneCutConfig::default())
        .expect("scene cut");

    let layer = ParallaxLayerSpec {
        layer_id: "l1".into(),
        z_depth: 2.0,
        opacity: 1.0,
        width: 16,
        height: 16,
    };
    let (parallax_out, _) =
        composite_parallax_25d_rgba8(&[(&layer, &grad)], 16, 16, &ParallaxCamera25D::default())
            .expect("parallax 2.5D");
    assert_eq!(parallax_out.len(), grad.len());

    // 5. M21.1–M21.5 optical flow, loudness, FFT, trim, and proxy/relink allocation cycle
    let flow_out = interpolate_optical_flow_rgba8(
        &grad,
        &film,
        16,
        16,
        OpticalFlowConfig::default(),
    )
    .expect("optical flow");
    assert_eq!(flow_out.rgba8.len(), grad.len());

    let stereo_pcm: Vec<f32> = (0..24_000_usize)
        .flat_map(|i| {
            let s = 0.1 * (std::f32::consts::TAU * 1_000.0 * (i as f32) / 48_000.0).sin();
            [s, s]
        })
        .collect();
    let loud_rep = audit_broadcast_loudness(
        &stereo_pcm,
        2,
        48_000,
        &LoudnessComplianceConfig {
            profile: BroadcastLoudnessProfile::EbuR128Broadcast,
            dialogue_spans_ms: Vec::new(),
        },
    )
    .expect("loudness compliance");
    assert!(!loud_rep.is_silent);

    let fft_rep = analyze_audio_reactive_fft(&stereo_pcm, 2, 48_000, AudioReactiveFftConfig::default())
        .expect("audio reactive fft");
    assert!(!fft_rep.frames.is_empty());

    let ntsc = |f: i64| RationalTime::from_frames(f, 30_000, 1_001).expect("ntsc");
    let trim_clips = vec![
        TrimClip {
            id: "c1".into(),
            track_id: "v1".into(),
            start: ntsc(0),
            source_in: ntsc(15),
            duration: ntsc(60),
            media_duration: ntsc(120),
            has_audio: true,
            sync_locked: true,
        },
        TrimClip {
            id: "c2".into(),
            track_id: "v1".into(),
            start: ntsc(60),
            source_in: ntsc(0),
            duration: ntsc(60),
            media_duration: ntsc(120),
            has_audio: true,
            sync_locked: true,
        },
    ];
    let trim_res = apply_trim_operation(
        &trim_clips,
        &TrimOperation::Ripple {
            clip_id: "c1".into(),
            edge: TrimEdge::Out,
            delta: ntsc(-5),
            sync_lock: true,
        },
        &TrimConfig {
            min_clip_duration: ntsc(1),
            clamp_to_handles: true,
            default_audio_xfade_ms: 5.0,
        },
    )
    .expect("trim op");
    assert!(trim_res.no_overlap);

    let proxy_rep = plan_smart_proxy(&ProxyPlanRequest {
        source_width: 1_080,
        source_height: 1_920,
        fps: 30.0,
        target_tier: ProxyTier::Proxy540p,
        mobile_ram_budget_mib: 128,
        codec_label: "av1".into(),
    })
    .expect("proxy plan");
    assert!(proxy_rep.within_ram_budget);

    let relink_rep = score_deterministic_relink(&RelinkRequest {
        originals: vec![RelinkOriginalMedia {
            media_id: "m1".into(),
            relative_path: "footage/a.mp4".into(),
            sha256_hex: "bbbb".into(),
            duration_ms: 4_000,
            file_size_bytes: 1_000,
        }],
        candidates: vec![RelinkCandidate {
            relative_path: "backup/a.mp4".into(),
            sha256_hex: "bbbb".into(),
            duration_ms: 4_000,
            file_size_bytes: 1_000,
        }],
        duration_tolerance_ms: 500,
    })
    .expect("relink score");
    assert_eq!(relink_rep.matched_count, 1);

    // 6. M22.1–M22.5 ASC CDL+RGC, planar homography, FOA, script align, and EDL/HDR10+ cycle
    let (_cdl_out, _cdl_rep) = apply_asc_cdl_rgc_rgba8(
        &grad,
        16,
        16,
        &AscCdlRgcConfig {
            cdl: AscCdlParams::default(),
            rgc: AcesRgcParams {
                enabled: true,
                direction: RgcDirection::Forward,
                ..AcesRgcParams::default()
            },
        },
    )
    .expect("asc cdl rgc");

    let corrs: Vec<PointCorrespondence> = [(0.0, 0.0), (100.0, 0.0), (100.0, 80.0), (0.0, 80.0), (50.0, 40.0)]
        .iter()
        .map(|&(x, y)| PointCorrespondence {
            src: Point2D { x, y },
            dst: Point2D { x: x * 1.1 + 5.0, y: y * 0.95 + 3.0 },
        })
        .collect();
    let hom = estimate_planar_homography_ransac(&corrs, &PlanarHomographyConfig::default())
        .expect("planar homography");
    assert_eq!(hom.inlier_count, 5);

    let foa = encode_mono_to_foa_ambix(
        &mono[..256],
        &FoaSourceConfig { azimuth_deg: 30.0, elevation_deg: 0.0, distance_m: 1.5, sample_rate: 48_000 },
    )
    .expect("foa encode");
    let foa_rot = rotate_foa_so3(
        &foa,
        &FoaRotationDeg { yaw_deg: 45.0, pitch_deg: 0.0, roll_deg: 0.0 },
    )
    .expect("foa rotate");
    let foa_stereo = decode_foa_to_stereo_binaural(&foa_rot).expect("foa decode");
    assert_eq!(foa_stereo.left.len() + foa_stereo.right.len(), 512);

    let lines = vec![ScriptLine { line_id: "l1".into(), text: "Hello world".into() }];
    let takes = vec![TakeTranscript {
        take_id: "t1".into(),
        tokens: vec![
            TranscriptToken { text: "Hello".into(), start_ms: 100, end_ms: 300 },
            TranscriptToken { text: "world".into(), start_ms: 320, end_ms: 600 },
        ],
    }];
    let align = align_script_to_timeline(&lines, &takes, &ScriptAlignConfig::default()).expect("script align");
    assert_eq!(align.segments.len(), 1);

    let edl = Cmx3600Edl {
        title: "DHAT_M22".into(),
        drop_frame: false,
        timebase: Timebase::FPS_24,
        events: vec![EdlEvent {
            event_number: 1,
            reel: "A001".into(),
            track: "V".into(),
            transition: EdlTransition::Cut,
            src_in: "01:00:00:00".into(),
            src_out: "01:00:02:00".into(),
            rec_in: "01:00:00:00".into(),
            rec_out: "01:00:02:00".into(),
            clip_name: Some("S1".into()),
            asc_cdl: None,
            m2_speed: None,
        }],
    };
    let edl_str = emit_cmx3600_edl(&edl).expect("emit edl");
    let edl_back = parse_cmx3600_edl(&edl_str, Timebase::FPS_24).expect("parse edl");
    let _fcpxml = edl_to_fcpxml_114_metadata_note(&edl_back).expect("fcpxml 1.14");
    let meta = Hdr10PlusMetadata {
        target_display_max_luminance_nits: 1_000.0,
        max_rgb_nits: [900.0, 850.0, 800.0],
        percentile_values_nits: vec![10.0, 100.0, 500.0],
        knee_point_x: 1_024,
        knee_point_y: 1_536,
        bezier_curve_anchors: vec![512, 1_024, 2_048, 3_072],
    };
    let t35 = meta.to_t35_bytes().expect("t35 encode");
    let _hdr_back = Hdr10PlusMetadata::from_t35_bytes(&t35).expect("t35 decode");

    // 7. M23.1–M23.5 multicam sync, .cube LUT+CIE, gyro stabilize, dynEQ/isolate, and captions
    let sync_sig: Vec<f32> = (0..1_024_usize).map(|i| (std::f32::consts::TAU * 800.0 * i as f32 / 48_000.0).sin()).collect();
    let _sync = sync_multicam_audio(&MulticamSyncRequest {
        reference: sync_sig.clone(), target: sync_sig, config: MulticamSyncConfig::default(),
    }).expect("multicam sync");
    let cube = "LUT_1D_SIZE 2\n0.0 0.0 0.0\n1.0 1.0 1.0\n";
    let _lut = run_lut_cube_cie(&LutCubeCieRequest {
        cube_text: cube.into(), samples: vec![[0.25, 0.5, 0.75], [1.0, 0.0, 0.0]], input_is_srgb: false,
    }).expect("lut cube cie");
    let gyro: Vec<GyroSample> = (0..16_usize)
        .map(|i| GyroSample { wx: 0.1 * (i as f64 * 0.5).sin(), wy: 0.05, wz: 0.02, dt_sec: 1.0 / 30.0 })
        .collect();
    let _gyro_rep = run_gyro_stabilize(&gyro, &GyroStabilizeConfig { smoother: GyroSmootherKind::SavitzkyGolay2, ..GyroStabilizeConfig::default() })
        .expect("gyro stabilize");
    let _dyn = process_dynamic_eq_isolate(&DynamicEqIsolateRequest {
        samples: vec![0.2_f32; 2_048], sample_rate: 48_000, eq_bands: vec![DynamicEqBandConfig::default()],
        deesser: SplitDeEsserConfig::default(), isolate: DialogueIsolateConfig::default(),
    }).expect("dynamic eq isolate");
    let _cap = validate_and_fix_captions(&CaptionComplianceRequest {
        standard: CaptionStandard::NetflixTimedText, fps: 24.0, shot_changes_ms: vec![],
        cps_latin_override: None, cps_cjk_indic_override: None, auto_fix: true,
        cues: vec![
            CaptionCue { index: 1, start_ms: 0.0, end_ms: 400.0, text: "क्षत्रिय ज्ञान".into() },
            CaptionCue { index: 2, start_ms: 1_200.0, end_ms: 2_800.0, text: "مرحبا CapStudio 2026".into() },
        ],
    }).expect("caption compliance");
}

fn run_m24_cycle() {
    let rgba = vec![128u8; 16 * 16 * 4];
    let p = capstudio_shaders::lens_distortion::LensDistortionParams { k1: -0.15, ..Default::default() };
    let _ = capstudio_shaders::lens_distortion::apply_lens_distortion_rgba8(&rgba, 16, 16, &p).expect("m24.1");
    let coarse = vec![0.5f32; 16 * 16];
    let _ = capstudio_vfx::guided_filter_matte::refine_matte_rgba8(&rgba, &coarse, 16, 16, &Default::default()).expect("m24.2");
    let pv = capstudio_audio::phase_vocoder_stretch::PhaseVocoderRequest {
        samples: vec![0.25f32; 2048], sample_rate: 48_000, config: Default::default(),
    };
    let _ = capstudio_audio::phase_vocoder_stretch::process_phase_vocoder_stretch(&pv).expect("m24.3");
    let c = vec![capstudio_timeline::reconform_diff::ReconformClip {
        clip_id: "c1".into(), source_id: "S1".into(), track: "V1".into(),
        src_in: 0, src_out: 48, timeline_in: 0, timeline_out: 48, speed_ratio: 1.0,
    }];
    let _ = capstudio_timeline::reconform_diff::compute_reconform_diff(&c, &c, &Default::default()).expect("m24.4");
    let wav = capstudio_interchange::bwf_ixml_meta::emit_bwf_wav_bytes(
        Some(&Default::default()), Some(&Default::default()), 48_000, 1, &[0, 0],
    ).expect("m24.5 emit");
    let _ = capstudio_interchange::bwf_ixml_meta::parse_bwf_wav_bytes(&wav).expect("m24.5 parse");
}


fn run_m25_cycle() {
    use capstudio_vfx::roto_bezier_mask as rm;
    let rgba = vec![128u8; 16 * 16 * 4];
    let _ = capstudio_shaders::hue_curves_grade::apply_hue_curves_grade_rgba8(&rgba, 16, 16, &Default::default()).expect("m25.1");
    let rcfg = rm::RotoMaskConfig {
        width: 16, height: 16, time_sec: 0.0, flatness_tol_px: 0.5, max_subdivision_depth: 5, invert_output: false,
        subpaths: vec![rm::RotoSubpath {
            id: "r".into(), vertices: vec![rm::RotoVertex::corner(3.0, 3.0), rm::RotoVertex::corner(13.0, 3.0), rm::RotoVertex::corner(13.0, 13.0), rm::RotoVertex::corner(3.0, 13.0)],
            holes: vec![], keyframes: vec![], transform: Default::default(), fill_rule: rm::RotoFillRule::NonZero,
            combine_mode: rm::RotoCombineMode::Add, inner_feather_px: 1.0, outer_feather_px: 1.0,
            feather_falloff: rm::RotoFeatherFalloff::Smoothstep, opacity: 1.0, inverted: false,
        }],
    };
    let _ = rm::rasterize_roto_mask(&rcfg).expect("m25.2");
    let fcfg = capstudio_audio::fdn_reverb::FdnReverbConfig::from_preset(capstudio_audio::fdn_reverb::FdnReverbPreset::StudioPlate, 48_000);
    let _ = capstudio_audio::fdn_reverb::process_fdn_reverb_stereo(&vec![0.1f32; 512], &fcfg).expect("m25.3");
    let rt = |n: i64| RationalTime::new(n * 1001, 24_000).expect("rt");
    let slot = capstudio_timeline::take_comping::AuditionSlot::new(
        "s", "a1", rt(0), rt(48),
        vec![capstudio_timeline::take_comping::TakeLane { take_id: "t1".into(), source_id: "m1.mov".into(), src_in: rt(0), src_out: rt(96), sync_offset: RationalTime::ZERO, rating: 5, notes: String::new(), favorite: true }],
        "t1",
    ).expect("m25.4");
    let _ = slot.flatten_to_plan().expect("m25.4 flatten");
    let ale = "Heading\nFIELD_DELIM\tTABS\nFPS\t24\n\nColumn\nName\tTracks\tStart\tEnd\n\nData\nA1\tVA1\t01:00:00:00\t01:00:01:00\n";
    let doc = capstudio_interchange::ale_dailies::parse_ale(ale).expect("m25.5 parse");
    let _ = capstudio_interchange::ale_dailies::emit_ale(&doc).expect("m25.5 emit");
}

#[test]
fn core_engine_cycles_have_zero_heap_leaks() {
    // Warm up one-time runtime/thread-local caches before profiling begins.
    run_engine_cycle();
    run_m24_cycle();
    run_m25_cycle();

    let report_path = std::env::temp_dir().join("capstudio-dhat-heap.json");
    let _profiler = dhat::Profiler::builder()
        .testing()
        .file_name(report_path)
        .build();

    run_engine_cycle();
    run_m24_cycle();
    run_m25_cycle();

    let stats = dhat::HeapStats::get();
    dhat::assert_eq!(stats.curr_blocks, 0);
    dhat::assert_eq!(stats.curr_bytes, 0);
}
