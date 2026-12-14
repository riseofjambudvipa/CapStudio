// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Responsive Breakpoint & Overflow Widget Tests
// Module:      apps/capstudio_app/test/widget_test.dart
// Purpose:     Verifies zero RenderFlex overflow across micro-screen (120x240),
//              budget Android (360x640), and desktop (1920x1080) viewports.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  Zero FlutterError exceptions on any supported viewport size.
// Inputs:      Simulated logical viewport sizes.
// Outputs:     Pass/fail test assertions for CapStudioApp.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

import 'package:capstudio_app/main.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  for (final Size size in const <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1920, 1080),
  ]) {
    testWidgets(
      'CapStudioApp renders with zero overflow at ${size.width.toInt()}x${size.height.toInt()}',
      (WidgetTester tester) async {
        tester.view.physicalSize = size;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        await tester.pumpWidget(const CapStudioApp());
        await tester.pumpAndSettle();

        expect(find.text('CapStudio'), findsOneWidget);
        expect(tester.takeException(), isNull);
      },
    );
  }
}
