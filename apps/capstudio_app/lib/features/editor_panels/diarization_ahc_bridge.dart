// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';

/// Supported stock B-Roll providers in the M11.3 panel.
enum StockBrollProvider {
  pexels('Pexels'),
  pixabay('Pixabay'),
  offlineCc0('Offline CC0');

  const StockBrollProvider(this.label);
  final String label;
}

/// Detected speaker entry for diarization badge and caption color controls.
class DiarizedSpeaker {
  const DiarizedSpeaker({required this.id, required this.name, required this.badgeColor, required this.usePerSpeakerCaptionColor});
  final String id;
  final String name;
  final Color badgeColor;
  final bool usePerSpeakerCaptionColor;

  DiarizedSpeaker copyWith({String? name, Color? badgeColor, bool? usePerSpeakerCaptionColor}) => DiarizedSpeaker(
        id: id,
        name: name ?? this.name,
        badgeColor: badgeColor ?? this.badgeColor,
        usePerSpeakerCaptionColor: usePerSpeakerCaptionColor ?? this.usePerSpeakerCaptionColor,
      );
}

/// Royalty-free background music track option.
class BgmTrack {
  const BgmTrack({required this.id, required this.title, required this.bpm, required this.license});
  final String id;
  final String title;
  final int bpm;
  final String license;
}

/// Stock B-Roll clip candidate available for 1-tap magnetic insertion.
class StockBrollCandidate {
  const StockBrollCandidate({required this.id, required this.title, required this.provider, required this.durationMs, required this.license});
  final String id;
  final String title;
  final StockBrollProvider provider;
  final int durationMs;
  final String license;
}

/// Overlap-free magnetic B-Roll placement record.
class MagneticBrollPlacement {
  const MagneticBrollPlacement({required this.clipId, required this.title, required this.startMs, required this.endMs, required this.snappedBoundary});
  final String clipId;
  final String title;
  final int startMs;
  final int endMs;
  final String snappedBoundary;
}

/// Computes WCAG 2.x contrast ratio between [a] and [b].
double computeWcagContrastRatio(Color a, Color b) {
  final double l1 = a.computeLuminance(), l2 = b.computeLuminance();
  return (math.max(l1, l2) + 0.05) / (math.min(l1, l2) + 0.05);
}

/// Result returned by running AHC speaker diarization (live Rust FFI or fallback).
class DiarizationRunResult {
  /// Creates a [DiarizationRunResult].
  const DiarizationRunResult({
    required this.speakers,
    required this.clusterCount,
    required this.segmentCount,
    required this.usedNativeFfi,
    required this.statusMessage,
  });

  final List<DiarizedSpeaker> speakers;
  final int clusterCount;
  final int segmentCount;
  final bool usedNativeFfi;
  final String statusMessage;
}

/// WCAG-AA verified (`>= 4.5:1` against white text) speaker badge palette.
const List<Color> kDiarizationWcagPalette = <Color>[
  Color(0xFF3730A3),
  Color(0xFF065F46),
  Color(0xFF9F1239),
  Color(0xFF1D4ED8),
  Color(0xFF6D28D9),
  Color(0xFF0F766E),
];

/// Default 3-segment speaker embedding probe forming 2 distinct AHC clusters.
const List<Map<String, Object?>> kDefaultDiarizationProbeSegments =
    <Map<String, Object?>>[
  <String, Object?>{
    'start_ms': 0,
    'end_ms': 1400,
    'embedding': <double>[1.0, 0.0, 0.0],
  },
  <String, Object?>{
    'start_ms': 1500,
    'end_ms': 2900,
    'embedding': <double>[0.0, 1.0, 0.0],
  },
  <String, Object?>{
    'start_ms': 3000,
    'end_ms': 4500,
    'embedding': <double>[0.98, 0.05, 0.0],
  },
];

/// Runs Rust `capstudio_diarize_ahc_json` via [engineService] when available,
/// falling back cleanly when native library is absent or input validation fails.
DiarizationRunResult runSpeakerDiarizationAhc({
  required CapStudioEngineService? engineService,
  List<Map<String, Object?>>? embeddingSegments,
  int expectedDim = 3,
  double cosineDistanceThreshold = 0.35,
  int minSpeakers = 1,
  int maxSpeakers = 6,
}) {
  final List<Map<String, Object?>> segments =
      embeddingSegments ?? kDefaultDiarizationProbeSegments;
  if (engineService != null && engineService.isNativeLoaded) {
    try {
      final Map<String, Object?> resp = engineService.diarizeAhc(
        <String, Object?>{
          'expected_dim': expectedDim,
          'cosine_distance_threshold': cosineDistanceThreshold,
          'min_speakers': minSpeakers,
          'max_speakers': maxSpeakers,
          'segments': segments,
        },
      );
      if (resp['ok'] == true) {
        final int count = ((resp['speaker_count'] as num?)?.toInt() ?? 0)
            .clamp(0, kDiarizationWcagPalette.length);
        final List<Object?> labeled =
            (resp['segments'] as List<Object?>?) ?? const <Object?>[];
        final List<DiarizedSpeaker> detected = List<DiarizedSpeaker>.generate(
          count,
          (int i) => DiarizedSpeaker(
            id: 'spk_${i + 1}',
            name: 'Speaker ${i + 1}',
            badgeColor: kDiarizationWcagPalette[i % kDiarizationWcagPalette.length],
            usePerSpeakerCaptionColor: true,
          ),
          growable: false,
        );
        return DiarizationRunResult(
          speakers: detected,
          clusterCount: count,
          segmentCount: labeled.length,
          usedNativeFfi: true,
          statusMessage:
              'Rust AHC FFI: $count speakers clustered across ${labeled.length} segments.',
        );
      }
      final String err = (resp['error'] ?? 'Invalid AHC input').toString();
      return DiarizationRunResult(
        speakers: const <DiarizedSpeaker>[],
        clusterCount: 0,
        segmentCount: 0,
        usedNativeFfi: false,
        statusMessage: 'AHC rejected input: $err',
      );
    } catch (e) {
      return DiarizationRunResult(
        speakers: const <DiarizedSpeaker>[],
        clusterCount: 0,
        segmentCount: 0,
        usedNativeFfi: false,
        statusMessage: 'AHC FFI error: $e',
      );
    }
  }
  return DiarizationRunResult(
    speakers: const <DiarizedSpeaker>[],
    clusterCount: 0,
    segmentCount: segments.length,
    usedNativeFfi: false,
    statusMessage: 'Offline mode: keeping existing speaker tracks.',
  );
}
