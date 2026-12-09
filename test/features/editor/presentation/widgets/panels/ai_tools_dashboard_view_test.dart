// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/features/editor/presentation/widgets/panels/ai_tools_dashboard_view.dart';

void main() {
  testWidgets('AiToolsDashboardView renders 3 sections and core tool items', (tester) async {
    bool silenceRemoverCalled = false;

    await tester.pumpWidget(
      ProviderScope(
        child: MaterialApp(
          home: Scaffold(
            body: AiToolsDashboardView(
              onOpenSilenceRemover: () => silenceRemoverCalled = true,
            ),
          ),
        ),
      ),
    );

    // Verify Section Headers
    expect(find.text('Hook Them'), findsOneWidget);
    expect(find.text('Sound Good'), findsOneWidget);
    expect(find.text('Look Good'), findsOneWidget);

    // Verify Tools
    expect(find.text('AI Captions'), findsOneWidget);
    expect(find.text('AI Auto B-rolls'), findsOneWidget);
    expect(find.text('AI Auto Zooms'), findsOneWidget);
    expect(find.text('AI Hook Title'), findsOneWidget);
    expect(find.text('Clean Audio'), findsOneWidget);
    expect(find.text('Remove Silence'), findsOneWidget);
    expect(find.text('Studio Color Grade'), findsOneWidget);
    expect(find.text('Remove Bad Takes'), findsOneWidget);

    // Verify Action buttons
    expect(find.text('Style'), findsOneWidget);
    expect(find.text('Edit'), findsNWidgets(3)); // Captions, Zooms, Hook Title
    expect(find.text('Activate'), findsNWidgets(5));

    // Tap Silence Remover Activate button
    final removeSilenceFinder = find.ancestor(
      of: find.text('Remove Silence'),
      matching: find.byType(Container),
    );
    expect(removeSilenceFinder, findsWidgets);

    final activateButtons = find.widgetWithText(InkWell, 'Activate');
    expect(activateButtons, findsWidgets);

    // Tap the third activate button (Remove Silence)
    await tester.tap(activateButtons.at(2));
    await tester.pump();
    expect(silenceRemoverCalled, isTrue);
  });
}
