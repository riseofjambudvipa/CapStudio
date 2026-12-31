// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Positive and negative E2E tests for the unified Next-Gen 2027 & Post-2027
//! ONNX sequential LRU pipeline orchestrator and commercial-safe firewall.

use capstudio_ai_offline::nextgen_onnx_orchestrator::{
    NEXTGEN_ONNX_RAM_CEILING_MIB, NextGenOnnxPlanRequest, NextGenOnnxStageKind,
    NextGenOnnxStageSpec, plan_nextgen_onnx_pipeline, validate_nextgen_onnx_stage,
};

#[test]
fn positive_all_seven_commercial_safe_models_schedule_under_128_mib_lru_cap() {
    let stages: Vec<NextGenOnnxStageSpec> = NextGenOnnxStageKind::ALL
        .iter()
        .map(|k| NextGenOnnxStageSpec {
            model_id: k.model_id().to_owned(),
            license: k.license_spdx().to_owned(),
            ram_mib_override: None,
        })
        .collect();
    let req = NextGenOnnxPlanRequest {
        stages,
        ram_ceiling_mib: NEXTGEN_ONNX_RAM_CEILING_MIB,
        bypass: false,
    };
    let report = plan_nextgen_onnx_pipeline(&req).expect("all 7 models must schedule cleanly");
    assert!(report.within_mobile_ram_cap);
    assert!(report.peak_ram_mib <= NEXTGEN_ONNX_RAM_CEILING_MIB);
    assert_eq!(report.steps.len(), 7);
    assert_eq!(report.total_evictions, 6);
    assert!(!report.zero_lsb_bypass);
}

#[test]
fn positive_repeated_stage_hits_lru_cache_and_bypass_is_zero_lsb() {
    let req = NextGenOnnxPlanRequest {
        stages: vec![
            NextGenOnnxStageSpec {
                model_id: "siglip2-base-patch16-int8".to_owned(),
                license: "Apache-2.0".to_owned(),
                ram_mib_override: None,
            },
            NextGenOnnxStageSpec {
                model_id: "siglip2-base-patch16-int8".to_owned(),
                license: "Apache-2.0".to_owned(),
                ram_mib_override: None,
            },
        ],
        ram_ceiling_mib: 128,
        bypass: false,
    };
    let rep = plan_nextgen_onnx_pipeline(&req).expect("repeated stage should succeed");
    assert_eq!(rep.total_cache_hits, 1);
    assert_eq!(rep.total_evictions, 0);
    assert!(rep.steps[1].cache_hit);

    let bypass_req = NextGenOnnxPlanRequest { bypass: true, ..req };
    let bypass_rep = plan_nextgen_onnx_pipeline(&bypass_req).expect("bypass should succeed");
    assert!(bypass_rep.zero_lsb_bypass);
    assert_eq!(bypass_rep.peak_ram_mib, 0);
    assert!(bypass_rep.steps.is_empty());
}

#[test]
fn negative_firewall_blocks_noncommercial_copyleft_unlisted_and_homoglyphs() {
    let blocked = [
        ("apple/mobileclip-s2", "Apache-2.0"),
        ("edgesam-3x-int8", "Apache-2.0"),
        ("depth-anything-v2-large", "Apache-2.0"),
        ("video-depth-anything-base", "Apache-2.0"),
        ("mmaudio-v2-large", "MIT"),
        ("wav2lip-gan", "Apache-2.0"),
        ("inria-3dgs-v1", "Apache-2.0"),
        ("siglip2-base-patch16-int8", "GPL-3.0"),
        ("siglip2-base-patch16-int8", "CC-BY-NC-4.0"),
        ("unknown-proprietary-model-v9", "MIT"),
        ("siglip2-base-patch16-int8", "Арache-2.0"), // Cyrillic homoglyph
    ];
    for (model_id, license) in blocked {
        assert!(
            validate_nextgen_onnx_stage(model_id, license).is_err(),
            "expected firewall to block {model_id} ({license})"
        );
    }
}

#[test]
fn negative_rejects_ram_ceiling_overflow_and_empty_stages() {
    let over_cap = NextGenOnnxPlanRequest {
        ram_ceiling_mib: 256,
        ..Default::default()
    };
    assert!(plan_nextgen_onnx_pipeline(&over_cap).is_err());

    let empty = NextGenOnnxPlanRequest {
        stages: Vec::new(),
        ram_ceiling_mib: 128,
        bypass: false,
    };
    assert!(plan_nextgen_onnx_pipeline(&empty).is_err());

    let stage_over = NextGenOnnxPlanRequest {
        stages: vec![NextGenOnnxStageSpec {
            model_id: "siglip2-base-patch16-int8".to_owned(),
            license: "Apache-2.0".to_owned(),
            ram_mib_override: Some(120),
        }],
        ram_ceiling_mib: 96,
        bypass: false,
    };
    assert!(plan_nextgen_onnx_pipeline(&stage_over).is_err());
}
