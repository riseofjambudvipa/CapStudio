// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:capstudio_app/features/content_tools/content_tools_m34_m37_extensions.dart';
import 'package:capstudio_app/features/content_tools/m34_m37_studio_suite_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  test('M34-M37 FFI bindings register 14 new symbols totaling 146/146', () {
    expect(CapStudioFfiBindingsM34.m34SymbolCount, 4);
    expect(CapStudioFfiBindingsM34.totalSymbolCount, 136);
    expect(CapStudioFfiBindingsM35.m35SymbolCount, 3);
    expect(CapStudioFfiBindingsM35.totalSymbolCount, 139);
    expect(CapStudioFfiBindingsM36.m36SymbolCount, 4);
    expect(CapStudioFfiBindingsM36.totalSymbolCount, 143);
    expect(CapStudioFfiBindingsM37.m37SymbolCount, 3);
    expect(CapStudioFfiBindingsM37.totalSymbolCount, 146);

    final Set<String> allNew = <String>{
      ...CapStudioFfiBindingsM34.symbolNames,
      ...CapStudioFfiBindingsM35.symbolNames,
      ...CapStudioFfiBindingsM36.symbolNames,
      ...CapStudioFfiBindingsM37.symbolNames,
    };
    expect(allNew.length, 14);
  });

  test('M34-M37 creator tools extend ContentToolsCatalog to 84 unique tools', () {
    expect(kM34M37ExtendedContentTools.length, 16);
    expect(ContentToolsCatalog.allTools.length, 84);
    final Set<String> ids =
        ContentToolsCatalog.allTools.map((ContentToolDefinition t) => t.id).toSet();
    expect(ids.length, 84);
    expect(CapStudioL10n.verifyFullKeyParity(), isTrue);
    expect(CapStudioL10n('ar').isRtl, isTrue);
    expect(CapStudioL10n('ar').t('m34_m37_title'), isNotEmpty);
  });

  test('M34-M37 live C-ABI symbols #133-#146 execute cleanly via dart:ffi', () {
    final CapStudioEngineService dry = CapStudioEngineService();
    expect(dry.evalPseGamutQc()['mode'], 'dry_run');
    expect(dry.planCode2VideoArchetype()['mode'], 'dry_run');
    expect(dry.analyzeWritingIntelligence()['mode'], 'dry_run');
    expect(dry.compileVideoMdIr()['mode'], 'dry_run');

    final CapStudioEngineService svc = CapStudioEngineService();
    svc.initialize();
    if (!svc.isNativeLoaded) {
      return;
    }

    // M34 (#133-#136)
    expect(svc.evalPseGamutQc()['pse_passed'], isTrue);
    expect(svc.evalAces2DvTrim()['dv_valid'], isTrue);
    expect(svc.evalBroadcastR128Guard()['compliant'], isTrue);
    expect(svc.auditProxyConform()['all_frame_exact'], isTrue);

    // M35 (#137-#139)
    expect(svc.planCode2VideoArchetype()['anti_slop_verified'], isTrue);
    expect(svc.planGameplayStoryBlueprint()['scene_count'], greaterThanOrEqualTo(2));
    expect(svc.bridgeWordSyncShort()['passes_hook_coverage'], isTrue);

    // M36 (#140-#143)
    expect(svc.analyzeWritingIntelligence()['voice_within_tolerance'], isTrue);
    expect(svc.planToonHorrorStudio()['dsl_valid'], isTrue);
    expect(svc.planToonHorrorArchetype()['determinism_passed'], isTrue);
    expect(svc.bridgeStudioShot()['qa_passed'], isTrue);

    // M37 (#144-#146)
    expect(svc.compileVideoMdIr()['preflight_passed'], isTrue);
    expect(svc.verifyChatEditTwoPass()['verified'], isTrue);
    expect(svc.auditCanvasFilmQa()['loop_seamless'], isTrue);
  });

  for (final Size vp in const <Size>[
    Size(120, 240),
    Size(390, 844),
    Size(768, 1024),
    Size(1920, 1080),
  ]) {
    testWidgets(
      'M34M37StudioSuiteCard renders overflow-free at ${vp.width.toInt()}x${vp.height.toInt()} (en & ar RTL)',
      (WidgetTester tester) async {
        tester.view.physicalSize = vp;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        final CapStudioEngineService svc = CapStudioEngineService();
        for (final String loc in const <String>['en', 'ar']) {
          await tester.pumpWidget(
            MaterialApp(
              home: Scaffold(
                body: SingleChildScrollView(
                  child: M34M37StudioSuiteCard(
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
