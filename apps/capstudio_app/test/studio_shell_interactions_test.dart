// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors
//
// Module:     apps/capstudio_app/test/studio_shell_interactions_test.dart
// Purpose:    Widget tests for studio shell splitters, safe zones, snap guides, and shortcuts.
// Platforms:  Windows, macOS, Linux, Android, iOS, Web
// Invariants: Verifies pan gestures, safe-zone silhouettes, and desktop NLE shortcut dispatch.
// License:    Apache-2.0 (Zero-GPL; see LICENSE and NOTICE)

// =============================================================================
// CapStudio — Pro Studio NLE Interactions Test Suite (Milestone 6 Wave 3)
// Module:      apps/capstudio_app/test/studio_shell_interactions_test.dart
// Purpose:     Verifies resizable vertical & horizontal splitters with cursors,
//              all 5 SafeZonePlatform silhouettes, magnetic center snap guides,
//              and desktop keyboard shortcuts (Space, J/K/L, Arrows, Undo/Redo,
//              Shift+Z timeline fit, and '?' Liquid Glass overlay).
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <500 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/studio/caption_style_cards.dart';
import 'package:capstudio_app/features/studio/pro_studio_shell.dart';
import 'package:capstudio_app/features/studio/pro_studio_stage.dart';
import 'package:capstudio_app/features/studio/safe_zone_overlay.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  void setDesktopViewport(WidgetTester tester) {
    tester.view.physicalSize = const Size(1440, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);
  }

  group('Resizable Draggable Splitters', () {
    testWidgets('vertical & horizontal splitters resize panes, clamp bounds, and expose resize cursors',
        (WidgetTester tester) async {
      setDesktopViewport(tester);

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: ProStudioWorkspace(
              initialTab: ProInspectorTab.styles,
              onTabChanged: (_) {},
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      final Finder vSplitter = find.byKey(const ValueKey<String>('studio_vertical_splitter'));
      final Finder hSplitter = find.byKey(const ValueKey<String>('studio_horizontal_splitter'));
      final Finder inspectorPane = find.byKey(const ValueKey<String>('studio_inspector_pane'));
      final Finder timelineDock = find.byKey(const ValueKey<String>('studio_timeline_dock'));

      expect(vSplitter, findsOneWidget);
      expect(hSplitter, findsOneWidget);

      // Verify cursor feedback on both splitters
      final MouseRegion vRegion = tester.widget<MouseRegion>(
        find.descendant(of: vSplitter, matching: find.byType(MouseRegion)).first,
      );
      final MouseRegion hRegion = tester.widget<MouseRegion>(
        find.descendant(of: hSplitter, matching: find.byType(MouseRegion)).first,
      );
      expect(vRegion.cursor, equals(SystemMouseCursors.resizeColumn));
      expect(hRegion.cursor, equals(SystemMouseCursors.resizeRow));

      // Drag vertical splitter right -> inspector widens
      final double initialInspectorW = tester.getSize(inspectorPane).width;
      await tester.drag(vSplitter, const Offset(80, 0));
      await tester.pumpAndSettle();
      expect(tester.getSize(inspectorPane).width, greaterThan(initialInspectorW + 40));

      // Drag vertical splitter far left -> clamps to min bound (>= 240)
      await tester.drag(vSplitter, const Offset(-600, 0));
      await tester.pumpAndSettle();
      expect(tester.getSize(inspectorPane).width, closeTo(240.0, 2.0));

      // Drag horizontal splitter upward -> timeline dock grows taller
      final double initialTimelineH = tester.getSize(timelineDock).height;
      await tester.drag(hSplitter, const Offset(0, -70));
      await tester.pumpAndSettle();
      expect(tester.getSize(timelineDock).height, greaterThan(initialTimelineH + 40));

      // Drag horizontal splitter far downward -> clamps to min height
      await tester.drag(hSplitter, const Offset(0, 400));
      await tester.pumpAndSettle();
      expect(tester.getSize(timelineDock).height, lessThanOrEqualTo(initialTimelineH));
    });
  });

  group('5-Platform Safe-Zone Silhouettes & Magnetic Center Snap', () {
    test('applyMagneticCenterSnap snaps within threshold and releases outside threshold', () {
      final MagneticSnapResult snapped = applyMagneticCenterSnap(rawX: 0.52, rawY: 0.48);
      expect(snapped.snappedX, isTrue);
      expect(snapped.snappedY, isTrue);
      expect(snapped.x, equals(0.5));
      expect(snapped.y, equals(0.5));

      final MagneticSnapResult free = applyMagneticCenterSnap(rawX: 0.30, rawY: 0.78);
      expect(free.snappedX, isFalse);
      expect(free.snappedY, isFalse);
      expect(free.x, equals(0.30));
      expect(free.y, equals(0.78));
    });

    testWidgets('all 5 SafeZonePlatform silhouettes toggle cleanly from stage toolbar',
        (WidgetTester tester) async {
      setDesktopViewport(tester);

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: ProStudioWorkspace(
              initialTab: ProInspectorTab.styles,
              onTabChanged: (_) {},
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      // Default is TikTok
      expect(find.byKey(const ValueKey<String>('safe_zone_overlay_tiktok')), findsOneWidget);

      for (final SafeZonePlatform platform in SafeZonePlatform.values) {
        await tester.tap(find.byKey(const ValueKey<String>('stage_safe_zone_selector')));
        await tester.pumpAndSettle();
        await tester.tap(find.byKey(ValueKey<String>('safe_zone_menu_${platform.name}')));
        await tester.pumpAndSettle();

        expect(find.byKey(ValueKey<String>('safe_zone_overlay_${platform.name}')), findsOneWidget);
        expect(find.text('Safe: ${platform.label}'), findsOneWidget);
      }
    });

    testWidgets('magnetic center snap guides activate during caption drag near center',
        (WidgetTester tester) async {
      setDesktopViewport(tester);
      final EditorStudioController controller = EditorStudioController();
      addTearDown(controller.dispose);

      double captionX = 0.5;
      double captionY = 0.52;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: StatefulBuilder(
              builder: (BuildContext _, StateSetter setState) {
                return ProStudioPreviewStage(
                  controller: controller,
                  selectedPreset: kProCaptionPresets.first,
                  aspectRatio: StudioAspectRatio.ratio9x16,
                  safeZonePlatform: SafeZonePlatform.smpte,
                  isPlaying: false,
                  captionVerticalPosition: captionY,
                  captionHorizontalPosition: captionX,
                  onCaptionPositionChanged: (double y) => setState(() => captionY = y),
                  onCaptionHorizontalPositionChanged: (double x) => setState(() => captionX = x),
                  onSelectAspectRatio: (_) {},
                  onSelectSafeZonePlatform: (_) {},
                  onTogglePlay: () {},
                );
              },
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      final Finder dragTarget = find.byKey(const ValueKey<String>('stage_caption_drag_target'));
      final Offset center = tester.getCenter(dragTarget);

      // Hold drag active near center so magnetic guides render
      final TestGesture gesture = await tester.startGesture(center);
      await tester.pump();
      await gesture.moveBy(const Offset(0, 40));
      await tester.pump();
      await gesture.moveBy(const Offset(0, -40));
      await tester.pump();

      expect(find.byKey(const ValueKey<String>('stage_snap_guide_vertical')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('stage_snap_guide_horizontal')), findsOneWidget);
      expect(captionX, equals(0.5));
      expect(captionY, equals(0.5));

      // Release drag -> guides disappear
      await gesture.up();
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('stage_snap_guide_vertical')), findsNothing);
      expect(find.byKey(const ValueKey<String>('stage_snap_guide_horizontal')), findsNothing);
    });
  });

  group('Desktop Keyboard Shortcut Engine & ? Overlay', () {
    testWidgets('Space, J/K/L shuttle, Arrow step, Ctrl+Z/Y Undo/Redo, Shift+Z fit, and ? overlay work',
        (WidgetTester tester) async {
      setDesktopViewport(tester);
      final EditorStudioController controller = EditorStudioController();
      addTearDown(controller.dispose);

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: ProStudioWorkspace(
              initialTab: ProInspectorTab.styles,
              onTabChanged: (_) {},
              controller: controller,
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      // 1. Space toggles Play / Pause
      final int initialMs = controller.playheadMs;
      await tester.sendKeyEvent(LogicalKeyboardKey.space);
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 50));
      await tester.pump(const Duration(milliseconds: 300));
      expect(controller.playheadMs, greaterThan(initialMs));

      // Space again pauses
      await tester.sendKeyEvent(LogicalKeyboardKey.space);
      await tester.pumpAndSettle();
      final int afterPauseMs = controller.playheadMs;
      await tester.pump(const Duration(milliseconds: 200));
      expect(controller.playheadMs, equals(afterPauseMs));

      // 2. Arrow Right / Left step forward & backward
      await tester.sendKeyEvent(LogicalKeyboardKey.arrowRight);
      await tester.pumpAndSettle();
      expect(controller.playheadMs, equals(afterPauseMs + 100));

      await tester.sendKeyEvent(LogicalKeyboardKey.arrowLeft);
      await tester.pumpAndSettle();
      expect(controller.playheadMs, equals(afterPauseMs));

      // 3. J (Shuttle Reverse), K (Pause), L (Shuttle Forward)
      controller.setPlayheadMs(1500);
      await tester.pump();
      await tester.sendKeyEvent(LogicalKeyboardKey.keyJ);
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 50));
      await tester.pump(const Duration(milliseconds: 300));
      expect(controller.playheadMs, lessThan(1500));
      expect(find.byKey(const ValueKey<String>('stage_shuttle_badge')), findsOneWidget);

      // K pauses shuttle
      await tester.sendKeyEvent(LogicalKeyboardKey.keyK);
      await tester.pumpAndSettle();
      final int kPausedMs = controller.playheadMs;
      await tester.pump(const Duration(milliseconds: 200));
      expect(controller.playheadMs, equals(kPausedMs));

      // L starts forward shuttle; second L accelerates to 2x
      await tester.sendKeyEvent(LogicalKeyboardKey.keyL);
      await tester.pump();
      await tester.sendKeyEvent(LogicalKeyboardKey.keyL);
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 50));
      await tester.pump(const Duration(milliseconds: 200));
      expect(controller.playheadMs, greaterThan(kPausedMs));
      expect(find.text('2×'), findsOneWidget);

      // K pauses cleanly before Undo/Redo
      await tester.sendKeyEvent(LogicalKeyboardKey.keyK);
      await tester.pumpAndSettle();

      // 4. Ctrl+Z (Undo) & Ctrl+Y / Shift+Ctrl+Z (Redo)
      final int wordCountBefore = controller.words.length;
      controller.deleteWord(controller.words.first.id);
      await tester.pumpAndSettle();
      expect(controller.words.length, equals(wordCountBefore - 1));

      await tester.sendKeyDownEvent(LogicalKeyboardKey.controlLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyZ);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.controlLeft);
      await tester.pumpAndSettle();
      expect(controller.words.length, equals(wordCountBefore));

      await tester.sendKeyDownEvent(LogicalKeyboardKey.controlLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyY);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.controlLeft);
      await tester.pumpAndSettle();
      expect(controller.words.length, equals(wordCountBefore - 1));

      // Undo again then test Shift+Ctrl+Z redo
      await tester.sendKeyDownEvent(LogicalKeyboardKey.controlLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyZ);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.controlLeft);
      await tester.pumpAndSettle();
      expect(controller.words.length, equals(wordCountBefore));

      await tester.sendKeyDownEvent(LogicalKeyboardKey.controlLeft);
      await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyZ);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.controlLeft);
      await tester.pumpAndSettle();
      expect(controller.words.length, equals(wordCountBefore - 1));

      // 5. Shift+Z zooms timeline back to fit (1.0x)
      await tester.tap(find.byKey(const ValueKey<String>('timeline_zoom_in_btn')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey<String>('timeline_zoom_in_btn')));
      await tester.pumpAndSettle();
      expect(find.text('2.0×'), findsOneWidget);

      await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyZ);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
      await tester.pumpAndSettle();
      expect(find.text('1.0×'), findsOneWidget);

      // 6. '?' toggles Liquid Glass Keyboard Shortcuts overlay
      expect(find.byKey(const ValueKey<String>('studio_shortcuts_overlay')), findsNothing);
      await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.slash);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('studio_shortcuts_overlay')), findsOneWidget);
      expect(find.text('Keyboard Shortcuts'), findsOneWidget);

      // Pressing Escape dismisses overlay
      await tester.sendKeyEvent(LogicalKeyboardKey.escape);
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('studio_shortcuts_overlay')), findsNothing);
    });
  });
}
