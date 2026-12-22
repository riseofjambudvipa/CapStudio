// SPDX-License-Identifier: Apache-2.0

//! End-to-end perceptual visual, audio, timeline, and container golden regression gates
//! for Milestone 21 pipelines (M21.1–M21.5):
//! - M21.1 Optical Flow (`validate_optical_flow_wgsl`, `interpolate_optical_flow_rgba8`)
//! - M21.2 Broadcast Loudness Compliance (`audit_broadcast_loudness`)
//! - M21.3 Audio-Reactive FFT Spectrum (`analyze_audio_reactive_fft`)
//! - M21.4 RationalTime Trim Engine (`apply_trim_operation` on NTSC `30000/1001`)
//! - M21.5 Smart Proxy Planner & Deterministic Relink (`plan_smart_proxy`, `score_deterministic_relink`)

use std::f32::consts::TAU;

use capstudio_api::RationalTime;
use capstudio_audio::audio_reactive_fft::{AudioReactiveFftConfig, analyze_audio_reactive_fft};
use capstudio_audio::loudness_compliance::{
    BroadcastLoudnessProfile, DialogueSpanMs, LoudnessComplianceConfig, LoudnessViolationKind,
    SILENCE_LUFS_SENTINEL, audit_broadcast_loudness,
};
use capstudio_container::proxy_pipeline::{
    ProxyPlanRequest, ProxyTier, RelinkCandidate, RelinkOriginalMedia, RelinkRequest,
    plan_smart_proxy, score_deterministic_relink,
};
use capstudio_qa::{VisualRegressionThresholds, evaluate_golden_frame};
use capstudio_shaders::optical_flow::{
    OpticalFlowConfig, OpticalFlowMode, interpolate_optical_flow_rgba8, validate_optical_flow_wgsl,
};
use capstudio_timeline::trim_engine::{
    TrimClip, TrimConfig, TrimEdge, TrimOperation, apply_trim_operation,
};

fn build_blob_rgba8(w: u32, h: u32, cx: f32, cy: f32) -> Vec<u8> {
    let mut buf = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let v = (-(dx * dx + dy * dy) / 14.0).exp();
            let c = (v * 225.0 + 15.0).clamp(0.0, 255.0).round() as u8;
            buf.extend_from_slice(&[c, c, c, 255]);
        }
    }
    buf
}

fn corrupt_rgba(frame: &[u8]) -> Vec<u8> {
    let mut bad = frame.to_vec();
    for px in bad.as_chunks_mut::<4>().0.iter_mut().step_by(2) {
        px[0] = 255u8.saturating_sub(px[0]);
        px[2] = px[2].saturating_add(90);
    }
    bad
}

#[test]
fn m21_1_optical_flow_golden_passes_and_fails_closed() {
    validate_optical_flow_wgsl().expect("optical flow WGSL validates");
    let (w, h) = (32_u32, 32_u32);
    let frame_a = build_blob_rgba8(w, h, 14.0, 16.0);
    let frame_b = build_blob_rgba8(w, h, 16.0, 16.0);
    let cfg = OpticalFlowConfig::default();

    let run_a = interpolate_optical_flow_rgba8(&frame_a, &frame_b, w, h, cfg).expect("flow A");
    let run_b = interpolate_optical_flow_rgba8(&frame_a, &frame_b, w, h, cfg).expect("flow B");
    assert!(run_a.report.wgsl_validated);
    assert!(!run_a.report.scene_cut_fallback);
    assert_eq!(run_a.report.effective_mode, OpticalFlowMode::OpticalFlow);

    let thr = VisualRegressionThresholds::strict_shader_golden();
    let pass = evaluate_golden_frame("m21_optical_flow", &run_a.rgba8, &run_b.rgba8, w as usize, h as usize, thr)
        .expect("eval optical flow golden");
    assert!(pass.passed, "deterministic optical flow must pass: {pass:?}");
    assert!(pass.ssimulacra2_score >= 99.9);

    let bad = corrupt_rgba(&run_a.rgba8);
    let fail = evaluate_golden_frame("m21_optical_flow_corrupt", &run_a.rgba8, &bad, w as usize, h as usize, thr)
        .expect("eval corrupted optical flow");
    assert!(!fail.passed, "corrupted optical flow must fail gate: {fail:?}");

    // Hard scene cut falls back to FrameBlend.
    let black = vec![0_u8; (w * h * 4) as usize];
    let white = vec![255_u8; (w * h * 4) as usize];
    let cut = interpolate_optical_flow_rgba8(&black, &white, w, h, cfg).expect("scene cut fallback");
    assert!(cut.report.scene_cut_fallback);
    assert_eq!(cut.report.effective_mode, OpticalFlowMode::FrameBlend);

    // Invalid NaN config fails closed.
    let nan_cfg = OpticalFlowConfig {
        alpha: f32::NAN,
        ..cfg
    };
    assert!(interpolate_optical_flow_rgba8(&frame_a, &frame_b, w, h, nan_cfg).is_err());
}

