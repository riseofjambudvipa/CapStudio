// SPDX-License-Identifier: Apache-2.0

use capstudio_interchange::{
    ConformMatchStatus, MasterMediaRecord, ProxyClipRecord, audit_proxy_to_master_conform,
};

#[test]
fn proxy_to_master_conform_relinks_frame_exact_and_flags_drift_or_missing() {
    let masters = vec![MasterMediaRecord {
        master_uri: "camera/A001C001.mov".to_owned(),
        reel_name: "A001".to_owned(),
        start_tc: "01:00:00:00".to_owned(),
        total_frames: 2400,
        fps_num: 24,
        fps_den: 1,
        drop_frame: false,
    }];

    let proxies = vec![
        ProxyClipRecord {
            clip_id: "clip_ok".to_owned(),
            reel_name: "A001".to_owned(),
            source_in_tc: "01:00:10:00".to_owned(),
            duration_frames: 240,
            fps_num: 24,
            fps_den: 1,
            drop_frame: false,
        },
        ProxyClipRecord {
            clip_id: "clip_drift".to_owned(),
            reel_name: "A001".to_owned(),
            source_in_tc: "01:00:00;00".to_owned(),
            duration_frames: 120,
            fps_num: 30000,
            fps_den: 1001,
            drop_frame: true,
        },
        ProxyClipRecord {
            clip_id: "clip_missing".to_owned(),
            reel_name: "B009".to_owned(),
            source_in_tc: "01:00:00:00".to_owned(),
            duration_frames: 100,
            fps_num: 24,
            fps_den: 1,
            drop_frame: false,
        },
    ];

    let report = audit_proxy_to_master_conform(&proxies, &masters).expect("conform audit");
    assert!(!report.all_frame_exact);
    assert_eq!(report.relinked_count, 1);
    assert_eq!(report.mismatch_count, 1);
    assert_eq!(report.missing_count, 1);
    assert_eq!(report.diffs[0].status, ConformMatchStatus::FrameExactRelinked);
    assert_eq!(report.diffs[0].master_offset_frames, Some(240));
    assert_eq!(report.diffs[1].status, ConformMatchStatus::DriftOrMismatch);
    assert_eq!(report.diffs[2].status, ConformMatchStatus::MissingMaster);
}
