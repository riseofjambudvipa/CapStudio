// SPDX-License-Identifier: Apache-2.0

//! End-to-end deterministic golden regression gates for Milestone 26 (`M26.1`–`M26.5`).

use std::collections::BTreeMap;
use std::f64::consts::TAU;

use capstudio_api::RationalTime;
use capstudio_audio::audio_restoration::{
    AudioRestorationConfig, DeclickConfig, DeclipConfig, DehumConfig, DeplosiveConfig,
    restore_audio_f32,
};
use capstudio_interchange::imf_package::{
    ImfAssetEntry, ImfAssetMap, ImfCompositionPlaylist, ImfEditRate, ImfHashAlgorithm,
    ImfPackingList, ImfPklAsset, ImfResource, ImfSegment, ImfSequence, ImfSequenceKind,
    validate_imf_package,
};
use capstudio_interchange::imf_xml::{
    base64_encode, emit_asset_map_xml, emit_cpl_xml, emit_pkl_xml, parse_asset_map_xml,
    parse_cpl_xml, parse_pkl_xml, sha256_digest, validate_imf_relative_path,
};
use capstudio_shaders::color_wheels_grade::{
    AdaptationMethod, ColorWheelsConfig, WhiteBalanceConfig, apply_color_wheels_rgba8,
    validate_color_wheels_wgsl,
};
use capstudio_timeline::tempo_map::{TempoCurve, TempoMap, TempoNode, TimeSignature};
use capstudio_vfx::roto_bezier_mask::{
    RotoCombineMode, RotoFeatherFalloff, RotoFillRule, RotoMaskConfig, RotoSubpath, RotoTransform,
    RotoVertex, rasterize_roto_mask,
};
use capstudio_vfx::telea_inpaint::{
    TeleaInpaintConfig, inpaint_inside_roto_mask_rgba8, inpaint_telea_rgba8,
};

#[test]
fn m26_1_color_wheels_wgsl_identity_and_adaptation_determinism_gate() {
    validate_color_wheels_wgsl().expect("color_wheels_grade.wgsl validates via naga");
    let mut rgba = Vec::with_capacity(32 * 32 * 4);
    for y in 0..32_u32 {
        for x in 0..32_u32 {
            rgba.extend_from_slice(&[(x * 8) as u8, (y * 8) as u8, 255 - (x * 4) as u8, 255]);
        }
    }
    let (id_out, id_rep) =
        apply_color_wheels_rgba8(&rgba, 32, 32, &ColorWheelsConfig::default()).expect("identity");
    assert_eq!(id_out, rgba);
    assert_eq!(id_rep.max_channel_delta_lsb, 0);
    assert!(id_rep.is_identity);

    for method in [AdaptationMethod::Bradford, AdaptationMethod::Cat16] {
        let cfg = ColorWheelsConfig {
            white_balance: WhiteBalanceConfig { kelvin: 4_800.0, tint_duv: 0.01, method },
            contrast: 1.15, saturation: 1.05, mix: 1.0,
            ..ColorWheelsConfig::default()
        };
        let (out1, rep1) = apply_color_wheels_rgba8(&rgba, 32, 32, &cfg).expect("pass 1");
        let (out2, _) = apply_color_wheels_rgba8(&rgba, 32, 32, &cfg).expect("pass 2");
        assert_eq!(out1, out2, "non-deterministic output for {method:?}");
        assert!(rep1.max_channel_delta_lsb > 0);
    }
}

