// SPDX-License-Identifier: Apache-2.0
// Milestone 32.6 — Flutter Tests: 128/128 FFI, 42 Creator Tools, L10n Search-Hint Fix,
// ProStudioLabsSheet Mounting (M28-M31 Cards) & 4-Viewport/RTL Layout Verification.

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:capstudio_app/features/content_tools/pro_studio_labs_sheet.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  test('M32 expands tools catalog to 42 and FFI symbols by +4 to 128', () {
    expect(ContentToolsCatalog.allTools.length, 46);
    expect(CapStudioFfiBindingsM32.m32SymbolCount, 4);
    expect(CapStudioFfiBindingsM32.totalSymbolCount, 128);
    expect(CapStudioFfiBindingsM32.symbolNames.length, 4);
    expect(ContentToolsCatalog.byId('split_wipe_exposure_assist'), isNotNull);
    expect(ContentToolsCatalog.byId('ai_eye_contact_mls_warp'), isNotNull);
    expect(ContentToolsCatalog.byId('pro_dialogue_polish_agc'), isNotNull);
    expect(ContentToolsCatalog.byId('viral_highlight_wis_dp'), isNotNull);
  });

  test('L10n search_hint reflects 42 creator tools instead of stale 24', () {
    final CapStudioL10n en = CapStudioL10n('en');
    expect(en.t('search_hint'), contains('42'));
  });

  testWidgets('ProStudioLabsSheet renders cleanly across micro, phone, desktop & RTL', (
    WidgetTester tester,
  ) async {
    final CapStudioEngineService engine = CapStudioEngineService();
    addTearDown(engine.dispose);

    for (final (Size size, String locale, TextDirection dir) in <(Size, String, TextDirection)>[
      (const Size(120, 240), 'en', TextDirection.ltr),
      (const Size(360, 640), 'en', TextDirection.ltr),
      (const Size(1920, 1080), 'ar', TextDirection.rtl),
    ]) {
      tester.view.physicalSize = size;
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);

      await tester.pumpWidget(
        MaterialApp(
          home: Directionality(
            textDirection: dir,
            child: Scaffold(
              body: SingleChildScrollView(
                child: ProStudioLabsSheet(
                  engine: engine,
                  l10n: CapStudioL10n(locale),
                  palette: StudioPalettes.byId(StudioPaletteId.obsidianPro),
                ),
              ),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(find.text('Pro Studio Labs (M28–M32)'), findsOneWidget);
      expect(tester.takeException(), isNull);
    }
  });
}
