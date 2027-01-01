// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('Next-Gen 3DGS Virtual Studio Relight & Parabolic Fly-To (#176)', () {
    test('registers C-ABI #176 symbol and 92nd offline creator tool', () {
      expect(
        CapStudioFfiBindingsNextGen3dLipSync.symbolNames,
        contains('capstudio_render_3d_splat_relight_json'),
      );
      expect(CapStudioFfiBindingsNextGen3dLipSync.nextGen3dLipSyncSymbolCount, 6);
      expect(CapStudioFfiBindingsNextGen3dLipSync.totalSymbolCount, 176);

      expect(ContentToolsCatalog.allTools.length, 92);
      final ContentToolDefinition? tool =
          ContentToolsCatalog.byId('render_3d_splat_relight');
      expect(tool, isNotNull);
      expect(tool!.offlineCapable, isTrue);
      expect(tool.title, contains('3DGS Virtual Studio Relight'));

      final ToolDryRunResult dryRun = ContentToolsCatalog.executeDryRun(
        tool,
        input: 'model=gsplat-webgpu-v1; splats=1024; kelvin=3200; cutaway=0.0',
      );
      expect(dryRun.offlineExecuted, isTrue);
      expect(dryRun.steps.length, 3);
      expect(dryRun.outputSummary, contains('3DGS Virtual Studio Relight'));
    });

    test('evaluates evalRender3dSplatRelight cleanly or reports unavailable native lib', () {
      final CapStudioEngineService engine = CapStudioEngineService();
      final Map<String, Object?> res = engine.evalRender3dSplatRelight(
        splatCount: 128,
        frameCount: 6,
        keyKelvin: 3200.0,
        cutawayPlaneX: 0.0,
      );
      expect(res, isA<Map<String, Object?>>());
      expect(res.containsKey('ok'), isTrue);
    });

    test('keeps 12-locale + Arabic RTL L10n parity at 92 creator tools', () {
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
        expect(l10n.t('tools_subtitle'), contains('92'));
        expect(l10n.t('search_hint'), contains('92'));
      }
      final CapStudioL10n ar = CapStudioL10n('ar');
      expect(ar.isRtl, isTrue);
      expect(ar.t('tools_subtitle'), contains('92'));
    });
  });
}
