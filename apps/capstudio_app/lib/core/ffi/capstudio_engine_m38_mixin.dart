// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_m38.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_bindings_m38.dart';

/// CRDT Review Loop, dotLottie v2.0 + Reactive Shader Graph,
/// Beat-Synchronous Music Retargeting, and ADM EAR + BT.2446/ΔE_ITP FFI mixin (`#147–#150`).
mixin CapStudioEngineM38Mixin on ChangeNotifier {
  bool get isNativeLoaded;
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m38CoreBindings;
  CapStudioFfiBindingsM38? _m38Bindings;
  CapStudioFfiMarshaler? _m38Marshaler;
  String? _m38BoundPath;

  Map<String, Object?> syncReviewLoop({String branch = 'cut_v3'}) =>
      _callM38Json(
        (CapStudioFfiBindingsM38 b) => b.reviewLoopSyncJson,
        <String, Object?>{'branch': branch},
      );

  Map<String, Object?> evalDotLottieReactiveGraph({
    double bass = 0.8,
    double onset = 0.5,
  }) =>
      _callM38Json(
        (CapStudioFfiBindingsM38 b) => b.dotLottieReactiveGraphJson,
        <String, Object?>{'bass': bass, 'onset': onset},
      );

  Map<String, Object?> retargetMusicAmbience({
    double targetDurationSecs = 5.05,
  }) =>
      _callM38Json(
        (CapStudioFfiBindingsM38 b) => b.musicRetargetAmbienceJson,
        <String, Object?>{'target_duration_secs': targetDurationSecs},
      );

  Map<String, Object?> auditAdmEarBt2446Qc({bool invertPhase = false}) =>
      _callM38Json(
        (CapStudioFfiBindingsM38 b) => b.admEarBt2446QcJson,
        <String, Object?>{'invert_phase': invertPhase},
      );

  Map<String, Object?> _callM38Json(
    CapStudioJsonFn Function(CapStudioFfiBindingsM38) selector,
    Map<String, Object?> payload,
  ) {
    final String? path = engineInfo.libraryPath;
    if (!isNativeLoaded || path == null || path.isEmpty) {
      return <String, Object?>{'ok': false, 'mode': 'dry_run', 'payload': payload};
    }
    if (_m38Bindings == null || _m38BoundPath != path) {
      final DynamicLibrary lib = path == 'process' ? DynamicLibrary.process() : DynamicLibrary.open(path);
      _m38CoreBindings = CapStudioFfiBindings(lib);
      _m38Bindings = CapStudioFfiBindingsM38(lib);
      _m38Marshaler = CapStudioFfiMarshaler(_m38CoreBindings!);
      _m38BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m38Bindings!);
    final Map<String, Object?> decoded = _m38Marshaler!.withCString(
      jsonEncode(payload),
      (Pointer<Uint8> ptr) => _m38Marshaler!.decodeRustJson(fn(ptr)),
    );
    if (decoded['ok'] == true && decoded['data'] is Map<String, Object?>) {
      return decoded['data']! as Map<String, Object?>;
    }
    throw StateError('M38 native call failed');
  }
}
