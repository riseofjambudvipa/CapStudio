// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/features/editor_panels/denoise_depth_panel.dart';
import 'package:capstudio_app/features/editor_panels/stem_mixer_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  late CapStudioEngineService engineService;

  setUpAll(() {
    engineService = CapStudioEngineService();
    final bool loaded = engineService.initialize();
    expect(loaded, isTrue, reason: 'libcapstudio_bridge.so must load for M16.2b FFI tests');
  });

  tearDownAll(() => engineService.dispose());

  test('Live Rust FFI capstudio_stem_mixer_probe_json validates all 5 models and mixes stems', () {
    for (final StemMixerModelOption opt in kStemMixerModelOptions) {
      final StemMixerProbeResult res = probeStemMixerFfi(
        engineService: engineService,
        model: opt,
        dryWetMix: 0.85,
        voiceGainDb: 1.0,
        musicGainDb: -16.0,
        targetLufs: -14.0,
        ceilingDbfs: -1.0,
      );
      expect(res.ok, isTrue, reason: 'Model ${opt.modelId} failed: ${res.error}');
      expect(res.usedNativeFfi, isTrue);
      expect(res.modelId, opt.modelId);
      expect(res.peakDbfs, lessThanOrEqualTo(-0.99));
    }

    const int n = 320;
    final List<double> dry = List<double>.generate(
      n,
      (int i) => 0.25 * math.sin(2.0 * math.pi * 220.0 * i / 48000.0),
    );
    final List<double> wet = List<double>.generate(
      n,
      (int i) => 0.20 * math.sin(2.0 * math.pi * 220.0 * i / 48000.0),
    );
    final List<double> music = List<double>.generate(
      n,
      (int i) => 0.10 * math.sin(2.0 * math.pi * 110.0 * i / 48000.0),
    );
    final Map<String, Object?> explicit = engineService.probeStemMixer(<String, Object?>{
      'model_id': 'MossFormer2_SE_48K',
      'sample_rate_hz': 48000,
      'dry_wet_mix': 0.70,
      'voice_gain_db': 0.0,
      'music_gain_db': -14.0,
      'target_lufs': -16.0,
      'ceiling_dbfs': -1.0,
      'dry_speech': dry,
      'wet_speech': wet,
      'music_stem': music,
    });
    expect(explicit['ok'], isTrue);
    expect(explicit['used_synthetic_probe'], isFalse);
    final Map<String, Object?> rep = explicit['report']! as Map<String, Object?>;
    expect(rep['samples_processed'], n);
    expect((rep['peak_dbfs']! as num).toDouble(), lessThanOrEqualTo(-0.99));
  });

  test('Live Rust FFI capstudio_stem_mixer_probe_json rejects banned models and invalid inputs fail-closed', () {
    final Map<String, Object?> bannedDemucs = engineService.probeStemMixer(<String, Object?>{
      'validate_custom_model': <String, Object?>{
        'model_id': 'htdemucs-v4',
        'spdx_license': 'MIT',
        'sha256_hex': 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
        'estimated_ram_mib': 96,
        'sample_rate_hz': 48000,
      },
    });
    expect(bannedDemucs['ok'], isFalse);

    final Map<String, Object?> bannedGpl = engineService.probeStemMixer(<String, Object?>{
      'validate_custom_model': <String, Object?>{
        'model_id': 'custom-dereverb',
        'spdx_license': 'GPL-3.0-only',
        'sha256_hex': 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb',
        'estimated_ram_mib': 64,
        'sample_rate_hz': 48000,
      },
    });
    expect(bannedGpl['ok'], isFalse);

    final Map<String, Object?> badDryWet = engineService.probeStemMixer(<String, Object?>{
      'dry_wet_mix': 1.5,
    });
    expect(badDryWet['ok'], isFalse);

    final Map<String, Object?> badTarget = engineService.probeStemMixer(<String, Object?>{
      'target_lufs': -4.0,
    });
    expect(badTarget['ok'], isFalse);

    final StemMixerProbeResult offline = probeStemMixerFfi(
      engineService: null,
      model: kStemMixerModelOptions.first,
      dryWetMix: 0.85,
      voiceGainDb: 0.0,
      musicGainDb: -14.0,
      targetLufs: -14.0,
      ceilingDbfs: -1.0,
    );
    expect(offline.ok, isFalse);
    expect(offline.usedNativeFfi, isFalse);
  });

  testWidgets('DenoiseDepthPanel wires StemMixerCard with live Rust FFI controls', (
    WidgetTester tester,
  ) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: SingleChildScrollView(
            child: DenoiseDepthPanel(engineService: engineService),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('stem_mixer_glass_card')), findsOneWidget);
    expect(find.byKey(const Key('stem_mixer_ffi_badge')), findsOneWidget);
    expect(
      find.descendant(
        of: find.byKey(const Key('stem_mixer_ffi_badge')),
        matching: find.text('Rust FFI'),
      ),
      findsOneWidget,
    );

    final Finder gtcrnChip = find.byKey(const Key('stem_model_GTCRN'));
    await tester.ensureVisible(gtcrnChip);
    await tester.tap(gtcrnChip);
    await tester.pumpAndSettle();

    final Text status = tester.widget<Text>(find.byKey(const Key('stem_mixer_status_text')));
    expect(status.data, contains('GTCRN'));
    expect(status.data, contains('LUFS'));
    expect(tester.takeException(), isNull);
  });

  for (final Size size in const <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1920, 1080),
    Size(3840, 2160),
  ]) {
    testWidgets(
      'DenoiseDepthPanel with M16.2b StemMixerCard has zero overflow at ${size.width.toInt()}x${size.height.toInt()}',
      (WidgetTester tester) async {
        tester.view.physicalSize = size;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.reset);

        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: SingleChildScrollView(
                child: DenoiseDepthPanel(engineService: engineService),
              ),
            ),
          ),
        );
        await tester.pumpAndSettle();

        expect(find.byKey(const Key('stem_mixer_glass_card')), findsOneWidget);
        expect(tester.takeException(), isNull);
      },
    );
  }
}
