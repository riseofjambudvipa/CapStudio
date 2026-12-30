// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_m39.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_bindings_m39.dart';

/// Rolling-Shutter Rectifier + Film Halation Optics, Podcast
/// Auto-Cam Switcher + Lip-Sync Viseme, STFT COLA Spectral Voice Mastering,
/// and C2PA 2.5 Lineage + WIT Plugin ABI + 2026 ABR Validator FFI mixin (`#151–#154`).
mixin CapStudioEngineM39Mixin on ChangeNotifier {
  bool get isNativeLoaded;
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m39CoreBindings;
  CapStudioFfiBindingsM39? _m39Bindings;
  CapStudioFfiMarshaler? _m39Marshaler;
  String? _m39BoundPath;

  Map<String, Object?> evalRollingShutterHalation({
    double readoutMs = 15.0,
    double halationStrength = 0.35,
  }) =>
      _callM39Json(
        (CapStudioFfiBindingsM39 b) => b.rollingShutterHalationJson,
        <String, Object?>{
          'readout_ms': readoutMs,
          'halation_strength': halationStrength,
        },
      );

  Map<String, Object?> evalPodcastMulticamLipsync({
    int cameraCount = 3,
    double minShotSecs = 2.0,
  }) =>
      _callM39Json(
        (CapStudioFfiBindingsM39 b) => b.podcastMulticamLipsyncJson,
        <String, Object?>{
          'camera_count': cameraCount,
          'min_shot_secs': minShotSecs,
        },
      );

  Map<String, Object?> masterSpectralVoice({
    double targetLufs = -14.0,
    double deEssDb = 4.5,
  }) =>
      _callM39Json(
        (CapStudioFfiBindingsM39 b) => b.spectralVoiceMasterJson,
        <String, Object?>{
          'target_lufs': targetLufs,
          'de_ess_db': deEssDb,
        },
      );

  Map<String, Object?> validateC2paWitAbrDelivery({
    String profile = 'abr_2026',
  }) =>
      _callM39Json(
        (CapStudioFfiBindingsM39 b) => b.c2paWitAbrDeliveryJson,
        <String, Object?>{'profile': profile},
      );

  Map<String, Object?> _callM39Json(
    CapStudioJsonFn Function(CapStudioFfiBindingsM39) selector,
    Map<String, Object?> payload,
  ) {
    final String? path = engineInfo.libraryPath;
    if (!isNativeLoaded || path == null || path.isEmpty) {
      return <String, Object?>{'ok': false, 'mode': 'dry_run', 'payload': payload};
    }
    if (_m39Bindings == null || _m39BoundPath != path) {
      final DynamicLibrary lib = path == 'process' ? DynamicLibrary.process() : DynamicLibrary.open(path);
      _m39CoreBindings = CapStudioFfiBindings(lib);
      _m39Bindings = CapStudioFfiBindingsM39(lib);
      _m39Marshaler = CapStudioFfiMarshaler(_m39CoreBindings!);
      _m39BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m39Bindings!);
    final Map<String, Object?> decoded = _m39Marshaler!.withCString(
      jsonEncode(payload),
      (Pointer<Uint8> ptr) => _m39Marshaler!.decodeRustJson(fn(ptr)),
    );
    if (decoded['ok'] == true && decoded['data'] is Map<String, Object?>) {
      return decoded['data']! as Map<String, Object?>;
    }
    throw StateError('M39 native call failed');
  }
}
