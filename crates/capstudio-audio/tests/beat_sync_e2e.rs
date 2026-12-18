// SPDX-License-Identifier: Apache-2.0

use std::f32::consts::TAU;

use capstudio_audio::{
    AudioError, BeatDetectConfig, BeatGridReport, BeatMarker, CutSnapConfig, detect_beat_grid,
    plan_beat_synced_cuts,
};

fn synthesize_click_track(
    sample_rate: u32,
    duration_secs: f32,
    bpm: f32,
    accent_every: usize,
) -> Vec<f32> {
    let total_samples = (sample_rate as f32 * duration_secs).round() as usize;
    let mut pcm = vec![0.0_f32; total_samples];
    let beat_interval = f64::from(sample_rate) * 60.0 / f64::from(bpm);
    let hit_len = ((sample_rate as f32) * 0.045) as usize;

    let mut beat_idx = 0usize;
    loop {
        let start = (beat_idx as f64 * beat_interval).round() as usize;
        if start >= total_samples {
            break;
        }
        let is_accent = accent_every > 0 && beat_idx.is_multiple_of(accent_every);
        let amp = if is_accent { 0.95_f32 } else { 0.55_f32 };
        let base_freq = if is_accent { 110.0_f32 } else { 220.0_f32 };
        for i in 0..hit_len {
            if start + i >= total_samples {
                break;
            }
            let t = i as f32 / sample_rate as f32;
            let env = (-t * 65.0).exp();
            let click = (TAU * (base_freq + 900.0 * (-t * 120.0).exp()) * t).sin();
            pcm[start + i] += amp * env * click;
        }
        beat_idx += 1;
    }

    pcm
}

#[test]
fn detects_120_bpm_click_track_grid_and_downbeats() {
    let sample_rate = 48_000;
    let pcm = synthesize_click_track(sample_rate, 4.0, 120.0, 4);
    let cfg = BeatDetectConfig {
        sample_rate,
        ..BeatDetectConfig::default()
    };

    let report = detect_beat_grid(&pcm, &cfg).expect("120 BPM detection should succeed");

    assert_eq!(report.duration_ms, 4_000);
    assert!(
        (report.estimated_bpm - 120.0).abs() <= 3.0,
        "expected ~120 BPM, got {}",
        report.estimated_bpm
    );
    assert!(
        report.confidence > 0.35,
        "expected high confidence, got {}",
        report.confidence
    );
    assert!(
        report.onsets_ms.len() >= 6,
        "expected >= 6 detected onsets, got {}",
        report.onsets_ms.len()
    );
    assert!(
        report.beats.len() >= 7,
        "expected >= 7 beat markers in 4s @ 120 BPM, got {}",
        report.beats.len()
    );

    for pair in report.beats.windows(2) {
        let gap = pair[1].time_ms.saturating_sub(pair[0].time_ms);
        assert!(
            (475..=525).contains(&gap),
            "expected ~500ms beat interval, got {gap}ms"
        );
    }

    let downbeat_indices: Vec<usize> = report
        .beats
        .iter()
        .enumerate()
        .filter(|(_, b)| b.is_downbeat)
        .map(|(i, _)| i)
        .collect();
    assert!(
        downbeat_indices.len() >= 2,
        "expected at least 2 downbeats in 4s @ 120 BPM"
    );
    for pair in downbeat_indices.windows(2) {
        assert_eq!(pair[1] - pair[0], 4, "downbeats must occur every 4 beats");
    }
    for beat in &report.beats {
        assert_eq!(beat.is_downbeat, beat.beat_in_bar == 0);
    }
}

