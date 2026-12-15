// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/studio/studio_top_bar.dart';
import 'package:capstudio_app/main.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('StudioGlassTheme & concentricRadius', () {
    test('all 6 palettes build valid StudioGlassTheme extensions', () {
      expect(StudioPalettes.all.length, equals(6));
      for (final StudioPalette palette in StudioPalettes.all) {
        final ThemeData themeData = buildStudioThemeData(palette);
        final StudioGlassTheme? glass = themeData.extension<StudioGlassTheme>();
        expect(glass, isNotNull);
        expect(glass!.paletteId, equals(palette.id));
        expect(glass.brightness, equals(palette.brightness));
        expect(glass.canvasBackground, equals(palette.background));
        expect(glass.accent, equals(palette.accent));
        expect(glass.reduceTransparency, isFalse);
        expect(glass.glassOpacity, lessThan(1.0));
        expect(glass.blurSigma, greaterThan(0.0));
        expect(palette.passesWcagAa, isTrue);
      }

      final StudioGlassTheme lightGlass = StudioGlassTheme.fromPalette(
        StudioPalettes.paperLight,
      );
      expect(lightGlass.brightness, equals(Brightness.light));
      expect(lightGlass.isLight, isTrue);

      final StudioGlassTheme hcGlass = StudioGlassTheme.fromPalette(
        StudioPalettes.highContrastAccessible,
      );
      expect(hcGlass.isHighContrast, isTrue);
      expect(
        hcGlass.borderGlass,
        equals(StudioPalettes.highContrastAccessible.border),
      );
    });

    test('Reduce Transparency switches glass opacity and blur cleanly', () {
      for (final StudioPalette palette in StudioPalettes.all) {
        final StudioGlassTheme translucent = StudioGlassTheme.fromPalette(
          palette,
          reduceTransparency: false,
        );
        final StudioGlassTheme opaque = StudioGlassTheme.fromPalette(
          palette,
          reduceTransparency: true,
        );

        expect(translucent.windowSurface.a, lessThan(1.0));
        expect(translucent.blurSigma, greaterThan(0.0));
        expect(translucent.liquidSheen, isNotNull);

        expect(opaque.reduceTransparency, isTrue);
        expect(opaque.windowSurface.a, equals(1.0));
        expect(opaque.cardSurface.a, equals(1.0));
        expect(opaque.glassOpacity, equals(1.0));
        expect(opaque.blurSigma, equals(0.0));
        expect(opaque.liquidSheen, isNull);
      }
    });

    test('concentricRadius clamps to >= 4.0 and supports lerp', () {
      expect(concentricRadius(16.0, 6.0), equals(10.0));
      expect(concentricRadius(10.0, 8.0), equals(4.0));
      expect(concentricRadius(4.0, 12.0), equals(4.0));
      expect(concentricRadius(0.0, 5.0), equals(4.0));

      final StudioGlassTheme dark = StudioGlassTheme.fromPalette(
        StudioPalettes.obsidianPro,
      );
      final StudioGlassTheme light = StudioGlassTheme.fromPalette(
        StudioPalettes.paperLight,
      );
      final StudioGlassTheme mid = dark.lerp(light, 0.5);
      expect(mid.paletteId, equals(StudioPaletteId.paperLight));
      expect(mid.blurSigma, closeTo(17.0, 0.01));
    });

    testWidgets('OS MediaQuery.highContrast forces opaque StudioGlassTheme', (
      WidgetTester tester,
    ) async {
      late StudioGlassTheme resolved;
      await tester.pumpWidget(
        MediaQuery(
          data: const MediaQueryData(highContrast: true),
          child: MaterialApp(
            theme: buildStudioThemeData(
              StudioPalettes.obsidianPro,
              reduceTransparency: false,
            ),
            home: Builder(
              builder: (BuildContext context) {
                resolved = StudioGlassTheme.of(context);
                return const SizedBox.shrink();
              },
            ),
          ),
        ),
      );

      expect(resolved.reduceTransparency, isTrue);
      expect(resolved.glassOpacity, equals(1.0));
      expect(resolved.blurSigma, equals(0.0));
    });
  });

  group('StudioTopBar Responsive & Interactive QA', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(3840, 2160),
    ];

    for (final Size vp in viewports) {
      testWidgets(
        'StudioTopBar has zero RenderFlex overflow at ${vp.width.toInt()}x${vp.height.toInt()}',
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
                theme: buildStudioThemeData(StudioPalettes.obsidianPro),
                home: Scaffold(
                  body: Column(
                    children: <Widget>[
                      StudioTopBar(
                        inEditor: false,
                        onModeChanged: (_) {},
                        projectTitle: 'Launch_Reel_9x16.capstudio',
                        hasUnsavedChanges: true,
                        onProjectTitleChanged: (_) {},
                        activePaletteId: StudioPaletteId.obsidianPro,
                        onPaletteChanged: (_) {},
                        reduceTransparency: false,
                        onReduceTransparencyChanged: (_) {},
                        onOpenDiagnostics: () {},
                        onExport: () {},
                      ),
                    ],
                  ),
                ),
              ),
            );
            await tester.pumpAndSettle();
          } finally {
            FlutterError.onError = prev;
          }

          expect(find.text('CapStudio'), findsOneWidget);
          expect(errors, isEmpty);
          expect(tester.takeException(), isNull);
        },
      );
    }

    testWidgets(
      'CapStudioApp switches palettes live and toggles Reduce Transparency',
      (WidgetTester tester) async {
        tester.view.physicalSize = const Size(1280, 720);
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        await tester.pumpWidget(const CapStudioApp());
        await tester.pumpAndSettle();

        BuildContext shellCtx = tester.element(find.byType(CapStudioHomeShell));
        expect(
          StudioGlassTheme.of(shellCtx).paletteId,
          equals(StudioPaletteId.obsidianPro),
        );
        expect(StudioGlassTheme.of(shellCtx).reduceTransparency, isFalse);

        await tester.tap(find.byKey(const Key('top_bar_palette_menu')));
        await tester.pumpAndSettle();
        await tester.tap(find.byKey(const Key('palette_option_paperLight')));
        await tester.pumpAndSettle();

        shellCtx = tester.element(find.byType(CapStudioHomeShell));
        expect(
          StudioGlassTheme.of(shellCtx).paletteId,
          equals(StudioPaletteId.paperLight),
        );
        expect(
          StudioGlassTheme.of(shellCtx).brightness,
          equals(Brightness.light),
        );

        await tester.tap(
          find.byKey(const Key('top_bar_reduce_transparency_btn')),
        );
        await tester.pumpAndSettle();

        shellCtx = tester.element(find.byType(CapStudioHomeShell));
        expect(StudioGlassTheme.of(shellCtx).reduceTransparency, isTrue);
        expect(StudioGlassTheme.of(shellCtx).glassOpacity, equals(1.0));
        expect(StudioGlassTheme.of(shellCtx).blurSigma, equals(0.0));
      },
    );
  });
}
