// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/editor/editor_studio_screen.dart';
import 'package:capstudio_app/features/studio/caption_style_cards.dart';
import 'package:capstudio_app/features/studio/studio_top_bar.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('Linux UI Polish — StudioTopBar adaptive Export button', () {
    Widget buildTopBarHost({
      StudioPalette palette = StudioPalettes.obsidianPro,
      String title = 'CapStudio_2026_Launch_Promo_9x16_Final.capstudio',
    }) {
      return MaterialApp(
        theme: buildStudioThemeData(palette),
        home: Scaffold(
          body: Column(
            children: <Widget>[
              StudioTopBar(
                inEditor: true,
                onModeChanged: (_) {},
                projectTitle: title,
                hasUnsavedChanges: true,
                onProjectTitleChanged: (_) {},
                activePaletteId: palette.id,
                onPaletteChanged: (_) {},
                reduceTransparency: false,
                onReduceTransparencyChanged: (_) {},
                onOpenDiagnostics: () {},
                onExport: () {},
              ),
            ],
          ),
        ),
      );
    }

    for (final Size vp in const <Size>[Size(1280, 800), Size(1024, 768)]) {
      testWidgets(
        'renders full "Export" label without clipping or overflow at ${vp.width.toInt()}x${vp.height.toInt()}',
        (WidgetTester tester) async {
          final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
          final FlutterExceptionHandler? prev = FlutterError.onError;
          FlutterError.onError = errors.add;

          tester.view.physicalSize = vp;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          try {
            await tester.pumpWidget(buildTopBarHost());
            await tester.pumpAndSettle();
          } finally {
            FlutterError.onError = prev;
          }

          expect(errors, isEmpty);
          expect(tester.takeException(), isNull);

          final Finder exportBtn = find.byKey(const Key('top_bar_export_btn'));
          final Finder exportLabel = find.descendant(
            of: exportBtn,
            matching: find.text('Export'),
          );
          expect(exportBtn, findsOneWidget);
          expect(exportLabel, findsOneWidget);

          final Rect barRect = tester.getRect(find.byType(StudioTopBar));
          final Rect btnRect = tester.getRect(exportBtn);
          final Rect textRect = tester.getRect(exportLabel);

          expect(btnRect.right, lessThanOrEqualTo(vp.width));
          expect(btnRect.right, lessThanOrEqualTo(barRect.right));
          expect(textRect.right, lessThanOrEqualTo(btnRect.right));
          expect(textRect.width, greaterThanOrEqualTo(32.0));
        },
      );
    }

    for (final Size vp in const <Size>[Size(360, 640), Size(120, 240)]) {
      testWidgets(
        'has zero RenderFlex overflow and degrades gracefully at ${vp.width.toInt()}x${vp.height.toInt()}',
        (WidgetTester tester) async {
          final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
          final FlutterExceptionHandler? prev = FlutterError.onError;
          FlutterError.onError = errors.add;

          tester.view.physicalSize = vp;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          try {
            await tester.pumpWidget(buildTopBarHost());
            await tester.pumpAndSettle();
          } finally {
            FlutterError.onError = prev;
          }

          expect(errors, isEmpty);
          expect(tester.takeException(), isNull);
          expect(find.text('CapStudio'), findsOneWidget);
          // Below 600px, Export degrades to icon+tooltip or overflow menu.
          expect(find.text('Export'), findsNothing);
        },
      );
    }
  });

  group('Linux UI Polish — WCAG-AA contrast on selected amber cards', () {
    test('highContrastInkFor achieves >= 4.5:1 on bright amber colors', () {
      const List<Color> amberSurfaces = <Color>[
        Color(0xFFF59E0B),
        Color(0xFFFFB347),
        Color(0xFFFFE047),
        Colors.amber,
      ];
      for (final Color bg in amberSurfaces) {
        final Color fg = highContrastInkFor(bg);
        expect(contrastRatio(fg, bg), greaterThanOrEqualTo(4.5));
        expect(fg, equals(const Color(0xFF141414)));
      }
    });

    testWidgets(
      'EditorStudioScreen selected amber style card has WCAG-AA contrast >= 4.5',
      (WidgetTester tester) async {
        tester.view.physicalSize = const Size(1280, 800);
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        final EditorStudioController controller = EditorStudioController();
        addTearDown(controller.dispose);

        await tester.pumpWidget(
          MaterialApp(
            theme: buildStudioThemeData(StudioPalettes.obsidianPro),
            home: EditorStudioScreen(controller: controller),
          ),
        );
        await tester.pumpAndSettle();

        final Finder selectedCard = find.byKey(
          Key('editor_style_card_${controller.selectedStyle.id}'),
        );
        expect(selectedCard, findsOneWidget);

        final Container cardContainer = tester.widget<Container>(
          find
              .descendant(of: selectedCard, matching: find.byType(Container))
              .first,
        );
        final BoxDecoration decoration =
            cardContainer.decoration! as BoxDecoration;
        final Color bgColor = decoration.color!;

        final Iterable<Text> texts = tester.widgetList<Text>(
          find.descendant(of: selectedCard, matching: find.byType(Text)),
        );
        expect(texts, isNotEmpty);
        for (final Text t in texts) {
          final Color fgColor = t.style!.color!;
          expect(
            contrastRatio(fgColor, bgColor),
            greaterThanOrEqualTo(4.5),
            reason:
                'Text "${t.data}" ($fgColor) on amber card ($bgColor) must pass WCAG AA',
          );
        }
      },
    );

    testWidgets(
      'ProCaptionStyleBrowser selected amber card has WCAG-AA contrast >= 4.5',
      (WidgetTester tester) async {
        tester.view.physicalSize = const Size(1280, 800);
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        final ProCaptionStylePreset firstPreset = kProCaptionPresets.first;
        final ThemeData amberTheme = buildStudioThemeData(
          StudioPalettes.obsidianPro,
        ).copyWith(
          colorScheme: StudioPalettes.obsidianPro
              .toThemeData()
              .colorScheme
              .copyWith(primaryContainer: const Color(0xFFF59E0B)),
        );

        await tester.pumpWidget(
          MaterialApp(
            theme: amberTheme,
            home: Scaffold(
              body: SizedBox(
                width: 420,
                height: 600,
                child: ProCaptionStyleBrowser(
                  selectedPreset: firstPreset,
                  onSelectPreset: (_) {},
                ),
              ),
            ),
          ),
        );
        await tester.pumpAndSettle();

        final Finder selectedCard = find.byKey(
          ValueKey<String>('style_card_${firstPreset.id}'),
        );
        expect(selectedCard, findsOneWidget);

        final Container cardContainer = tester.widget<Container>(
          find
              .descendant(of: selectedCard, matching: find.byType(Container))
              .first,
        );
        final BoxDecoration decoration =
            cardContainer.decoration! as BoxDecoration;
        final Color bgColor = decoration.color!;
        expect(bgColor, equals(const Color(0xFFF59E0B)));

        final Text titleText = tester.widget<Text>(
          find.descendant(
            of: selectedCard,
            matching: find.text(firstPreset.name),
          ),
        );
        final Color fgColor = titleText.style!.color!;
        expect(contrastRatio(fgColor, bgColor), greaterThanOrEqualTo(4.5));
      },
    );
  });

  group('Linux UI Polish — Emoji fontFamilyFallback on StudioPalettes', () {
    test('all 6 StudioPalettes TextThemes include Noto Color Emoji fallback', () {
      for (final StudioPalette palette in StudioPalettes.all) {
        final ThemeData directTheme = palette.toThemeData();
        final ThemeData glassTheme = buildStudioThemeData(palette);

        for (final ThemeData theme in <ThemeData>[directTheme, glassTheme]) {
          final TextTheme tt = theme.textTheme;
          final List<TextStyle?> styles = <TextStyle?>[
            tt.displayLarge,
            tt.headlineMedium,
            tt.titleLarge,
            tt.titleMedium,
            tt.bodyLarge,
            tt.bodyMedium,
            tt.bodySmall,
            tt.labelLarge,
            tt.labelSmall,
          ];
          for (final TextStyle? style in styles) {
            expect(style, isNotNull);
            expect(
              style!.fontFamilyFallback,
              contains('Noto Color Emoji'),
              reason: '${palette.name} TextTheme must include Noto Color Emoji',
            );
            expect(
              style.fontFamilyFallback,
              containsAll(const <String>[
                'Noto Color Emoji',
                'Apple Color Emoji',
                'Segoe UI Emoji',
                'Noto Emoji',
                'DejaVu Sans',
              ]),
            );
          }
        }
      }
    });
  });
}
