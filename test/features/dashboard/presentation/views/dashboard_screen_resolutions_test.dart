import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:capstudio/features/dashboard/presentation/views/dashboard_screen.dart';
import 'package:capstudio/features/dashboard/presentation/controllers/dashboard_controller.dart';
import 'package:capstudio/core/database/schemas/project.dart';
import 'package:capstudio/core/settings/settings_service.dart';
import 'package:capstudio/core/utils/app_dirs.dart';
import 'package:capstudio/core/assets/asset_manifest.dart';
import 'package:capstudio/core/assets/asset_verification_service.dart';
import '../../../../helpers/widget_helpers.dart';
import '../../../../helpers/project_fixture.dart';

class TestResolutionDashboardController extends DashboardController {
  TestResolutionDashboardController(DashboardState initialState) : super() {
    state = initialState;
  }

  @override
  Future<void> loadProjects() async {}

  @override
  Future<void> deleteProject(String projectId) async {}
}

class FakeAssetVerificationNotifier extends AssetVerificationNotifier {
  FakeAssetVerificationNotifier(super.state);

  @override
  Future<void> reVerify() async {}
}

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  late Directory tempDir;
  late AssetManifest testManifest;
  late AssetVerificationResult testVerification;
  late Project sampleProject;

  setUp(() async {
    SharedPreferences.setMockInitialValues({
      'app_theme': 'obsidianAmber',
    });
    tempDir = Directory.systemTemp.createTempSync('capstudio_dashboard_res_test_');
    AppDirs.setSupportPathForTesting(tempDir.path);
    await AppDirs.init();
    await SettingsService.instance.init();

    testManifest = AssetManifest(
      version: '2.0',
      packs: [
        const AssetPack(
          id: 'googleNonAnimated',
          name: 'Google Noto (Static)',
          description: 'High-quality flat Google Noto emoji set.',
          required: true,
          sizeBytes: 10 * 1024 * 1024,
          compressedSizeBytes: 5 * 1024 * 1024,
          downloadUrl: 'http://example.com',
          checksum: '',
          version: '1.0',
          fileCount: 10,
          format: 'zip',
          animated: false,
          localFolder: 'google_noto_emojis_non_animated_pack',
        ),
      ],
      emojis: [],
    );

    testVerification = const AssetVerificationResult(
      allRequiredPresent: true,
      missing: [],
      installedPackIds: ['googleNonAnimated'],
      hasAnyEmojis: true,
    );

    sampleProject = makeProject(
      projectId: 'proj_res_dashboard',
      name: 'Landscape Demo Project With Very Long Title For Word Wrap Testing',
      duration: 19.87,
      status: 'ready',
    );
  });

  tearDown(() {
    try {
      tempDir.deleteSync(recursive: true);
    } catch (_) { /* Ignored during headless widget teardown */ }
  });

  Future<void> pumpDashboardAtSize(
    WidgetTester tester,
    Size size, {
    List<Project>? projects,
  }) async {
    final controller = TestResolutionDashboardController(
      DashboardState(
        projects: projects ?? [sampleProject],
        isLoading: false,
      ),
    );

    await pumpTestWidget(
      tester,
      const DashboardScreen(),
      size: size,
      overrides: [
        dashboardProvider.overrideWith((ref) => controller),
        assetManifestProvider.overrideWithValue(testManifest),
        assetVerificationProvider.overrideWith((ref) => FakeAssetVerificationNotifier(testVerification)),
      ],
    );
    await tester.pump(const Duration(milliseconds: 100));
  }

  group('DashboardScreen Multi-Resolution & Orientation Tests', () {
    testWidgets('Renders cleanly on 800x500 minimum desktop window', (tester) async {
      await pumpDashboardAtSize(tester, const Size(800, 500));
      expect(find.text('CapStudio'), findsOneWidget);
      expect(tester.takeException(), isNull);
    });

    testWidgets('Renders cleanly on 720x1600 mobile portrait', (tester) async {
      await pumpDashboardAtSize(tester, const Size(720, 1600));
      expect(find.text('CapStudio'), findsOneWidget);
      expect(tester.takeException(), isNull);
    });

    testWidgets('Renders cleanly on 1600x720 mobile landscape', (tester) async {
      await pumpDashboardAtSize(tester, const Size(1600, 720));
      expect(find.text('CapStudio'), findsOneWidget);
      expect(tester.takeException(), isNull);
    });

    testWidgets('Renders cleanly on 1080x1920 desktop vertical portrait monitor', (tester) async {
      await pumpDashboardAtSize(tester, const Size(1080, 1920));
      expect(find.text('CapStudio'), findsOneWidget);
      expect(tester.takeException(), isNull);
    });

    testWidgets('Renders on tiny 120x120 screen without throwing exceptions', (tester) async {
      await pumpDashboardAtSize(tester, const Size(120, 120));
      expect(tester.takeException(), isNull);
    });

    testWidgets('Boundary test: Handles 10x10 viewport safely without crashing', (tester) async {
      await pumpDashboardAtSize(tester, const Size(10, 10));
      expect(tester.takeException(), isNull);
    });
  });
}
