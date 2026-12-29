// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_m28.dart';
import 'capstudio_ffi_models_m28.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_models_m28.dart';

/// Mixin exposing the 5 story blueprint, viral auto-edit, SEO pack, audiogram, and source-to-video C-ABI FFI endpoints (`#107–#111`)
/// on [CapStudioEngineService] with deterministic offline fallback.
mixin CapStudioEngineM28Mixin on ChangeNotifier {
  /// Provided by the host service to confirm native library readiness.
  bool get isNativeLoaded;

  /// Provided by the host service for resolving the loaded native library path.
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m28CoreBindings;
  CapStudioFfiBindingsM28? _m28Bindings;
  CapStudioFfiMarshaler? _m28Marshaler;
  String? _m28BoundPath;

  /// Builds a deterministic faceless story & genre blueprint (`#107`).
  StoryBlueprintResult buildStoryBlueprint(Map<String, Object?> request) {
    if (!isNativeLoaded) return StoryBlueprintResult.fallback(request);
    try {
      return StoryBlueprintResult.fromJson(
        _callM28Json(
          (CapStudioFfiBindingsM28 b) => b.storyBlueprintJson,
          request,
        ),
      );
    } catch (_) {
      return StoryBlueprintResult.fallback(request);
    }
  }

  /// Plans a 1-click viral auto-edit pass (`#108`).
  ViralAutoEditResult planViralAutoEdit(Map<String, Object?> request) {
    if (!isNativeLoaded) return ViralAutoEditResult.fallback(request);
    try {
      return ViralAutoEditResult.fromJson(
        _callM28Json(
          (CapStudioFfiBindingsM28 b) => b.viralAutoEditJson,
          request,
        ),
      );
    } catch (_) {
      return ViralAutoEditResult.fallback(request);
    }
  }

  /// Generates SEO titles, hashtags, and timestamped chapters (`#109`).
  SeoPackResult generateSeoPack(Map<String, Object?> request) {
    if (!isNativeLoaded) return SeoPackResult.fallback(request);
    try {
      return SeoPackResult.fromJson(
        _callM28Json(
          (CapStudioFfiBindingsM28 b) => b.seoPackJson,
          request,
        ),
      );
    } catch (_) {
      return SeoPackResult.fallback(request);
    }
  }

  /// Generates a podcast audiogram reactive waveform recipe (`#110`).
  AudiogramRecipeResult buildAudiogramRecipe(Map<String, Object?> request) {
    if (!isNativeLoaded) return AudiogramRecipeResult.fallback(request);
    try {
      return AudiogramRecipeResult.fromJson(
        _callM28Json(
          (CapStudioFfiBindingsM28 b) => b.audiogramRecipeJson,
          request,
        ),
      );
    } catch (_) {
      return AudiogramRecipeResult.fallback(request);
    }
  }

  /// Converts a URL, PDF, or Markdown source into video scene beats (`#111`).
  SourceToVideoResult convertSourceToVideo(Map<String, Object?> request) {
    if (!isNativeLoaded) return SourceToVideoResult.fallback(request);
    try {
      return SourceToVideoResult.fromJson(
        _callM28Json(
          (CapStudioFfiBindingsM28 b) => b.sourceToVideoJson,
          request,
        ),
      );
    } catch (_) {
      return SourceToVideoResult.fallback(request);
    }
  }

  Map<String, Object?> _callM28Json(
    CapStudioJsonFn Function(CapStudioFfiBindingsM28) selector,
    Map<String, Object?> request,
  ) {
    final String? path = engineInfo.libraryPath;
    if (_m28Bindings == null || _m28BoundPath != path) {
      final DynamicLibrary lib =
          (path == null || path.isEmpty || path == 'process')
              ? DynamicLibrary.process()
              : DynamicLibrary.open(path);
      final CapStudioFfiBindings core = CapStudioFfiBindings(lib);
      _m28CoreBindings = core;
      _m28Bindings = CapStudioFfiBindingsM28(lib);
      _m28Marshaler = CapStudioFfiMarshaler(_m28CoreBindings!);
      _m28BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m28Bindings!);
    return _m28Marshaler!.withCString(
      jsonEncode(request),
      (Pointer<Uint8> ptr) => _m28Marshaler!.decodeRustJson(fn(ptr)),
    );
  }
}
