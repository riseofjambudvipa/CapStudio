// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// M27.6 C-ABI symbol bindings (`#102–#106`) separated from
/// `capstudio_ffi_bindings.dart` to keep both files compact and readable.
class CapStudioFfiBindingsM27 {
  /// Number of anamorphic glow, Kalman track, true-peak limiter, chapter sync, and ADM BWF C-ABI symbols.
  static const int m27SymbolCount = 5;

  /// Ordered list of the 5 anamorphic glow, Kalman track, true-peak limiter, chapter sync, and ADM BWF C-ABI symbol names.
  static const List<String> symbolNames = <String>[
    'capstudio_anamorphic_glow_blur_json',
    'capstudio_kalman_box_track_json',
    'capstudio_true_peak_limiter_json',
    'capstudio_marker_chapter_sync_json',
    'capstudio_adm_bwf_validate_json',
  ];

  CapStudioFfiBindingsM27(DynamicLibrary lib)
      : anamorphicGlowBlurJson =
            _jsonFn(lib, 'capstudio_anamorphic_glow_blur_json'),
        kalmanBoxTrackJson = _jsonFn(lib, 'capstudio_kalman_box_track_json'),
        truePeakLimiterJson = _jsonFn(lib, 'capstudio_true_peak_limiter_json'),
        markerChapterSyncJson =
            _jsonFn(lib, 'capstudio_marker_chapter_sync_json'),
        admBwfValidateJson = _jsonFn(lib, 'capstudio_adm_bwf_validate_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn anamorphicGlowBlurJson;
  final CapStudioJsonFn kalmanBoxTrackJson;
  final CapStudioJsonFn truePeakLimiterJson;
  final CapStudioJsonFn markerChapterSyncJson;
  final CapStudioJsonFn admBwfValidateJson;
}
