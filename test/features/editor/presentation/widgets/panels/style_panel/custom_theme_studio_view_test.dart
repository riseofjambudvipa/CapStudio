// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:capstudio/core/settings/settings_service.dart';
import 'package:capstudio/features/editor/presentation/controllers/editor_controller.dart';
import 'package:capstudio/features/editor/presentation/widgets/panels/style_panel/custom_theme_studio_view.dart';
import '../../../../../../helpers/project_fixture.dart';

void main() {
  setUp(() async {
    SharedPreferences.setMockInitialValues({});
    await SettingsService.instance.init();
  });

  testWidgets('CustomThemeStudioView renders all controls matching live studio architecture', (tester) async {
    final project = makeProject();
    bool backCalled = false;
    bool themeCreated = false;

    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          editorProvider.overrideWith((ref) => EditorController(ref)..setProject(project)),
        ],
        child: MaterialApp(
          home: Scaffold(
            body: CustomThemeStudioView(
              onBack: () => backCalled = true,
              onThemeCreated: () => themeCreated = true,
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    // 1. Verify Top Header
    expect(find.text('Create theme'), findsNWidgets(2)); // Top bar button + Bottom button
    expect(find.byIcon(Icons.arrow_back), findsOneWidget);

    // 2. Verify Typography Settings
    expect(find.text('Font Family'), findsOneWidget);
    expect(find.text('Font Weight'), findsOneWidget);
    expect(find.text('+ Upload your own font'), findsOneWidget);

    // 3. Verify Appearance & Dimensions
    expect(find.text('Color'), findsOneWidget);
    expect(find.text('Size (PX)'), findsOneWidget);
    expect(find.text('Uppercase'), findsOneWidget);
    expect(find.text('Shadow'), findsOneWidget);
    expect(find.text('Stroke'), findsOneWidget);
    expect(find.text('Stroke color'), findsOneWidget);

    // 4. Verify Layout & Animation
    expect(find.text('Display word'), findsOneWidget);
    expect(find.text('Position Y'), findsOneWidget);
    expect(find.text('Animation'), findsOneWidget);
    expect(find.text('Punctuation'), findsOneWidget);
    expect(find.text('Caption animation'), findsOneWidget);

    // 5. Verify Emoji & Highlights
    expect(find.text('Emoji position'), findsOneWidget);
    expect(find.text('Emoji motion'), findsOneWidget);
    expect(find.text('Animated emojis'), findsOneWidget);
    expect(find.text('Highlight colors'), findsOneWidget);
    expect(find.text('Main color'), findsOneWidget);
    expect(find.text('Second color'), findsOneWidget);
    expect(find.text('Third color'), findsOneWidget);

    // 6. Test Back navigation
    await tester.tap(find.byIcon(Icons.arrow_back));
    await tester.pumpAndSettle();
    expect(backCalled, isTrue);

    // 7. Test Theme creation
    await tester.tap(find.text('Create theme').first);
    await tester.pumpAndSettle();
    expect(themeCreated, isTrue);
  });
}
