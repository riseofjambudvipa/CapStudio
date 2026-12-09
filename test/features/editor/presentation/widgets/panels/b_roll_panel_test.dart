// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/app/theme_provider.dart';
import 'package:capstudio/core/database/schemas/project.dart';
import 'package:capstudio/core/database/schemas/word.dart';
import 'package:capstudio/features/editor/presentation/controllers/editor_controller.dart';
import 'package:capstudio/features/editor/presentation/widgets/panels/b_roll_panel.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('BRollPanel renders 1:1 action pills, scene cards, and supports Auto B-rolls and inline media explorer', (tester) async {
    tester.view.physicalSize = const Size(1280, 2400);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.resetPhysicalSize);

    final words = [
      WordSchema()
        ..wordId = 'w1'
        ..text = 'Here'
        ..start = 0.0
        ..end = 0.5,
      WordSchema()
        ..wordId = 'w2'
        ..text = 'is'
        ..start = 0.5
        ..end = 1.0,
      WordSchema()
        ..wordId = 'w3'
        ..text = 'our'
        ..start = 1.0
        ..end = 1.5,
      WordSchema()
        ..wordId = 'w4'
        ..text = 'money'
        ..start = 1.5
        ..end = 2.0,
      WordSchema()
        ..wordId = 'w5'
        ..text = 'strategy.'
        ..start = 2.0
        ..end = 2.5,
      WordSchema()
        ..wordId = 'w6'
        ..text = 'We'
        ..start = 10.0
        ..end = 10.5,
      WordSchema()
        ..wordId = 'w7'
        ..text = 'scale'
        ..start = 10.5
        ..end = 11.0,
      WordSchema()
        ..wordId = 'w8'
        ..text = 'with'
        ..start = 11.0
        ..end = 11.5,
      WordSchema()
        ..wordId = 'w9'
        ..text = 'coding.'
        ..start = 11.5
        ..end = 12.0,
    ];

    final project = Project()
      ..projectId = 'broll_test_proj'
      ..name = 'Test Video'
      ..width = 1920
      ..height = 1080
      ..duration = 30.0
      ..words = words;

    final container = ProviderContainer();
    container.read(editorProvider.notifier).setProject(project);

    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: container,
        child: const MaterialApp(
          home: Scaffold(
            body: BRollPanel(),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    // 1. Verify Top Action Bar Pills & Add Intro button
    expect(find.text('Auto B-rolls'), findsOneWidget);
    expect(find.text('Auto Zooms'), findsOneWidget);
    expect(find.text('Hook Title'), findsOneWidget);
    expect(find.text('Trim'), findsOneWidget);
    expect(find.text('Add Intro'), findsOneWidget);

    // 2. Verify Scene Cards are rendered
    expect(find.text('Here'), findsOneWidget);
    expect(find.text('strategy.'), findsOneWidget);
    expect(find.text('We'), findsOneWidget);
    expect(find.text('coding.'), findsOneWidget);
    expect(find.text('A-roll'), findsWidgets);

    // 3. Trigger Auto B-rolls
    await tester.tap(find.text('Auto B-rolls'));
    await tester.pump(const Duration(milliseconds: 500));
    await tester.pumpAndSettle();

    final state = container.read(editorProvider);
    expect(state.bRollClips.length, greaterThanOrEqualTo(1));

    // 4. Verify B-roll chip is now visible on the scene
    expect(find.textContaining('B-roll'), findsWidgets);

    // 5. Trigger Auto Zooms
    await tester.tap(find.text('Auto Zooms'));
    await tester.pumpAndSettle();
    expect(find.text('Zoom'), findsWidgets);

    // 6. Test inline media picker on tapping B-roll chip and choosing Change Asset
    final brollChip = find.textContaining('B-roll ').first;
    await tester.ensureVisible(brollChip);
    await tester.tap(brollChip);
    await tester.pumpAndSettle();

    await tester.tap(find.text('Change Asset'));
    await tester.pump();
    await tester.pump(const Duration(milliseconds: 300));

    expect(find.text('Video Stock'), findsOneWidget);
    expect(find.text('Image Stock'), findsOneWidget);
    expect(find.text('🔥 Trendy'), findsOneWidget);

    // Tap Back button to return to scenes list
    await tester.tap(find.byIcon(Icons.arrow_back));
    await tester.pump();
    await tester.pump(const Duration(milliseconds: 300));

    expect(find.text('Auto B-rolls'), findsOneWidget);

    // 7. Verify removing B-roll via close icon on chip
    final closeChipBtn = find.byIcon(Icons.close).first;
    await tester.tap(closeChipBtn);
    await tester.pumpAndSettle();

    expect(container.read(editorProvider).bRollClips.length, state.bRollClips.length - 1);
  });

  testWidgets('BRollPanel and BRollSceneCard maintain high contrast in both Light and Dark modes', (tester) async {
    final words = [
      WordSchema()
        ..wordId = 'w1'
        ..text = 'Amazing'
        ..start = 0.0
        ..end = 1.0,
      WordSchema()
        ..wordId = 'w2'
        ..text = 'cinematic'
        ..start = 1.0
        ..end = 2.0,
      WordSchema()
        ..wordId = 'w3'
        ..text = 'video.'
        ..start = 2.0
        ..end = 3.0,
    ];

    final project = Project()
      ..projectId = 'broll_contrast_proj'
      ..name = 'Contrast Test'
      ..width = 1080
      ..height = 1920
      ..duration = 10.0
      ..words = words;

    // Test in Light Mode
    final container = ProviderContainer();
    container.read(themeProvider.notifier).setDarkMode(false);
    container.read(editorProvider.notifier).setProject(project);

    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: container,
        child: const MaterialApp(
          home: Scaffold(
            body: BRollPanel(),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    // Verify Add Intro is rendered in light mode
    final addIntro = find.text('Add Intro');
    expect(addIntro, findsOneWidget);

    // Verify transcript sentence text is legible in Light Mode (not white text)
    final wordText = tester.widget<Text>(find.text('Amazing'));
    expect(wordText.style?.color?.computeLuminance(), lessThan(0.3), reason: 'Transcript text must be dark in Light Mode');

    // Test in Dark Mode
    container.read(themeProvider.notifier).setDarkMode(true);
    await tester.pumpAndSettle();

    final darkWordText = tester.widget<Text>(find.text('Amazing'));
    expect(darkWordText.style?.color?.computeLuminance(), greaterThan(0.7), reason: 'Transcript text must be bright in Dark Mode');
  });
}
