// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/features/ai_studio/ai_studio_controller.dart';
import 'package:capstudio_app/features/ai_studio/ai_studio_screen.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  const viewports = <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1920, 1080),
    Size(3840, 2160),
  ];

  for (final size in viewports) {
    testWidgets(
      'AiStudioScreen renders with zero overflow at ${size.width.toInt()}x${size.height.toInt()}',
      (WidgetTester tester) async {
        tester.view.physicalSize = size;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        await tester.pumpWidget(
          const MaterialApp(home: AiStudioScreen()),
        );
        await tester.pumpAndSettle();

        expect(find.text('AI Studio'), findsOneWidget);
        expect(tester.takeException(), isNull);
      },
    );
  }

  testWidgets(
    'AiStudioScreen validates BYOK/Ollama loopback, previews dry-run diff, and performs 1-click Undo AI Turn',
    (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final controller = AiStudioController();
      addTearDown(controller.dispose);

      await tester.pumpWidget(
        MaterialApp(home: AiStudioScreen(controller: controller)),
      );
      await tester.pumpAndSettle();

      // Negative 1: BYOK without API key must fail validation and not mutate timeline.
      await tester.tap(find.byKey(const Key('ai_provider_chip_openRouterByok')));
      await tester.pumpAndSettle();
      await tester.enterText(
        find.byKey(const Key('ai_studio_prompt_field')),
        'Add kinetic captions',
      );
      await tester.tap(find.byKey(const Key('ai_studio_dry_run_btn')));
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('ai_studio_config_error')), findsOneWidget);
      expect(controller.pendingProposal, isNull);
      expect(controller.timelineRevision, 1);

      // Negative 2: Local Ollama with remote non-loopback host must be rejected.
      await tester.tap(find.byKey(const Key('ai_provider_chip_localOllama')));
      await tester.pumpAndSettle();
      await tester.enterText(
        find.byKey(const Key('ai_ollama_endpoint_field')),
        'https://remote.example.com:11434',
      );
      await tester.tap(find.byKey(const Key('ai_studio_dry_run_btn')));
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('ai_studio_config_error')), findsOneWidget);
      expect(controller.pendingProposal, isNull);
      expect(controller.timelineRevision, 1);

      // Positive 1: OpenRouter :free stages a dry-run diff without mutating timeline yet.
      await tester.tap(find.byKey(const Key('ai_provider_chip_openRouterFree')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const Key('ai_studio_dry_run_btn')));
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('ai_studio_diff_card')), findsOneWidget);
      expect(controller.pendingProposal, isNotNull);
      expect(controller.timelineRevision, 1);

      // Positive 2: Applying staged diff increments revision; 1-click Undo reverts atomically.
      await tester.tap(find.byKey(const Key('ai_studio_apply_btn')));
      await tester.pumpAndSettle();
      expect(controller.timelineRevision, 2);
      expect(controller.canUndo, isTrue);

      await tester.tap(find.byKey(const Key('ai_studio_undo_btn')));
      await tester.pumpAndSettle();
      expect(controller.timelineRevision, 1);
      expect(controller.canRedo, isTrue);

      await tester.tap(find.byKey(const Key('ai_studio_redo_btn')));
      await tester.pumpAndSettle();
      expect(controller.timelineRevision, 2);
      expect(tester.takeException(), isNull);
    },
  );
}