#[test]
fn detects_90_bpm_click_track_accurately() {
    let sample_rate = 48_000;
    let pcm = synthesize_click_track(sample_rate, 5.0, 90.0, 4);
    let cfg = BeatDetectConfig {
        sample_rate,
        ..BeatDetectConfig::default()
    };

    let report = detect_beat_grid(&pcm, &cfg).expect("90 BPM detection should succeed");

    assert_eq!(report.duration_ms, 5_000);
    assert!(
        (report.estimated_bpm - 90.0).abs() <= 3.0,
        "expected ~90 BPM, got {}",
        report.estimated_bpm
    );
    assert!(report.confidence > 0.35);
    assert!(report.beats.len() >= 6);
    for pair in report.beats.windows(2) {
        let gap = pair[1].time_ms.saturating_sub(pair[0].time_ms);
        assert!(
            (635..=700).contains(&gap),
            "expected ~667ms beat interval for 90 BPM, got {gap}ms"
        );
    }
}

#[test]
fn plan_beat_synced_cuts_snaps_prefers_downbeats_and_enforces_min_clip_ms() {
    let grid = BeatGridReport {
        estimated_bpm: 120.0,
        confidence: 0.95,
        duration_ms: 4_000,
        onsets_ms: vec![0, 500, 1_000, 1_500, 2_000, 2_500, 3_000, 3_500],
        beats: vec![
            BeatMarker { time_ms: 0, strength: 1.0, is_downbeat: true, bar_index: 0, beat_in_bar: 0 },
            BeatMarker { time_ms: 500, strength: 0.6, is_downbeat: false, bar_index: 0, beat_in_bar: 1 },
            BeatMarker { time_ms: 1_000, strength: 0.7, is_downbeat: false, bar_index: 0, beat_in_bar: 2 },
            BeatMarker { time_ms: 1_500, strength: 0.6, is_downbeat: false, bar_index: 0, beat_in_bar: 3 },
            BeatMarker { time_ms: 1_900, strength: 0.65, is_downbeat: false, bar_index: 0, beat_in_bar: 3 },
            BeatMarker { time_ms: 2_000, strength: 1.0, is_downbeat: true, bar_index: 1, beat_in_bar: 0 },
            BeatMarker { time_ms: 3_000, strength: 0.7, is_downbeat: false, bar_index: 1, beat_in_bar: 2 },
        ],
    };

    // 1_920 is closer to regular beat 1_900 (20ms) than downbeat 2_000 (80ms),
    // but both are inside max_snap_window_ms = 120, so prefer_downbeats picks 2_000.
    let cfg = CutSnapConfig {
        min_clip_ms: 600,
        max_snap_window_ms: 120,
        prefer_downbeats: true,
    };
    let targets = [530_u64, 900, 1_920, 2_250, 3_400];
    let cuts = plan_beat_synced_cuts(&targets, &grid, &cfg).expect("cut snap should succeed");
    assert_eq!(cuts.len(), targets.len());

    // First cut: 530 -> snaps to 500 (delta -30)
    assert_eq!(cuts[0].snapped_ms, 500);
    assert_eq!(cuts[0].delta_ms, -30);
    assert!(cuts[0].snapped_to_beat);
    assert!(!cuts[0].is_downbeat);

    // Second cut: 900 -> min_allowed is 500 + 600 = 1_100, no beat in [1100..=1020], clamps to 1_100
    assert_eq!(cuts[1].snapped_ms, 1_100);
    assert!(!cuts[1].snapped_to_beat);

    // Third cut: 1_920 -> prefers downbeat at 2_000 over closer regular beat at 1_900
    assert_eq!(cuts[2].snapped_ms, 2_000);
    assert_eq!(cuts[2].delta_ms, 80);
    assert!(cuts[2].snapped_to_beat);
    assert!(cuts[2].is_downbeat);

    // Fourth cut: 2_250 -> min_allowed is 2_600, no beat within window, clamps to 2_600
    assert_eq!(cuts[3].snapped_ms, 2_600);
    assert!(!cuts[3].snapped_to_beat);

    // Fifth cut: 3_400 -> far from any beat (>120ms), stays at 3_400 unsnapped
    assert_eq!(cuts[4].snapped_ms, 3_400);
    assert_eq!(cuts[4].delta_ms, 0);
    assert!(!cuts[4].snapped_to_beat);

    for pair in cuts.windows(2) {
        assert!(
            pair[1].snapped_ms >= pair[0].snapped_ms + cfg.min_clip_ms,
            "min_clip_ms violated: {} -> {}",
            pair[0].snapped_ms,
            pair[1].snapped_ms
        );
    }

    // With prefer_downbeats = false, 1_920 snaps to the closer 1_900 regular beat.
    let no_pref = CutSnapConfig {
        prefer_downbeats: false,
        ..cfg
    };
    let single = plan_beat_synced_cuts(&[1_920], &grid, &no_pref).expect("single snap");
    assert_eq!(single[0].snapped_ms, 1_900);
    assert!(single[0].snapped_to_beat);
    assert!(!single[0].is_downbeat);
}

