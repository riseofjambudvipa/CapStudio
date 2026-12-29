// SPDX-License-Identifier: Apache-2.0

//! Extracted M24–M26 engine cycles for the `dhat-heap` zero-leak CI gate.

use std::collections::BTreeMap;

use capstudio_api::RationalTime;
use capstudio_audio::audio_restoration::{AudioRestorationConfig, restore_audio_f32};
use capstudio_interchange::imf_package::{
    ImfAssetEntry, ImfAssetMap, ImfCompositionPlaylist, ImfEditRate, ImfHashAlgorithm,
    ImfPackingList, ImfPklAsset, ImfResource, ImfSegment, ImfSequence, ImfSequenceKind,
    validate_imf_package,
};
use capstudio_interchange::imf_xml::{
    base64_encode, emit_asset_map_xml, emit_cpl_xml, emit_pkl_xml, parse_asset_map_xml,
    parse_cpl_xml, parse_pkl_xml, sha256_digest,
};
use capstudio_shaders::color_wheels_grade::{ColorWheelsConfig, apply_color_wheels_rgba8};
use capstudio_timeline::tempo_map::{GridDivision, SnapMode, TempoMap};
use capstudio_timeline::tempo_map_ops::snap_time_to_grid;
use capstudio_vfx::telea_inpaint::{TeleaInpaintConfig, inpaint_telea_rgba8};

pub fn run_m24_cycle() {
    let rgba = vec![128u8; 16 * 16 * 4];
    let p = capstudio_shaders::lens_distortion::LensDistortionParams {
        k1: -0.15,
        ..Default::default()
    };
    let _ = capstudio_shaders::lens_distortion::apply_lens_distortion_rgba8(&rgba, 16, 16, &p)
        .expect("m24.1");
    let coarse = vec![0.5f32; 16 * 16];
    let _ = capstudio_vfx::guided_filter_matte::refine_matte_rgba8(
        &rgba,
        &coarse,
        16,
        16,
        &Default::default(),
    )
    .expect("m24.2");
    let pv = capstudio_audio::phase_vocoder_stretch::PhaseVocoderRequest {
        samples: vec![0.25f32; 2048],
        sample_rate: 48_000,
        config: Default::default(),
    };
    let _ = capstudio_audio::phase_vocoder_stretch::process_phase_vocoder_stretch(&pv)
        .expect("m24.3");
    let c = vec![capstudio_timeline::reconform_diff::ReconformClip {
        clip_id: "c1".into(),
        source_id: "S1".into(),
        track: "V1".into(),
        src_in: 0,
        src_out: 48,
        timeline_in: 0,
        timeline_out: 48,
        speed_ratio: 1.0,
    }];
    let _ = capstudio_timeline::reconform_diff::compute_reconform_diff(&c, &c, &Default::default())
        .expect("m24.4");
    let wav = capstudio_interchange::bwf_ixml_meta::emit_bwf_wav_bytes(
        Some(&Default::default()),
        Some(&Default::default()),
        48_000,
        1,
        &[0, 0],
    )
    .expect("m24.5 emit");
    let _ = capstudio_interchange::bwf_ixml_meta::parse_bwf_wav_bytes(&wav).expect("m24.5 parse");
}

