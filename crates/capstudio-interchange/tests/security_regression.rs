// SPDX-License-Identifier: Apache-2.0
//! Security regression tests for proxy conform signed-cast wraparound and caption shot snapping.

use capstudio_interchange::{
    CaptionComplianceRequest, CaptionCue, CaptionStandard, ConformMatchStatus, MasterMediaRecord,
    ProxyClipRecord, audit_proxy_to_master_conform, validate_and_fix_captions,
};

#[test]
fn proxy_conform_rejects_u64_max_duration_wraparound() {
    let proxies = vec![ProxyClipRecord {
        clip_id: "c1".to_string(),
        reel_name: "A001".to_string(),
        source_in_tc: "01:00:00:00".to_string(),
        duration_frames: u64::MAX,
        fps_num: 24,
        fps_den: 1,
        drop_frame: false,
    }];
    let masters = vec![MasterMediaRecord {
        reel_name: "A001".to_string(),
        master_uri: "file:///masters/A001.mov".to_string(),
        start_tc: "01:00:00:00".to_string(),
        total_frames: 240,
        fps_num: 24,
        fps_den: 1,
        drop_frame: false,
    }];
    let report = audit_proxy_to_master_conform(&proxies, &masters).expect("audit");
    assert_eq!(report.relinked_count, 0);
    assert_eq!(report.mismatch_count, 1);
    assert_eq!(report.diffs[0].status, ConformMatchStatus::DriftOrMismatch);
}

#[test]
fn netflix_caption_shot_snapping_handles_large_shot_list_efficiently() {
    let shots: Vec<f64> = (0..5_000).map(|i| (i as f64) * 1000.0).collect();
    let cues = vec![CaptionCue {
        index: 1,
        start_ms: 1990.0,
        end_ms: 2950.0,
        text: "Hello world".to_string(),
    }];
    let req = CaptionComplianceRequest {
        standard: CaptionStandard::NetflixTimedText,
        fps: 24.0,
        cues,
        shot_changes_ms: shots,
        auto_fix: true,
        cps_latin_override: None,
        cps_cjk_indic_override: None,
    };
    let report = validate_and_fix_captions(&req).expect("validate captions");
    assert_eq!(report.fixed_cues.len(), 1);
    assert!((report.fixed_cues[0].start_ms - 2000.0).abs() < 1e-6);
}
