// SPDX-License-Identifier: Apache-2.0

//! Positive and negative ABI tests for `capstudio-plugin-sdk` (`#![no_std]`).

use capstudio_plugin_sdk::{
    ABI_VERSION, CapabilityFlag, DEFAULT_FUEL_BUDGET, MAX_LINEAR_MEMORY_KIB, METRIC_WORDS_STYLED,
    PluginStatus, VskillDescriptor, native_metric_snapshot, reset_native_metrics,
    run_caption_emphasis_kernel,
};

#[test]
fn descriptor_validation_accepts_safe_plugins_and_rejects_violations() {
    let valid = VskillDescriptor {
        abi_version: ABI_VERSION,
        capability_mask: (CapabilityFlag::TimelineReadOnly as u32)
            | (CapabilityFlag::MetricsLogging as u32)
            | (CapabilityFlag::CaptionStyleTransform as u32),
        max_memory_kib: 16_384,
        suggested_fuel_budget: 500_000,
        name: "kinetic-emphasis-pro",
        version: "0.1.0",
    };
    assert_eq!(valid.validate(), Ok(()));
    assert!(valid.has_capability(CapabilityFlag::CaptionStyleTransform));
    assert!(!valid.has_capability(CapabilityFlag::AudioDspPure));

    let bad_abi = VskillDescriptor {
        abi_version: ABI_VERSION + 1,
        ..valid
    };
    assert_eq!(bad_abi.validate(), Err(PluginStatus::AbiMismatch));

    let unknown_cap = VskillDescriptor {
        capability_mask: 1 << 30,
        ..valid
    };
    assert_eq!(unknown_cap.validate(), Err(PluginStatus::CapabilityDenied));

    let mem_bomb = VskillDescriptor {
        max_memory_kib: MAX_LINEAR_MEMORY_KIB + 1,
        ..valid
    };
    assert_eq!(mem_bomb.validate(), Err(PluginStatus::BudgetExceeded));

    let over_fuel = VskillDescriptor {
        suggested_fuel_budget: DEFAULT_FUEL_BUDGET + 1,
        ..valid
    };
    assert_eq!(over_fuel.validate(), Err(PluginStatus::BudgetExceeded));

    let empty_name = VskillDescriptor { name: "", ..valid };
    assert_eq!(empty_name.validate(), Err(PluginStatus::InvalidInput));
}

#[test]
fn reference_caption_emphasis_kernel_emits_metrics_and_rejects_bad_inputs() {
    reset_native_metrics();

    let styled = run_caption_emphasis_kernel(40, 25);
    assert_eq!(styled, 10);
    let (calls, metric_id, value) = native_metric_snapshot();
    assert_eq!(calls, 1);
    assert_eq!(metric_id, METRIC_WORDS_STYLED);
    assert_eq!(value, 10);

    assert_eq!(
        run_caption_emphasis_kernel(0, 50),
        PluginStatus::InvalidInput as i32
    );
    assert_eq!(
        run_caption_emphasis_kernel(20, 120),
        PluginStatus::InvalidInput as i32
    );
    assert_eq!(
        run_caption_emphasis_kernel(-5, 10),
        PluginStatus::InvalidInput as i32
    );
}
