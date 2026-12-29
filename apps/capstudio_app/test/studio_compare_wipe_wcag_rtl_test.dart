// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/theme/studio_glass.dart';
import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/pro_studio_labs_sheet.dart';
import 'package:capstudio_app/features/studio/caption_style_cards.dart';
import 'package:capstudio_app/features/studio/pro_ai_workspace_hub.dart';
import 'package:capstudio_app/features/studio/pro_stage_tool_popovers.dart';
import 'package:capstudio_app/features/studio/pro_studio_stage.dart';
import 'package:capstudio_app/features/studio/pro_studio_stage_overlay.dart';
import 'package:capstudio_app/features/studio/safe_zone_overlay.dart';
import 'package:capstudio_app/features/studio/stage_compare_wipe.dart';
import 'package:capstudio_app/features/studio/studio_home_action_pills.dart';
import 'package:capstudio_app/features/studio/studio_top_bar_nav.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

Widget _wrapPaperLight(
  Widget child, {
  TextDirection direction = TextDirection.ltr,
}) {
  return MaterialApp(
    theme: ThemeData.light().copyWith(
      extensions: <ThemeExtension<dynamic>>[
        StudioGlassTheme.fromPalette(StudioPalettes.paperLight),
      ],
    ),
    home: Directionality(
      textDirection: direction,
      child: Scaffold(body: child),
    ),
  );
}

