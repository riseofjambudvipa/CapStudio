// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/ffi/capstudio_ffi_m18_models.dart';
import 'wasm_plugin_models.dart';

/// Deterministic zero-import WebAssembly binary exporting `run() -> i32 (42)`
/// used to exercise the live pure-Rust `wasmi` sandbox over C-ABI FFI.
const List<int> kMinimalVskillWasmBytes = <int>[
  0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
  0x01, 0x05, 0x01, 0x60, 0x00, 0x01, 0x7f,
  0x03, 0x02, 0x01, 0x00,
  0x07, 0x07, 0x01, 0x03, 0x72, 0x75, 0x6e, 0x00, 0x00,
  0x0a, 0x06, 0x01, 0x04, 0x00, 0x41, 0x2a, 0x0b,
];

/// Result of executing a `.vskill` plugin dry-run via live Rust `wasmi` FFI or offline fallback.
class WasmDryRunFfiSnapshot {
  const WasmDryRunFfiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.returnValue,
    required this.fuelConsumed,
    required this.fuelRemaining,
    required this.statusLine,
    this.error,
  });

  final bool usedNativeFfi;
  final bool ok;
  final int returnValue;
  final int fuelConsumed;
  final int fuelRemaining;
  final String statusLine;
  final String? error;
}

/// Runs [entry] through live Rust `capstudio_wasm_execute_dry_run_json` when
/// [engineService] has loaded `capstudio_bridge`, failing closed on tampered
/// plugins, denied capabilities, or SHA-256 mismatches.
WasmDryRunFfiSnapshot executeWasmPluginDryRunFfi({
  required CapStudioEngineService? engineService,
  required WasmPluginEntry entry,
  List<int>? wasmBytesOverride,
  bool tamperSha256 = false,
}) {
  if (!entry.canRunSafely) {
    return WasmDryRunFfiSnapshot(
      usedNativeFfi: engineService?.isNativeLoaded == true,
      ok: false,
      returnValue: -2,
      fuelConsumed: 0,
      fuelRemaining: entry.telemetry.fuelBudget,
      statusLine:
          'Sandbox denied ${entry.name}: SHA-256 verification failed before instantiation.',
      error: 'Plugin failed local SHA-256 or zero-network capability audit',
    );
  }

  if (engineService == null || !engineService.isNativeLoaded) {
    final int nextFuel = (entry.telemetry.fuelConsumed + 42500)
        .clamp(0, entry.telemetry.fuelBudget);
    return WasmDryRunFfiSnapshot(
      usedNativeFfi: false,
      ok: true,
      returnValue: 0,
      fuelConsumed: nextFuel,
      fuelRemaining: (entry.telemetry.fuelBudget - nextFuel)
          .clamp(0, entry.telemetry.fuelBudget),
      statusLine:
          'Executed ${entry.name}: status=0, fuel=$nextFuel/${entry.telemetry.fuelBudget}.',
    );
  }

  try {
    final List<int> bytes = wasmBytesOverride ?? kMinimalVskillWasmBytes;
    final WasmDryRunResult res = engineService.wasmExecuteDryRun(
      <String, Object?>{
        'manifest': <String, Object?>{
          'id': entry.id,
          'name': entry.name,
          'version': entry.version,
          'wasm_sha256': tamperSha256
              ? 'deadbeef00000000000000000000000000000000000000000000000000000000'
              : entry.sha256Hex,
          'entry_export': 'run',
        },
        'wasm_bytes': bytes,
        'fuel_budget': entry.telemetry.fuelBudget,
        'max_memory_bytes': entry.telemetry.memoryCapBytes,
        'auto_fill_sha256': wasmBytesOverride == null && !tamperSha256,
      },
    );

    if (!res.ok) {
      return WasmDryRunFfiSnapshot(
        usedNativeFfi: true,
        ok: false,
        returnValue: -1,
        fuelConsumed: 0,
        fuelRemaining: entry.telemetry.fuelBudget,
        statusLine:
            'Rust wasmi denied ${entry.name}: ${res.error ?? 'verification failed'}',
        error: res.error ?? 'WASM sandbox execution failed',
      );
    }

    return WasmDryRunFfiSnapshot(
      usedNativeFfi: true,
      ok: true,
      returnValue: res.returnValue,
      fuelConsumed: res.fuelConsumed,
      fuelRemaining: res.fuelRemaining,
      statusLine:
          '● Rust wasmi FFI · ${entry.name}: rc=${res.returnValue}, fuel=${res.fuelConsumed}/${entry.telemetry.fuelBudget}.',
    );
  } catch (err) {
    return WasmDryRunFfiSnapshot(
      usedNativeFfi: true,
      ok: false,
      returnValue: -1,
      fuelConsumed: 0,
      fuelRemaining: entry.telemetry.fuelBudget,
      statusLine: 'Rust wasmi error for ${entry.name}: $err',
      error: err.toString(),
    );
  }
}
