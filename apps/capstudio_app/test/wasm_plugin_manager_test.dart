// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/features/plugins/wasm_plugin_manager_screen.dart';
import 'package:capstudio_app/features/plugins/wasm_plugin_models.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('WasmPluginManagerController Fail-Closed Security & Telemetry', () {
    test('blocks tampered plugin enablement and dry-run fail-closed', () {
      final WasmPluginManagerController controller =
          WasmPluginManagerController();
      expect(controller.verifiedCount, 3);
      expect(controller.activeCount, 2);

      // Tampered plugin must be blocked from enabling or executing.
      expect(controller.togglePlugin('vskill.untrusted_sample', true), isFalse);
      expect(controller.runSandboxDryRun('vskill.untrusted_sample'), isFalse);
      expect(controller.statusMessage, contains('SHA-256'));

      // Verified plugin executes deterministically and increments fuel/metrics.
      final int fuelBefore = controller.plugins
          .firstWhere((WasmPluginEntry p) => p.id == 'vskill.kinetic_emphasis')
          .telemetry
          .fuelConsumed;
      expect(controller.runSandboxDryRun('vskill.kinetic_emphasis'), isTrue);
      final WasmPluginEntry updated = controller.plugins
          .firstWhere((WasmPluginEntry p) => p.id == 'vskill.kinetic_emphasis');
      expect(updated.telemetry.fuelConsumed, greaterThan(fuelBefore));
      expect(updated.telemetry.metricsLogged, 13);
    });

    test('filters by query and SHA-256 verified-only toggle', () {
      final WasmPluginManagerController controller =
          WasmPluginManagerController();
      controller.setOnlyVerified(true);
      expect(controller.filteredPlugins.length, 3);

      controller.setSearchQuery('loudness');
      expect(controller.filteredPlugins.length, 1);
      expect(controller.filteredPlugins.first.id, 'vskill.loudness_guard');
    });
  });

  group('WasmPluginManagerScreen 5-Viewport Zero-Overflow & Interaction QA', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(1920, 1080),
      Size(3840, 2160),
    ];

    for (final Size size in viewports) {
      testWidgets(
        'renders with zero RenderFlex overflow at ${size.width.toInt()}x${size.height.toInt()}',
        (WidgetTester tester) async {
          tester.view.physicalSize = size;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(() {
            tester.view.resetPhysicalSize();
            tester.view.resetDevicePixelRatio();
          });

          await tester.pumpWidget(
            const MaterialApp(home: WasmPluginManagerScreen()),
          );
          await tester.pumpAndSettle();

          expect(find.byKey(const Key('wasm_plugin_manager_title')), findsOneWidget);
          expect(find.byKey(const Key('wasm_plugin_status_banner')), findsOneWidget);
          expect(tester.takeException(), isNull);
        },
      );
    }

    testWidgets('interactive toggle, verified filter, and sandbox run update UI', (
      WidgetTester tester,
    ) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(() {
        tester.view.resetPhysicalSize();
        tester.view.resetDevicePixelRatio();
      });

      final WasmPluginManagerController controller =
          WasmPluginManagerController();
      await tester.pumpWidget(
        MaterialApp(home: WasmPluginManagerScreen(controller: controller)),
      );
      await tester.pumpAndSettle();

      // Run sandbox on verified plugin
      await tester.tap(
        find.byKey(const Key('wasm_plugin_run_vskill.kinetic_emphasis')),
      );
      await tester.pumpAndSettle();
      expect(find.textContaining('Executed Kinetic Emphasis Pro'), findsOneWidget);

      // Filter verified-only hides tampered plugin
      await tester.tap(find.byKey(const Key('wasm_plugin_verified_filter')));
      await tester.pumpAndSettle();
      expect(find.text('Tampered External Pack'), findsNothing);
    });
  });
}