#[test]
fn m21_2_loudness_compliance_golden_and_fail_closed() {
    let sr = 48_000_u32;
    let frames = (sr as usize) * 2;
    let stereo: Vec<f32> = (0..frames)
        .flat_map(|i| {
            let s = 0.08 * (TAU * 1_000.0 * (i as f32) / (sr as f32)).sin();
            [s, s]
        })
        .collect();
    let cfg = LoudnessComplianceConfig {
        profile: BroadcastLoudnessProfile::AtscA85Broadcast,
        dialogue_spans_ms: vec![DialogueSpanMs {
            start_ms: 250,
            end_ms: 1_750,
        }],
    };
    let rep = audit_broadcast_loudness(&stereo, 2, sr, &cfg).expect("ATSC audit");
    assert!(!rep.is_silent);
    assert!(rep.integrated_lufs.is_finite());
    assert!(rep.dialogue_gated_lkfs.is_some());
    assert!(rep.lra_unstable, "< 60s program must flag lra_unstable");

    // Digital silence uses JSON-safe sentinel and emits DigitalSilence violation.
    let silence = vec![0.0_f32; frames * 2];
    let sil_rep = audit_broadcast_loudness(&silence, 2, sr, &cfg).expect("silence audit");
    assert!(sil_rep.is_silent);
    assert!(!sil_rep.compliant);
    assert_eq!(sil_rep.integrated_lufs, SILENCE_LUFS_SENTINEL);
    assert_eq!(sil_rep.violations[0].kind, LoudnessViolationKind::DigitalSilence);

    // Poisoned NaN sample fails closed.
    let mut poisoned = stereo;
    poisoned[32] = f32::NAN;
    assert!(audit_broadcast_loudness(&poisoned, 2, sr, &cfg).is_err());
}

#[test]
fn m21_3_audio_reactive_fft_separates_bass_and_mid_and_fails_closed() {
    let sr = 48_000_u32;
    let frames = 4_800_usize;
    let cfg = AudioReactiveFftConfig::default();

    let bass_sig: Vec<f32> = (0..frames)
        .flat_map(|i| {
            let s = 0.7 * (TAU * 100.0 * (i as f32) / (sr as f32)).sin();
            [s, s]
        })
        .collect();
    let bass_rep = analyze_audio_reactive_fft(&bass_sig, 2, sr, cfg).expect("bass FFT");
    assert!(!bass_rep.is_silent);
    assert!(bass_rep.peak_bass > bass_rep.peak_mid);
    assert!(bass_rep.peak_bass > bass_rep.peak_high);

    let mid_sig: Vec<f32> = (0..frames)
        .flat_map(|i| {
            let s = 0.7 * (TAU * 1_000.0 * (i as f32) / (sr as f32)).sin();
            [s, s]
        })
        .collect();
    let mid_rep = analyze_audio_reactive_fft(&mid_sig, 2, sr, cfg).expect("mid FFT");
    assert!(mid_rep.peak_mid > mid_rep.peak_bass);

    let silence = vec![0.0_f32; frames * 2];
    let sil_rep = analyze_audio_reactive_fft(&silence, 2, sr, cfg).expect("silent FFT");
    assert!(sil_rep.is_silent);

    // Non-power-of-two FFT size fails closed.
    let bad_cfg = AudioReactiveFftConfig {
        fft_size: 1_000,
        ..cfg
    };
    assert!(analyze_audio_reactive_fft(&bass_sig, 2, sr, bad_cfg).is_err());
    // NaN fails closed.
    let mut poisoned = bass_sig;
    poisoned[0] = f32::NAN;
    assert!(analyze_audio_reactive_fft(&poisoned, 2, sr, cfg).is_err());
}

