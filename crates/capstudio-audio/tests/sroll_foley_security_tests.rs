// SPDX-License-Identifier: Apache-2.0

use capstudio_audio::sroll_foley::{
    SRollFoleyConfig, SRollFoleyEvent, SRollFoleyEventKind, apply_phone_speaker_lpf,
    render_sroll_foley_mono,
};

#[test]
fn sroll_foley_blocks_oom_duration_non_finite_gains_and_low_sr_lpf_panic() {
    let mut samples = vec![0.5_f64; 32];
    apply_phone_speaker_lpf(&mut samples, 0, 12_000.0);
    apply_phone_speaker_lpf(&mut samples, 50, f32::NAN);

    let cfg = SRollFoleyConfig::default();
    let ok_ev = SRollFoleyEvent {
        timestamp_ms: 100,
        kind: SRollFoleyEventKind::Click,
        duration_ms: 12,
        gain_offset_db: 0.0,
    };
    assert!(render_sroll_foley_mono(&[ok_ev], &cfg).is_ok());

    let huge_ev = SRollFoleyEvent { duration_ms: 1_000_000, ..ok_ev };
    assert!(render_sroll_foley_mono(&[huge_ev], &cfg).is_err());

    let bad_cfg = SRollFoleyConfig { bed_gain_db: f32::NAN, ..cfg };
    assert!(render_sroll_foley_mono(&[ok_ev], &bad_cfg).is_err());
}