#[test]
fn m26_2_telea_linear_ramp_unmasked_exact_and_roto_bridge_gate() {
    let (w, h) = (32_u32, 32_u32);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    let mut mask = vec![0.0_f32; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let v = (20 + x * 6) as u8;
            rgba.extend_from_slice(&[v, v, v, 255]);
            if (14..18).contains(&x) && (14..18).contains(&y) { mask[(y * w + x) as usize] = 1.0; }
        }
    }
    let orig = rgba.clone();
    for y in 14..18_u32 {
        for x in 14..18_u32 {
            let p = ((y * w + x) * 4) as usize;
            rgba[p] = 255; rgba[p + 1] = 0; rgba[p + 2] = 0;
        }
    }
    let cfg = TeleaInpaintConfig { epsilon_radius: 5, mask_threshold: 0.5, mask_dilate_px: 0 };
    let res = inpaint_telea_rgba8(&rgba, w, h, &mask, &cfg).expect("telea inpaint");
    assert_eq!(res.metrics.inpainted_pixels, 16);
    let mut max_err = 0_u8;
    for (idx, &m) in mask.iter().enumerate() {
        let p = idx * 4;
        if m <= cfg.mask_threshold {
            assert_eq!(&res.rgba[p..p + 4], &rgba[p..p + 4], "unmasked pixel altered");
        } else {
            max_err = max_err.max(res.rgba[p].abs_diff(orig[p]));
        }
    }
    assert!(max_err <= 8, "linear ramp max error {max_err} > 8 LSB");

    let roto = rasterize_roto_mask(&RotoMaskConfig {
        width: w, height: h, time_sec: 0.0, flatness_tol_px: 0.5,
        max_subdivision_depth: 5, invert_output: false,
        subpaths: vec![RotoSubpath {
            id: "hole".into(),
            vertices: vec![
                RotoVertex::corner(12.0, 12.0), RotoVertex::corner(20.0, 12.0),
                RotoVertex::corner(20.0, 20.0), RotoVertex::corner(12.0, 20.0),
            ],
            holes: vec![], keyframes: vec![], transform: RotoTransform::default(),
            fill_rule: RotoFillRule::NonZero, combine_mode: RotoCombineMode::Add,
            inner_feather_px: 1.0, outer_feather_px: 1.0,
            feather_falloff: RotoFeatherFalloff::Smoothstep, opacity: 1.0, inverted: false,
        }],
    }).expect("roto mask");
    assert!(inpaint_inside_roto_mask_rgba8(&rgba, &roto, &cfg).expect("bridge").metrics.inpainted_pixels > 0);
}

#[test]
fn m26_3_audio_restoration_dehum_40db_declick_snr_and_finite_gate() {
    let (sr, frames) = (48_000_u32, 48_000_usize);
    let hum: Vec<f32> = (0..frames).map(|i| (0.5 * (TAU * 50.0 * i as f64 / sr as f64).sin()) as f32).collect();
    let dehum_cfg = AudioRestorationConfig {
        dehum: DehumConfig { enabled: true, fundamental_hz: 50.0, harmonics: 4, q: 12.0 },
        deplosive: DeplosiveConfig { enabled: false, ..Default::default() },
        declick: DeclickConfig { enabled: false, ..Default::default() },
        declip: DeclipConfig { enabled: false, ..Default::default() },
    };
    let hum_res = restore_audio_f32(&hum, 1, sr, &dehum_cfg).expect("dehum");
    assert!(hum_res.samples.iter().all(|s| s.is_finite()));
    let tail = frames * 3 / 4;
    let rms = |xs: &[f32]| (xs.iter().map(|s| (*s as f64).powi(2)).sum::<f64>() / xs.len() as f64).sqrt();
    let atten_db = 20.0 * (rms(&hum[tail..]) / rms(&hum_res.samples[tail..]).max(1e-12)).log10();
    assert!(atten_db >= 40.0, "50 Hz de-hum {atten_db:.2} dB < 40 dB");

    let clean: Vec<f32> = (0..4_096_usize).map(|i| (0.3 * (TAU * 440.0 * i as f64 / sr as f64).sin()) as f32).collect();
    let mut clicked = clean.clone();
    clicked[2_000] = 0.95;
    let dc_cfg = AudioRestorationConfig {
        dehum: DehumConfig { enabled: false, ..Default::default() },
        deplosive: DeplosiveConfig { enabled: false, ..Default::default() },
        declick: DeclickConfig { enabled: true, ar_order: 8, threshold_sigma: 5.0, max_click_run: 16 },
        declip: DeclipConfig { enabled: false, ..Default::default() },
    };
    let dc_res = restore_audio_f32(&clicked, 1, sr, &dc_cfg).expect("declick");
    assert!(dc_res.samples.iter().all(|s| s.is_finite() && s.abs() <= 2.0));
    assert!(dc_res.report.clicks_detected >= 1);
    let sq_err = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| ((*x - *y) as f64).powi(2)).sum::<f64>();
    assert!(sq_err(&dc_res.samples, &clean) < sq_err(&clicked, &clean) * 0.2);
}

#[test]
fn m26_4_tempo_map_10h_ntsc_zero_drift_and_ramp_roundtrip_gate() {
    let map = TempoMap::default();
    let ten_hours = RationalTime::new(36_000, 1).expect("10h");
    let ticks = map.time_to_ticks(ten_hours).expect("to ticks");
    assert_eq!(ticks, 69_120_000);
    assert_eq!(map.ticks_to_time(ticks).expect("back"), ten_hours);

    let ntsc_t = RationalTime::from_frames(10_000, 30_000, 1_001).expect("ntsc");
    let ntsc_back = map.ticks_to_time(map.time_to_ticks(ntsc_t).expect("nt")).expect("nb");
    assert!((ntsc_back.to_display_seconds() - ntsc_t.to_display_seconds()).abs() * 1e6 < 600.0);

    for curve in [TempoCurve::Linear, TempoCurve::Exponential] {
        let ramp = TempoMap {
            nodes: vec![
                TempoNode { time: RationalTime::ZERO, bpm_micro: 90_000_000, curve },
                TempoNode { time: RationalTime::new(20, 1).expect("20s"), bpm_micro: 150_000_000, curve: TempoCurve::Step },
            ],
            time_signatures: vec![TimeSignature { bar: 1, numerator: 4, denominator: 4 }],
        };
        let probe = RationalTime::new(7_500, 1_000).expect("7.5s");
        let t1 = ramp.time_to_ticks(probe).expect("t1");
        let t2 = ramp.time_to_ticks(ramp.ticks_to_time(t1).expect("rt")).expect("t2");
        assert!((t1 - t2).abs() <= 1, "{curve:?} tick drift {} > 1", (t1 - t2).abs());
    }
}

