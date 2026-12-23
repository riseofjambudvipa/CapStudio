// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';

import 'package:capstudio_app/core/ffi/capstudio_ai_offline_ffi.dart';
import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:flutter_test/flutter_test.dart';

String _resolveBridgePath() {
  final String? envOverride = Platform.environment['CAPSTUDIO_BRIDGE_LIB'];
  if (envOverride != null && File(envOverride).existsSync()) {
    return envOverride;
  }
  final String cargoTarget =
      Platform.environment['CARGO_TARGET_DIR'] ?? '/tmp/cargo_target';
  for (final String candidate in <String>[
    '$cargoTarget/release/libcapstudio_bridge.so',
    '$cargoTarget/debug/libcapstudio_bridge.so',
  ]) {
    if (File(candidate).existsSync()) {
      return candidate;
    }
  }
  throw StateError('libcapstudio_bridge.so not found in $cargoTarget');
}

void main() {
  late String libPath;
  late CapStudioNativeBridge bridge;

  setUpAll(() {
    libPath = _resolveBridgePath();
    bridge = CapStudioNativeBridge.open(libraryPath: libPath);
  });

  test('91/91 FFI symbol parity includes all 3 Milestone 17.5 symbols', () {
    expect(bridge.boundSymbolCount, 91);
    expect(CapStudioNativeBridge.boundSymbolNames.toSet().length, 91);
    expect(
      CapStudioNativeBridge.boundSymbolNames,
      containsAll(<String>[
        'capstudio_compute_video_scopes_json',
        'capstudio_detect_beats_json',
        'capstudio_multicam_autodirect_json',
      ]),
    );
  });

  test('Live FFI: capstudio_compute_video_scopes_json positive & negative', () {
    final Map<String, Object?> smpte = bridge.computeVideoScopes(
      <String, Object?>{
        'width': 56,
        'height': 16,
        'use_smpte_bars': true,
        'color_space': 'rec709',
        'columns': 28,
        'bins': 64,
      },
    );
    expect(smpte['ok'], isTrue, reason: '${smpte['error']}');
    final Map<String, Object?> data =
        (smpte['data']! as Map<Object?, Object?>).cast<String, Object?>();
    expect(data['width'], 56);
    expect(data['height'], 16);
    expect(data['color_space'], 'rec709');
    expect((data['luma_waveform']! as List<Object?>).length, 28);

    final Map<String, Object?> badCs = bridge.computeVideoScopes(
      <String, Object?>{
        'width': 16,
        'height': 16,
        'use_smpte_bars': true,
        'color_space': 'invalid_space',
      },
    );
    expect(badCs['ok'], isFalse);
  });

  test('Live FFI: capstudio_detect_beats_json positive & negative', () {
    final Map<String, Object?> resp = bridge.detectBeats(<String, Object?>{
      'sample_rate': 48000,
      'min_bpm': 80.0,
      'max_bpm': 160.0,
      'sensitivity': 1.0,
      'beats_per_bar': 4,
      'synthetic_bpm': 120.0,
      'duration_ms': 4000,
      'candidate_cuts_ms': <int>[480, 1960, 3020],
    });
    expect(resp['ok'], isTrue, reason: '${resp['error']}');
    final Map<String, Object?> data =
        (resp['data']! as Map<Object?, Object?>).cast<String, Object?>();
    final Map<String, Object?> grid =
        (data['beat_grid']! as Map<Object?, Object?>).cast<String, Object?>();
    final double bpm = (grid['estimated_bpm']! as num).toDouble();
    expect((bpm - 120.0).abs(), lessThanOrEqualTo(4.0));
    final List<Object?> snapped = data['snapped_cuts']! as List<Object?>;
    expect(snapped.length, 3);

    final Map<String, Object?> missingSource = bridge.detectBeats(
      <String, Object?>{'sample_rate': 48000},
    );
    expect(missingSource['ok'], isFalse);
  });

  test('Live FFI: capstudio_multicam_autodirect_json positive & negative', () {
    final Map<String, Object?> resp = bridge.multicamAutodirect(
      <String, Object?>{
        'total_duration_ms': 10000,
        'min_shot_duration_ms': 1500,
        'wide_shot_on_overlap': true,
        'wide_shot_on_silence': true,
        'angles': <Map<String, Object?>>[
          <String, Object?>{
            'angle_id': 'cam_wide',
            'label': 'Wide Shot',
            'media_uri': 'asset://wide.mp4',
            'speaker_id': null,
            'is_wide_shot': true,
            'sync_offset_ms': 0,
          },
          <String, Object?>{
            'angle_id': 'cam_a',
            'label': 'Host',
            'media_uri': 'asset://host.mp4',
            'speaker_id': 'host',
            'is_wide_shot': false,
            'sync_offset_ms': 0,
          },
        ],
        'segments': <Map<String, Object?>>[
          <String, Object?>{
            'speaker_id': 'host',
            'start_ms': 0,
            'end_ms': 6000,
            'energy_db': -14.0,
          },
        ],
      },
    );
    expect(resp['ok'], isTrue, reason: '${resp['error']}');
    final Map<String, Object?> data =
        (resp['data']! as Map<Object?, Object?>).cast<String, Object?>();
    expect(data['total_duration_ms'], 10000);
    final List<Object?> cuts = data['cuts']! as List<Object?>;
    expect(cuts.length, 2);

    final Map<String, Object?> emptyAngles = bridge.multicamAutodirect(
      <String, Object?>{
        'total_duration_ms': 5000,
        'angles': const <Object?>[],
        'segments': const <Object?>[],
      },
    );
    expect(emptyAngles['ok'], isFalse);
  });

  test('CapStudioEngineService exposes all 3 M17.5 methods with 91/91 parity', () {
    final CapStudioEngineService service = CapStudioEngineService();
    addTearDown(service.dispose);
    expect(service.initialize(libraryPath: libPath), isTrue);
    expect(service.engineInfo.boundSymbolCount, 91);
    expect(service.engineInfo.totalExportedSymbols, 91);

    final Map<String, Object?> scopes = service.computeVideoScopes(
      <String, Object?>{
        'width': 32,
        'height': 16,
        'use_smpte_bars': true,
        'color_space': 'bt2020',
        'columns': 16,
        'bins': 32,
      },
    );
    expect(scopes['ok'], isTrue);

    final Map<String, Object?> beats = service.detectBeats(<String, Object?>{
      'sample_rate': 48000,
      'synthetic_bpm': 120.0,
      'duration_ms': 3000,
    });
    expect(beats['ok'], isTrue);

    final Map<String, Object?> multicam = service.multicamAutodirect(
      <String, Object?>{
        'total_duration_ms': 4000,
        'angles': <Map<String, Object?>>[
          <String, Object?>{
            'angle_id': 'cam_1',
            'label': 'Main',
            'media_uri': 'asset://main.mp4',
            'speaker_id': 'host',
            'is_wide_shot': false,
            'sync_offset_ms': 0,
          },
        ],
        'segments': <Map<String, Object?>>[
          <String, Object?>{
            'speaker_id': 'host',
            'start_ms': 0,
            'end_ms': 4000,
            'energy_db': -15.0,
          },
        ],
      },
    );
    expect(multicam['ok'], isTrue);
  });
}
