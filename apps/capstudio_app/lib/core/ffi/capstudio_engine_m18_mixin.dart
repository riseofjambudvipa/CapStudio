// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'capstudio_engine_service.dart';
import 'capstudio_native_bridge.dart';

/// Typed Dart bridge extensions for the 8 core pro pipeline C-ABI FFI endpoints.
extension CapStudioM18Bridge on CapStudioNativeBridge {
  /// Plans speed-ramp curves, Gauss-Legendre source times, and audio tempo segments.
  TimeRemapPlanResult timeRemapPlan(Map<String, Object?> request) =>
      TimeRemapPlanResult.fromJson(
        callAiOfflineSymbol('time_remap_plan', request),
      );

  /// Runs HSL secondary color qualification and power-window masking with `naga` check.
  HslPowerWindowResult hslPowerWindow(Map<String, Object?> request) =>
      HslPowerWindowResult.fromJson(
        callAiOfflineSymbol('hsl_power_window', request),
      );

  /// Runs 5-band parametric EQ, split-band dynamic de-esser, and room-tone matching.
  AudioEqDeEsserResult audioEqDeEsser(Map<String, Object?> request) =>
      AudioEqDeEsserResult.fromJson(
        callAiOfflineSymbol('audio_eq_deesser', request),
      );

  /// Runs pure-Rust single-point or 2-point planar similarity NCC motion tracking.
  MotionTrack2dResult motionTrack2d(Map<String, Object?> request) =>
      MotionTrack2dResult.fromJson(
        callAiOfflineSymbol('motion_track_2d', request),
      );

  /// Runs pure-Rust L1 optimal camera-path stabilization on inter-frame motion samples.
  VfxStabilizeResult vfxStabilizeTrack(Map<String, Object?> request) =>
      VfxStabilizeResult.fromJson(
        callAiOfflineSymbol('vfx_stabilize_track', request),
      );

  /// Signs, embeds `c2pa` UUID box, extracts, and verifies an ISO-BMFF container.
  C2paSignVerifyResult c2paSignVerify(Map<String, Object?> request) =>
      C2paSignVerifyResult.fromJson(
        callAiOfflineSymbol('c2pa_sign_verify', request),
      );

  /// Exports or imports OTIO 0.18 / FCPXML 1.11-1.13 conform timelines.
  InterchangeConformResult interchangeConform(Map<String, Object?> request) =>
      InterchangeConformResult.fromJson(
        callAiOfflineSymbol('interchange_conform', request),
      );

  /// Validates and runs a `.vskill` WASM plugin in the pure-Rust `wasmi` sandbox.
  WasmDryRunResult wasmExecuteDryRun(Map<String, Object?> request) =>
      WasmDryRunResult.fromJson(
        callAiOfflineSymbol('wasm_execute_dry_run', request),
      );
}

/// High-level [CapStudioEngineService] facade methods for core pro pipeline endpoints.
extension CapStudioM18Service on CapStudioEngineService {
  TimeRemapPlanResult timeRemapPlan(Map<String, Object?> request) =>
      TimeRemapPlanResult.fromJson(
        dispatchM18Json('time_remap_plan', request),
      );

  HslPowerWindowResult hslPowerWindow(Map<String, Object?> request) =>
      HslPowerWindowResult.fromJson(
        dispatchM18Json('hsl_power_window', request),
      );

  AudioEqDeEsserResult audioEqDeEsser(Map<String, Object?> request) =>
      AudioEqDeEsserResult.fromJson(
        dispatchM18Json('audio_eq_deesser', request),
      );

  MotionTrack2dResult motionTrack2d(Map<String, Object?> request) =>
      MotionTrack2dResult.fromJson(
        dispatchM18Json('motion_track_2d', request),
      );

  VfxStabilizeResult vfxStabilizeTrack(Map<String, Object?> request) =>
      VfxStabilizeResult.fromJson(
        dispatchM18Json('vfx_stabilize_track', request),
      );

  C2paSignVerifyResult c2paSignVerify(Map<String, Object?> request) =>
      C2paSignVerifyResult.fromJson(
        dispatchM18Json('c2pa_sign_verify', request),
      );

  InterchangeConformResult interchangeConform(Map<String, Object?> request) =>
      InterchangeConformResult.fromJson(
        dispatchM18Json('interchange_conform', request),
      );

  WasmDryRunResult wasmExecuteDryRun(Map<String, Object?> request) =>
      WasmDryRunResult.fromJson(
        dispatchM18Json('wasm_execute_dry_run', request),
      );
}