pub fn run_m25_cycle() {
    use capstudio_vfx::roto_bezier_mask as rm;
    let rgba = vec![128u8; 16 * 16 * 4];
    let _ = capstudio_shaders::hue_curves_grade::apply_hue_curves_grade_rgba8(
        &rgba,
        16,
        16,
        &Default::default(),
    )
    .expect("m25.1");
    let rcfg = rm::RotoMaskConfig {
        width: 16,
        height: 16,
        time_sec: 0.0,
        flatness_tol_px: 0.5,
        max_subdivision_depth: 5,
        invert_output: false,
        subpaths: vec![rm::RotoSubpath {
            id: "r".into(),
            vertices: vec![
                rm::RotoVertex::corner(3.0, 3.0),
                rm::RotoVertex::corner(13.0, 3.0),
                rm::RotoVertex::corner(13.0, 13.0),
                rm::RotoVertex::corner(3.0, 13.0),
            ],
            holes: vec![],
            keyframes: vec![],
            transform: Default::default(),
            fill_rule: rm::RotoFillRule::NonZero,
            combine_mode: rm::RotoCombineMode::Add,
            inner_feather_px: 1.0,
            outer_feather_px: 1.0,
            feather_falloff: rm::RotoFeatherFalloff::Smoothstep,
            opacity: 1.0,
            inverted: false,
        }],
    };
    let _ = rm::rasterize_roto_mask(&rcfg).expect("m25.2");
    let fcfg = capstudio_audio::fdn_reverb::FdnReverbConfig::from_preset(
        capstudio_audio::fdn_reverb::FdnReverbPreset::StudioPlate,
        48_000,
    );
    let _ = capstudio_audio::fdn_reverb::process_fdn_reverb_stereo(&vec![0.1f32; 512], &fcfg)
        .expect("m25.3");
    let rt = |n: i64| RationalTime::new(n * 1001, 24_000).expect("rt");
    let slot = capstudio_timeline::take_comping::AuditionSlot::new(
        "s",
        "a1",
        rt(0),
        rt(48),
        vec![capstudio_timeline::take_comping::TakeLane {
            take_id: "t1".into(),
            source_id: "m1.mov".into(),
            src_in: rt(0),
            src_out: rt(96),
            sync_offset: RationalTime::ZERO,
            rating: 5,
            notes: String::new(),
            favorite: true,
        }],
        "t1",
    )
    .expect("m25.4");
    let _ = slot.flatten_to_plan().expect("m25.4 flatten");
    let ale = "Heading\nFIELD_DELIM\tTABS\nFPS\t24\n\nColumn\nName\tTracks\tStart\tEnd\n\nData\nA1\tVA1\t01:00:00:00\t01:00:01:00\n";
    let doc = capstudio_interchange::ale_dailies::parse_ale(ale).expect("m25.5 parse");
    let _ = capstudio_interchange::ale_dailies::emit_ale(&doc).expect("m25.5 emit");
}

