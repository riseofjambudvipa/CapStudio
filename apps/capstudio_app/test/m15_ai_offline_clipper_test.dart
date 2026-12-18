// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';
import 'dart:math' as math;

import 'package:capstudio_app/core/ffi/capstudio_ai_offline_ffi.dart';
import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/features/studio/pro_studio_shell.dart';
import 'package:capstudio_app/features/editor/transcription_panel.dart';
import 'package:capstudio_app/features/editor/word_panel/word_panel_screen.dart';
import 'package:capstudio_app/features/editor_panels/editor_panels_screen.dart';
import 'package:capstudio_app/features/editor_panels/viral_clipper_panel.dart';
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
  test('Live dart:ffi calls all 6 M15.6 on-device AI symbols (positive & negative)', () {
    final CapStudioNativeBridge bridge =
        CapStudioNativeBridge.open(libraryPath: _resolveBridgeLib());
    expect(bridge.boundSymbolCount, 54);

    // 1. Whisper plan + decode
    final Map<String, Object?> whisper = bridge.whisperPlanDecode(
      <String, Object?>{
        'tier': 'whisper-hinglish-tiny-onnx',
        'available_cpu_cores': 6,
        'ram_budget_mb': 256,
        'tokens': const <Map<String, Object?>>[
          <String, Object?>{'text': '<|0.00|>', 'confidence': 0.99},
          <String, Object?>{'text': 'Namaste', 'confidence': 0.95},
          <String, Object?>{'text': '<|0.80|>', 'confidence': 0.99},
        ],
      },
    );
    expect(whisper['ok'], isTrue);
    expect(whisper['word_count'], 1);

    // 2. DTW align
    final Map<String, Object?> dtw = bridge.dtwAlign(<String, Object?>{
      'num_tokens': 2,
      'num_frames': 4,
      'frame_hop_ms': 20.0,
      'median_kernel': 1,
      'attention': const <double>[0.9, 0.8, 0.1, 0.0, 0.0, 0.1, 0.8, 0.9],
      'words': const <String>['Namaste', 'CapStudio'],
    });
    expect(dtw['ok'], isTrue);
    expect(dtw['aligned_count'], 2);

    // 3. Neural VAD
    final List<double> pcm = List<double>.filled(8000, 0.0, growable: true);
    for (int i = 0; i < 8000; i++) {
      pcm.add(0.45 * math.sin(2.0 * math.pi * 300.0 * i / 16000.0));
    }
    pcm.addAll(List<double>.filled(8000, 0.0));
    final Map<String, Object?> vad = bridge.neuralVad(<String, Object?>{
      'pcm_16k': pcm,
      'min_speech_ms': 60,
      'min_silence_ms': 100,
    });
    expect(vad['ok'], isTrue);
    expect((vad['speech_count']! as num).toInt(), greaterThanOrEqualTo(1));

    // 4. Cosine AHC speaker diarization
    final Map<String, Object?> ahc = bridge.diarizeAhc(<String, Object?>{
      'expected_dim': 3,
      'segments': const <Map<String, Object?>>[
        <String, Object?>{'start_ms': 0, 'end_ms': 1000, 'embedding': <double>[1, 0, 0]},
        <String, Object?>{'start_ms': 1000, 'end_ms': 2000, 'embedding': <double>[0, 1, 0]},
        <String, Object?>{'start_ms': 2000, 'end_ms': 3000, 'embedding': <double>[0.98, 0.05, 0]},
      ],
    });
    expect(ahc['ok'], isTrue);
    expect(ahc['speaker_count'], 2);

    // 5. Permissive G2P + 60fps viseme (positive + negative GPL rejection)
    final Map<String, Object?> tts = bridge.ttsViseme(<String, Object?>{
      'text': 'Bhai mast video hai',
      'language': 'hinglish',
      'total_duration_ms': 1000,
    });
    expect(tts['ok'], isTrue);
    expect(tts['viseme_frame_count'], 60);

    final Map<String, Object?> bannedTts = bridge.ttsViseme(<String, Object?>{
      'text': 'hello',
      'language': 'en',
      'backend_id': 'espeak-ng',
    });
    expect(bannedTts['ok'], isFalse);

    // 6. Hinglish + semantic cosine emoji matcher
    final Map<String, Object?> emoji = bridge.semanticEmoji(<String, Object?>{
      'caption': 'Bhai paisa vasool video',
      'embedding_dim': 3,
      'limit': 3,
    });
    expect(emoji['ok'], isTrue);
    expect((emoji['hits']! as List<Object?>), isNotEmpty);
  });

  testWidgets('TranscriptionPanel works inside WordPanelScreen without overflow',
      (WidgetTester tester) async {
    tester.view.physicalSize = const Size(420, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      const MaterialApp(home: Scaffold(body: WordPanelScreen())),
    );
    await tester.pumpAndSettle();

    final Finder tab = find.byKey(const ValueKey<String>('word_panel_section_transcribe'));
    expect(tab, findsOneWidget);
    await tester.ensureVisible(tab);
    await tester.tap(tab);
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('transcription_panel_card')), findsOneWidget);
    await tester.tap(find.byKey(const Key('transcription_tier_small')));
    await tester.pumpAndSettle();
    final Finder retransBtn = find.byKey(const Key('transcription_retranscribe_btn'));
    await tester.ensureVisible(retransBtn);
    await tester.tap(retransBtn);
    await tester.pumpAndSettle();

    expect(find.textContaining('Re-Transcribe Again (#1)'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets('ViralClipperPanel works inside EditorPanelsScreen without overflow',
      (WidgetTester tester) async {
    tester.view.physicalSize = const Size(420, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      const MaterialApp(home: EditorPanelsScreen()),
    );
    await tester.pumpAndSettle();

    final Finder tab = find.byKey(const Key('editor_panel_tab_viralClipper'));
    expect(tab, findsOneWidget);
    await tester.ensureVisible(tab);
    await tester.tap(tab);
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('viral_clipper_panel_card')), findsOneWidget);
    await tester.tap(find.byKey(const Key('viral_clipper_dur_60s')));
    await tester.pumpAndSettle();
    final Finder extractBtn = find.byKey(const Key('viral_clipper_extract_btn'));
    await tester.ensureVisible(extractBtn);
    await tester.tap(extractBtn);
    await tester.pumpAndSettle();

    expect(
      find.textContaining('Queued 4 Shorts'),
      findsOneWidget,
    );
    expect(tester.takeException(), isNull);
  });

  testWidgets('TranscriptionPanel and ViralClipperPanel fit 120x240 micro screen',
      (WidgetTester tester) async {
    tester.view.physicalSize = const Size(120, 240);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      const MaterialApp(
        home: Scaffold(
          body: SingleChildScrollView(
            child: Column(
              children: <Widget>[
                TranscriptionPanel(),
                ViralClipperPanel(),
              ],
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(tester.takeException(), isNull);
  });

  testWidgets(
      'ProStudioWorkspace wires shared live CapStudioEngineService to TranscriptionPanel & ViralClipperPanel',
      (WidgetTester tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final CapStudioEngineService engine = CapStudioEngineService();
    expect(engine.initialize(libraryPath: _resolveBridgeLib()), isTrue);
    addTearDown(engine.dispose);

    ProInspectorTab current = ProInspectorTab.words;
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: StatefulBuilder(
            builder: (BuildContext _, StateSetter setState) {
              return ProStudioWorkspace(
                initialTab: current,
                engineService: engine,
                onTabChanged: (ProInspectorTab t) => setState(() => current = t),
              );
            },
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    // 1. Words -> Transcribe uses live Rust FFI via shared engineService
    final Finder transcribeTab =
        find.byKey(const ValueKey<String>('word_panel_section_transcribe'));
    await tester.ensureVisible(transcribeTab);
    await tester.tap(transcribeTab);
    await tester.pumpAndSettle();
    expect(find.text('Rust FFI'), findsOneWidget);
    expect(find.textContaining('Ready via Rust FFI'), findsOneWidget);

    // 2. Switch to B-Roll -> Viral Clipper uses live Rust Retention FFI
    final Finder brollTab = find.text('B-Roll').first;
    await tester.tap(brollTab);
    await tester.pumpAndSettle();
    final Finder clipperTab = find.byKey(const Key('editor_panel_tab_viralClipper'));
    await tester.ensureVisible(clipperTab);
    await tester.tap(clipperTab);
    await tester.pumpAndSettle();
    expect(find.text('Rust FFI'), findsOneWidget);
    expect(find.textContaining('Rust Retention FFI'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets(
      'TranscriptionPanel & ViralClipperPanel fail closed to Offline Plan when engineService is uninitialized',
      (WidgetTester tester) async {
    tester.view.physicalSize = const Size(480, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final CapStudioEngineService uninitialized = CapStudioEngineService();
    addTearDown(uninitialized.dispose);

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: SingleChildScrollView(
            child: Column(
              children: <Widget>[
                TranscriptionPanel(engineService: uninitialized),
                ViralClipperPanel(engineService: uninitialized),
              ],
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Offline Plan'), findsOneWidget);
    expect(find.text('Zero-GPL Offline'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
