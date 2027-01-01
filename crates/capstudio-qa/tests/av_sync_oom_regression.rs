// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_qa::av_sync::{AvSyncTestSpec, generate_flash_beep_signal};

#[test]
fn av_sync_valid_spec_succeeds_and_extreme_bounds_fail_closed() {
    let valid = AvSyncTestSpec::default();
    assert!(valid.validate().is_ok());
    let sig = generate_flash_beep_signal(valid, 0.0, 0.0).expect("default spec should synthesize");
    assert!(!sig.video_luma_frames.is_empty());

    let huge_dur = AvSyncTestSpec { duration_secs: 1e6, ..Default::default() };
    assert!(huge_dur.validate().is_err(), "1e6 duration must be rejected");

    let huge_fps = AvSyncTestSpec { fps_num: u32::MAX, fps_den: 1, duration_secs: 10.0, ..Default::default() };
    assert!(huge_fps.validate().is_err(), "u32::MAX fps must be rejected");
}