void main() {
  group('StageColorCompareWipe & StageAudioColorStatusBadges', () {
    testWidgets('neutral grade bypasses color filter and wipe handle', (
      WidgetTester tester,
    ) async {
      await tester.pumpWidget(
        _wrapPaperLight(
          const SizedBox(
            width: 300,
            height: 200,
            child: StageColorCompareWipe(
              colorFilter: null,
              compareEnabled: true,
              child: Text('Frame'),
            ),
          ),
        ),
      );
      expect(find.byKey(const ValueKey<String>('stage_color_filter')), findsNothing);
      expect(find.byKey(const ValueKey<String>('stage_compare_wipe_handle')), findsNothing);
    });

    testWidgets('graded split wipe drags within clamped bounds and resets on double tap', (
      WidgetTester tester,
    ) async {
      double fraction = 0.5;
      const StageColorAdjustments graded = StageColorAdjustments(contrast: 1.4, warmth: 1.25);

      await tester.pumpWidget(
        _wrapPaperLight(
          StatefulBuilder(
            builder: (BuildContext _, StateSetter setState) => SizedBox(
              width: 300,
              height: 200,
              child: StageColorCompareWipe(
                colorFilter: graded.toColorFilter(),
                compareEnabled: true,
                splitFraction: fraction,
                onSplitChanged: (double v) => setState(() => fraction = v),
                child: const ColoredBox(color: Colors.blueGrey),
              ),
            ),
          ),
        ),
      );

      expect(find.byKey(const ValueKey<String>('stage_compare_wipe_stack')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('stage_compare_before_label')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('stage_compare_after_label')), findsOneWidget);

      await tester.drag(find.byKey(const ValueKey<String>('stage_compare_wipe_handle')), const Offset(90, 0));
      await tester.pumpAndSettle();
      expect(fraction, greaterThan(0.7));
      expect(fraction, lessThanOrEqualTo(0.95));

      await tester.tap(find.byKey(const ValueKey<String>('stage_compare_wipe_handle')));
      await tester.pump(const Duration(milliseconds: 50));
      await tester.tap(find.byKey(const ValueKey<String>('stage_compare_wipe_handle')));
      await tester.pumpAndSettle();
      expect(fraction, closeTo(0.5, 0.001));
    });

    testWidgets('status badges expose compare toggle only when color grade is active', (
      WidgetTester tester,
    ) async {
      bool toggled = false;
      await tester.pumpWidget(
        _wrapPaperLight(
          StageAudioColorStatusBadges(
            cleanAudioEnabled: false,
            colorAdjustments: StageColorAdjustments.neutral,
            onToggleCompareSplit: () => toggled = true,
          ),
        ),
      );
      expect(find.byKey(const ValueKey<String>('stage_compare_wipe_toggle')), findsNothing);

      await tester.pumpWidget(
        _wrapPaperLight(
          StageAudioColorStatusBadges(
            cleanAudioEnabled: true,
            colorAdjustments: const StageColorAdjustments(saturation: 1.5),
            compareSplitEnabled: false,
            onToggleCompareSplit: () => toggled = true,
          ),
        ),
      );
      await tester.tap(find.byKey(const ValueKey<String>('stage_compare_wipe_toggle')));
      await tester.pump();
      expect(toggled, isTrue);
    });
  });

  group('SafeZonePlatform thirds & narrow stage header parity', () {
    testWidgets('renders 3x3 rule-of-thirds overlay and keeps selector on narrow width', (
      WidgetTester tester,
    ) async {
      await tester.pumpWidget(
        _wrapPaperLight(
          SizedBox(
            width: 300,
            child: Column(
              children: <Widget>[
                ProStageHeaderBar(
                  selectedPreset: kProCaptionPresets.first,
                  aspectRatio: StudioAspectRatio.ratio9x16,
                  activeSafeZone: SafeZonePlatform.thirds,
                  onSelectAspectRatio: (_) {},
                  onSelectSafeZonePlatform: (_) {},
                ),
                const SizedBox(
                  width: 240,
                  height: 160,
                  child: Stack(
                    children: <Widget>[
                      SafeZoneOverlay(platform: SafeZonePlatform.thirds),
                    ],
                  ),
                ),
              ],
            ),
          ),
        ),
      );
      expect(find.byKey(const ValueKey<String>('stage_safe_zone_selector')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('safe_zone_overlay_thirds')), findsOneWidget);
      expect(tester.takeException(), isNull);
    });
  });

  group('WCAG-AA Paper Light contrast, RTL & 120x240-3840x2160 zero-overflow', () {
    test('ensureLightContrast enforces >= 4.5:1 on Paper Light for all top-bar and home accents', () {
      final Color surface = StudioGlassTheme.fromPalette(StudioPalettes.paperLight).windowSurface;
      for (final Color accent in const <Color>[
        Color(0xFF34D399),
        Color(0xFFF97316),
        Color(0xFF10B981),
        Color(0xFF22C55E),
        StudioTokens.accentAmber,
        StudioTokens.accentCyan,
        StudioTokens.accentMint,
      ]) {
        final Color fg = ensureLightContrast(accent, surface);
        expect(
          contrastRatio(fg, surface),
          greaterThanOrEqualTo(4.5),
          reason: 'Accent $accent darkened to $fg must achieve >= 4.5:1 on Paper Light',
        );
      }
    });

    testWidgets('top bar nav, action pills, and segmented control render zero-overflow in RTL at 120x240 and 3840x2160', (
      WidgetTester tester,
    ) async {
      for (final Size viewport in const <Size>[Size(120, 240), Size(3840, 2160)]) {
        await tester.binding.setSurfaceSize(viewport);
        addTearDown(() => tester.binding.setSurfaceSize(null));

        await tester.pumpWidget(
          _wrapPaperLight(
            SingleChildScrollView(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  StudioHomeNavTabs(
                    activeTab: StudioHomeNavTab.projects,
                    onTabSelected: (_) {},
                    compact: viewport.width < 320,
                  ),
                  StudioAiTitlePill(onTap: () {}, compact: viewport.width < 320),
                  StudioHomeActionPills(
                    isMicro: viewport.width < 220,
                    onOpenBrandKits: () {},
                  ),
                  StudioSegmentedControl<int>(
                    compact: true,
                    selected: 0,
                    onChanged: (_) {},
                    items: const <StudioSegmentItem<int>>[
                      StudioSegmentItem<int>(value: 0, label: 'Styles'),
                      StudioSegmentItem<int>(value: 1, label: 'Captions'),
                    ],
                  ),
                ],
              ),
            ),
            direction: TextDirection.rtl,
          ),
        );
        await tester.pump();
        expect(tester.takeException(), isNull, reason: 'Overflow at $viewport');
      }
    });
  });

  group('ProAiWorkspaceHub shared CapStudioEngineService wiring', () {
    testWidgets('forwards provided engineService to ProStudioLabsSheet', (
      WidgetTester tester,
    ) async {
      final CapStudioEngineService sharedEngine = CapStudioEngineService();
      addTearDown(sharedEngine.dispose);

      await tester.pumpWidget(
        _wrapPaperLight(
          SizedBox(
            width: 800,
            height: 600,
            child: ProAiWorkspaceHub(
              initialTab: ProAiHubTab.proLabs,
              engineService: sharedEngine,
            ),
          ),
        ),
      );
      await tester.pump();

      final ProStudioLabsSheet labs =
          tester.widget<ProStudioLabsSheet>(find.byType(ProStudioLabsSheet));
      expect(identical(labs.engine, sharedEngine), isTrue);
    });
  });
}
