// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_vfx::{UnitQuat, smooth_savitzky_golay};

#[test]
fn savitzky_golay_handles_empty_zero_window_and_excessive_order_without_panic() {
    assert!(smooth_savitzky_golay(&[], 0, 0).is_empty());
    let seq = vec![UnitQuat::identity(); 9];
    assert_eq!(smooth_savitzky_golay(&seq, 0, 2).len(), 9);
    assert_eq!(smooth_savitzky_golay(&seq, 5, 100).len(), 9);
    assert_eq!(smooth_savitzky_golay(&seq, 5, 2).len(), 9);
}
