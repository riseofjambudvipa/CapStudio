// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:capstudio/core/database/isar_service.dart';
import 'package:capstudio/core/database/schemas/project.dart';
import 'package:capstudio/core/settings/settings_service.dart';
import 'package:capstudio/features/editor/presentation/controllers/editor_controller.dart';
import 'package:capstudio/features/editor/presentation/widgets/editor_header_bar.dart';
import '../../../../helpers/project_fixture.dart';
import '../../../../mocks/mocks.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() {
    registerFallbackValue(Project());
  });

  setUp(() async {
    SharedPreferences.setMockInitialValues({});
    await SettingsService.instance.init();
    final mockIsar = MockIsarService();
    when(() => mockIsar.isInitialized).thenReturn(true);
    when(() => mockIsar.saveProject(any())).thenAnswer((_) async {});
    IsarService.instance = mockIsar;
  });

  testWidgets('EditorHeaderBar renders Save, Export, Undo, Redo, and Settings actions', (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(() {
      tester.view.resetPhysicalSize();
      tester.view.resetDevicePixelRatio();
    });

    final project = makeProject(name: 'Portrait Demo');

    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          editorProvider.overrideWith((ref) => EditorController(ref)..setProject(project)),
        ],
        child: MaterialApp(
          home: Scaffold(
            body: EditorHeaderBar(
              project: project,
              isCompactWidth: false,
              desktopSidebarOpen: true,
              onToggleSidebar: () {},
              onSave: () {},
              onExport: () {},
              onBack: () {},
            ),
          ),
        ),
      ),
    );

    // Verify Project Name, Save & Export buttons
    expect(find.text('Portrait Demo'), findsOneWidget);
    expect(find.text('Save'), findsOneWidget);
    expect(find.text('Export'), findsOneWidget);

    // Verify Undo, Redo, and Settings buttons are present
    expect(find.byIcon(Icons.undo), findsOneWidget);
    expect(find.byIcon(Icons.redo), findsOneWidget);
    expect(find.byIcon(Icons.settings_outlined), findsOneWidget);
  });
}
