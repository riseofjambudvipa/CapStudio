// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_m36.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_bindings_m36.dart';

/// Writing Intelligence & Toon Horror Studio FFI mixin (`#140–#143`).
mixin CapStudioEngineM36Mixin on ChangeNotifier {
  bool get isNativeLoaded;
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m36CoreBindings;
  CapStudioFfiBindingsM36? _m36Bindings;
  CapStudioFfiMarshaler? _m36Marshaler;
  String? _m36BoundPath;

  Map<String, Object?> analyzeWritingIntelligence({
    String script = 'Short punchy hook. Real stakes keep viewers watching.',
  }) => _callM36Json(
    (CapStudioFfiBindingsM36 b) => b.writingIntelligenceJson,
    <String, Object?>{'script': script},
  );

  Map<String, Object?> planToonHorrorStudio({
    String title = 'Midnight Subway',
  }) => _callM36Json(
    (CapStudioFfiBindingsM36 b) => b.toonHorrorStudioJson,
    <String, Object?>{'title': title},
  );

  Map<String, Object?> planToonHorrorArchetype({
    String archetype = 'creepypasta',
  }) => _callM36Json(
    (CapStudioFfiBindingsM36 b) => b.toonHorrorArchetypeJson,
    <String, Object?>{'archetype': archetype},
  );

  Map<String, Object?> bridgeStudioShot({String shotId = 'shot_01'}) =>
      _callM36Json(
        (CapStudioFfiBindingsM36 b) => b.studioShotBridgeJson,
        <String, Object?>{'shot_id': shotId},
      );

  Map<String, Object?> _callM36Json(
    CapStudioJsonFn Function(CapStudioFfiBindingsM36) selector,
    Map<String, Object?> payload,
  ) {
    final String? path = engineInfo.libraryPath;
    if (!isNativeLoaded || path == null || path.isEmpty) {
      return <String, Object?>{'ok': false, 'mode': 'dry_run', 'payload': payload};
    }
    if (_m36Bindings == null || _m36BoundPath != path) {
      final DynamicLibrary lib = path == 'process' ? DynamicLibrary.process() : DynamicLibrary.open(path);
      _m36CoreBindings = CapStudioFfiBindings(lib);
      _m36Bindings = CapStudioFfiBindingsM36(lib);
      _m36Marshaler = CapStudioFfiMarshaler(_m36CoreBindings!);
      _m36BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m36Bindings!);
    final Map<String, Object?> decoded = _m36Marshaler!.withCString(
      jsonEncode(payload),
      (Pointer<Uint8> ptr) => _m36Marshaler!.decodeRustJson(fn(ptr)),
    );
    if (decoded['ok'] == true && decoded['data'] is Map<String, Object?>) {
      return decoded['data']! as Map<String, Object?>;
    }
    throw StateError('M36 native call failed');
  }
}
