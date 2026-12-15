// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — 120-Style Live Gallery & Customizer Test Suite (Milestone 6 Wave 2)
// Module:      apps/capstudio_app/test/caption_style_gallery_m6_test.dart
// Purpose:     Verifies 120-style registry coverage across 10 categories, search
//              & category filtering, selection callback, Customize tab live
//              controls, and zero RenderFlex overflow across 4 viewports.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:capstudio_app/features/editor/caption_style_registry.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/studio/caption_style_cards.dart';
import 'package:capstudio_app/features/studio/caption_style_customizer.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('120-Style Catalog Integrity', () {
    test('kProCaptionPresets exposes all 120 styles spanning all 10 categories', () {
      expect(kProCaptionPresets.length, equals(120));
      final Set<String> uniqueIds =
          kProCaptionPresets.map((ProCaptionStylePreset p) => p.id).toSet();
      expect(uniqueIds.length, equals(120));

      final Set<CaptionStyleCategory?> categories = kProCaptionPresets
          .map((ProCaptionStylePreset p) => p.styleCategory)
          .toSet();
      expect(categories.length, equals(10));
      for (final CaptionStyleCategory cat in CaptionStyleCategory.values) {
        final int count = kProCaptionPresets
            .where((ProCaptionStylePreset p) => p.styleCategory == cat)
            .length;
        expect(count, equals(12), reason: '${cat.label} should have 12 styles');
      }
    });
  });

  group('Gallery Filtering & Selection', () {
    testWidgets('search filtering, category pill filtering, and selecting a style fires onSelectPreset',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final EditorStudioController controller = EditorStudioController();
      addTearDown(controller.dispose);

      ProCaptionStylePreset selected = kProCaptionPresets.first;
      final List<ProCaptionStylePreset> selections = <ProCaptionStylePreset>[];

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: StatefulBuilder(
              builder: (BuildContext _, StateSetter setState) {
                return SizedBox(
                  width: 380,
                  height: 680,
                  child: ProCaptionStyleGallery(
                    selectedPreset: selected,
                    controller: controller,
                    onSelectPreset: (ProCaptionStylePreset preset) {
                      selections.add(preset);
                      setState(() => selected = preset);
                    },
                  ),
                );
              },
            ),
          ),
        ),
      );

      expect(find.text('120 / 120'), findsOneWidget);
      expect(find.text('Presets (120)'), findsOneWidget);
      expect(find.text('Customize'), findsOneWidget);

      // Scroll horizontal category bar and tap Neon Cyber (12 styles)
      final Finder neonPill =
          find.byKey(const ValueKey<String>('category_pill_neon_cyber'));
      await tester.ensureVisible(neonPill);
      await tester.pumpAndSettle();
      await tester.tap(neonPill);
      await tester.pumpAndSettle();
      expect(find.text('12 / 120'), findsOneWidget);
      expect(controller.selectedCategory, equals(CaptionStyleCategory.neonCyber));

      // Search within Neon Cyber for "Cyber Cyan"
      await tester.enterText(
        find.byKey(const ValueKey<String>('style_gallery_search')),
        'Cyber Cyan',
      );
      await tester.pumpAndSettle();
      expect(find.text('1 / 120'), findsOneWidget);
      final Finder cardFinder =
          find.byKey(const ValueKey<String>('style_card_neon_cyber_cyber_cyan'));
      expect(cardFinder, findsOneWidget);

      // Select the filtered style card
      await tester.tap(cardFinder);
      await tester.pumpAndSettle();
      expect(selections.length, equals(1));
      expect(selections.first.id, equals('neon_cyber_cyber_cyan'));
      expect(controller.selectedStyle.id, equals('neon_cyber_cyber_cyan'));
    });
  });

  group('Customize Tab Live Controls', () {
    testWidgets('switching to Customize updates font scale, stroke, uppercase, highlight color, animation, and Auto-SFX',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final EditorStudioController controller = EditorStudioController();
      addTearDown(controller.dispose);

      ProCaptionStylePreset? lastCustomized;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: SizedBox(
              width: 380,
              height: 680,
              child: ProCaptionStyleGallery(
                selectedPreset: kProCaptionPresets.first,
                controller: controller,
                onSelectPreset: (_) {},
                onPresetCustomized: (ProCaptionStylePreset p) => lastCustomized = p,
              ),
            ),
          ),
        ),
      );

      // Switch to Customize tab
      await tester.tap(find.byKey(const ValueKey<String>('gallery_tab_customize')));
      await tester.pumpAndSettle();
      expect(find.byType(CaptionStyleCustomizerPanel), findsOneWidget);

      // Adjust Font Scale slider
      final Finder fontSlider =
          find.byKey(const ValueKey<String>('customizer_font_scale_slider'));
      final Offset sliderRight = tester.getTopRight(fontSlider) - const Offset(12, 0);
      await tester.tapAt(Offset(sliderRight.dx, tester.getCenter(fontSlider).dy));
      await tester.pumpAndSettle();
      expect(controller.fontScale, greaterThan(1.0));

      // Adjust Stroke Width slider
      final Finder strokeSlider =
          find.byKey(const ValueKey<String>('customizer_stroke_width_slider'));
      final Offset strokeRight = tester.getTopRight(strokeSlider) - const Offset(12, 0);
      await tester.tapAt(Offset(strokeRight.dx, tester.getCenter(strokeSlider).dy));
      await tester.pumpAndSettle();
      expect(controller.strokeWidth, greaterThan(4.0));

      // Toggle Uppercase switch
      final bool beforeUpper = controller.uppercase;
      final Finder upperSwitch =
          find.byKey(const ValueKey<String>('customizer_uppercase_switch'));
      await tester.ensureVisible(upperSwitch);
      await tester.tap(upperSwitch);
      await tester.pumpAndSettle();
      expect(controller.uppercase, equals(!beforeUpper));

      // Toggle Auto-SFX switch
      final bool beforeSfx = controller.autoFillSfx;
      final Finder sfxSwitch =
          find.byKey(const ValueKey<String>('customizer_auto_sfx_switch'));
      await tester.ensureVisible(sfxSwitch);
      await tester.tap(sfxSwitch);
      await tester.pumpAndSettle();
      expect(controller.autoFillSfx, equals(!beforeSfx));

      // Pick a Highlight Color swatch (index 1 = Cyan)
      final Finder colorSwatch =
          find.byKey(const ValueKey<String>('customizer_color_1'));
      await tester.ensureVisible(colorSwatch);
      await tester.tap(colorSwatch);
      await tester.pumpAndSettle();
      expect(
        lastCustomized?.highlightColor.toARGB32(),
        equals(kCustomizerHighlightSwatches[1].toARGB32()),
      );

      // Pick an Animation Preset chip
      final Finder animChip =
          find.byKey(const ValueKey<String>('customizer_anim_neonPulse'));
      await tester.ensureVisible(animChip);
      await tester.tap(animChip);
      await tester.pumpAndSettle();
      expect(
        lastCustomized?.animationPreset,
        equals(CaptionAnimationPreset.neonPulse),
      );
    });
  });

  group('4-Viewport Zero-Overflow Matrix', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(3840, 2160),
    ];

    for (final Size vp in viewports) {
      testWidgets(
        'Presets & Customize have zero RenderFlex overflow at ${vp.width.toInt()}x${vp.height.toInt()}',
        (WidgetTester tester) async {
          final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
          final FlutterExceptionHandler? prev = FlutterError.onError;
          FlutterError.onError = errors.add;

          tester.view.physicalSize = vp;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          try {
            await tester.pumpWidget(
              MaterialApp(
                home: Scaffold(
                  body: ProCaptionStyleGallery(
                    selectedPreset: kProCaptionPresets.first,
                    onSelectPreset: (_) {},
                  ),
                ),
              ),
            );
            await tester.pumpAndSettle();

            await tester.tap(
              find.byKey(const ValueKey<String>('gallery_tab_customize')),
            );
            await tester.pumpAndSettle();
          } finally {
            FlutterError.onError = prev;
          }

          expect(errors, isEmpty);
          expect(tester.takeException(), isNull);
        },
      );
    }
  });
}
