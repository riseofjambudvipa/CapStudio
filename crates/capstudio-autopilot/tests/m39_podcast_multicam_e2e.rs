// SPDX-License-Identifier: Apache-2.0

use capstudio_autopilot::{
    CameraShotTarget, PodcastCamConfig, SpeakerEnergyFrame, plan_podcast_multicam,
};

fn build_frames(duration_ms: u64, step_ms: u64, mut energy_fn: impl FnMut(u64) -> Vec<f32>) -> Vec<SpeakerEnergyFrame> {
    let mut frames = Vec::new();
    let mut t = 0;
    while t < duration_ms {
        frames.push(SpeakerEnergyFrame {
            time_ms: t,
            speaker_db: energy_fn(t),
        });
        t += step_ms;
    }
    frames
}

#[test]
fn bypass_mode_when_disabled_or_single_speaker() {
    let cfg = PodcastCamConfig::default();
    let single = build_frames(2_000, cfg.frame_step_ms, |_| vec![-18.0]);
    let plan_single = plan_podcast_multicam(&single, &cfg).expect("single speaker plan");
    assert!(plan_single.bypassed);
    assert_eq!(plan_single.switch_count, 0);
    assert_eq!(plan_single.segments.len(), 1);
    assert_eq!(plan_single.segments[0].target, CameraShotTarget::SingleSpeaker(0));
    assert_eq!(plan_single.segments[0].start_ms, 0);
    assert_eq!(plan_single.segments[0].end_ms, 2_000);

    let mut disabled = cfg.clone();
    disabled.enabled = false;
    let stereo = build_frames(2_000, disabled.frame_step_ms, |_| vec![-18.0, -50.0]);
    let plan_disabled = plan_podcast_multicam(&stereo, &disabled).expect("disabled plan");
    assert!(plan_disabled.bypassed);
    assert_eq!(plan_disabled.switch_count, 0);
    assert_eq!(plan_disabled.segments.len(), 1);
}

#[test]
fn ignores_short_500ms_backchannel_and_non_finite_db() {
    let cfg = PodcastCamConfig::default();
    let frames = build_frames(6_000, cfg.frame_step_ms, |t| {
        if (3_000..3_500).contains(&t) {
            vec![f32::NAN, -18.0]
        } else {
            vec![-18.0, -55.0]
        }
    });
    let plan = plan_podcast_multicam(&frames, &cfg).expect("backchannel plan");
    assert!(!plan.bypassed);
    assert_eq!(plan.switch_count, 0);
    assert_eq!(plan.segments.len(), 1);
    assert_eq!(plan.segments[0].target, CameraShotTarget::SingleSpeaker(0));
}

#[test]
fn crosstalk_triggers_wide_shot_and_recovers_to_single_speaker() {
    let cfg = PodcastCamConfig::default();
    let frames = build_frames(8_000, cfg.frame_step_ms, |t| {
        if t < 3_000 {
            vec![-18.0, -55.0]
        } else if t < 4_500 {
            vec![-19.0, -21.0]
        } else {
            vec![-55.0, -18.0]
        }
    });
    let plan = plan_podcast_multicam(&frames, &cfg).expect("crosstalk plan");
    assert!(plan.wide_shot_count >= 1);
    assert!(plan.segments.iter().any(|s| s.target == CameraShotTarget::Wide));
    assert_eq!(
        plan.segments.last().expect("last segment").target,
        CameraShotTarget::SingleSpeaker(1)
    );
}

#[test]
fn enforces_min_shot_duration_on_rapid_alternating_speakers() {
    let cfg = PodcastCamConfig::default();
    let frames = build_frames(12_000, cfg.frame_step_ms, |t| {
        if (t / 1_000) % 2 == 0 {
            vec![-18.0, -55.0]
        } else {
            vec![-55.0, -18.0]
        }
    });
    let plan = plan_podcast_multicam(&frames, &cfg).expect("rapid plan");
    for seg in &plan.segments {
        let dur = seg.end_ms.saturating_sub(seg.start_ms);
        assert!(
            dur >= cfg.min_shot_duration_ms || seg.target == CameraShotTarget::Wide,
            "segment {:?} shorter than min_shot_duration_ms: {}ms",
            seg,
            dur
        );
    }
}

#[test]
fn j_cut_lead_is_clamped_and_segments_stay_contiguous() {
    let cfg = PodcastCamConfig {
        j_cut_lead_ms: 5_000,
        ..PodcastCamConfig::default()
    };
    let frames = build_frames(7_000, cfg.frame_step_ms, |t| {
        if t < 3_000 {
            vec![-18.0, -55.0]
        } else {
            vec![-55.0, -18.0]
        }
    });
    let plan = plan_podcast_multicam(&frames, &cfg).expect("j-cut plan");
    assert!(plan.switch_count >= 1);
    assert_eq!(plan.segments[0].audio_lead_ms, 0);
    for pair in plan.segments.windows(2) {
        let prev = pair[0];
        let cur = pair[1];
        assert_eq!(prev.end_ms, cur.start_ms);
        let prev_dur = prev.end_ms - prev.start_ms;
        let cur_dur = cur.end_ms - cur.start_ms;
        assert!(prev_dur >= cfg.frame_step_ms);
        assert!(cur_dur >= cfg.frame_step_ms);
        assert!(cur.audio_lead_ms >= 0);
        assert!((cur.audio_lead_ms as u64) <= prev_dur - cfg.frame_step_ms);
        assert!((cur.audio_lead_ms as u64) <= cur_dur - cfg.frame_step_ms);
    }
}
