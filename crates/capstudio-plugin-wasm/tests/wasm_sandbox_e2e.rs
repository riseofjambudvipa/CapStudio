// SPDX-License-Identifier: Apache-2.0

//! End-to-end security and determinism tests for `capstudio-plugin-wasm`.

use capstudio_plugin_wasm::{
    MetricRecord, PluginWasmError, VskillCapabilities, VskillManifest, WasmPluginRuntime,
    WasmSandboxConfig, compute_wasm_sha256_hex,
};

fn build_manifest(id: &str, wasm_bytes: &[u8]) -> VskillManifest {
    VskillManifest {
        id: id.to_string(),
        name: format!("Test Plugin {id}"),
        version: "0.1.0".to_string(),
        wasm_sha256: compute_wasm_sha256_hex(wasm_bytes),
        entry_export: "run".to_string(),
        capabilities: VskillCapabilities::default(),
    }
}

#[test]
fn valid_plugin_passes_sha256_runs_cleanly_and_reports_fuel_and_metrics() {
    let wat_src = r#"
        (module
          (import "capstudio" "log_metric" (func $log_metric (param i32 i64)))
          (func (export "run") (result i32)
            (call $log_metric (i32.const 7) (i64.const 4200))
            (call $log_metric (i32.const 9) (i64.const -12))
            (i32.add (i32.const 19) (i32.const 23))
          )
        )
    "#;
    let wasm = wat::parse_str(wat_src).expect("valid WAT should assemble");
    let manifest = build_manifest("com.capstudio.valid-meter", &wasm);

    let runtime = WasmPluginRuntime::with_default_config().expect("default runtime should init");
    let report = runtime
        .execute_entry(&manifest, &wasm)
        .expect("valid plugin should execute cleanly");

    assert_eq!(report.plugin_id, "com.capstudio.valid-meter");
    assert_eq!(report.export_name, "run");
    assert_eq!(report.return_value, 42);
    assert!(
        report.fuel_consumed > 0,
        "execution must consume measurable fuel"
    );
    assert_eq!(
        report.fuel_consumed + report.fuel_remaining,
        report.fuel_budget
    );
    assert_eq!(
        report.metrics,
        vec![
            MetricRecord {
                metric_id: 7,
                value: 4200,
            },
            MetricRecord {
                metric_id: 9,
                value: -12,
            },
        ]
    );
    assert_eq!(report.dropped_metrics, 0);
}

#[test]
fn hostile_infinite_loop_traps_deterministically_with_out_of_fuel() {
    let wat_src = r#"
        (module
          (func (export "run") (result i32)
            (loop $spin
              (br $spin)
            )
            (i32.const 0)
          )
        )
    "#;
    let wasm = wat::parse_str(wat_src).expect("valid WAT should assemble");
    let manifest = build_manifest("com.capstudio.hostile-loop", &wasm);

    let config = WasmSandboxConfig {
        fuel_budget: 25_000,
        ..WasmSandboxConfig::default()
    };
    let runtime = WasmPluginRuntime::new(config).expect("runtime should init");
    let err = runtime
        .execute_entry(&manifest, &wasm)
        .expect_err("infinite loop must trap with OutOfFuel");

    match err {
        PluginWasmError::OutOfFuel { budget, consumed } => {
            assert_eq!(budget, 25_000);
            assert!(consumed > 0 && consumed <= budget);
        }
        other => panic!("expected OutOfFuel, got {other:?}"),
    }
}

#[test]
fn hostile_memory_grow_bomb_is_blocked_by_resource_limiter() {
    // Attempts to grow linear memory by 2,048 pages (128 MiB), exceeding the 64 MiB default cap.
    let wat_src = r#"
        (module
          (memory 1)
          (func (export "run") (result i32)
            (memory.grow (i32.const 2048))
          )
        )
    "#;
    let wasm = wat::parse_str(wat_src).expect("valid WAT should assemble");
    let manifest = build_manifest("com.capstudio.hostile-mem-bomb", &wasm);

    let runtime = WasmPluginRuntime::with_default_config().expect("runtime should init");
    let err = runtime
        .execute_entry(&manifest, &wasm)
        .expect_err("memory.grow bomb must be blocked by ResourceLimiter");

    match err {
        PluginWasmError::MemoryLimitExceeded {
            requested_bytes,
            limit_bytes,
        } => {
            assert_eq!(limit_bytes, 64 * 1024 * 1024);
            assert!(requested_bytes > limit_bytes);
        }
        other => panic!("expected MemoryLimitExceeded, got {other:?}"),
    }
}

#[test]
fn hostile_unauthorized_import_wasi_sock_open_is_rejected_at_instantiation() {
    let wat_src = r#"
        (module
          (import "wasi_snapshot_preview1" "sock_open" (func $sock_open (param i32 i32 i32) (result i32)))
          (func (export "run") (result i32)
            (call $sock_open (i32.const 0) (i32.const 1) (i32.const 2))
          )
        )
    "#;
    let wasm = wat::parse_str(wat_src).expect("valid WAT should assemble");
    let manifest = build_manifest("com.capstudio.hostile-socket", &wasm);

    let runtime = WasmPluginRuntime::with_default_config().expect("runtime should init");
    let err = runtime
        .execute_entry(&manifest, &wasm)
        .expect_err("unauthorized WASI socket import must be rejected");

    assert_eq!(
        err,
        PluginWasmError::UnauthorizedImport {
            module: "wasi_snapshot_preview1".to_string(),
            name: "sock_open".to_string(),
        }
    );
}

#[test]
fn tampered_wasm_fails_sha256_verification_before_instantiation() {
    let wat_src = r#"
        (module
          (func (export "run") (result i32)
            (i32.const 7)
          )
        )
    "#;
    let original_wasm = wat::parse_str(wat_src).expect("valid WAT should assemble");
    let manifest = build_manifest("com.capstudio.tampered", &original_wasm);

    let mut tampered_wasm = original_wasm.clone();
    let last = tampered_wasm
        .last_mut()
        .expect("wasm binary must be non-empty");
    *last ^= 0x01;

    let runtime = WasmPluginRuntime::with_default_config().expect("runtime should init");
    let err = runtime
        .execute_entry(&manifest, &tampered_wasm)
        .expect_err("tampered payload must fail SHA-256 verification");

    match err {
        PluginWasmError::Sha256Mismatch { expected, actual } => {
            assert_eq!(expected, manifest.wasm_sha256);
            assert_ne!(expected, actual);
        }
        other => panic!("expected Sha256Mismatch, got {other:?}"),
    }
}

#[test]
fn manifest_requesting_network_or_filesystem_capability_is_denied_fail_closed() {
    let wat_src = r#"(module (func (export "run") (result i32) (i32.const 1)))"#;
    let wasm = wat::parse_str(wat_src).expect("valid WAT should assemble");

    let mut manifest = build_manifest("com.capstudio.net-escape", &wasm);
    manifest.capabilities.allow_network = true;

    let runtime = WasmPluginRuntime::with_default_config().expect("runtime should init");
    let err = runtime
        .execute_entry(&manifest, &wasm)
        .expect_err("network capability must be denied");

    assert!(matches!(
        err,
        PluginWasmError::CapabilityDenied { capability, .. } if capability == "allow_network"
    ));
}
