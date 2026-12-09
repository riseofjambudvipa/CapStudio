import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:mocktail/mocktail.dart';
import 'package:path/path.dart' as p;
import 'package:capstudio/core/database/schemas/project.dart';
import 'package:capstudio/core/database/isar_service.dart';
import 'package:capstudio/core/utils/app_dirs.dart';
import 'package:capstudio/core/utils/premium_blur_dialog.dart';
import 'package:capstudio/core/audio/audio_service.dart';
import 'package:capstudio/features/editor/presentation/views/editor_screen.dart';
import 'package:capstudio/features/editor/presentation/widgets/editor_header_bar.dart';
import 'package:capstudio/core/assets/asset_manifest.dart';
import 'package:capstudio/core/assets/asset_verification_service.dart';
import 'package:capstudio/core/emoji/emoji_service.dart';
import '../../../../test_environment.dart';
import '../../../../helpers/project_fixture.dart';
import '../../../../mocks/mocks.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() {
    registerFallbackValue(Project());
  });

  registerTestEnvironment(silenceLogs: true);

  final mockManifest = AssetManifest(version: '2.0', packs: [], emojis: []);
  const mockVerification = AssetVerificationResult(
    allRequiredPresent: true,
    missing: [],
    installedPackIds: [],
    hasAnyEmojis: true,
  );

  late Project testProject;
  late MockIsarService mockIsar;

  setUp(() {
    for (int i = 0; i < 44; i++) {
      AudioService.instance.registerSfx('sfx_$i', 'mock_fixture_path');
    }

    EmojiService.instance.setEmojisForTesting([
      const EmojiModel(
        unicode: '1f381',
        glyph: '🎁',
        name: 'wrapped gift',
        keywords: ['gift', 'present', 'box', 'wrapped'],
        group: 'Activities',
        styles: {'googleNonAnimated': 'gift.png'},
        shortcodes: ['gift'],
      ),
    ]);

    mockIsar = MockIsarService();
    IsarService.instance = mockIsar;
    when(() => mockIsar.isInitialized).thenReturn(true);
    when(() => mockIsar.init()).thenAnswer((_) async {});
    when(() => mockIsar.close()).thenAnswer((_) async {});
    when(() => mockIsar.saveProject(any())).thenAnswer((_) async {});

    testProject = makeProject(
      projectId: 'proj_res_test',
      name: 'Resolution Test Project',
      videoPath: p.join(AppDirs.support, 'test_res.mp4'),
      duration: 15.0,
      width: 1920,
      height: 1080,
      trimStart: 0.0,
      trimEnd: 15.0,
      status: 'draft',
      config: makeConfig(
        name: 'default',
        fontFamily: 'Montserrat',
        fontWeight: '900',
        textTransform: 'uppercase',
        color: '#ffffff',
        fontSize: 24.0,
        top: 70.0,
      ),
      words: [],
    );

    final file = File(testProject.videoPath);
    file.parent.createSync(recursive: true);
    file.writeAsStringSync('mock_video_bytes');
  });

  tearDown(() {
    try {
      final file = File(testProject.videoPath);
      if (file.existsSync()) file.deleteSync();
    } catch (_) { /* Ignored during headless widget teardown */ }
  });

  Widget buildTestApp() {
    return ProviderScope(
      overrides: [
        assetManifestProvider.overrideWithValue(mockManifest),
        assetVerificationProvider.overrideWith((ref) => AssetVerificationNotifier(mockVerification)),
      ],
      child: const MaterialApp(
        home: EditorScreen(projectId: 'proj_res_test'),
      ),
    );
  }

  group('EditorScreen Multi-Resolution & Orientation Tests', () {
    testWidgets('Renders cleanly on 800x500 minimum desktop window', (WidgetTester tester) async {
      tester.view.physicalSize = const Size(800, 500);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(() {
        tester.view.resetPhysicalSize();
        tester.view.resetDevicePixelRatio();
      });

      when(() => mockIsar.getProject('proj_res_test')).thenAnswer((_) async => testProject);

      await tester.pumpWidget(buildTestApp());
      await tester.pump();
      await tester.runAsync(() async {
        await Future.delayed(const Duration(milliseconds: 300));
      });
      await tester.pump();

      expect(find.byType(EditorHeaderBar), findsOneWidget);
    });

    testWidgets('Renders cleanly on 720x1600 mobile portrait', (WidgetTester tester) async {
      tester.view.physicalSize = const Size(720, 1600);
      tester.view.devicePixelRatio = 2.0;
      addTearDown(() {
        tester.view.resetPhysicalSize();
        tester.view.resetDevicePixelRatio();
      });

      when(() => mockIsar.getProject('proj_res_test')).thenAnswer((_) async => testProject);

      await tester.pumpWidget(buildTestApp());
      await tester.pump();
      await tester.runAsync(() async {
        await Future.delayed(const Duration(milliseconds: 300));
      });
      await tester.pump();

      expect(find.byType(EditorHeaderBar), findsOneWidget);
    });

    testWidgets('Renders cleanly on 1600x720 mobile landscape', (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1600, 720);
      tester.view.devicePixelRatio = 2.0;
      addTearDown(() {
        tester.view.resetPhysicalSize();
        tester.view.resetDevicePixelRatio();
      });

      when(() => mockIsar.getProject('proj_res_test')).thenAnswer((_) async => testProject);

      await tester.pumpWidget(buildTestApp());
      await tester.pump();
      await tester.runAsync(() async {
        await Future.delayed(const Duration(milliseconds: 300));
      });
      await tester.pump();

      expect(find.byType(EditorHeaderBar), findsOneWidget);
    });

    testWidgets('Renders cleanly on 1080x1920 desktop vertical portrait monitor', (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1080, 1920);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(() {
        tester.view.resetPhysicalSize();
        tester.view.resetDevicePixelRatio();
      });

      when(() => mockIsar.getProject('proj_res_test')).thenAnswer((_) async => testProject);

      await tester.pumpWidget(buildTestApp());
      await tester.pump();
      await tester.runAsync(() async {
        await Future.delayed(const Duration(milliseconds: 300));
      });
      await tester.pump();

      expect(find.byType(EditorHeaderBar), findsOneWidget);
    });

    testWidgets('Renders on tiny 120x120 screen without throwing exceptions', (WidgetTester tester) async {
      tester.view.physicalSize = const Size(120, 120);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(() {
        tester.view.resetPhysicalSize();
        tester.view.resetDevicePixelRatio();
      });

      when(() => mockIsar.getProject('proj_res_test')).thenAnswer((_) async => testProject);

      await tester.pumpWidget(buildTestApp());
      await tester.pump();
      await tester.runAsync(() async {
        await Future.delayed(const Duration(milliseconds: 300));
      });
      await tester.pump();

      expect(find.byType(EditorHeaderBar), findsOneWidget);
    });

    testWidgets('PremiumBlurDialog handles 120x120 and 10x10 viewports safely without crashing', (WidgetTester tester) async {
      for (final testSize in [const Size(120, 120), const Size(10, 10)]) {
        tester.view.physicalSize = testSize;
        tester.view.devicePixelRatio = 1.0;

        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: Builder(
                builder: (context) {
                  return const PremiumBlurDialog(
                    child: Text('Test Dialog Content'),
                  );
                },
              ),
            ),
          ),
        );
        await tester.pump();

        expect(find.text('Test Dialog Content'), findsOneWidget);
      }

      tester.view.resetPhysicalSize();
      tester.view.resetDevicePixelRatio();
    });
  });
}
