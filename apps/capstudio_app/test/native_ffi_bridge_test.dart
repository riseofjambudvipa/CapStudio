// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';

import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:flutter_test/flutter_test.dart';

String _resolveCompiledBridgePath() {
  final String? envOverride = Platform.environment['CAPSTUDIO_BRIDGE_LIB'];
  if (envOverride != null && File(envOverride).existsSync()) {
    return envOverride;
  }
  final String cargoTarget =
      Platform.environment['CARGO_TARGET_DIR'] ?? '/tmp/cargo_target';
  final List<String> candidates = <String>[
    '$cargoTarget/release/libcapstudio_bridge.so',
    '$cargoTarget/debug/libcapstudio_bridge.so',
  ];
  for (final String candidate in candidates) {
    if (File(candidate).existsSync()) {
      return candidate;
    }
  }
  throw StateError(
    'Compiled libcapstudio_bridge.so not found in $candidates; run cargo build -p capstudio-bridge first.',
  );
}

void main() {
  test(
    'Live dart:ffi bridge executes AddTrack, AddClip, Undo, Redo on Rust TimelineEngine',
    () {
      final CapStudioNativeBridge bridge = CapStudioNativeBridge.open(
        libraryPath: _resolveCompiledBridgePath(),
      );
      final CapStudioEngineSession session = bridge.createSession();
      addTearDown(session.dispose);

      final Map<String, Object?> initial = session.snapshot();
      expect(initial['ok'], isTrue);
      expect(initial['rev'], 0);
      expect(initial['track_count'], 0);

      final Map<String, Object?> trackResp = session.executeCommand(<String, Object?>{
        'AddTrack': <String, Object?>{
          'id': 'v1',
          'name': 'Main Video',
          'kind': 'Video',
        },
      });
      expect(trackResp['ok'], isTrue);
      expect(trackResp['rev'], 1);
      expect(trackResp['track_count'], 1);

      final Map<String, Object?> clipResp = session.executeCommand(<String, Object?>{
        'AddClip': <String, Object?>{
          'id': 'c1',
          'track_id': 'v1',
          'asset_ref': 'media://scene01.mp4',
          'start': <String, Object?>{'num': 0, 'den': 1},
          'duration': <String, Object?>{'num': 150, 'den': 30},
          'source_in': <String, Object?>{'num': 0, 'den': 1},
        },
      });
      expect(clipResp['ok'], isTrue);
      expect(clipResp['rev'], 2);
      expect(clipResp['clip_count'], 1);

      final Map<String, Object?> undoResp = session.executeCommand(<String, Object?>{
        'Undo': null,
      });
      expect(undoResp['ok'], isTrue);
      expect(undoResp['rev'], 3);
      expect(undoResp['clip_count'], 0);

      final Map<String, Object?> redoResp = session.executeCommand(<String, Object?>{
        'Redo': null,
      });
      expect(redoResp['ok'], isTrue);
      expect(redoResp['rev'], 4);
      expect(redoResp['clip_count'], 1);

      final Map<String, Object?> badResp = session.executeCommand(<String, Object?>{
        'InvalidCommand': <String, Object?>{},
      });
      expect(badResp['ok'], isFalse);

      final Map<String, Object?> snap = session.snapshot();
      expect(snap['ok'], isTrue);
      expect(snap['rev'], 4);
      expect(snap['clip_count'], 1);
    },
  );

  test(
    'Live dart:ffi bridge lists Rust providers and scrubs secrets/PII',
    () {
      final CapStudioNativeBridge bridge = CapStudioNativeBridge.open(
        libraryPath: _resolveCompiledBridgePath(),
      );

      final Map<String, Object?> providers = bridge.listProviders();
      expect(providers['ok'], isTrue);
      final List<Object?> items = providers['providers']! as List<Object?>;
      expect(items.length, greaterThanOrEqualTo(2));

      final String scrubbed = bridge.redactText(
        'Failed with Authorization: Bearer tok_live_999 and alice@example.com',
      );
      expect(scrubbed, isNot(contains('tok_live_999')));
      expect(scrubbed, isNot(contains('alice@example.com')));
      expect(scrubbed, contains('[REDACTED]'));
    },
  );
}
