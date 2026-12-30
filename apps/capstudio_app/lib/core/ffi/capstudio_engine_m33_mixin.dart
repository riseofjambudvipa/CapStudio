// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_m33.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_bindings_m33.dart';

/// Motion Graphics & Broadcast Finishing FFI mixin (`#129–#132`).
mixin CapStudioEngineM33Mixin on ChangeNotifier {
  /// Whether the native Rust library is loaded on this platform.
  bool get isNativeLoaded;

  /// Runtime engine descriptor supplying `libraryPath`.
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m33CoreBindings;
  CapStudioFfiBindingsM33? _m33Bindings;
  CapStudioFfiMarshaler? _m33Marshaler;
  String? _m33BoundPath;

  /// `#129` Evaluates analytical spring-physics kinetic graphics & shutter-angle blur.
  Map<String, Object?> evalSpringMotion({
    String kind = 'safe_lower_third',
    double stiffness = 100.0,
    double damping = 12.0,
    double timeSec = 0.25,
    double shutterAngleDeg = 180.0,
  }) => _callM33Json(
    (CapStudioFfiBindingsM33 b) => b.springMotionJson,
    <String, Object?>{
      'kind': kind,
      'stiffness': stiffness,
      'damping': damping,
      'time_sec': timeSec,
      'shutter_angle_deg': shutterAngleDeg,
    },
  );

  /// `#130` Emits & validates W3C TTML/IMSC 1.1 captions and MP4 `chpl`/`tx3g` chapters.
  Map<String, Object?> encodeTtmlChapters({
    String language = 'en',
    String captionText = 'CapStudio Broadcast',
  }) => _callM33Json(
    (CapStudioFfiBindingsM33 b) => b.ttmlChaptersJson,
    <String, Object?>{
      'language': language,
      'caption_text': captionText,
    },
  );

  /// `#131` Plans multi-aspect batch repurposing (`16:9` -> `9:16`, `1:1`, `4:5`).
  Map<String, Object?> planBatchRepurpose({
    int sourceWidth = 1920,
    int sourceHeight = 1080,
    int maxClips = 2,
  }) => _callM33Json(
    (CapStudioFfiBindingsM33 b) => b.batchRepurposeJson,
    <String, Object?>{
      'source_width': sourceWidth,
      'source_height': sourceHeight,
      'max_clips': maxClips,
    },
  );

  /// `#132` Runs temporal deflicker + rounded-rect PiP analytical Gaussian shadow.
  Map<String, Object?> applyDeflickerPip({
    int width = 16,
    int height = 16,
    bool enabled = true,
  }) => _callM33Json(
    (CapStudioFfiBindingsM33 b) => b.deflickerPipJson,
    <String, Object?>{
      'width': width,
      'height': height,
      'enabled': enabled,
    },
  );

  Map<String, Object?> _callM33Json(
    CapStudioJsonFn Function(CapStudioFfiBindingsM33) selector,
    Map<String, Object?> payload,
  ) {
    final String? path = engineInfo.libraryPath;
    if (!isNativeLoaded || path == null || path.isEmpty) {
      return <String, Object?>{'ok': false, 'mode': 'dry_run', 'payload': payload};
    }
    if (_m33Bindings == null || _m33BoundPath != path) {
      final DynamicLibrary lib = path == 'process' ? DynamicLibrary.process() : DynamicLibrary.open(path);
      _m33CoreBindings = CapStudioFfiBindings(lib);
      _m33Bindings = CapStudioFfiBindingsM33(lib);
      _m33Marshaler = CapStudioFfiMarshaler(_m33CoreBindings!);
      _m33BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m33Bindings!);
    final Map<String, Object?> decoded = _m33Marshaler!.withCString(
      jsonEncode(payload),
      (Pointer<Uint8> ptr) => _m33Marshaler!.decodeRustJson(fn(ptr)),
    );
    if (decoded['ok'] == true && decoded['data'] is Map<String, Object?>) {
      return decoded['data']! as Map<String, Object?>;
    }
    throw StateError('M33 native call failed');
  }
}
