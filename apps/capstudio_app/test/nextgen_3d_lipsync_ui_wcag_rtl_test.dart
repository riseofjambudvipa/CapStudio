// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/nextgen_3d_lipsync_studio_card.dart';
import 'package:capstudio_app/features/content_tools/pro_studio_labs_sheet.dart';
import 'package:capstudio_app/features/studio/caption_style_actions_bar.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  testWidgets('ProStudioLabsSheet mounts 3DGS & Lip-Sync chip #12 and runs dry-run passes', (
    WidgetTester tester,
  ) async {
    final CapStudioEngineService engine = CapStudioEngineService();
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: SingleChildScrollView(
            child: ProStudioLabsSheet(
              engine: engine,
              l10n: CapStudioL10n('en'),
              palette: StudioPalettes.obsidianPro,
            ),
          ),
        ),
      ),
    );

    final Finder chip12 = find.byKey(const ValueKey<String>('pro_studio_lab_chip_12'));
    expect(chip12, findsOneWidget);
    await tester.tap(chip12);
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey<String>('nextgen_3d_lipsync_studio_card')), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey<String>('splat_bypass_chip')));
    await tester.pump();
    expect(find.textContaining('0-LSB opacity bypass enabled'), findsOneWidget);

    final Finder splatBtn = find.byKey(const ValueKey<String>('run_gaussian_splat_btn'));
    await tester.ensureVisible(splatBtn);
    await tester.tap(splatBtn);
    await tester.pump();
    expect(find.textContaining('3DGS [16 splats'), findsOneWidget);

    final Finder silenceBtn = find.byKey(const ValueKey<String>('lipsync_silence_btn'));
    await tester.ensureVisible(silenceBtn);
    await tester.tap(silenceBtn);
    await tester.pump();
    final Finder lipBtn = find.byKey(const ValueKey<String>('run_musetalk_lipsync_btn'));
    await tester.ensureVisible(lipBtn);
    await tester.tap(lipBtn);
    await tester.pump();
    expect(find.textContaining('Lip-Sync [musetalk-1.5-int8'), findsOneWidget);
    expect(find.textContaining('amp=0.00'), findsOneWidget);
  });

  for (final Size viewport in const <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1280, 720),
    Size(3840, 2160),
  ]) {
    testWidgets(
      'NextGen3dLipSyncStudioCard zero-overflow at ${viewport.width.toInt()}x${viewport.height.toInt()} in ar RTL',
      (WidgetTester tester) async {
        await tester.binding.setSurfaceSize(viewport);
        addTearDown(() => tester.binding.setSurfaceSize(null));

        await tester.pumpWidget(
          MaterialApp(
            home: Directionality(
              textDirection: TextDirection.rtl,
              child: Scaffold(
                body: SingleChildScrollView(
                  child: NextGen3dLipSyncStudioCard(
                    engine: CapStudioEngineService(),
                    l10n: CapStudioL10n('ar'),
                    palette: StudioPalettes.paperLight,
                  ),
                ),
              ),
            ),
          ),
        );
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);
        expect(find.byKey(const ValueKey<String>('nextgen_3d_lipsync_studio_card')), findsOneWidget);
      },
    );
  }

  test('WCAG-AA >= 4.5:1 contrast holds for amber Save Title ink and kinetic_pop pack accent', () {
    const Color amberBg = Color(0xFFF97316);
    const Color darkInk = Color(0xFF141414);
    expect(
      contrastRatio(darkInk, amberBg),
      greaterThanOrEqualTo(4.5),
    );
    expect(
      contrastRatio(Colors.white, amberBg),
      lessThan(4.5),
    );

    final CommunityStylePack kinetic = kCommunityStylePacks.firstWhere(
      (CommunityStylePack pack) => pack.id == 'kinetic_pop',
    );
    expect(
      contrastRatio(kinetic.accent, StudioPalettes.paperLight.surface),
      greaterThanOrEqualTo(4.5),
    );
  });
}
