// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/features/settings/settings_controller.dart';
import 'package:capstudio_app/features/settings/settings_sections.dart';
import 'package:capstudio_app/features/studio/media_import_service.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  test('MediaImportService.validateMediaPath accepts clean paths and blocks encoded traversal', () {
    expect(MediaImportService.validateMediaPath('/tmp/studio/clip.mp4'), isNull);
    expect(MediaImportService.validateMediaPath('file:///etc/passwd'), isNotNull);
    expect(MediaImportService.validateMediaPath('/tmp/%2e%2e/secret.mp4'), isNotNull);
    expect(MediaImportService.validateMediaPath('/tmp/a%2fb.mp4'), isNotNull);
    expect(MediaImportService.validateMediaPath('/tmp/a%5cb.mp4'), isNotNull);
    expect(MediaImportService.validateMediaPath('/tmp/bad\nname.mp4'), isNotNull);
  });

  testWidgets('MCP settings snippet redacts raw bearer token in UI display', (WidgetTester tester) async {
    final StudioSettingsController ctrl = StudioSettingsController();
    addTearDown(ctrl.dispose);
    final String rawToken = ctrl.mcpToken;
    expect(ctrl.mcpClientSnippet(McpClientTarget.cursor), contains(rawToken));
    expect(ctrl.mcpClientSnippet(McpClientTarget.cursor, redacted: true), isNot(contains(rawToken)));

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: SingleChildScrollView(
            child: Builder(
              builder: (BuildContext context) => buildMcpSettingsSection(
                ctrl,
                McpClientTarget.cursor,
                (_) {},
                StudioGlassTheme.of(context),
                false,
              ),
            ),
          ),
        ),
      ),
    );

    final Text snippetWidget = tester.widget<Text>(find.byKey(const Key('settings_mcp_snippet')));
    expect(snippetWidget.data, isNotNull);
    expect(snippetWidget.data!, isNot(contains(rawToken)));
    expect(snippetWidget.data!, contains(ctrl.mcpRedactedToken));
  });
}
