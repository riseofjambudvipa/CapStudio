// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// Next-Gen Audio & Realtime Speech C-ABI symbol bindings (`#162–#163`),
/// bringing total Dart-bound C-ABI symbols from 161 to 163/163.
class CapStudioFfiBindingsNextGenAudio {
  static const int nextGenAudioSymbolCount = 2;
  static const int totalSymbolCount = 163;

  static const List<String> symbolNames = <String>[
    'capstudio_neural_stem_separate_json',
    'capstudio_realtime_speech_stream_json',
  ];

  CapStudioFfiBindingsNextGenAudio(DynamicLibrary lib)
      : neuralStemSeparateJson = _jsonFn(lib, 'capstudio_neural_stem_separate_json'),
        realtimeSpeechStreamJson = _jsonFn(lib, 'capstudio_realtime_speech_stream_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn neuralStemSeparateJson;
  final CapStudioJsonFn realtimeSpeechStreamJson;
}
