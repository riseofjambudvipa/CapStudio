// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/features/content_tools/api_integrations/api_integrations_screen.dart';
import 'package:capstudio_app/features/diagnostics/studio_logs_panel.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  testWidgets('StudioLogsPanel redacts secrets before copying to clipboard', (WidgetTester tester) async {
    String? copiedText;
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
      SystemChannels.platform,
      (MethodCall call) async {
        if (call.method == 'Clipboard.setData') {
          copiedText = (call.arguments as Map<dynamic, dynamic>)['text'] as String?;
        }
        return null;
      },
    );
    addTearDown(() {
      tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(SystemChannels.platform, null);
      StudioLogService.instance.clear();
    });

    StudioLogService.instance.clear();
    StudioLogService.instance.log(
      StudioLogLevel.error,
      'Auth',
      'Failed with Authorization: Bearer supersecret_token_9876543210 and email ops@example.com',
    );

    await tester.pumpWidget(
      const MaterialApp(
        home: Scaffold(
          body: SizedBox(width: 900, height: 600, child: StudioLogsPanel()),
        ),
      ),
    );
    await tester.pumpAndSettle();

    await tester.tap(find.byKey(const ValueKey<String>('logs_export_btn')));
    await tester.pumpAndSettle();

    expect(copiedText, isNotNull);
    expect(copiedText, isNot(contains('supersecret_token_9876543210')));
    expect(copiedText, isNot(contains('ops@example.com')));
    expect(copiedText, contains('[REDACTED'));
  });

  testWidgets('ApiIntegrationsScreen masks API key in MCP snippet while obscure is enabled', (WidgetTester tester) async {
    String? copiedSnippet;
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
      SystemChannels.platform,
      (MethodCall call) async {
        if (call.method == 'Clipboard.setData') {
          copiedSnippet = (call.arguments as Map<dynamic, dynamic>)['text'] as String?;
        }
        return null;
      },
    );
    addTearDown(() {
      tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(SystemChannels.platform, null);
    });

    await tester.pumpWidget(const MaterialApp(home: ApiIntegrationsScreen()));
    await tester.pumpAndSettle();

    // Copy snippet to learn the raw key, then verify the visible SelectableText does NOT expose it.
    await tester.tap(find.text('Copy').last);
    await tester.pumpAndSettle();
    expect(copiedSnippet, isNotNull);
    expect(copiedSnippet, contains('cap_'));

    final Iterable<SelectableText> renderedSnippets = tester.widgetList<SelectableText>(find.byType(SelectableText));
    final String joinedVisible = renderedSnippets.map((SelectableText w) => w.data ?? '').join('\n');
    expect(joinedVisible, contains('cap_••••••••••••••••'));
    expect(joinedVisible, isNot(equals(copiedSnippet)));
  });
}
