import 'dart:io';
import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/core/fonts/font_service.dart';
import 'package:capstudio/core/utils/app_dirs.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  late Directory tempDir;
  late FontService service;

  setUp(() async {
    tempDir = Directory.systemTemp.createTempSync('font_service_test_');
    AppDirs.setSupportPathForTesting(tempDir.path);

    // Mock binary messenger channel for FontLoader: flutter/assets
    // FontLoader sends the loaded font using flutter/assets method channel
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger.setMockMethodCallHandler(
      SystemChannels.skia, // Or any other channel FontLoader might use
      (MethodCall methodCall) async {
        return null;
      },
    );

    // FontLoader interactions are isolated to verify registration without native font rasterization.
    service = FontService.instance;
  });

  tearDown(() {
    try {
      tempDir.deleteSync(recursive: true);
    } catch (e) {
      debugPrint('Directory cleanup error in font_service_test: $e');
    }
    // Reset loaded fonts of service to avoid test pollution
    service.resetForTesting();
  });

  group('FontService Tests', () {
    test('init should create fonts directory and initialize successfully', () async {
      await service.init();
      expect(service.fontsDirectory, isNotEmpty);
      expect(Directory(service.fontsDirectory).existsSync(), isTrue);
    });

    test('should import and register custom TTF/OTF font file', () async {
      await service.init();

      // Create a mock font fixture
      final mockFontFile = File('${tempDir.path}/TestFont-Regular.ttf');
      mockFontFile.writeAsBytesSync(List.generate(100, (i) => i));

      // Import the font
      final fontName = await service.importFont(mockFontFile.path);

      // Verify normalization and list addition
      expect(fontName, equals('TestFont'));
      expect(service.availableFonts, contains('TestFont'));

      // Check if file is copied to fonts directory
      final copiedFile = File('${service.fontsDirectory}/Custom/TestFont-Regular.ttf');
      expect(copiedFile.existsSync(), isTrue);
    });

    test('should register and unregister font successfully', () async {
      await service.init();

      final mockFontFile = File('${tempDir.path}/AnotherFont.otf');
      mockFontFile.writeAsBytesSync(List.generate(100, (i) => i));

      await service.registerDownloadedFont(mockFontFile.path);
      expect(service.availableFonts, contains('AnotherFont'));

      service.unregisterFont('AnotherFont');
      expect(service.availableFonts, isNot(contains('AnotherFont')));
    });

    test('should scan and load existing fonts on initialization', () async {
      // First ensure the directory exists and has a font in it
      final fontsPath = '${tempDir.path}/fonts';
      final customFontsPath = '$fontsPath/Custom';
      Directory(customFontsPath).createSync(recursive: true);
      
      final existingFont = File('$customFontsPath/PreExisting-Regular.ttf');
      existingFont.writeAsBytesSync(List.generate(100, (i) => i));

      // Re-initialize with pre-populated directories
      await service.init();

      // It should automatically register PreExisting font
      expect(service.availableFonts, contains('PreExisting'));
    });

    test('should import font bytes and normalize name', () async {
      await service.init();
      
      final bytes = Uint8List.fromList(List.generate(100, (i) => i));
      final fontName = await service.importFontBytes(bytes, 'MyCustomFont-Bold');
      
      expect(fontName, equals('MyCustomFont'));
      expect(service.availableFonts, contains('MyCustomFont'));
      expect(service.availableFonts, isNot(contains('MyCustomFont-Bold')));
    });
  });
}
