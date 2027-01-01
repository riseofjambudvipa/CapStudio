// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// Next-Gen Audio & Realtime Speech C-ABI symbol bindings (`#162–#163`, `#169`, `#172`),
/// bringing total Dart-bound C-ABI symbols to 172/172.
class CapStudioFfiBindingsNextGenAudio {
  static const int nextGenAudioSymbolCount = 5;
  static const int totalSymbolCount = 177;

  static const List<String> symbolNames = <String>[
    'capstudio_neural_stem_separate_json',
    'capstudio_realtime_speech_stream_json',
    'capstudio_realtime_speech_captions_json',
    'capstudio_neural_stem_six_json',
    'capstudio_realtime_diarized_index_json',
  ];

  CapStudioFfiBindingsNextGenAudio(DynamicLibrary lib)
      : neuralStemSeparateJson = _jsonFn(lib, 'capstudio_neural_stem_separate_json'),
        realtimeSpeechStreamJson = _jsonFn(lib, 'capstudio_realtime_speech_stream_json'),
        realtimeSpeechCaptionsJson = _jsonFn(lib, 'capstudio_realtime_speech_captions_json'),
        neuralStemSixJson = _jsonFn(lib, 'capstudio_neural_stem_six_json'),
        realtimeDiarizedIndexJson = _jsonFn(lib, 'capstudio_realtime_diarized_index_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn neuralStemSeparateJson;
  final CapStudioJsonFn realtimeSpeechStreamJson;
  final CapStudioJsonFn realtimeSpeechCaptionsJson;
  final CapStudioJsonFn neuralStemSixJson;
  final CapStudioJsonFn realtimeDiarizedIndexJson;
}
