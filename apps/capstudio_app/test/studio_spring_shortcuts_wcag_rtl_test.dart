// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors
//
// Module:     apps/capstudio_app/test/studio_spring_shortcuts_wcag_rtl_test.dart
// Purpose:    Tests for spring physics, R128 loudness card, WCAG-AA contrast, and RTL mirroring.
// Platforms:  Windows, macOS, Linux, Android, iOS, Web
// Invariants: Verifies PaperLight >= 4.5:1 contrast, RTL directional positioning, and overlay guards.
// License:    Apache-2.0 (Zero-GPL; see LICENSE and NOTICE)

import 'dart:math' as math;

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_glass.dart';
import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/spring_motion_physics_section.dart';
import 'package:capstudio_app/features/content_tools/story_studio_screen.dart';
import 'package:capstudio_app/features/content_tools/transitions_gallery_v2_card.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/editor/word_panel/filler_find_replace.dart';
import 'package:capstudio_app/features/studio/loudness_compliance_card.dart';
import 'package:capstudio_app/features/studio/pro_m7_inspector_helpers.dart';
import 'package:capstudio_app/features/studio/stage_compare_wipe.dart';
import 'package:capstudio_app/features/studio/studio_shortcuts.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

double _contrastRatio(Color fg, Color bg) {
  final double l1 = fg.computeLuminance();
  final double l2 = bg.computeLuminance();
  return (math.max(l1, l2) + 0.05) / (math.min(l1, l2) + 0.05);
}

Widget _wrapApp({
  required Widget child,
  StudioPalette? palette,
  TextDirection direction = TextDirection.ltr,
}) {
  final StudioPalette p = palette ?? StudioPalettes.obsidianPro;
  return MaterialApp(
    theme: ThemeData(
      brightness: p.brightness,
      extensions: <ThemeExtension<dynamic>>[StudioGlassTheme.fromPalette(p)],
    ),
    home: Directionality(
      textDirection: direction,
      child: Scaffold(body: child),
    ),
  );
}