pub fn run_m26_cycle() {
    // M26.1 Color Wheels
    let rgba = vec![128u8; 16 * 16 * 4];
    let cw_cfg = ColorWheelsConfig {
        contrast: 1.1,
        ..ColorWheelsConfig::default()
    };
    let _ = apply_color_wheels_rgba8(&rgba, 16, 16, &cw_cfg).expect("m26.1");

    // M26.2 Telea FMM Inpainting
    let mut mask = vec![0.0_f32; 16 * 16];
    for y in 7..9 {
        for x in 7..9 {
            mask[y * 16 + x] = 1.0;
        }
    }
    let _ = inpaint_telea_rgba8(&rgba, 16, 16, &mask, &TeleaInpaintConfig::default())
        .expect("m26.2");

    // M26.3 Broadcast Audio Restoration
    let pcm = vec![0.15_f32; 1_024];
    let _ = restore_audio_f32(&pcm, 1, 48_000, &AudioRestorationConfig::default()).expect("m26.3");

    // M26.4 TempoMap
    let map = TempoMap::default();
    let t = RationalTime::new(1_250, 1_000).expect("m26.4 time");
    let ticks = map.time_to_ticks(t).expect("m26.4 to_ticks");
    let _ = map.ticks_to_time(ticks).expect("m26.4 to_time");
    let _ = snap_time_to_grid(&map, t, GridDivision::Beat, SnapMode::Nearest).expect("m26.4 snap");

    // M26.5 IMF 3-doc emit/parse/validate
    let bytes = b"DHAT_IMF_PAYLOAD".to_vec();
    let aid = "urn:uuid:aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa".to_string();
    let pid = "urn:uuid:bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb".to_string();
    let am = ImfAssetMap {
        id: "urn:uuid:cccccccc-cccc-4ccc-8ccc-cccccccccccc".into(),
        creator: "CapStudio".into(),
        volume_count: 1,
        issue_date: "2026-01-01T00:00:00Z".into(),
        issuer: "CapStudio".into(),
        assets: vec![
            ImfAssetEntry { id: pid.clone(), packing_list: true, path: "PKL.xml".into(), offset: 0, length: None },
            ImfAssetEntry { id: aid.clone(), packing_list: false, path: "v.mxf".into(), offset: 0, length: Some(bytes.len() as u64) },
        ],
    };
    let pkl = ImfPackingList {
        id: pid,
        annotation: None,
        issue_date: "2026-01-01T00:00:00Z".into(),
        issuer: "CapStudio".into(),
        creator: "CapStudio".into(),
        assets: vec![ImfPklAsset {
            id: aid.clone(),
            annotation: None,
            hash_algorithm: ImfHashAlgorithm::Sha256,
            hash_base64: base64_encode(&sha256_digest(&bytes)),
            size: bytes.len() as u64,
            mime_type: "application/mxf".into(),
            original_file_name: Some("v.mxf".into()),
        }],
    };
    let cpl = ImfCompositionPlaylist {
        id: "urn:uuid:dddddddd-dddd-4ddd-8ddd-dddddddddddd".into(),
        annotation: None,
        issue_date: "2026-01-01T00:00:00Z".into(),
        issuer: "CapStudio".into(),
        creator: "CapStudio".into(),
        content_title: "Dhat".into(),
        edit_rate: ImfEditRate { num: 24, den: 1 },
        segments: vec![ImfSegment {
            id: "urn:uuid:eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee".into(),
            sequences: vec![ImfSequence {
                id: "urn:uuid:ffffffff-ffff-4fff-8fff-ffffffffffff".into(),
                track_id: "urn:uuid:00000000-0000-4000-8000-000000000000".into(),
                kind: ImfSequenceKind::MainImage,
                resources: vec![ImfResource {
                    id: "urn:uuid:99999999-9999-4999-8999-999999999999".into(),
                    track_file_id: Some(aid.clone()),
                    edit_rate: ImfEditRate { num: 24, den: 1 },
                    intrinsic_duration: 24,
                    entry_point: 0,
                    source_duration: 24,
                    repeat_count: 1,
                    source_encoding: None,
                }],
                markers: vec![],
            }],
        }],
    };
    let am2 = parse_asset_map_xml(&emit_asset_map_xml(&am).expect("am")).expect("am p");
    let pkl2 = parse_pkl_xml(&emit_pkl_xml(&pkl).expect("pkl")).expect("pkl p");
    let cpl2 = parse_cpl_xml(&emit_cpl_xml(&cpl).expect("cpl")).expect("cpl p");
    let mut payloads = BTreeMap::new();
    payloads.insert(aid, bytes);
    let rep = validate_imf_package(&am2, &pkl2, &cpl2, Some(&payloads));
    assert!(rep.valid, "m26.5 dhat cycle IMF package must be valid");
}

