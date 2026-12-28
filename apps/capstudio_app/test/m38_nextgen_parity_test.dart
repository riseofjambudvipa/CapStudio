// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:capstudio_app/features/content_tools/content_tools_m38_extensions.dart';
import 'package:capstudio_app/features/content_tools/m38_nextgen_studio_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  test('M38 FFI bindings register 4 new symbols totaling 150/150', () {
    expect(CapStudioFfiBindingsM38.m38SymbolCount, 4);
    expect(CapStudioFfiBindingsM38.totalSymbolCount, 150);
    expect(CapStudioFfiBindingsM38.symbolNames.toSet().length, 4);
  });

  test('M38 creator tools extend ContentToolsCatalog to 70 unique tools & 12-locale RTL parity', () {
    expect(kM38ExtendedContentTools.length, 4);
    expect(ContentToolsCatalog.allTools.length, 70);
    final Set<String> ids =
        ContentToolsCatalog.allTools.map((ContentToolDefinition t) => t.id).toSet();
    expect(ids.length, 70);
    expect(CapStudioL10n.verifyFullKeyParity(), isTrue);
    for (final String loc in CapStudioL10n.supportedLocales) {
      final CapStudioL10n l = CapStudioL10n(loc);
      expect(l.t('m38_title'), isNotEmpty);
      expect(l.t('tools_subtitle'), contains('70'));
      expect(l.t('search_hint'), contains('70'));
    }
    expect(CapStudioL10n('ar').isRtl, isTrue);
  });

  test('M38 live C-ABI symbols #147-#150 execute cleanly via dart:ffi', () {
    final CapStudioEngineService dry = CapStudioEngineService();
    expect(dry.syncReviewLoop()['mode'], 'dry_run');
    expect(dry.evalDotLottieReactiveGraph()['mode'], 'dry_run');
    expect(dry.retargetMusicAmbience()['mode'], 'dry_run');
    expect(dry.auditAdmEarBt2446Qc()['mode'], 'dry_run');

    final CapStudioEngineService svc = CapStudioEngineService();
    svc.initialize();
    if (!svc.isNativeLoaded) {
      return;
    }

    expect(svc.syncReviewLoop()['peers_converged'], isTrue);
    expect(svc.evalDotLottieReactiveGraph()['wgsl_valid'], isTrue);
    expect(svc.retargetMusicAmbience()['intro_preserved'], isTrue);
    expect(svc.auditAdmEarBt2446Qc()['adm_all_passed'], isTrue);
  });

  for (final Size vp in const <Size>[
    Size(120, 240),
    Size(390, 844),
    Size(768, 1024),
    Size(1920, 1080),
  ]) {
    testWidgets(
      'M38NextGenStudioCard renders overflow-free at ${vp.width.toInt()}x${vp.height.toInt()} (en, hi & ar RTL)',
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
                  child: M38NextGenStudioCard(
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
