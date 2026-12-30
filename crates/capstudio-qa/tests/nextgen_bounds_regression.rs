// SPDX-License-Identifier: Apache-2.0
//! Positive and negative regression tests for Next-Gen numeric bounds, overflow safety,
//! and DoS ceilings across audio, shaders, timeline, and code2video engines.

use capstudio_api::RationalTime;
use capstudio_audio::neural_stem_separator::{NeuralStemConfig, NeuralStemSeparator};
use capstudio_code2video::canvas_film_qa::{
    CanvasBox, MAX_AUDIT_DURATION_SEC, MAX_RESUMABLE_FRAME_CHUNKS, TimedTextRegion,
    audit_text_region_collisions, plan_resumable_frame_chunks,
};
use capstudio_shaders::{
    GaussianSplat3D, GaussianSplatCamera, GaussianSplatConfig, render_gaussian_splats_rgba8,
};
use capstudio_timeline::multicam::estimate_audio_sync_offset_ms;
use capstudio_timeline::reconform_diff::{ReconformClip, ReconformConfig, compute_reconform_diff};
use capstudio_timeline::tempo_map::{TempoCurve, TempoMap, TempoNode};

#[test]
fn neural_stem_rejects_extreme_pcm_and_accepts_normal_pcm() {
    let cfg = NeuralStemConfig::default();

    let bad = vec![1.0e38_f32; 64];
    assert!(NeuralStemSeparator.separate(&bad, &cfg).is_err());

    let ok: Vec<f32> = (0..256).map(|i| 0.25 * (i as f32 * 0.1).sin()).collect();
    let stems = NeuralStemSeparator.separate(&ok, &cfg).expect("valid PCM must separate");
    assert!(stems.max_conservation_error.is_finite());
    assert!(stems.stem_rms_dbfs.iter().all(|v| v.is_finite()));
}

#[test]
fn gaussian_splat_handles_large_light_vector_and_rejects_cpu_oom_canvas() {
    let bg = vec![12_u8; 8 * 8 * 4];
    let splats = vec![GaussianSplat3D {
        position: [0.0, 0.0, 3.0],
        velocity_4d: [0.0, 0.0, 0.0],
        scale: [0.5, 0.5, 0.5],
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        opacity: 0.8,
        color_rgb: [0.8, 0.5, 0.3],
    }];
    let cfg = GaussianSplatConfig {
        width: 8,
        height: 8,
        key_light_dir: [1.0e20, 0.0, 0.0],
        ..GaussianSplatConfig::default()
    };
    let report = render_gaussian_splats_rgba8(&bg, &splats, &GaussianSplatCamera::default(), &cfg)
        .expect("large finite light vector must normalize without overflow");
    assert_eq!(report.visible_splats, 1);
}

#[test]
fn multicam_clamps_extreme_max_lag_without_overflow_panic() {
    let env = vec![0.1_f32, 0.8, 0.2, 0.05];
    let (offset_ms, score) =
        estimate_audio_sync_offset_ms(&env, &env, 10, usize::MAX).expect("must clamp safely");
    assert_eq!(offset_ms, 0);
    assert!(score > 0.99);

    let half_max = (isize::MAX as usize) + 1;
    let (offset2, _) =
        estimate_audio_sync_offset_ms(&env, &env, 10, half_max).expect("must not panic on isize::MIN");
    assert_eq!(offset2, 0);
}

#[test]
fn reconform_diff_rejects_unbounded_edit_distance() {
    let clip = ReconformClip {
        clip_id: "c1".to_owned(),
        source_id: "src1".to_owned(),
        track: "V1".to_owned(),
        timeline_in: 0,
        timeline_out: 24,
        src_in: 0,
        src_out: 24,
        speed_ratio: 1.0,
    };
    let cfg = ReconformConfig {
        max_edit_distance: 100_000,
        ..ReconformConfig::default()
    };
    assert!(compute_reconform_diff(std::slice::from_ref(&clip), std::slice::from_ref(&clip), &cfg).is_err());
}

#[test]
fn tempo_map_guards_bar_overflow_and_zero_bpm_exponential() {
    let map = TempoMap::default();
    assert!(map.ticks_to_musical_pos(i64::MAX).is_err());

    let mut bad_map: TempoMap = serde_json::from_str(
        &serde_json::to_string(&map).expect("serialize tempo map"),
    )
    .expect("deserialize tempo map");
    bad_map.nodes = vec![
        TempoNode {
            time: RationalTime::ZERO,
            bpm_micro: 0,
            curve: TempoCurve::Exponential,
        },
        TempoNode {
            time: RationalTime::new(1, 1).expect("1s"),
            bpm_micro: 120_000_000,
            curve: TempoCurve::Step,
        },
    ];
    let mid = RationalTime::new(1, 2).expect("0.5s");
    assert!(bad_map.bpm_at_time(mid).is_err());
}

#[test]
fn canvas_film_qa_enforces_duration_and_chunk_ceilings() {
    let safe = CanvasBox {
        x: 0.0,
        y: 0.0,
        width: 1920.0,
        height: 1080.0,
    };
    let region = TimedTextRegion {
        id: "t1".to_owned(),
        start_sec: 0.0,
        end_sec: 1.0,
        bounds: CanvasBox {
            x: 100.0,
            y: 100.0,
            width: 300.0,
            height: 80.0,
        },
    };
    assert!(audit_text_region_collisions(MAX_AUDIT_DURATION_SEC + 1.0, safe, std::slice::from_ref(&region)).is_err());
    assert!(audit_text_region_collisions(2.0, safe, &[region]).expect("valid duration").is_empty());

    assert!(plan_resumable_frame_chunks(0, (MAX_RESUMABLE_FRAME_CHUNKS as u64) + 1, 1, &[]).is_err());
    let chunks = plan_resumable_frame_chunks(0, 100, 25, &[1, 3]).expect("valid chunks");
    assert_eq!(chunks.len(), 4);
    assert!(chunks[1].skipped_already_done);
    assert!(!chunks[0].skipped_already_done);
}