pub fn run_m27_cycle() {
    use capstudio_api::RationalTime;
    use capstudio_audio::{TruePeakLimiterConfig, apply_bs1770_true_peak_limiter};
    use capstudio_interchange::{
        embed_adm_in_wav_bytes, encode_axml, encode_chna, extract_adm_from_wav_bytes,
        preset_atmos_7_1_4_with_object, validate_adm,
    };
    use capstudio_shaders::{BloomMotionBlurConfig, apply_bloom_motion_blur_rgba8};
    use capstudio_timeline::{
        MarkerCategory, MarkerColor, MarkerCommand, MarkerStatus, TimelineEngine, TimelineMarker,
        execute_marker_command, export_chapters_csv, export_markers_edl_notes, generate_chapters,
    };
    use capstudio_vfx::{
        BBox2D, Detection, MultiObjectTracker, MultiObjectTrackerConfig, PrivacyBlurConfig,
        PrivacyBlurMode, apply_privacy_blur_to_rgba8, export_callout_anchors,
    };

    // M27.1 Anamorphic bloom & shutter motion blur
    let mut frame = vec![128_u8; 16 * 16 * 4];
    let bcfg = BloomMotionBlurConfig {
        threshold: 0.3,
        bloom_radius_px: 3,
        anamorphic_ratio: 2.0,
        bloom_intensity: 1.0,
        shutter_length_px: 2.0,
        shutter_samples: 3,
        ..BloomMotionBlurConfig::default()
    };
    let _ = apply_bloom_motion_blur_rgba8(&frame, 16, 16, &bcfg).expect("m27.1");

    // M27.2 Kalman multi-object tracker, callout anchors, privacy blur
    let mut tracker =
        MultiObjectTracker::new(MultiObjectTrackerConfig::default()).expect("m27.2 new");
    let dets = [Detection {
        bbox: BBox2D { x: 2.0, y: 2.0, width: 8.0, height: 8.0 },
        confidence: 0.9,
        class_id: 1,
    }];
    let tracks = tracker.step(0, &dets, None).expect("m27.2 step");
    let _ = export_callout_anchors(&tracks, 16, 16).expect("m27.2 anchors");
    let pcfg = PrivacyBlurConfig {
        mode: PrivacyBlurMode::Pixelate { block_size_px: 4 },
        feather_px: 0,
        strength: 1.0,
    };
    let _ = apply_privacy_blur_to_rgba8(&mut frame, 16, 16, &[dets[0].bbox], &pcfg)
        .expect("m27.2 blur");

    // M27.3 BS.1770-5 4x oversampled true-peak limiter
    let pcm: Vec<f32> = (0..512_usize)
        .map(|n| {
            (std::f64::consts::SQRT_2
                * ((n as f64) * std::f64::consts::FRAC_PI_2 + std::f64::consts::FRAC_PI_4).sin())
                as f32
        })
        .collect();
    let _ = apply_bs1770_true_peak_limiter(&pcm, 48_000, 1, &TruePeakLimiterConfig::default())
        .expect("m27.3");

    // M27.4 Ripple-linked markers & chapters
    let mut engine = TimelineEngine::new();
    for (id, sec) in [("c0", 0_i64), ("c1", 15), ("c2", 30)] {
        let pos = RationalTime::new(sec, 1).expect("m27.4 time");
        execute_marker_command(
            &mut engine,
            MarkerCommand::Add(TimelineMarker {
                id: id.into(), position: pos, duration: None, label: id.into(),
                note: String::new(), color: MarkerColor::Blue, category: MarkerCategory::Chapter,
                status: MarkerStatus::Open, linked_track_id: None, linked_clip_id: None,
            }),
        )
        .expect("m27.4 add");
    }
    let ch = generate_chapters(&engine.snapshot().markers);
    let _ = export_chapters_csv(&ch);
    let _ = export_markers_edl_notes(&engine.snapshot().markers, 30_000, 1_001);

    // M27.5 ADM BWF axml/chna validate + WAV roundtrip
    let doc = preset_atmos_7_1_4_with_object();
    assert!(validate_adm(&doc).valid, "m27.5 preset valid");
    let _ = encode_axml(&doc).expect("m27.5 axml");
    let _ = encode_chna(&doc.chna).expect("m27.5 chna");
    let mut wav = vec![0_u8; 46];
    wav[0..4].copy_from_slice(b"RIFF");
    wav[4..8].copy_from_slice(&38_u32.to_le_bytes());
    wav[8..12].copy_from_slice(b"WAVE");
    wav[12..16].copy_from_slice(b"fmt ");
    wav[16..20].copy_from_slice(&16_u32.to_le_bytes());
    wav[20..22].copy_from_slice(&1_u16.to_le_bytes());
    wav[22..24].copy_from_slice(&1_u16.to_le_bytes());
    wav[24..28].copy_from_slice(&48_000_u32.to_le_bytes());
    wav[28..32].copy_from_slice(&96_000_u32.to_le_bytes());
    wav[32..34].copy_from_slice(&2_u16.to_le_bytes());
    wav[34..36].copy_from_slice(&16_u16.to_le_bytes());
    wav[36..40].copy_from_slice(b"data");
    wav[40..44].copy_from_slice(&2_u32.to_le_bytes());
    let emb = embed_adm_in_wav_bytes(&wav, &doc).expect("m27.5 embed");
    let ext = extract_adm_from_wav_bytes(&emb).expect("m27.5 extract");
    assert!(validate_adm(&ext).valid, "m27.5 roundtrip valid");
}
