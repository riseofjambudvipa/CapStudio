// SPDX-License-Identifier: Apache-2.0

import 'package:capstudio_app/features/autopilot/autopilot_controller.dart';
import 'package:capstudio_app/features/autopilot/autopilot_screen.dart';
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
      'AutopilotDashboardScreen renders with zero overflow at ${size.width.toInt()}x${size.height.toInt()}',
      (WidgetTester tester) async {
        tester.view.physicalSize = size;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        await tester.pumpWidget(
          const MaterialApp(home: AutopilotDashboardScreen()),
        );
        await tester.pumpAndSettle();

        expect(
          find.byKey(const Key('autopilot_connectors_card')),
          findsOneWidget,
        );
        expect(find.byKey(const Key('autopilot_job_job-1')), findsOneWidget);
        expect(tester.takeException(), isNull);
      },
    );
  }

  testWidgets(
    'AutopilotDashboardScreen enforces human approval gate, connector checks, and 1-click Approve/Reject',
    (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final AutopilotDashboardController controller =
          AutopilotDashboardController();
      addTearDown(controller.dispose);

      // Negative invariant: cannot publish directly without explicit approval.
      expect(controller.publishJob('job-1'), isFalse);

      await tester.pumpWidget(
        MaterialApp(home: AutopilotDashboardScreen(controller: controller)),
      );
      await tester.pumpAndSettle();

      // 1-click Approve & Publish on job-1.
      await tester.tap(find.byKey(const Key('autopilot_approve_publish_job-1')));
      await tester.pumpAndSettle();
      expect(controller.publishedCount, equals(1));
      expect(controller.pendingApprovalCount, equals(1));

      // Reject job-2 at the approval gate.
      await tester.tap(find.byKey(const Key('autopilot_reject_job-2')));
      await tester.pumpAndSettle();
      expect(controller.pendingApprovalCount, equals(0));
      expect(
        controller.jobs
            .firstWhere((AutopilotJobItem j) => j.id == 'job-2')
            .status,
        equals(AutopilotJobStatus.rejected),
      );

      // Disconnect all active publishers -> hasActivePublisher must become false.
      await tester.tap(find.byKey(const Key('connector_youtube')));
      await tester.tap(find.byKey(const Key('connector_instagram')));
      await tester.pumpAndSettle();
      expect(controller.hasActivePublisher, isFalse);
      expect(tester.takeException(), isNull);
    },
  );
}
