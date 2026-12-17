// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/features/editor/transcription_panel.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  late CapStudioEngineService engine;

  setUpAll(() {
    engine = CapStudioEngineService();
    engine.initialize();
  });

  tearDownAll(() {
    engine.dispose();
  });

  test('Live Rust FFI capstudio_asr_route_json routes Indic streaming, offline & mobile tiers', () {
    expect(engine.isNativeLoaded, isTrue);

    final Map<String, Object?> streaming = engine.asrRoute(const <String, Object?>{
      'language_tag': 'hinglish',
      'ram_budget_mib': 512,
      'streaming_required': true,
      'script_mode': 'AutoCodeSwitch',
      'tokens': <Map<String, Object?>>[
        <String, Object?>{'text': 'नमस्ते', 'start_ms': 0, 'end_ms': 400, 'confidence': 0.98},
        <String, Object?>{'text': 'dosto', 'start_ms': 410, 'end_ms': 800, 'confidence': 0.96},
      ],
    });
    expect(streaming['ok'], isTrue);
    expect(streaming['engine'], 'sra_vaani1');
    expect(streaming['model_id'], 'sravaani-1.0-tdt-int8');
    expect(streaming['license_spdx'], 'MIT');
    expect(streaming['normalized_token_count'], 2);

    final Map<String, Object?> offline = engine.asrRoute(const <String, Object?>{
      'language_tag': 'hi-IN',
      'ram_budget_mib': 512,
      'streaming_required': false,
      'script_mode': 'Devanagari',
    });
    expect(offline['ok'], isTrue);
    expect(offline['engine'], 'indic_conformer600_m_multi');

    final Map<String, Object?> mobile = engine.asrRoute(const <String, Object?>{
      'language_tag': 'hinglish',
      'ram_budget_mib': 128,
      'streaming_required': true,
      'script_mode': 'RomanHinglish',
      'tokens': <Map<String, Object?>>[
        <String, Object?>{'text': 'नमस्ते', 'start_ms': 0, 'end_ms': 400, 'confidence': 0.98},
      ],
    });
    expect(mobile['ok'], isTrue);
    expect(mobile['engine'], 'moonshine_v2_streaming');
    expect(mobile['estimated_ram_mib'], 64);
    final List<Object?> mobileTokens = mobile['normalized_tokens']! as List<Object?>;
    final Map<Object?, Object?> firstTok = mobileTokens.first! as Map<Object?, Object?>;
    expect(firstTok['script'], 'roman_hinglish');
  });

  test('Live Rust FFI capstudio_asr_route_json rejects banned models and invalid inputs fail-closed', () {
    final Map<String, Object?> bannedModel = engine.asrRoute(const <String, Object?>{
      'language_tag': 'hinglish',
      'ram_budget_mib': 512,
      'validate_model': <String, Object?>{
        'model_id': 'sensevoice-small-onnx',
        'license_spdx': 'MIT',
      },
    });
    expect(bannedModel['ok'], isFalse);

    final Map<String, Object?> bannedLicense = engine.asrRoute(const <String, Object?>{
      'language_tag': 'hinglish',
      'ram_budget_mib': 512,
      'validate_model': <String, Object?>{
        'model_id': 'custom-asr',
        'license_spdx': 'CC-BY-NC-4.0',
      },
    });
    expect(bannedLicense['ok'], isFalse);

    final Map<String, Object?> badScript = engine.asrRoute(const <String, Object?>{
      'script_mode': 'invalid_mode',
    });
    expect(badScript['ok'], isFalse);

    final Map<String, Object?> zeroRam = engine.asrRoute(const <String, Object?>{
      'ram_budget_mib': 0,
    });
    expect(zeroRam['ok'], isFalse);
  });

  testWidgets('TranscriptionPanel exposes live Indic ASR engine & code-switching modes without overflow', (WidgetTester tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.resetPhysicalSize);

    final TranscriptionPanelController ctrl =
        TranscriptionPanelController(engineService: engine);
    addTearDown(ctrl.dispose);

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: SingleChildScrollView(
            child: TranscriptionPanel(controller: ctrl),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(ctrl.lastSummary.asrRoute.usedAsrFfi, isTrue);
    expect(ctrl.lastSummary.asrRoute.modelId, 'sravaani-1.0-tdt-int8');
    expect(find.byKey(const Key('transcription_asr_routed_chip')), findsOneWidget);
    expect(find.byKey(const Key('transcription_script_Devanagari')), findsOneWidget);
    expect(find.byKey(const Key('transcription_script_RomanHinglish')), findsOneWidget);
    expect(find.byKey(const Key('transcription_script_AutoCodeSwitch')), findsOneWidget);

    // Switch to RomanHinglish and IndicConformer 600M.
    await tester.tap(find.byKey(const Key('transcription_asr_engine_indic_conformer_600m_multi')));
    await tester.pumpAndSettle();
    expect(ctrl.lastSummary.asrRoute.modelId, 'indic-conformer-600m-multi-int8');

    await tester.tap(find.byKey(const Key('transcription_script_RomanHinglish')));
    await tester.pumpAndSettle();
    expect(ctrl.lastSummary.asrRoute.scriptMode, 'roman_hinglish');
    expect(ctrl.lastSummary.asrRoute.previewText, contains('dosto'));
    expect(tester.takeException(), isNull);
  });

  testWidgets('TranscriptionPanel with M16.1b ASR controls fits 120x240 micro screen with zero overflow', (WidgetTester tester) async {
    tester.view.physicalSize = const Size(120, 240);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.resetPhysicalSize);

    await tester.pumpWidget(
      const MaterialApp(
        home: Scaffold(
          body: SingleChildScrollView(
            child: TranscriptionPanel(),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('transcription_asr_routed_chip')), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
