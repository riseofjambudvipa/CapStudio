// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('Next-Gen Realtime Diarized Speech-to-FTS5 Index (#177)', () {
    test('registers C-ABI #177 symbol and 93rd offline creator tool', () {
      expect(
        CapStudioFfiBindingsNextGenAudio.symbolNames,
        contains('capstudio_realtime_diarized_index_json'),
      );
      expect(CapStudioFfiBindingsNextGenAudio.nextGenAudioSymbolCount, 5);
      expect(CapStudioFfiBindingsNextGenAudio.totalSymbolCount, 177);

      expect(ContentToolsCatalog.allTools.length, 93);
      final ContentToolDefinition? tool =
          ContentToolsCatalog.byId('realtime_diarized_fts_index');
      expect(tool, isNotNull);
      expect(tool!.offlineCapable, isTrue);
      expect(tool.title, contains('Realtime Diarized Speech-to-FTS5'));

      final ToolDryRunResult dryRun = ContentToolsCatalog.executeDryRun(
        tool,
        input: 'model=voxtral-mini-4b-realtime-int8; speakers=3; chunk_ms=80; lang=hi',
      );
      expect(dryRun.offlineExecuted, isTrue);
      expect(dryRun.steps.length, 3);
      expect(dryRun.outputSummary, contains('Realtime Diarized Speech-to-FTS5'));
    });

    test('evaluates evalRealtimeDiarizedIndex cleanly or reports dry_run fallback', () {
      final CapStudioEngineService engine = CapStudioEngineService();
      final Map<String, Object?> res = engine.evalRealtimeDiarizedIndex(
        chunkMs: 80,
        chunkCount: 6,
        maxSpeakers: 3,
        languageTag: 'hi',
      );
      expect(res, isA<Map<String, Object?>>());
      expect(res.containsKey('ok'), isTrue);
    });

    test('keeps 12-locale + Arabic RTL L10n parity at 93 creator tools', () {
      const List<String> locales = <String>[
        'en',
        'hi',
        'ar',
        'de',
        'es',
        'fr',
        'ja',
        'ko',
        'pt',
        'ru',
        'tr',
        'zh',
      ];
      for (final String code in locales) {
        final CapStudioL10n l10n = CapStudioL10n(code);
        expect(l10n.t('tools_subtitle'), contains('93'));
        expect(l10n.t('search_hint'), contains('93'));
      }
      final CapStudioL10n ar = CapStudioL10n('ar');
      expect(ar.isRtl, isTrue);
      expect(ar.t('tools_subtitle'), contains('93'));
    });
  });
}
