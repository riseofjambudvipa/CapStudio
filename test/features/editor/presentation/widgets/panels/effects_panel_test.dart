// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/features/editor/presentation/widgets/panels/effects_panel.dart';
import 'package:capstudio/features/editor/presentation/controllers/editor_controller.dart';
import '../../../../../helpers/project_fixture.dart';

void main() {
  testWidgets('EffectsPanel renders all 5 viral studio sections and handles actions', (tester) async {
    final project = makeProject();

    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          editorProvider.overrideWith((ref) => EditorController(ref)..setProject(project)),
        ],
        child: const MaterialApp(
          home: Scaffold(
            body: EffectsPanel(),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    // 1. Verify Core Section Titles
    expect(find.text('Color grade'), findsOneWidget);
    expect(find.text('Caption motion moves'), findsOneWidget);
    expect(find.text('Cover frame'), findsOneWidget);
    expect(find.text('Title lines'), findsOneWidget);
    expect(find.text('CTA widgets'), findsOneWidget);

    // 2. Verify Color Grade Sliders
    expect(find.text('Brightness'), findsOneWidget);
    expect(find.text('Contrast'), findsOneWidget);
    expect(find.text('Saturation'), findsOneWidget);
    expect(find.text('Warmth'), findsOneWidget);

    // 3. Verify Camera Moves
    expect(find.text('+ Punch in'), findsOneWidget);
    expect(find.text('+ Punch out'), findsOneWidget);
    expect(find.text('+ Shake'), findsOneWidget);
    expect(find.text('+ Blur pulse'), findsOneWidget);

    // Tap Punch In
    await tester.tap(find.text('+ Punch in'));
    await tester.pumpAndSettle();
    expect(find.textContaining('Punch in applied'), findsOneWidget);

    // 4. Verify Cover Frame
    expect(find.text('Use current frame'), findsOneWidget);
    await tester.tap(find.text('Use current frame'));
    await tester.pumpAndSettle();
    expect(find.textContaining('Cover frame frozen'), findsOneWidget);

    // 5. Verify Title Lines Options
    expect(find.text('Solid'), findsOneWidget);
    expect(find.text('Blur'), findsOneWidget);
    expect(find.text('None'), findsOneWidget);
    expect(find.text('Backdrop darkness'), findsOneWidget);

    // Scroll and tap Blur Backdrop
    await tester.ensureVisible(find.text('Blur'));
    await tester.tap(find.text('Blur'));
    await tester.pumpAndSettle();

    // 6. Verify CTA Widgets
    await tester.ensureVisible(find.text('+ Add'));
    expect(find.text('+ Add'), findsOneWidget);
    expect(
      find.text('No active CTA or Hook banner — add one to display in the preview & export.'),
      findsOneWidget,
    );

    // Tap + Add to open CTA Picker
    await tester.tap(find.text('+ Add'));
    await tester.pumpAndSettle();

    expect(find.text('Add CTA Widget'), findsOneWidget);
    expect(find.text('🔔 Subscribe & Bell'), findsOneWidget);

    // Select Subscribe
    await tester.tap(find.text('🔔 Subscribe & Bell'));
    await tester.pumpAndSettle();

    expect(find.text('🔔 Subscribe & Bell'), findsOneWidget);
  });
}
