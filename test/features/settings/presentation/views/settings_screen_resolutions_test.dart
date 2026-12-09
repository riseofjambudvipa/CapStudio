import 'dart:convert';
import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:capstudio/features/settings/presentation/views/settings_screen.dart';
import 'package:capstudio/core/settings/settings_service.dart';
import 'package:capstudio/core/utils/app_dirs.dart';
import '../../../../helpers/widget_helpers.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  late Directory tempDir;

  setUp(() async {
    tempDir = Directory.systemTemp.createTempSync('capstudio_settings_res_test_');
    AppDirs.setSupportPathForTesting(tempDir.path);
    await AppDirs.init();

    SharedPreferences.setMockInitialValues({
      'app_theme': 'obsidianAmber',
      'whisper_cli_path': Platform.isWindows ? r'C:\bin\whisper-cli.exe' : '/bin/whisper-cli',
      'ffmpeg_cli_path': Platform.isWindows ? r'C:\bin\ffmpeg.exe' : '/bin/ffmpeg',
      'default_language': 'en',
      'use_vad': true,
      'vad_threshold': 0.6,
      'use_gpu': false,
      'whisper_threads': 4,
    });

    await SettingsService.instance.init();

    final binaryMessenger = TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;
    binaryMessenger.setMockMessageHandler('flutter/assets', (message) async {
      if (message == null) return null;
      final key = utf8.decode(message.buffer.asUint8List(message.offsetInBytes, message.lengthInBytes));
      if (key.contains('locales_manifest.json')) {
        final bytes = utf8.encoder.convert(jsonEncode([
          {'code': 'en', 'name': 'English'},
          {'code': 'es', 'name': 'Spanish'},
        ]));
        return bytes.buffer.asByteData();
      }
      return null;
    });
  });

  tearDown(() {
    try {
      tempDir.deleteSync(recursive: true);
    } catch (_) { /* Ignored during headless widget teardown */ }
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMessageHandler('flutter/assets', null);
  });

  Future<void> pumpSettingsAtSize(WidgetTester tester, Size size) async {
    await pumpTestWidget(
      tester,
      const SettingsScreen(),
      size: size,
    );
    await tester.pump(const Duration(milliseconds: 100));
  }

  group('SettingsScreen Multi-Resolution & Orientation Tests', () {
    testWidgets('Renders cleanly on 800x500 minimum desktop window', (tester) async {
      await pumpSettingsAtSize(tester, const Size(800, 500));
      expect(find.text('SETTINGS'), findsOneWidget);
      expect(tester.takeException(), isNull);
    });

    testWidgets('Renders cleanly on 720x1600 mobile portrait', (tester) async {
      await pumpSettingsAtSize(tester, const Size(720, 1600));
      expect(find.text('SETTINGS'), findsOneWidget);
      expect(tester.takeException(), isNull);
    });

    testWidgets('Renders cleanly on 1600x720 mobile landscape', (tester) async {
      await pumpSettingsAtSize(tester, const Size(1600, 720));
      expect(find.text('SETTINGS'), findsOneWidget);
      expect(tester.takeException(), isNull);
    });

    testWidgets('Renders cleanly on 1080x1920 desktop vertical portrait monitor', (tester) async {
      await pumpSettingsAtSize(tester, const Size(1080, 1920));
      expect(find.text('SETTINGS'), findsOneWidget);
      expect(tester.takeException(), isNull);
    });

    testWidgets('Renders on tiny 120x120 screen without throwing exceptions', (tester) async {
      await pumpSettingsAtSize(tester, const Size(120, 120));
      expect(tester.takeException(), isNull);
    });

    testWidgets('Boundary test: Handles 10x10 viewport safely without crashing', (tester) async {
      await pumpSettingsAtSize(tester, const Size(10, 10));
      expect(tester.takeException(), isNull);
    });
  });
}
