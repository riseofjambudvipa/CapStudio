// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_m35.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_bindings_m35.dart';

/// Code2Video Archetypes & Word-Sync Shorts FFI mixin (`#137–#139`).
mixin CapStudioEngineM35Mixin on ChangeNotifier {
  bool get isNativeLoaded;
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m35CoreBindings;
  CapStudioFfiBindingsM35? _m35Bindings;
  CapStudioFfiMarshaler? _m35Marshaler;
  String? _m35BoundPath;

  Map<String, Object?> planCode2VideoArchetype({
    String archetype = 'explainer',
    String topic = 'CapStudio Engine',
  }) => _callM35Json(
    (CapStudioFfiBindingsM35 b) => b.code2videoArchetypeJson,
    <String, Object?>{'archetype': archetype, 'topic': topic},
  );

  Map<String, Object?> planGameplayStoryBlueprint({
    String topic = 'Night Shift Run',
  }) => _callM35Json(
    (CapStudioFfiBindingsM35 b) => b.gameplayStoryBlueprintJson,
    <String, Object?>{'topic': topic},
  );

  Map<String, Object?> bridgeWordSyncShort({double durationSec = 15.0}) =>
      _callM35Json(
        (CapStudioFfiBindingsM35 b) => b.wordSyncShortBridgeJson,
        <String, Object?>{'duration_sec': durationSec},
      );

  Map<String, Object?> _callM35Json(
    CapStudioJsonFn Function(CapStudioFfiBindingsM35) selector,
    Map<String, Object?> payload,
  ) {
    final String? path = engineInfo.libraryPath;
    if (!isNativeLoaded || path == null || path.isEmpty) {
      return <String, Object?>{'ok': false, 'mode': 'dry_run', 'payload': payload};
    }
    if (_m35Bindings == null || _m35BoundPath != path) {
      final DynamicLibrary lib = path == 'process' ? DynamicLibrary.process() : DynamicLibrary.open(path);
      _m35CoreBindings = CapStudioFfiBindings(lib);
      _m35Bindings = CapStudioFfiBindingsM35(lib);
      _m35Marshaler = CapStudioFfiMarshaler(_m35CoreBindings!);
      _m35BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m35Bindings!);
    final Map<String, Object?> decoded = _m35Marshaler!.withCString(
      jsonEncode(payload),
      (Pointer<Uint8> ptr) => _m35Marshaler!.decodeRustJson(fn(ptr)),
    );
    if (decoded['ok'] == true && decoded['data'] is Map<String, Object?>) {
      return decoded['data']! as Map<String, Object?>;
    }
    throw StateError('M35 native call failed');
  }
}
