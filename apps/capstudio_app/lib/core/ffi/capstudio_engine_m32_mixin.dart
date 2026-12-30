// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_m32.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_bindings_m32.dart';

/// Next-Gen Pro Studio FFI mixin (`#125–#128`).
mixin CapStudioEngineM32Mixin on ChangeNotifier {
  /// Whether the native Rust library is loaded on this platform.
  bool get isNativeLoaded;

  /// Runtime engine descriptor supplying `libraryPath`.
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m32CoreBindings;
  CapStudioFfiBindingsM32? _m32Bindings;
  CapStudioFfiMarshaler? _m32Marshaler;
  String? _m32BoundPath;

  /// `#125` Evaluates Dual-Kawase blur + angled A/B split-screen wipe & exposure assist.
  Map<String, Object?> evalSplitWipeKawase({
    double wipePosX = 0.5,
    double wipeAngleDeg = 0.0,
    int kawasePasses = 2,
    String overlayMode = 'none',
    bool exportMode = false,
  }) => _callM32Json(
    (CapStudioFfiBindingsM32 b) => b.splitWipeKawaseJson,
    <String, Object?>{
      'wipe_pos_x': wipePosX,
      'wipe_angle_deg': wipeAngleDeg,
      'kawase_passes': kawasePasses,
      'overlay_mode': overlayMode,
      'export_mode': exportMode,
    },
  );

  /// `#126` Applies Schaefer (2006) MLS 2D mesh warp for offline eye-contact redirection.
  Map<String, Object?> applyGazeMlsWarp({
    double shiftXPx = 3.0,
    double shiftYPx = -1.0,
    double strength = 0.75,
    double headYawDeg = 0.0,
    double openness = 0.8,
  }) => _callM32Json(
    (CapStudioFfiBindingsM32 b) => b.gazeMlsWarpJson,
    <String, Object?>{
      'shift_x_px': shiftXPx,
      'shift_y_px': shiftYPx,
      'strength': strength,
      'head_yaw_deg': headYawDeg,
      'openness': openness,
    },
  );

  /// `#127` Runs ITU-R BS.1770-5 Dialogue AGC, click/breath suppression & AR(12) room-tone fill.
  Map<String, Object?> runDialoguePolish({
    double targetLufs = -16.0,
    double clickSuppress = 0.75,
    double breathAttenuationDb = 9.0,
    bool fillRoomTone = true,
  }) => _callM32Json(
    (CapStudioFfiBindingsM32 b) => b.dialoguePolishJson,
    <String, Object?>{
      'target_lufs': targetLufs,
      'click_suppress': clickSuppress,
      'breath_attenuation_db': breathAttenuationDb,
      'fill_room_tone': fillRoomTone,
    },
  );

  /// `#128` Runs Multi-Modal Viral Highlight Scorer & Exact WIS-DP Rough-Cut Auto-Assembler.
  Map<String, Object?> selectViralHighlights([
    Map<String, Object?>? customRequest,
  ]) => _callM32Json(
    (CapStudioFfiBindingsM32 b) => b.viralHighlightsJson,
    customRequest ?? const <String, Object?>{},
  );

  Map<String, Object?> _callM32Json(
    CapStudioJsonFn Function(CapStudioFfiBindingsM32) selector,
    Map<String, Object?> payload,
  ) {
    final String? path = engineInfo.libraryPath;
    if (!isNativeLoaded || path == null || path.isEmpty) {
      return <String, Object?>{'ok': false, 'mode': 'dry_run', 'payload': payload};
    }
    if (_m32Bindings == null || _m32BoundPath != path) {
      final DynamicLibrary lib = path == 'process' ? DynamicLibrary.process() : DynamicLibrary.open(path);
      _m32CoreBindings = CapStudioFfiBindings(lib);
      _m32Bindings = CapStudioFfiBindingsM32(lib);
      _m32Marshaler = CapStudioFfiMarshaler(_m32CoreBindings!);
      _m32BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m32Bindings!);
    final Map<String, Object?> decoded = _m32Marshaler!.withCString(
      jsonEncode(payload),
      (Pointer<Uint8> ptr) => _m32Marshaler!.decodeRustJson(fn(ptr)),
    );
    if (decoded['ok'] == true && decoded['data'] is Map<String, Object?>) {
      return decoded['data']! as Map<String, Object?>;
    }
    throw StateError('M32 native call failed');
  }
}
