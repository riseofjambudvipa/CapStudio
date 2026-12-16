// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/features/editor/transcription_panel.dart';
import 'package:capstudio_app/features/editor_panels/diarization_bgm_broll_panel.dart';
import 'package:capstudio_app/features/editor_panels/editor_panels_screen.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

String _resolveBridgeLib() {
  final String? override = Platform.environment['CAPSTUDIO_BRIDGE_LIB'];
  if (override != null && File(override).existsSync()) return override;
  final String target =
      Platform.environment['CARGO_TARGET_DIR'] ?? '/tmp/cargo_target';
  for (final String p in <String>[
    '$target/release/libcapstudio_bridge.so',
    '$target/debug/libcapstudio_bridge.so',
  ]) {
    if (File(p).existsSync()) return p;
  }
  throw StateError('libcapstudio_bridge.so not found in $target');
}

void main() {
  test('TranscriptionPanelController runs live Rust Whisper + Neural VAD + DTW FFI', () {
    final CapStudioEngineService engine = CapStudioEngineService();
    expect(engine.initialize(libraryPath: _resolveBridgeLib()), isTrue);
    addTearDown(engine.dispose);

    final TranscriptionPanelController ctrl = TranscriptionPanelController(
      engineService: engine,
    );
    addTearDown(ctrl.dispose);

    final TranscriptionPlanSummary initial = ctrl.lastSummary;
    expect(initial.usedNativeFfi, isTrue);
    expect(initial.usedVadFfi, isTrue);
    expect(initial.vadSpeechSegments, greaterThanOrEqualTo(1));
    expect(initial.usedDtwFfi, isTrue);
    expect(initial.dtwAlignedWords, greaterThanOrEqualTo(2));
    expect(initial.statusMessage, contains('Rust FFI'));
    expect(initial.statusMessage, contains('<50ms'));

    // Toggling Neural VAD off disables VAD FFI while keeping DTW FFI live.
    ctrl.setNeuralVad(false);
    expect(ctrl.lastSummary.usedNativeFfi, isTrue);
    expect(ctrl.lastSummary.usedVadFfi, isFalse);
    expect(ctrl.lastSummary.vadSpeechSegments, 0);
    expect(ctrl.lastSummary.usedDtwFfi, isTrue);

    // Toggling DTW off disables DTW FFI cleanly.
    ctrl.setDtwAlign(false);
    expect(ctrl.lastSummary.usedNativeFfi, isTrue);
    expect(ctrl.lastSummary.usedDtwFfi, isFalse);
    expect(ctrl.lastSummary.dtwAlignedWords, 0);
  });

  test('DiarizationBgmBrollController clusters via live Rust AHC FFI and fails closed on invalid input', () {
    final CapStudioEngineService engine = CapStudioEngineService();
    expect(engine.initialize(libraryPath: _resolveBridgeLib()), isTrue);
    addTearDown(engine.dispose);

    final DiarizationBgmBrollController ctrl = DiarizationBgmBrollController(
      engineService: engine,
    );
    addTearDown(ctrl.dispose);

    // Positive: live Rust AHC clustering detects 2 distinct speakers from 3 segments.
    final DiarizationRunResult ok = ctrl.runAhcDiarization();
    expect(ok.usedNativeFfi, isTrue);
    expect(ok.clusterCount, 2);
    expect(ok.segmentCount, 3);
    expect(ctrl.speakers.length, 2);
    expect(ctrl.usedNativeDiarizationFfi, isTrue);
    expect(ctrl.lastDiarizationStatus, contains('Rust AHC FFI'));
    for (final DiarizedSpeaker s in ctrl.speakers) {
      expect(computeWcagContrastRatio(s.badgeColor, Colors.white), greaterThanOrEqualTo(4.5));
    }

    // Negative: mismatched embedding dimensionality fails closed and preserves prior speakers.
    final DiarizationRunResult bad = ctrl.runAhcDiarization(
      expectedDim: 8,
      embeddingSegments: const <Map<String, Object?>>[
        <String, Object?>{'start_ms': 0, 'end_ms': 500, 'embedding': <double>[1.0, 0.0]},
      ],
    );
    expect(bad.usedNativeFfi, isFalse);
    expect(bad.clusterCount, 0);
    expect(bad.statusMessage, contains('AHC rejected input'));
    expect(ctrl.speakers.length, 2);
  });

  testWidgets('EditorPanelsScreen wires live AHC diarization button end-to-end without overflow',
      (WidgetTester tester) async {
    final CapStudioEngineService engine = CapStudioEngineService();
    expect(engine.initialize(libraryPath: _resolveBridgeLib()), isTrue);
    addTearDown(engine.dispose);

    tester.view.physicalSize = const Size(420, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(home: EditorPanelsScreen(engineService: engine)),
    );
    await tester.pumpAndSettle();

    final Finder speakersTab = find.byKey(const Key('editor_panel_tab_speakersBgm'));
    expect(speakersTab, findsOneWidget);
    await tester.ensureVisible(speakersTab);
    await tester.tap(speakersTab);
    await tester.pumpAndSettle();

    final Finder detectBtn = find.byKey(const Key('speaker_diarize_ahc_btn'));
    expect(detectBtn, findsOneWidget);
    await tester.ensureVisible(detectBtn);
    await tester.tap(detectBtn);
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('speaker_diarization_status')), findsOneWidget);
    expect(find.textContaining('Rust AHC FFI: 2 speakers'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