#[test]
fn m21_4_trim_engine_ntsc_invariants_and_fail_closed_handles() {
    let (num, den) = (30_000_i64, 1_001_i64);
    let f = |n: i64| RationalTime::from_frames(n, num, den).expect("ntsc rational");
    let clips = vec![
        TrimClip {
            id: "c1".into(),
            track_id: "v1".into(),
            start: f(0),
            source_in: f(30),
            duration: f(90),
            media_duration: f(180),
            has_audio: true,
            sync_locked: true,
        },
        TrimClip {
            id: "c2".into(),
            track_id: "v1".into(),
            start: f(90),
            source_in: f(30),
            duration: f(90),
            media_duration: f(180),
            has_audio: true,
            sync_locked: true,
        },
        TrimClip {
            id: "a1".into(),
            track_id: "a1".into(),
            start: f(120),
            source_in: f(0),
            duration: f(30),
            media_duration: f(120),
            has_audio: true,
            sync_locked: true,
        },
    ];
    let strict_cfg = TrimConfig {
        min_clip_duration: f(1),
        clamp_to_handles: false,
        default_audio_xfade_ms: 5.0,
    };

    // Roll preserves total duration and avoids overlap.
    let roll = apply_trim_operation(
        &clips,
        &TrimOperation::Roll {
            left_clip_id: "c1".into(),
            right_clip_id: "c2".into(),
            delta: f(15),
        },
        &strict_cfg,
    )
    .expect("roll trim");
    assert!(roll.no_overlap);
    assert!(roll.total_duration_preserved);
    assert!(roll.source_bounds_ok);

    // Slip preserves total duration.
    let slip = apply_trim_operation(
        &clips,
        &TrimOperation::Slip {
            clip_id: "c1".into(),
            delta: f(10),
        },
        &strict_cfg,
    )
    .expect("slip trim");
    assert!(slip.total_duration_preserved);
    assert!(slip.source_bounds_ok);

    // Ripple shifts sync-locked downstream clips.
    let ripple = apply_trim_operation(
        &clips,
        &TrimOperation::Ripple {
            clip_id: "c1".into(),
            edge: TrimEdge::Out,
            delta: f(-10),
            sync_lock: true,
        },
        &strict_cfg,
    )
    .expect("ripple trim");
    assert!(ripple.no_overlap);
    assert_eq!(ripple.shifted_clip_ids, vec!["c2", "a1"]);

    // Exceeding head handle with clamp_to_handles=false fails closed.
    assert!(
        apply_trim_operation(
            &clips,
            &TrimOperation::Slip {
                clip_id: "c1".into(),
                delta: f(-60),
            },
            &strict_cfg,
        )
        .is_err(),
        "slip beyond head handle must fail closed when clamping is disabled"
    );
}

#[test]
fn m21_5_proxy_plan_and_relink_golden_and_fail_closed() {
    // Portrait 1080x1920 -> 540x960 even-aligned YUV420p within 128 MiB budget.
    let plan = plan_smart_proxy(&ProxyPlanRequest {
        source_width: 1_080,
        source_height: 1_920,
        fps: 30.0,
        target_tier: ProxyTier::Proxy540p,
        mobile_ram_budget_mib: 128,
        codec_label: "av1".into(),
    })
    .expect("portrait 540p plan");
    assert_eq!(plan.proxy_width, 540);
    assert_eq!(plan.proxy_height, 960);
    assert!(plan.is_portrait);
    assert!(plan.yuv420p_even_aligned);
    assert!(plan.within_ram_budget);

    // Odd source dimensions still produce even-aligned YUV420p output.
    let odd_plan = plan_smart_proxy(&ProxyPlanRequest {
        source_width: 1_081,
        source_height: 1_921,
        fps: 30.0,
        target_tier: ProxyTier::Proxy540p,
        mobile_ram_budget_mib: 128,
        codec_label: "h264".into(),
    })
    .expect("odd source plan");
    assert!(odd_plan.yuv420p_even_aligned);

    // Exceeding mobile RAM budget fails closed.
    assert!(
        plan_smart_proxy(&ProxyPlanRequest {
            source_width: 7_680,
            source_height: 4_320,
            fps: 120.0,
            target_tier: ProxyTier::Proxy1080p,
            mobile_ram_budget_mib: 64,
            codec_label: "av1".into(),
        })
        .is_err(),
        "oversized 8K/120 proxy exceeding 64 MiB must fail closed"
    );

    // Exact SHA-256 relink match scores 1.0 deterministically.
    let hash = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let relink = score_deterministic_relink(&RelinkRequest {
        originals: vec![RelinkOriginalMedia {
            media_id: "m1".into(),
            relative_path: "clips/a.mp4".into(),
            sha256_hex: hash.into(),
            duration_ms: 5_000,
            file_size_bytes: 1_000_000,
        }],
        candidates: vec![RelinkCandidate {
            relative_path: "archive/a_moved.mp4".into(),
            sha256_hex: hash.into(),
            duration_ms: 5_000,
            file_size_bytes: 1_000_000,
        }],
        duration_tolerance_ms: 500,
    })
    .expect("relink score");
    assert_eq!(relink.matched_count, 1);
    assert_eq!(relink.results[0].confidence_score, 1.0);
    assert_eq!(relink.results[0].match_reason, "exact_sha256");

    // Path traversal fails closed.
    assert!(
        score_deterministic_relink(&RelinkRequest {
            originals: vec![RelinkOriginalMedia {
                media_id: "m1".into(),
                relative_path: "../secret.mp4".into(),
                sha256_hex: hash.into(),
                duration_ms: 1_000,
                file_size_bytes: 100,
            }],
            candidates: Vec::new(),
            duration_tolerance_ms: 500,
        })
        .is_err(),
        "path traversal must fail closed"
    );
}