#[test]
fn m26_5_imf_three_doc_roundtrip_tamper_and_security_gate() {
    let bytes = b"CAPSTUDIO_IMF_GOLDEN_PAYLOAD".to_vec();
    let (aid, pid) = ("urn:uuid:11111111-1111-4111-8111-111111111111".to_string(), "urn:uuid:22222222-2222-4222-8222-222222222222".to_string());
    let am = ImfAssetMap {
        id: "urn:uuid:33333333-3333-4333-8333-333333333333".into(), creator: "QA".into(), volume_count: 1,
        issue_date: "2026-01-01T00:00:00Z".into(), issuer: "CapStudio".into(),
        assets: vec![
            ImfAssetEntry { id: pid.clone(), packing_list: true, path: "PKL.xml".into(), offset: 0, length: None },
            ImfAssetEntry { id: aid.clone(), packing_list: false, path: "video.mxf".into(), offset: 0, length: Some(bytes.len() as u64) },
        ],
    };
    let pkl = ImfPackingList {
        id: pid, annotation: None, issue_date: "2026-01-01T00:00:00Z".into(), issuer: "CapStudio".into(), creator: "QA".into(),
        assets: vec![ImfPklAsset {
            id: aid.clone(), annotation: None, hash_algorithm: ImfHashAlgorithm::Sha256,
            hash_base64: base64_encode(&sha256_digest(&bytes)), size: bytes.len() as u64, mime_type: "application/mxf".into(), original_file_name: Some("video.mxf".into()),
        }],
    };
    let cpl = ImfCompositionPlaylist {
        id: "urn:uuid:44444444-4444-4444-8444-444444444444".into(), annotation: None, issue_date: "2026-01-01T00:00:00Z".into(),
        issuer: "CapStudio".into(), creator: "QA".into(), content_title: "Golden".into(), edit_rate: ImfEditRate { num: 24, den: 1 },
        segments: vec![ImfSegment { id: "urn:uuid:55555555-5555-4555-8555-555555555555".into(), sequences: vec![ImfSequence {
            id: "urn:uuid:66666666-6666-4666-8666-666666666666".into(), track_id: "urn:uuid:77777777-7777-4777-8777-777777777777".into(),
            kind: ImfSequenceKind::MainImage, markers: vec![],
            resources: vec![ImfResource {
                id: "urn:uuid:88888888-8888-4888-8888-888888888888".into(), track_file_id: Some(aid.clone()), edit_rate: ImfEditRate { num: 24, den: 1 },
                intrinsic_duration: 24, entry_point: 0, source_duration: 24, repeat_count: 1, source_encoding: None,
            }],
        }] }],
    };
    let am2 = parse_asset_map_xml(&emit_asset_map_xml(&am).expect("am")).expect("am p");
    let pkl2 = parse_pkl_xml(&emit_pkl_xml(&pkl).expect("pkl")).expect("pkl p");
    let cpl2 = parse_cpl_xml(&emit_cpl_xml(&cpl).expect("cpl")).expect("cpl p");
    let mut payloads = BTreeMap::new();
    payloads.insert(aid.clone(), bytes.clone());
    assert!(validate_imf_package(&am2, &pkl2, &cpl2, Some(&payloads)).valid);

    let mut bad = bytes;
    bad[0] ^= 0xFF;
    payloads.insert(aid, bad);
    let tamper = validate_imf_package(&am2, &pkl2, &cpl2, Some(&payloads));
    assert!(!tamper.valid && tamper.issues.iter().any(|i| i.code == "HashMismatch"));

    assert!(parse_asset_map_xml("<!DOCTYPE AssetMap [<!ENTITY x SYSTEM \"file:///etc/passwd\">]><AssetMap/>").is_err());
    assert!(validate_imf_relative_path("../secret.mxf").is_err());
    assert!(validate_imf_relative_path("/abs/video.mxf").is_err());
}
