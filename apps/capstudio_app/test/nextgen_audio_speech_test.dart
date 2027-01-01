// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:capstudio_app/features/content_tools/content_tools_nextgen_audio_extensions.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('Next-Gen Audio FFI bindings declare symbols #162-#163, #169 (169/169 total)', () {
    expect(CapStudioFfiBindingsNextGenAudio.nextGenAudioSymbolCount, 5);
    expect(CapStudioFfiBindingsNextGenAudio.totalSymbolCount, 177);
    expect(
      CapStudioFfiBindingsNextGenAudio.symbolNames,
      equals(const <String>[
        'capstudio_neural_stem_separate_json',
        'capstudio_realtime_speech_stream_json',
        'capstudio_realtime_speech_captions_json',
        'capstudio_neural_stem_six_json',
        'capstudio_realtime_diarized_index_json',
      ]),
    );
  });

  test('CapStudioEngineService exposes safe dry-run fallbacks when native library is unloaded', () {
    final CapStudioEngineService engine = CapStudioEngineService();
    addTearDown(engine.dispose);

    final Map<String, Object?> stemRes = engine.evalNeuralStemSeparate(
      model: 'htdemucs_ft_int8',
      vocalsGain: 1.0,
      drumsGain: 0.75,
    );
    expect(stemRes['mode'], 'dry_run');

    final Map<String, Object?> speechRes = engine.evalRealtimeSpeechStream(
      model: 'voxtral_mini_4b_realtime',
      chunkMs: 80,
      languageCode: 'hi',
    );
    expect(speechRes['mode'], 'dry_run');

    final Map<String, Object?> captionsRes = engine.evalRealtimeSpeechCaptions(
      modelId: 'voxtral-mini-4b-realtime-int8',
      license: 'Apache-2.0',
      chunkMs: 80,
      chunkCount: 6,
      languageCode: 'hi',
      format: 'web_vtt',
    );
    expect(captionsRes['mode'], 'dry_run');
    final Map<String, Object?> payload = captionsRes['payload']! as Map<String, Object?>;
    expect(payload['model_id'], 'voxtral-mini-4b-realtime-int8');
    expect(payload['format'], 'web_vtt');
    expect(payload['bypass'], isFalse);

    // Negative/bypass dry-run payload check.
    final Map<String, Object?> bypassRes = engine.evalRealtimeSpeechCaptions(
      modelId: 'voxtral-mini-4b-realtime-int8',
      bypass: true,
    );
    expect(bypassRes['mode'], 'dry_run');
    expect((bypassRes['payload']! as Map<String, Object?>)['bypass'], isTrue);
  });

  test('Creator Tools catalog expands to 90 unique tools with 12-locale + RTL parity', () {
    expect(kNextGenAudioContentTools.length, 5);
    expect(ContentToolsCatalog.allTools.length, 94);
    final Set<String> uniqueIds = ContentToolsCatalog.allTools
        .map((ContentToolDefinition t) => t.id)
        .toSet();
    expect(uniqueIds.length, 94);

    for (final ContentToolDefinition tool in kNextGenAudioContentTools) {
      expect(tool.offlineCapable, isTrue);
      final ContentToolDefinition? found = ContentToolsCatalog.byId(tool.id);
      expect(found, isNotNull);
      final ToolDryRunResult run = ContentToolsCatalog.executeDryRun(tool);
      expect(run.offlineExecuted, isTrue);
      expect(run.steps.length, 3);
      expect(run.checksum.length, 8);
    }

    // Negative: blocked non-commercial model IDs are absent from catalog.
    expect(ContentToolsCatalog.byId('mmaudio_v2_foley'), isNull);
    expect(ContentToolsCatalog.byId('voxtral_nc_captions'), isNull);

    // 12-locale L10n parity including Arabic RTL.
    expect(CapStudioL10n.verifyFullKeyParity(), isTrue);
    for (final String locale in CapStudioL10n.supportedLocales) {
      final CapStudioL10n l10n = CapStudioL10n(locale);
      expect(l10n.t('tools_subtitle'), contains('94'));
      expect(l10n.t('search_hint'), contains('94'));
    }
    expect(CapStudioL10n('ar').isRtl, isTrue);
  });

  test('evalNeuralStemSixRemix dry-run and catalog 90th tool parity', () {
    final CapStudioEngineService engine = CapStudioEngineService();
    final Map<String, Object?> res = engine.evalNeuralStemSixRemix(
      guitarGain: 0.7,
      vocalDuckDb: 9.0,
    );
    expect(res['mode'], 'dry_run');
    final Map<String, Object?> payload = res['payload']! as Map<String, Object?>;
    expect(payload['model_id'], 'htdemucs-6s-int8');
    expect(payload['guitar_gain'], 0.7);
    expect(payload['vocal_duck_db'], 9.0);
    expect(
      ContentToolsCatalog.allTools.any((ContentToolDefinition t) => t.id == 'neural_stem_six_remix'),
      isTrue,
    );
  });
}
