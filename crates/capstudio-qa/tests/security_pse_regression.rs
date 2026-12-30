// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_qa::{PseFrameSample, analyze_broadcast_pse, mitigate_pse_luminance_ema};

#[test]
fn pse_qc_fails_closed_on_nan_and_accepts_valid_frames() {
    let nan_frames = [
        PseFrameSample {
            timestamp_ms: 0,
            luminance_nits: 10.0,
            red_linear: 0.1,
            green_linear: 0.1,
            blue_linear: 0.1,
            affected_area_fraction: 0.5,
        },
        PseFrameSample {
            timestamp_ms: 100,
            luminance_nits: f64::NAN,
            red_linear: 0.9,
            green_linear: 0.0,
            blue_linear: 0.0,
            affected_area_fraction: 0.5,
        },
    ];
    assert!(analyze_broadcast_pse(&nan_frames).is_err());
    assert!(mitigate_pse_luminance_ema(&nan_frames, 0.5).is_err());

    let ok_frames = [
        nan_frames[0],
        PseFrameSample {
            luminance_nits: 12.0,
            ..nan_frames[1]
        },
    ];
    assert!(analyze_broadcast_pse(&ok_frames).expect("valid PSE").passed);
    assert!(mitigate_pse_luminance_ema(&ok_frames, 0.5).is_ok());
}