#[test]
fn silence_returns_zero_confidence_and_empty_beats() {
    let silence = vec![0.0_f32; 48_000 * 3];
    let report =
        detect_beat_grid(&silence, &BeatDetectConfig::default()).expect("silence is valid");
    assert_eq!(report.duration_ms, 3_000);
    assert_eq!(report.estimated_bpm, 0.0);
    assert_eq!(report.confidence, 0.0);
    assert!(report.onsets_ms.is_empty());
    assert!(report.beats.is_empty());
}

#[test]
fn invalid_inputs_fail_closed() {
    let valid_pcm = vec![0.1_f32; 4_096];
    let default_cfg = BeatDetectConfig::default();

    // Empty buffer
    assert!(matches!(
        detect_beat_grid(&[], &default_cfg),
        Err(AudioError::InvalidArgument(_))
    ));

    // NaN / Inf samples
    let mut with_nan = valid_pcm.clone();
    with_nan[128] = f32::NAN;
    assert!(matches!(
        detect_beat_grid(&with_nan, &default_cfg),
        Err(AudioError::InvalidArgument(_))
    ));
    let mut with_inf = valid_pcm.clone();
    with_inf[64] = f32::INFINITY;
    assert!(matches!(
        detect_beat_grid(&with_inf, &default_cfg),
        Err(AudioError::InvalidArgument(_))
    ));

    // Invalid sample rates (0 and > 192_000)
    assert!(matches!(
        detect_beat_grid(
            &valid_pcm,
            &BeatDetectConfig { sample_rate: 0, ..default_cfg }
        ),
        Err(AudioError::InvalidSampleRate(0))
    ));
    assert!(matches!(
        detect_beat_grid(
            &valid_pcm,
            &BeatDetectConfig { sample_rate: 192_001, ..default_cfg }
        ),
        Err(AudioError::InvalidSampleRate(192_001))
    ));

    // Invalid BPM ranges
    assert!(matches!(
        detect_beat_grid(
            &valid_pcm,
            &BeatDetectConfig { min_bpm: 120.0, max_bpm: 120.0, ..default_cfg }
        ),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        detect_beat_grid(
            &valid_pcm,
            &BeatDetectConfig { min_bpm: 150.0, max_bpm: 100.0, ..default_cfg }
        ),
        Err(AudioError::InvalidArgument(_))
    ));

    // Invalid sensitivity & beats_per_bar
    assert!(matches!(
        detect_beat_grid(
            &valid_pcm,
            &BeatDetectConfig { sensitivity: 0.05, ..default_cfg }
        ),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        detect_beat_grid(
            &valid_pcm,
            &BeatDetectConfig { beats_per_bar: 0, ..default_cfg }
        ),
        Err(AudioError::InvalidArgument(_))
    ));

    // Unsorted target cut timestamps
    let empty_grid = BeatGridReport {
        estimated_bpm: 0.0,
        confidence: 0.0,
        duration_ms: 2_000,
        onsets_ms: Vec::new(),
        beats: Vec::new(),
    };
    assert!(matches!(
        plan_beat_synced_cuts(&[1_000, 500], &empty_grid, &CutSnapConfig::default()),
        Err(AudioError::InvalidArgument(_))
    ));
}
