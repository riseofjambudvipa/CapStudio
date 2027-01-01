// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_nextgen_audio.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_bindings_nextgen_audio.dart';

/// Engine mixin exposing Neural 4-Stem Separation (`HTDemucs` MIT),
/// Sub-200ms Realtime Streaming Speech (`Voxtral Mini 4B Realtime` Apache-2.0),
/// and Live Word-Timed SRT/WebVTT Captioning via C-ABI symbols `#162–#163`, `#169`.
mixin CapStudioEngineNextGenAudioMixin on ChangeNotifier {
  bool get isNativeLoaded;
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _audioCoreBindings;
  CapStudioFfiBindingsNextGenAudio? _audioBindings;
  CapStudioFfiMarshaler? _audioMarshaler;
  String? _audioBoundPath;

  Map<String, Object?> evalNeuralStemSeparate({
    String model = 'htdemucs_ft_int8',
    double vocalsGain = 1.0,
    double drumsGain = 1.0,
    double bassGain = 1.0,
    double otherGain = 1.0,
    bool soloVocals = false,
  }) =>
      _callNextGenAudioJson(
        (CapStudioFfiBindingsNextGenAudio b) => b.neuralStemSeparateJson,
        <String, Object?>{
          'model': model,
          'vocals_gain': vocalsGain,
          'drums_gain': drumsGain,
          'bass_gain': bassGain,
          'other_gain': otherGain,
          'solo_vocals': soloVocals,
        },
      );

  Map<String, Object?> evalRealtimeSpeechStream({
    String model = 'voxtral_mini_4b_realtime',
    int chunkMs = 80,
    String languageCode = 'en',
    int chunks = 4,
  }) =>
      _callNextGenAudioJson(
        (CapStudioFfiBindingsNextGenAudio b) => b.realtimeSpeechStreamJson,
        <String, Object?>{
          'model': model,
          'chunk_ms': chunkMs,
          'language_code': languageCode,
          'chunks': chunks,
        },
      );

  Map<String, Object?> evalRealtimeSpeechCaptions({
    String modelId = 'voxtral-mini-4b-realtime-int8',
    String license = 'Apache-2.0',
    int chunkMs = 80,
    int chunkCount = 6,
    int maxCharsPerLine = 42,
    String languageCode = 'en',
    String format = 'srt',
    bool bypass = false,
  }) =>
      _callNextGenAudioJson(
        (CapStudioFfiBindingsNextGenAudio b) => b.realtimeSpeechCaptionsJson,
        <String, Object?>{
          'model_id': modelId,
          'license': license,
          'chunk_ms': chunkMs,
          'chunk_count': chunkCount,
          'max_chars_per_line': maxCharsPerLine,
          'language_code': languageCode,
          'format': format,
          'bypass': bypass,
        },
      );

  Map<String, Object?> evalNeuralStemSixRemix({
    String modelId = 'htdemucs-6s-int8',
    String license = 'MIT',
    int sampleRateHz = 48000,
    int estimatedRamMib = 112,
    double vocalsGain = 1.0,
    double drumsGain = 1.0,
    double bassGain = 1.0,
    double guitarGain = 1.0,
    double pianoGain = 1.0,
    double otherGain = 1.0,
    String? soloStem,
    double vocalDuckDb = 0.0,
    bool bypass = false,
  }) =>
      _callNextGenAudioJson(
        (CapStudioFfiBindingsNextGenAudio b) => b.neuralStemSixJson,
        <String, Object?>{
          'model_id': modelId,
          'license': license,
          'sample_rate_hz': sampleRateHz,
          'estimated_ram_mib': estimatedRamMib,
          'vocals_gain': vocalsGain,
          'drums_gain': drumsGain,
          'bass_gain': bassGain,
          'guitar_gain': guitarGain,
          'piano_gain': pianoGain,
          'other_gain': otherGain,
          'solo_stem': ?soloStem,
          'vocal_duck_db': vocalDuckDb,
          'bypass': bypass,
        },
      );


  Map<String, Object?> evalRealtimeDiarizedIndex({
    String modelId = 'voxtral-mini-4b-realtime-int8',
    String license = 'Apache-2.0',
    int estimatedRamMib = 118,
    int chunkMs = 80,
    int chunkCount = 8,
    int maxSpeakers = 2,
    String languageTag = 'en',
    double speechActivityRatio = 0.75,
    bool bypass = false,
  }) =>
      _callNextGenAudioJson(
        (CapStudioFfiBindingsNextGenAudio b) => b.realtimeDiarizedIndexJson,
        <String, Object?>{
          'model_id': modelId,
          'license': license,
          'estimated_ram_mib': estimatedRamMib,
          'chunk_ms': chunkMs,
          'chunk_count': chunkCount,
          'max_speakers': maxSpeakers,
          'language_tag': languageTag,
          'speech_activity_ratio': speechActivityRatio,
          'bypass': bypass,
        },
      );

  Map<String, Object?> _callNextGenAudioJson(
    CapStudioJsonFn Function(CapStudioFfiBindingsNextGenAudio) selector,
    Map<String, Object?> payload,
  ) {
    final String? path = engineInfo.libraryPath;
    if (!isNativeLoaded || path == null || path.isEmpty) {
      return <String, Object?>{'ok': false, 'mode': 'dry_run', 'payload': payload};
    }
    if (_audioBindings == null || _audioBoundPath != path) {
      final DynamicLibrary lib = path == 'process' ? DynamicLibrary.process() : DynamicLibrary.open(path);
      _audioCoreBindings = CapStudioFfiBindings(lib);
      _audioBindings = CapStudioFfiBindingsNextGenAudio(lib);
      _audioMarshaler = CapStudioFfiMarshaler(_audioCoreBindings!);
      _audioBoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_audioBindings!);
    final Map<String, Object?> decoded = _audioMarshaler!.withCString(
      jsonEncode(payload),
      (Pointer<Uint8> ptr) => _audioMarshaler!.decodeRustJson(fn(ptr)),
    );
    if (decoded['ok'] == true && decoded['data'] is Map<String, Object?>) {
      return decoded['data']! as Map<String, Object?>;
    }
    throw StateError('Next-Gen Audio native call failed');
  }
}
