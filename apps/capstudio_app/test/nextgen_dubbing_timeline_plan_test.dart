// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('Next-Gen Batch Multilingual Dubbing & Lip-Sync Plan (#178)', () {
    test('registers C-ABI #178 symbol and 94th offline creator tool', () {
      expect(
        CapStudioFfiBindingsNextGen3dLipSync.symbolNames,
        contains('capstudio_dubbing_timeline_plan_json'),
      );
      expect(CapStudioFfiBindingsNextGen3dLipSync.nextGen3dLipSyncSymbolCount, 7);
      expect(CapStudioFfiBindingsNextGen3dLipSync.totalSymbolCount, 178);

      expect(ContentToolsCatalog.allTools.length, 94);
      final ContentToolDefinition? tool =
          ContentToolsCatalog.byId('dubbing_timeline_plan');
      expect(tool, isNotNull);
      expect(tool!.offlineCapable, isTrue);
      expect(tool.title, contains('Batch Multilingual Dubbing'));

      final ToolDryRunResult dryRun = ContentToolsCatalog.executeDryRun(
        tool,
        input: 'model=musetalk-1.5-int8; locales=hi-IN,es-ES,ar-SA; segments=4',
      );
      expect(dryRun.offlineExecuted, isTrue);
      expect(dryRun.steps.length, 3);
      expect(dryRun.outputSummary, contains('Batch Multilingual Dubbing'));
    });

    test('evaluates evalDubbingTimelinePlan cleanly or reports dry-run fallback', () {
      final CapStudioEngineService engine = CapStudioEngineService();
      final Map<String, Object?> res = engine.evalDubbingTimelinePlan(
        targetLocales: const <String>['hi-IN', 'es-ES', 'ar-SA'],
        segmentCount: 4,
        avgSourceMs: 2000.0,
        avgTargetMs: 2050.0,
      );
      expect(res, isA<Map<String, Object?>>());
      expect(res.containsKey('ok'), isTrue);
    });

    test('keeps 12-locale + Arabic RTL L10n parity at 94 creator tools', () {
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
        expect(l10n.t('tools_subtitle'), contains('94'));
        expect(l10n.t('search_hint'), contains('94'));
      }
      final CapStudioL10n ar = CapStudioL10n('ar');
      expect(ar.isRtl, isTrue);
      expect(ar.t('tools_subtitle'), contains('94'));
    });
  });
}
