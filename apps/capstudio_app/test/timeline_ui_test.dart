// SPDX-License-Identifier: Apache-2.0

import 'package:capstudio_app/features/timeline/timeline_controller.dart';
import 'package:capstudio_app/features/timeline/timeline_screen.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  for (final Size size in const <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1920, 1080),
    Size(3840, 2160),
  ]) {
    testWidgets(
      'TimelineStudioScreen renders with zero overflow at ${size.width.toInt()}x${size.height.toInt()}',
      (WidgetTester tester) async {
        tester.view.physicalSize = size;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        await tester.pumpWidget(
          const MaterialApp(home: TimelineStudioScreen()),
        );
        await tester.pumpAndSettle();

        expect(
          find.byKey(const Key('timeline_playhead_repaint_boundary')),
          findsOneWidget,
        );
        expect(
          find.byKey(const Key('timeline_caption_preview_card')),
          findsOneWidget,
        );
        expect(tester.takeException(), isNull);
      },
    );
  }

  testWidgets(
    'TimelineStudioScreen scrubs 120fps playhead, clamps zoom, and switches caption SFX preset',
    (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final TimelineUiController controller = TimelineUiController();
      addTearDown(controller.dispose);

      await tester.pumpWidget(
        MaterialApp(home: TimelineStudioScreen(controller: controller)),
      );
      await tester.pumpAndSettle();

      // 1. Scrub playhead and verify clamping bounds.
      controller.scrubPlayhead(0.75);
      await tester.pumpAndSettle();
      expect(find.text('75% · 1.0x'), findsOneWidget);

      controller.scrubPlayhead(-0.4);
      expect(controller.playheadPosition.value, equals(0.0));
      controller.scrubPlayhead(2.5);
      expect(controller.playheadPosition.value, equals(1.0));

      // 2. Switch Captiono caption style preset in gallery.
      await tester.tap(find.byKey(const Key('caption_style_editorial-typewriter')));
      await tester.pumpAndSettle();
      expect(find.text('Editorial Typewriter · Keystroke SFX'), findsOneWidget);

      // 3. Toggle playback and clamp zoom range.
      await tester.tap(find.byKey(const Key('timeline_play_button')));
      await tester.pumpAndSettle();
      expect(controller.isPlaying, isTrue);

      controller.setZoom(10.0);
      expect(controller.zoom, equals(4.0));
      controller.setZoom(0.01);
      expect(controller.zoom, equals(0.5));
      expect(tester.takeException(), isNull);
    },
  );
}
