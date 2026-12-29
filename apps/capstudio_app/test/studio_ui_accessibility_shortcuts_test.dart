// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;

import 'package:capstudio_app/core/theme/studio_glass.dart';
import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/ai_studio/ai_studio_screen.dart';
import 'package:capstudio_app/features/diagnostics/studio_logs_panel.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/studio/caption_style_actions_bar.dart';
import 'package:capstudio_app/features/studio/pro_studio_shell.dart';
import 'package:capstudio_app/features/studio/studio_shortcuts.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

double _contrastRatio(Color fg, Color bg) {
  final double l1 = fg.computeLuminance();
  final double l2 = bg.computeLuminance();
  return (math.max(l1, l2) + 0.05) / (math.min(l1, l2) + 0.05);
}

Color _compositeOver(Color fg, Color bg) {
  final double a = fg.a;
  return Color.from(
    alpha: 1.0,
    red: fg.r * a + bg.r * (1.0 - a),
    green: fg.g * a + bg.g * (1.0 - a),
    blue: fg.b * a + bg.b * (1.0 - a),
  );
}

void main() {
  void setViewport(WidgetTester tester, Size size) {
    tester.view.physicalSize = size;
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);
  }

  group('WCAG-AA Contrast & Adaptive Liquid Glass', () {
    test('all 6 studio palettes clear WCAG-AA 4.5:1 for muted/secondary/primary text', () {
      for (final StudioPalette palette in StudioPalettes.all) {
        final StudioGlassTheme glass = StudioGlassTheme.fromPalette(palette);
        final Color cardOpaque = _compositeOver(glass.cardSurface, glass.canvasBackground);
        final Color sheenTop = glass.liquidSheen != null
            ? _compositeOver(glass.liquidSheen!.colors.first, cardOpaque)
            : cardOpaque;

        expect(_contrastRatio(glass.textPrimary, cardOpaque), greaterThanOrEqualTo(4.5),
            reason: '${palette.name} textPrimary failed WCAG-AA');
        expect(_contrastRatio(glass.textSecondary, cardOpaque), greaterThanOrEqualTo(4.5),
            reason: '${palette.name} textSecondary failed WCAG-AA');
        expect(_contrastRatio(glass.textMuted, cardOpaque), greaterThanOrEqualTo(4.5),
            reason: '${palette.name} textMuted failed WCAG-AA on cardSurface');
        expect(_contrastRatio(glass.textMuted, sheenTop), greaterThanOrEqualTo(4.5),
            reason: '${palette.name} textMuted failed WCAG-AA on sheen top-left');
      }

      final Color darkCard = _compositeOver(StudioTokens.cardBg, const Color(0xFF0A0A0D));
      expect(_contrastRatio(StudioTokens.textMuted, darkCard), greaterThanOrEqualTo(4.5));
      expect(_contrastRatio(StudioTokens.accentBlue, darkCard), greaterThanOrEqualTo(4.5));
    });

    testWidgets('StudioGlassPanel strips BackdropFilter in high-contrast mode and disabled chip blocks taps',
        (WidgetTester tester) async {
      int taps = 0;
      await tester.pumpWidget(
        MaterialApp(
          theme: buildStudioThemeData(StudioPalettes.obsidianPro),
          home: MediaQuery(
            data: const MediaQueryData(highContrast: true),
            child: Scaffold(
              body: StudioGlassPanel(
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: <Widget>[
                    StudioGlassActionChip(
                      key: const ValueKey<String>('disabled_glass_chip'),
                      icon: Icons.bolt_rounded,
                      label: 'Disabled',
                      enabled: false,
                      onTap: () => taps++,
                    ),
                    StudioBadgePill(label: 'Ready', accent: StudioTokens.accentBlue),
                  ],
                ),
              ),
            ),
          ),
        ),
      );

      expect(find.byType(BackdropFilter), findsNothing);
      await tester.tap(find.byKey(const ValueKey<String>('disabled_glass_chip')));
      await tester.pump();
      expect(taps, equals(0));
    });
  });

  group('Pro NLE Shortcuts, Stateful In/Out Range & Timeline Controls', () {
    testWidgets('Shift+Arrow steps +-1000ms, +/- zooms, Fit/Snap work, and I/O renders range overlay',
        (WidgetTester tester) async {
      setViewport(tester, const Size(1280, 720));
      final EditorStudioController controller = EditorStudioController();
      addTearDown(controller.dispose);
      controller.setPlayheadMs(500);

      await tester.pumpWidget(
        MaterialApp(
          theme: buildStudioThemeData(StudioPalettes.obsidianPro),
          home: Scaffold(
            body: ProStudioWorkspace(
              initialTab: ProInspectorTab.styles,
              controller: controller,
              onTabChanged: (_) {},
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      // Shift+ArrowRight must step +1000ms (not +1ms).
      await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.arrowRight);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
      await tester.pump();
      expect(controller.playheadMs, equals(1500));

      // Shift+ArrowLeft steps back -1000ms.
      await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.arrowLeft);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
      await tester.pump();
      expect(controller.playheadMs, equals(500));

      // '+' zooms in and Fit resets to 1.0x.
      await tester.sendKeyEvent(LogicalKeyboardKey.equal);
      await tester.pump();
      expect(find.text('1.5×'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey<String>('timeline_zoom_fit_btn')));
      await tester.pump();
      expect(find.text('1.0×'), findsOneWidget);

      // 'I' and 'O' render stateful timeline_io_range_overlay and Clear I/O removes it.
      expect(find.byKey(const ValueKey<String>('timeline_io_range_overlay')), findsNothing);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyI);
      await tester.pump();
      controller.setPlayheadMs(1600);
      await tester.pump();
      await tester.sendKeyEvent(LogicalKeyboardKey.keyO);
      await tester.pump();
      expect(find.byKey(const ValueKey<String>('timeline_io_range_overlay')), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey<String>('timeline_clear_io_btn')));
      await tester.pump();
      expect(find.byKey(const ValueKey<String>('timeline_io_range_overlay')), findsNothing);

      // Snap toggle chip exists and responds cleanly.
      expect(find.byKey(const ValueKey<String>('timeline_snap_toggle_btn')), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey<String>('timeline_snap_toggle_btn')));
      await tester.pump();
    });

    testWidgets('B/C/Backspace/G/+/- shortcuts fire and TextField focus blocks Undo/Redo/Edit hijacking',
        (WidgetTester tester) async {
      final FocusNode focusNode = FocusNode();
      addTearDown(focusNode.dispose);
      final List<String> events = <String>[];

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: StudioShortcutHost(
              focusNode: focusNode,
              onTogglePlayPause: () {},
              onShuttleReverse: () {},
              onShuttlePause: () {},
              onShuttleForward: () {},
              onStepBackward: () {},
              onStepForward: () {},
              onUndo: () => events.add('undo'),
              onRedo: () => events.add('redo'),
              onZoomTimelineToFit: () {},
              onZoomTimelineIn: () => events.add('zoom_in'),
              onZoomTimelineOut: () => events.add('zoom_out'),
              onToggleSnap: () => events.add('snap'),
              onSplitAtPlayhead: () => events.add('split'),
              onRippleDelete: () => events.add('ripple'),
              onToggleShortcutsOverlay: () {},
              onDismissShortcutsOverlay: () {},
              isShortcutsOverlayOpen: false,
              child: const Column(
                children: <Widget>[
                  Text('Canvas'),
                  TextField(key: ValueKey<String>('shortcut_guard_input')),
                ],
              ),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      for (final LogicalKeyboardKey k in <LogicalKeyboardKey>[
        LogicalKeyboardKey.keyB,
        LogicalKeyboardKey.keyC,
        LogicalKeyboardKey.backspace,
        LogicalKeyboardKey.equal,
        LogicalKeyboardKey.minus,
        LogicalKeyboardKey.keyG,
      ]) {
        await tester.sendKeyEvent(k);
      }
      await tester.pump();
      expect(events, equals(<String>['split', 'split', 'ripple', 'zoom_in', 'zoom_out', 'snap']));

      // Negative test: typing in TextField must block Ctrl+Z, B, G, Backspace.
      events.clear();
      await tester.tap(find.byKey(const ValueKey<String>('shortcut_guard_input')));
      await tester.pump();
      await tester.sendKeyDownEvent(LogicalKeyboardKey.controlLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyZ);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.controlLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyB);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyG);
      await tester.sendKeyEvent(LogicalKeyboardKey.backspace);
      await tester.pump();
      expect(events, isEmpty);
    });
  });

  group('Responsive 120x240-3840x2160 & RTL Zero-Overflow', () {
    testWidgets('AI Studio (120x240 & 4K), micro-screen Brand Kits dialog, and RTL Logs Panel do not overflow',
        (WidgetTester tester) async {
      for (final Size size in const <Size>[Size(120, 240), Size(3840, 2160)]) {
        setViewport(tester, size);
        await tester.pumpWidget(const MaterialApp(home: AiStudioScreen()));
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull, reason: 'AiStudioScreen overflowed at $size');
      }

      setViewport(tester, const Size(120, 240));
      await tester.pumpWidget(
        MaterialApp(
          home: Builder(
            builder: (BuildContext ctx) => Scaffold(
              body: ElevatedButton(
                key: const ValueKey<String>('open_brand_kits_test_btn'),
                onPressed: () => showBrandKitsQuickDialog(ctx),
                child: const Text('Open'),
              ),
            ),
          ),
        ),
      );
      await tester.tap(find.byKey(const ValueKey<String>('open_brand_kits_test_btn')));
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull);

      await tester.pumpWidget(
        const MaterialApp(
          home: Directionality(
            textDirection: TextDirection.rtl,
            child: Scaffold(body: StudioLogsPanel()),
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull);
    });
  });
}
