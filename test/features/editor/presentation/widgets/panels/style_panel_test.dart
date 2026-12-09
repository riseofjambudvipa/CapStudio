// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:capstudio/features/editor/presentation/controllers/editor_controller.dart';
import 'package:capstudio/features/editor/presentation/widgets/panels/style_panel.dart';
import 'package:capstudio/features/editor/presentation/widgets/panels/style_panel/style_customizer_view.dart';
import '../../../../../helpers/project_fixture.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  setUp(() {
    SharedPreferences.setMockInitialValues({});
  });

  Widget buildPanel({required double width}) {
    final project = makeProject();
    return ProviderScope(
      overrides: [
        editorProvider.overrideWith((ref) => EditorController(ref)..setProject(project)),
      ],
      child: MaterialApp(
        home: Scaffold(
          body: SizedBox(
            width: width,
            height: 700,
            child: const StylePanel(),
          ),
        ),
      ),
    );
  }

  group('StylePanel Widget Tests', () {
    testWidgets('renders transparent header, search bar, category tabs, and cards cleanly at 360px and 480px',
        (tester) async {
      for (final width in [360.0, 480.0]) {
        await tester.pumpWidget(buildPanel(width: width));
        await tester.pumpAndSettle();

        expect(tester.takeException(), isNull, reason: 'Failed at width $width');
        expect(find.text('Customize'), findsOneWidget);
        expect(find.text('Save Current'), findsOneWidget);
        expect(find.text('Brand Kits'), findsOneWidget);
        expect(find.byType(TextField), findsOneWidget);
        expect(find.text('All'), findsOneWidget);
        expect(find.text('Popular'), findsOneWidget);
        expect(find.text('Dynamic'), findsOneWidget);
      }
    });

    testWidgets('live search filters templates and clears cleanly', (tester) async {
      await tester.pumpWidget(buildPanel(width: 420));
      await tester.pumpAndSettle();

      await tester.enterText(find.byType(TextField), 'Ruby Focus');
      await tester.pumpAndSettle();

      expect(find.text('Ruby Focus'), findsWidgets);
      expect(find.text('Candy Bounce'), findsNothing);

      await tester.tap(find.byIcon(Icons.close_rounded));
      await tester.pumpAndSettle();

      expect(find.text('120'), findsOneWidget);
    });

    testWidgets('tapping Customize opens StyleCustomizerView', (tester) async {
      await tester.pumpWidget(buildPanel(width: 420));
      await tester.pumpAndSettle();

      await tester.tap(find.text('Customize'));
      await tester.pumpAndSettle();

      expect(find.byType(StyleCustomizerView), findsOneWidget);
    });
  });
}