void main() {
  group('Spring Motion & Broadcast R128 FFI Widgets', () {
    testWidgets('SpringMotionPhysicsSection evaluates preset & updates readout', (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      addTearDown(engine.dispose);

      await tester.pumpWidget(_wrapApp(
        child: SingleChildScrollView(
          child: TransitionsGalleryV2Card(engine: engine, l10n: CapStudioL10n('en')),
        ),
      ));
      await tester.pumpAndSettle();

      expect(find.byKey(const ValueKey<String>('spring_motion_physics_section')), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey<String>('spring_preset_kinetic_pop')));
      await tester.pumpAndSettle();

      final Text result = tester.widget<Text>(find.byKey(const ValueKey<String>('spring_motion_result_text')));
      expect(result.data, contains('Kinetic Pop'));
      expect(tester.takeException(), isNull);
    });

    testWidgets('LoudnessComplianceCard runs Broadcast R128 Guard cleanly', (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      addTearDown(engine.dispose);

      await tester.pumpWidget(_wrapApp(
        child: SingleChildScrollView(child: LoudnessComplianceCard(engineService: engine)),
      ));
      await tester.pumpAndSettle();

      await tester.tap(find.byKey(const ValueKey<String>('loudness_r128_guard_btn')));
      await tester.pumpAndSettle();

      final Text status = tester.widget<Text>(find.byKey(const ValueKey<String>('loudness_r128_guard_status')));
      expect(status.data, contains('R128 Guard'));
      expect(status.data, contains('-23 LUFS'));
      expect(tester.takeException(), isNull);
    });

    testWidgets('Zero overflow at 120x240 RTL and 3840x2160 4K LTR', (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      addTearDown(engine.dispose);

      for (final ({Size size, TextDirection dir}) cfg in <({Size size, TextDirection dir})>[
        (size: const Size(120, 240), dir: TextDirection.rtl),
        (size: const Size(3840, 2160), dir: TextDirection.ltr),
      ]) {
        tester.view.physicalSize = cfg.size;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        await tester.pumpWidget(_wrapApp(
          direction: cfg.dir,
          child: SingleChildScrollView(
            child: Column(
              children: <Widget>[
                SpringMotionPhysicsSection(engine: engine),
                LoudnessComplianceCard(engineService: engine),
              ],
            ),
          ),
        ));
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull, reason: 'Overflow at ${cfg.size} (${cfg.dir})');
      }
    });
  });

  group('Pro NLE Shortcuts (M Mute, Alt+X Clear Range) & Overlay Guard', () {
    testWidgets('Positive: M and Alt+X fire when overlay is closed', (WidgetTester tester) async {
      int muteCount = 0;
      int clearRangeCount = 0;
      final FocusNode focusNode = FocusNode();
      addTearDown(focusNode.dispose);

      await tester.pumpWidget(_wrapApp(
        child: StudioShortcutHost(
          focusNode: focusNode,
          onTogglePlayPause: () {},
          onShuttleReverse: () {},
          onShuttlePause: () {},
          onShuttleForward: () {},
          onStepBackward: () {},
          onStepForward: () {},
          onUndo: () {},
          onRedo: () {},
          onZoomTimelineToFit: () {},
          onToggleShortcutsOverlay: () {},
          onDismissShortcutsOverlay: () {},
          isShortcutsOverlayOpen: false,
          onToggleMute: () => muteCount++,
          onClearRangeMarkers: () => clearRangeCount++,
          child: const SizedBox.expand(),
        ),
      ));
      await tester.pumpAndSettle();

      await tester.sendKeyEvent(LogicalKeyboardKey.keyM);
      await tester.pump();
      expect(muteCount, 1);

      await tester.sendKeyDownEvent(LogicalKeyboardKey.altLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyX);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.altLeft);
      await tester.pump();
      expect(clearRangeCount, 1);
    });

    testWidgets('Negative: M and Alt+X are blocked when shortcuts overlay is open', (WidgetTester tester) async {
      int muteCount = 0;
      int clearRangeCount = 0;
      final FocusNode focusNode = FocusNode();
      addTearDown(focusNode.dispose);

      await tester.pumpWidget(_wrapApp(
        child: StudioShortcutHost(
          focusNode: focusNode,
          onTogglePlayPause: () {},
          onShuttleReverse: () {},
          onShuttlePause: () {},
          onShuttleForward: () {},
          onStepBackward: () {},
          onStepForward: () {},
          onUndo: () {},
          onRedo: () {},
          onZoomTimelineToFit: () {},
          onToggleShortcutsOverlay: () {},
          onDismissShortcutsOverlay: () {},
          isShortcutsOverlayOpen: true,
          onToggleMute: () => muteCount++,
          onClearRangeMarkers: () => clearRangeCount++,
          child: Stack(
            children: <Widget>[
              const SizedBox.expand(),
              StudioShortcutsOverlay(onClose: () {}),
            ],
          ),
        ),
      ));
      await tester.pumpAndSettle();

      await tester.sendKeyEvent(LogicalKeyboardKey.keyM);
      await tester.sendKeyDownEvent(LogicalKeyboardKey.altLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyX);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.altLeft);
      await tester.pump();

      expect(muteCount, 0);
      expect(clearRangeCount, 0);
      expect(find.text('Mute / Unmute Preview'), findsOneWidget);
      expect(find.text('Set / Jump / Clear In-Out'), findsOneWidget);
      expect(find.text('Toggle Timeline Snap'), findsOneWidget);
      expect(find.text('Toggle Safe Zone Grid'), findsOneWidget);
    });
  });

  group('Shared A11y Semantics, PaperLight WCAG-AA Contrast & RTL Mirroring', () {
    testWidgets('buildProM7Slider exposes semantic formatter callback', (WidgetTester tester) async {
      await tester.pumpWidget(_wrapApp(
        child: Builder(
          builder: (BuildContext ctx) => buildProM7Slider(
            ctx,
            label: 'Feather',
            valueText: '42%',
            value: 0.42,
            min: 0.0,
            max: 1.0,
            key: const Key('test_inspector_slider'),
            onChanged: (_) {},
          ),
        ),
      ));
      await tester.pumpAndSettle();

      final Slider slider = tester.widget<Slider>(find.byKey(const Key('test_inspector_slider')));
      expect(slider.semanticFormatterCallback, isNotNull);
      expect(slider.semanticFormatterCallback!(0.42), '42%');
    });

    testWidgets('PaperLight WCAG-AA (>= 4.5:1) holds on FillerFindReplaceDialog & StoryStudioScreen', (WidgetTester tester) async {
      final StudioPalette paper = StudioPalettes.paperLight;
      // Negative baseline: raw dark StudioTokens.textPrimary fails on PaperLight surface.
      expect(_contrastRatio(StudioTokens.textPrimary, paper.surface), lessThan(1.5));

      final EditorStudioController ctrl = EditorStudioController();
      addTearDown(ctrl.dispose);

      await tester.pumpWidget(_wrapApp(
        palette: paper,
        child: FillerFindReplaceDialog(controller: ctrl),
      ));
      await tester.pumpAndSettle();

      final Text title = tester.widget<Text>(find.text('Ripple Filler Cut & Find/Replace'));
      expect(_contrastRatio(title.style!.color!, paper.surface), greaterThanOrEqualTo(4.5));

      final CapStudioEngineService engine = CapStudioEngineService();
      addTearDown(engine.dispose);
      await tester.pumpWidget(_wrapApp(
        palette: paper,
        child: StoryStudioScreen(engineService: engine),
      ));
      await tester.pumpAndSettle();

      final Text storyTitle = tester.widget<Text>(find.byKey(const Key('story_studio_title')));
      expect(_contrastRatio(storyTitle.style!.color!, paper.surface), greaterThanOrEqualTo(4.5));
    });

    testWidgets('StageCompareWipe mirrors Before/After badges via PositionedDirectional in RTL', (WidgetTester tester) async {
      await tester.pumpWidget(_wrapApp(
        direction: TextDirection.rtl,
        child: const SizedBox(
          width: 320,
          height: 180,
          child: StageColorCompareWipe(
            colorFilter: ColorFilter.mode(Colors.transparent, BlendMode.dst),
            compareEnabled: true,
            splitFraction: 0.5,
            child: ColoredBox(color: Colors.black),
          ),
        ),
      ));
      await tester.pumpAndSettle();

      final Offset beforePos = tester.getTopLeft(find.byKey(const ValueKey<String>('stage_compare_before_label')));
      final Offset afterPos = tester.getTopLeft(find.byKey(const ValueKey<String>('stage_compare_after_label')));
      // In RTL, start (Before) is on the right side and end (After) is on the left side.
      expect(beforePos.dx, greaterThan(afterPos.dx));
    });
  });
}
