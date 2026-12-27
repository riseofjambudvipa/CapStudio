// SPDX-License-Identifier: Apache-2.0

use capstudio_audio::{BroadcastR128GuardConfig, enforce_broadcast_r128_s1_guard};

#[test]
fn broadcast_r128_s1_guard_enforces_short_term_ceiling_true_peak_and_phase_fix() {
    let sr = 48_000_u32;
    let frames = sr as usize * 3;
    // Generate hot anti-phase stereo tone (L = +0.95 sin, R = -0.95 sin -> corr = -1.0, loud ST).
    let mut pcm = Vec::with_capacity(frames * 2);
    for i in 0..frames {
        let s = (2.0 * std::f32::consts::PI * 440.0 * (i as f32) / (sr as f32)).sin() * 0.95;
        pcm.push(s);
        pcm.push(-s);
    }

    let cfg = BroadcastR128GuardConfig::default();
    let (processed, report) = enforce_broadcast_r128_s1_guard(&pcm, &cfg).expect("guard runs");
    assert_eq!(processed.len(), pcm.len());
    assert!(report.pre_stereo_correlation < -0.9);
    assert!(report.phase_fix_applied);
    assert!(report.post_peak_short_term_lufs <= -17.95);
    assert!(report.post_true_peak_dbtp <= -0.95);
    assert!(report.compliant);
}
