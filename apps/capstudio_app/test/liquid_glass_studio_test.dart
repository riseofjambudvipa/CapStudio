// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Liquid Glass & Interactive Pro NLE Widget Test Suite
// Module:      apps/capstudio_app/test/liquid_glass_studio_test.dart
// Purpose:     Verifies BackdropFilter Liquid Glass primitives, live stage
//              playback ticker, karaoke emoji bounce, 4 aspect ratios, vertical
//              caption drag, 4-track timeline zoom/scrub/waveform/split/delete,
//              home dashboard quick-launch, and 5-viewport zero-overflow QA.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:capstudio_app/core/theme/studio_glass.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/studio/caption_style_cards.dart';
import 'package:capstudio_app/features/studio/pro_studio_shell.dart';
import 'package:capstudio_app/features/studio/pro_studio_stage.dart';
import 'package:capstudio_app/features/studio/pro_studio_timeline.dart';
import 'package:capstudio_app/features/studio/studio_home_dashboard.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('Liquid Glass Primitives', () {
    testWidgets('StudioGlassPanel renders BackdropFilter and segmented control switches value',
        (WidgetTester tester) async {
      String selected = 'a';
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: StatefulBuilder(
              builder: (BuildContext _, StateSetter setState) {
                return StudioGlassPanel(
                  radius: 20,
                  child: StudioSegmentedControl<String>(
                    selected: selected,
                    onChanged: (String v) => setState(() => selected = v),
                    items: const <StudioSegmentItem<String>>[
                      StudioSegmentItem<String>(value: 'a', label: 'Alpha'),
                      StudioSegmentItem<String>(value: 'b', label: 'Beta'),
                    ],
                  ),
                );
              },
            ),
          ),
        ),
      );

      expect(find.byType(BackdropFilter), findsOneWidget);
      await tester.tap(find.text('Beta'));
      await tester.pumpAndSettle();
      expect(selected, equals('b'));
    });
  });

  group('Interactive Live Stage', () {
    testWidgets('play/pause ticker advances playhead, updates emoji, switches aspect ratios, and drags caption',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final EditorStudioController controller = EditorStudioController();
      addTearDown(controller.dispose);

      StudioAspectRatio ratio = StudioAspectRatio.ratio9x16;
      bool isPlaying = false;
      bool showSafeZone = true;
      double captionY = 0.78;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: StatefulBuilder(
              builder: (BuildContext _, StateSetter setState) {
                return AnimatedBuilder(
                  animation: controller,
                  builder: (BuildContext _, Widget? _) {
                    return ProStudioPreviewStage(
                      controller: controller,
                      selectedPreset: kProCaptionPresets.first,
                      aspectRatio: ratio,
                      showSafeZone: showSafeZone,
                      isPlaying: isPlaying,
                      captionVerticalPosition: captionY,
                      onCaptionPositionChanged: (double y) =>
                          setState(() => captionY = y),
                      onSelectAspectRatio: (StudioAspectRatio r) =>
                          setState(() => ratio = r),
                      onToggleSafeZone: () =>
                          setState(() => showSafeZone = !showSafeZone),
                      onTogglePlay: () =>
                          setState(() => isPlaying = !isPlaying),
                    );
                  },
                );
              },
            ),
          ),
        ),
      );

      final int startMs = controller.playheadMs;
      expect(find.byKey(const ValueKey<String>('stage_active_emoji')), findsOneWidget);

      // Start playback ticker and advance frames
      await tester.tap(find.byKey(const ValueKey<String>('stage_play_pause_btn')));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 50));
      await tester.pump(const Duration(milliseconds: 450));
      expect(controller.playheadMs, greaterThan(startMs));

      // Pause playback cleanly
      await tester.tap(find.byKey(const ValueKey<String>('stage_play_pause_btn')));
      await tester.pumpAndSettle();
      final int pausedMs = controller.playheadMs;
      await tester.pump(const Duration(milliseconds: 250));
      expect(controller.playheadMs, equals(pausedMs));

      // Switch aspect ratios: 16:9, 1:1, 4:5
      for (final StudioAspectRatio next in <StudioAspectRatio>[
        StudioAspectRatio.ratio16x9,
        StudioAspectRatio.ratio1x1,
        StudioAspectRatio.ratio4x5,
      ]) {
        await tester.tap(find.text(next.label));
        await tester.pumpAndSettle();
        expect(ratio, equals(next));
        expect(find.text(next.resolution), findsOneWidget);
      }

      // Drag caption vertically upward
      final double beforeY = captionY;
      await tester.drag(
        find.byKey(const ValueKey<String>('stage_caption_drag_target')),
        const Offset(0, -80),
      );
      await tester.pumpAndSettle();
      expect(captionY, lessThan(beforeY));
    });
  });

  group('Interactive 4-Track Timeline', () {
    testWidgets('supports zoom, scrubbing, audio waveform, clip selection, Split, and Delete',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final EditorStudioController controller = EditorStudioController();
      addTearDown(controller.dispose);

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Center(
              child: AnimatedBuilder(
                animation: controller,
                builder: (BuildContext _, Widget? _) {
                  return ProStudioTimelineDock(
                    controller: controller,
                    onScrub: controller.setPlayheadMs,
                  );
                },
              ),
            ),
          ),
        ),
      );

      expect(find.byKey(const ValueKey<String>('timeline_audio_waveform')), findsOneWidget);
      expect(find.text('1.0×'), findsOneWidget);

      // Scrub ruler at 1.0x zoom (fully visible in viewport)
      final Finder ruler = find.byKey(const ValueKey<String>('timeline_scrub_ruler'));
      final Rect rulerRect = tester.getRect(ruler);
      await tester.tapAt(Offset(rulerRect.left + rulerRect.width * 0.75, rulerRect.center.dy));
      await tester.pumpAndSettle();
      expect(controller.playheadMs, greaterThan(1500));

      // Zoom in twice -> 2.0x
      await tester.tap(find.byKey(const ValueKey<String>('timeline_zoom_in_btn')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey<String>('timeline_zoom_in_btn')));
      await tester.pumpAndSettle();
      expect(find.text('2.0×'), findsOneWidget);

      // Select clip w2 and Split it
      final int initialCount = controller.words.length;
      await tester.tap(find.byKey(const ValueKey<String>('timeline_word_clip_w2')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey<String>('timeline_split_btn')));
      await tester.pumpAndSettle();
      expect(controller.words.length, equals(initialCount + 1));

      // Delete selected clip
      await tester.tap(find.byKey(const ValueKey<String>('timeline_delete_btn')));
      await tester.pumpAndSettle();
      expect(controller.words.length, equals(initialCount));
      expect(controller.canUndo, isTrue);
    });
  });

  group('Home Dashboard Quick Launch & 5-Viewport Zero-Overflow Matrix', () {
    testWidgets('StudioHomeDashboard dispatches all 7 quick-launch actions',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final List<StudioHomeAction> fired = <StudioHomeAction>[];
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: StudioHomeDashboard(onAction: fired.add),
          ),
        ),
      );

      expect(StudioHomeAction.values.length, equals(7));
      for (final StudioHomeAction action in StudioHomeAction.values) {
        final Finder tile = find.byKey(ValueKey<String>('home_action_${action.name}'));
        await tester.ensureVisible(tile);
        await tester.tap(tile);
        await tester.pumpAndSettle();
      }
      expect(fired, equals(StudioHomeAction.values));
    });

    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(1920, 1080),
      Size(3840, 2160),
    ];

    for (final Size vp in viewports) {
      testWidgets(
        'ProStudioWorkspace & StudioHomeDashboard have zero RenderFlex overflow at ${vp.width.toInt()}x${vp.height.toInt()}',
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
                  body: StudioHomeDashboard(onAction: (_) {}),
                ),
              ),
            );
            await tester.pumpAndSettle();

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
