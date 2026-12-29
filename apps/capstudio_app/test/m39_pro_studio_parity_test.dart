// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:capstudio_app/features/content_tools/content_tools_m39_extensions.dart';
import 'package:capstudio_app/features/content_tools/m39_pro_studio_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  test('M39 FFI bindings register 4 new symbols totaling 154/154', () {
    expect(CapStudioFfiBindingsM39.m39SymbolCount, 4);
    expect(CapStudioFfiBindingsM39.totalSymbolCount, 154);
    expect(CapStudioFfiBindingsM39.symbolNames.toSet().length, 4);
    expect(
      CapStudioFfiBindingsM39.symbolNames,
      containsAll(<String>[
        'capstudio_rolling_shutter_halation_json',
        'capstudio_podcast_multicam_lipsync_json',
        'capstudio_spectral_voice_master_json',
        'capstudio_c2pa_wit_abr_delivery_json',
      ]),
    );
  });

  test('M39 creator tools extend ContentToolsCatalog to 77 unique tools & 12-locale RTL parity', () {
    expect(kM39ExtendedContentTools.length, 4);
    expect(ContentToolsCatalog.allTools.length, 77);
    final Set<String> ids =
        ContentToolsCatalog.allTools.map((ContentToolDefinition t) => t.id).toSet();
    expect(ids.length, 77);
    expect(CapStudioL10n.verifyFullKeyParity(), isTrue);
    for (final String loc in CapStudioL10n.supportedLocales) {
      final CapStudioL10n l = CapStudioL10n(loc);
      expect(l.t('m39_title'), isNotEmpty);
      expect(l.t('m39_sub'), isNotEmpty);
      expect(l.t('m39_tab_optics'), isNotEmpty);
      expect(l.t('m39_tab_multicam'), isNotEmpty);
      expect(l.t('m39_tab_voice'), isNotEmpty);
      expect(l.t('m39_tab_delivery'), isNotEmpty);
      expect(l.t('m39_run'), isNotEmpty);
      expect(l.t('m39_ready'), isNotEmpty);
      expect(l.t('tools_subtitle'), contains('77'));
      expect(l.t('search_hint'), contains('77'));
    }
    expect(CapStudioL10n('ar').isRtl, isTrue);
  });

  test('M39 dry-run C-ABI contract #151-#154 returns structured dry_run payloads', () {
    final CapStudioEngineService dry = CapStudioEngineService();
    expect(dry.evalRollingShutterHalation()['mode'], 'dry_run');
    expect(dry.evalPodcastMulticamLipsync()['mode'], 'dry_run');
    expect(dry.masterSpectralVoice()['mode'], 'dry_run');
    expect(dry.validateC2paWitAbrDelivery()['mode'], 'dry_run');
  });

  for (final Size vp in const <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1280, 720),
    Size(1920, 1080),
  ]) {
    testWidgets(
      'M39ProStudioCard renders overflow-free at ${vp.width.toInt()}x${vp.height.toInt()} (en, hi & ar RTL)',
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
                  child: M39ProStudioCard(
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
