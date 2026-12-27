// SPDX-License-Identifier: Apache-2.0

use capstudio_qa::{
    PseFrameSample, PseViolationKind, analyze_broadcast_pse, audit_ebu_r103_gamut,
    mitigate_pse_luminance_ema,
};

#[test]
fn pse_analyzer_catches_4hz_flash_and_ema_mitigation_attenuates_it() {
    // 5 full flash cycles in 1.0 second (every 100 ms alternating 10 nits <-> 95 nits).
    let mut frames = Vec::new();
    for i in 0..11 {
        let high = i % 2 == 1;
        frames.push(PseFrameSample {
            timestamp_ms: i * 100,
            luminance_nits: if high { 95.0 } else { 10.0 },
            red_linear: if high { 0.9 } else { 0.1 },
            green_linear: if high { 0.9 } else { 0.1 },
            blue_linear: if high { 0.9 } else { 0.1 },
            affected_area_fraction: 0.60,
        });
    }

    let report = analyze_broadcast_pse(&frames).expect("PSE analysis");
    assert!(!report.passed);
    assert!(report.peak_general_flashes_per_sec > 3);
    assert!(
        report
            .violations
            .iter()
            .any(|v| v.kind == PseViolationKind::GeneralFlashRate)
    );

    // Strong Annex-4 EMA mitigation (alpha=0.15) dampens luminance swings below 20 nits.
    let mitigated = mitigate_pse_luminance_ema(&frames, 0.15).expect("EMA mitigation");
    let after = analyze_broadcast_pse(&mitigated).expect("post-mitigation PSE");
    assert!(after.passed);
}

#[test]
fn ebu_r103_gamut_audit_passes_legal_and_flags_overshoot() {
    let legal = vec![[0.5_f32, 0.5, 0.5]; 200];
    let ok = audit_ebu_r103_gamut(&legal).expect("legal gamut");
    assert!(ok.passed);
    assert_eq!(ok.rgb_out_of_gamut_pixels, 0);

    let mut illegal = legal;
    for px in illegal.iter_mut().take(10) {
        *px = [1.20, 1.15, 1.10];
    }
    let bad = audit_ebu_r103_gamut(&illegal).expect("illegal gamut");
    assert!(!bad.passed);
    assert_eq!(bad.rgb_out_of_gamut_pixels, 10);
    assert!(bad.luma_out_of_gamut_pixels >= 10);
}
