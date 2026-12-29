// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/diagnostics/studio_logs_panel.dart';
import 'package:capstudio_app/features/settings/settings_controller.dart';
import 'package:capstudio_app/features/settings/settings_screen.dart';
import 'package:capstudio_app/features/studio/pro_studio_shell.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

Widget _wrap(Widget child) {
  return MaterialApp(
    theme: buildStudioThemeData(StudioPalettes.byId(StudioPaletteId.obsidianPro)),
    home: Scaffold(body: child),
  );
}

void main() {
  testWidgets('Debug mode locks Debug Logs switch ON and shows separate Logs tab', (
    WidgetTester tester,
  ) async {
    tester.view.physicalSize = const Size(1440, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final StudioSettingsController ctrl = StudioSettingsController(
      debugModeOverride: true,
      enableDebugConsole: false,
    );
    addTearDown(ctrl.dispose);

    expect(ctrl.isDebugConsoleLocked, isTrue);
    expect(ctrl.debugConsoleVisible, isTrue);

    // Attempting to turn off in debug mode is a no-op.
    ctrl.setEnableDebugConsole(false);
    expect(ctrl.debugConsoleVisible, isTrue);

    await tester.pumpWidget(_wrap(StudioSettingsScreen(controller: ctrl)));
    await tester.pumpAndSettle();

    final Switch debugSwitch = tester.widget<Switch>(
      find.byKey(const Key('settings_debug_console_switch')),
    );
    expect(debugSwitch.value, isTrue);
    expect(debugSwitch.onChanged, isNull);
    expect(find.byKey(const Key('settings_debug_console_locked_badge')), findsOneWidget);
    expect(find.text('LOCKED IN DEBUG'), findsOneWidget);
  });

  testWidgets('Release mode allows toggling Debug Logs ON/OFF and gates separate Logs tab', (
    WidgetTester tester,
  ) async {
    tester.view.physicalSize = const Size(1440, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final StudioSettingsController ctrl = StudioSettingsController(
      debugModeOverride: false,
      enableDebugConsole: false,
    );
    addTearDown(ctrl.dispose);

    expect(ctrl.isDebugConsoleLocked, isFalse);
    expect(ctrl.debugConsoleVisible, isFalse);

    // Settings switch is unlocked and toggleable in release mode.
    await tester.pumpWidget(_wrap(StudioSettingsScreen(controller: ctrl)));
    await tester.pumpAndSettle();

    final Finder switchFinder = find.byKey(const Key('settings_debug_console_switch'));
    final Switch beforeSwitch = tester.widget<Switch>(switchFinder);
    expect(beforeSwitch.value, isFalse);
    expect(beforeSwitch.onChanged, isNotNull);
    expect(find.byKey(const Key('settings_debug_console_release_badge')), findsOneWidget);

    await tester.ensureVisible(switchFinder);
    await tester.tap(switchFinder);
    await tester.pumpAndSettle();
    expect(ctrl.enableDebugConsole, isTrue);
    expect(ctrl.debugConsoleVisible, isTrue);

    // JSON roundtrip preserves enableDebugConsole.
    final StudioSettingsController restored = StudioSettingsController.fromJson(ctrl.toJson());
    addTearDown(restored.dispose);
    expect(restored.enableDebugConsole, isTrue);

    // Now verify ProStudioWorkspace shows Logs separately from Export when ON, and hides Logs when OFF.
    ProInspectorTab active = ProInspectorTab.styles;
    await tester.pumpWidget(
      _wrap(
        ProStudioWorkspace(
          initialTab: active,
          settingsController: ctrl,
          onTabChanged: (ProInspectorTab t) => active = t,
        ),
      ),
    );
    await tester.pumpAndSettle();

    // Both Export and Logs exist as separate tabs.
    expect(find.text('Export'), findsWidgets);
    expect(find.text('Logs'), findsWidgets);

    // Tap Logs tab and verify StudioLogsPanel with its own separate Export Logs button.
    await tester.tap(find.text('Logs').first);
    await tester.pumpAndSettle();
    expect(active, ProInspectorTab.logs);
    expect(find.byType(StudioLogsPanel), findsOneWidget);
    expect(find.byKey(const ValueKey<String>('logs_export_btn')), findsOneWidget);

    // Turning Debug Logs OFF in release hides the Logs tab and returns to Styles cleanly.
    ctrl.setEnableDebugConsole(false);
    await tester.pumpAndSettle();
    expect(find.byType(StudioLogsPanel), findsNothing);
    expect(find.text('Logs'), findsNothing);
    expect(find.text('Export'), findsWidgets);
  });

  testWidgets('Fullscreen preview toggles via stage button, F key, and Esc key cleanly', (
    WidgetTester tester,
  ) async {
    tester.view.physicalSize = const Size(1440, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final StudioSettingsController ctrl = StudioSettingsController(debugModeOverride: false);
    addTearDown(ctrl.dispose);

    await tester.pumpWidget(
      _wrap(
        ProStudioWorkspace(
          initialTab: ProInspectorTab.styles,
          settingsController: ctrl,
          onTabChanged: (ProInspectorTab _) {},
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey<String>('studio_inspector_pane')), findsOneWidget);
    expect(find.byKey(const ValueKey<String>('studio_fullscreen_preview_shell')), findsNothing);

    // 1. Toggle ON via stage_fullscreen_btn.
    await tester.tap(find.byKey(const ValueKey<String>('stage_fullscreen_btn')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey<String>('studio_fullscreen_preview_shell')), findsOneWidget);
    expect(find.byKey(const ValueKey<String>('studio_inspector_pane')), findsNothing);

    // 2. Toggle OFF via stage_fullscreen_btn.
    await tester.tap(find.byKey(const ValueKey<String>('stage_fullscreen_btn')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey<String>('studio_fullscreen_preview_shell')), findsNothing);
    expect(find.byKey(const ValueKey<String>('studio_inspector_pane')), findsOneWidget);

    // 3. Toggle ON via 'F' shortcut and exit via 'Esc'.
    await tester.sendKeyEvent(LogicalKeyboardKey.keyF);
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey<String>('studio_fullscreen_preview_shell')), findsOneWidget);

    await tester.sendKeyEvent(LogicalKeyboardKey.escape);
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey<String>('studio_fullscreen_preview_shell')), findsNothing);
    expect(find.byKey(const ValueKey<String>('studio_inspector_pane')), findsOneWidget);
  });
}
