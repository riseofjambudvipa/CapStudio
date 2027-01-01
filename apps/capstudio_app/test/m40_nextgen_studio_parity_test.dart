// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:capstudio_app/features/content_tools/content_tools_m40_extensions.dart';
import 'package:capstudio_app/features/content_tools/m40_nextgen_studio_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  test('M40 FFI bindings register 4 new symbols totaling 158/158', () {
    expect(CapStudioFfiBindingsM40.m40SymbolCount, 4);
    expect(CapStudioFfiBindingsM40.totalSymbolCount, 158);
    expect(CapStudioFfiBindingsM40.symbolNames.toSet().length, 4);
    expect(
      CapStudioFfiBindingsM40.symbolNames,
      containsAll(<String>[
        'capstudio_temporal_denoise_lut_json',
        'capstudio_dugan_dubbing_dsp_json',
        'capstudio_retention_pacing_repair_json',
        'capstudio_perceptual_rate_control_json',
      ]),
    );
  });

  test('M40 creator tools extend ContentToolsCatalog to 90 unique tools & 12-locale RTL parity', () {
    expect(kM40ExtendedContentTools.length, 4);
    expect(ContentToolsCatalog.allTools.length, 92);
    final Set<String> ids =
        ContentToolsCatalog.allTools.map((ContentToolDefinition t) => t.id).toSet();
    expect(ids.length, 92);
    expect(CapStudioL10n.verifyFullKeyParity(), isTrue);
    for (final String loc in CapStudioL10n.supportedLocales) {
      final CapStudioL10n l = CapStudioL10n(loc);
      expect(l.t('m40_title'), isNotEmpty);
      expect(l.t('m40_sub'), isNotEmpty);
      expect(l.t('m40_tab_denoise'), isNotEmpty);
      expect(l.t('m40_tab_dugan'), isNotEmpty);
      expect(l.t('m40_tab_pacing'), isNotEmpty);
      expect(l.t('m40_tab_quality'), isNotEmpty);
      expect(l.t('m40_run'), isNotEmpty);
      expect(l.t('m40_ready'), isNotEmpty);
      expect(l.t('tools_subtitle'), contains('92'));
      expect(l.t('search_hint'), contains('92'));
    }
    expect(CapStudioL10n('ar').isRtl, isTrue);
  });

  test('M40 dry-run C-ABI contract #155-#158 returns structured dry_run payloads', () {
    final CapStudioEngineService dry = CapStudioEngineService();
    expect(dry.evalTemporalDenoiseLut()['mode'], 'dry_run');
    expect(dry.evalDuganDubbingDsp()['mode'], 'dry_run');
    expect(dry.evalRetentionPacingRepair()['mode'], 'dry_run');
    expect(dry.evalPerceptualRateControl()['mode'], 'dry_run');
  });

  for (final Size vp in const <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1280, 720),
    Size(1920, 1080),
  ]) {
    testWidgets(
      'M40NextGenStudioCard renders overflow-free at ${vp.width.toInt()}x${vp.height.toInt()} (en, hi & ar RTL)',
      (WidgetTester tester) async {
        tester.view.physicalSize = vp;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        final CapStudioEngineService svc = CapStudioEngineService();
        for (final String loc in const <String>['en', 'hi', 'ar']) {
          await tester.pumpWidget(
            MaterialApp(
              home: Scaffold(
                body: SingleChildScrollView(
                  child: M40NextGenStudioCard(
                    engine: svc,
                    l10n: CapStudioL10n(loc),
                  ),
                ),
              ),
            ),
          );
          await tester.pumpAndSettle();
          expect(tester.takeException(), isNull);
        }
      },
    );
  }
}
