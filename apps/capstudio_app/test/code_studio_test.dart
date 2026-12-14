// SPDX-License-Identifier: Apache-2.0

import 'package:capstudio_app/features/code_studio/code_studio_controller.dart';
import 'package:capstudio_app/features/code_studio/code_studio_screen.dart';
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
      'CodeStudioScreen renders with zero overflow at ${size.width.toInt()}x${size.height.toInt()}',
      (WidgetTester tester) async {
        tester.view.physicalSize = size;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        await tester.pumpWidget(
          const MaterialApp(home: CodeStudioScreen()),
        );
        await tester.pumpAndSettle();

        expect(find.byKey(const Key('code_studio_preview_canvas')), findsOneWidget);
        expect(find.byKey(const Key('code_studio_editor_field')), findsOneWidget);
        expect(tester.takeException(), isNull);
      },
    );
  }

  testWidgets(
    'CodeStudioScreen supports instant scrub and 1-click AI code-edit Undo/Redo',
    (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final CodeStudioController controller = CodeStudioController();
      addTearDown(controller.dispose);

      await tester.pumpWidget(
        MaterialApp(home: CodeStudioScreen(controller: controller)),
      );
      await tester.pumpAndSettle();

      // 1. Apply an AI code edit and confirm source mutates.
      final String beforeAi = controller.sourceCode;
      await tester.tap(find.byKey(const Key('code_studio_ai_edit_button')));
      await tester.pumpAndSettle();
      expect(controller.sourceCode, isNot(equals(beforeAi)));
      expect(controller.hasAiUndoAvailable, isTrue);

      // 2. Tap 1-click Undo AI and confirm exact revert.
      await tester.tap(find.byKey(const Key('code_studio_undo_ai_button')));
      await tester.pumpAndSettle();
      expect(controller.sourceCode, equals(beforeAi));
      expect(controller.canRedo, isTrue);

      // 3. Tap Redo and confirm AI edit is restored.
      await tester.tap(find.byKey(const Key('code_studio_redo_button')));
      await tester.pumpAndSettle();
      expect(controller.sourceCode, contains('vignette_glow'));

      // 4. Instant scrub clamping (negative & out-of-range frames clamp safely).
      controller.scrubToFrame(90);
      await tester.pumpAndSettle();
      expect(find.text('Frame 90 / 180'), findsOneWidget);

      controller.scrubToFrame(-25);
      expect(controller.currentFrame, equals(0));
      controller.scrubToFrame(999);
      expect(controller.currentFrame, equals(180));
      expect(tester.takeException(), isNull);
    },
  );
}
