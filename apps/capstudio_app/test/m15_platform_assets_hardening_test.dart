// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:capstudio_app/core/assets/sha256_util.dart';
import 'package:flutter_test/flutter_test.dart';

const List<int> _pngMagic = <int>[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
const List<int> _icoMagic = <int>[0x00, 0x00, 0x01, 0x00];
const List<int> _ttfMagic = <int>[0x00, 0x01, 0x00, 0x00];

/// Known SHA-256 digests of the stock Flutter blue default icons replaced in M15.3.
const Map<String, String> _stockFlutterIconHashes = <String, String>{
  'android/app/src/main/res/mipmap-xxxhdpi/ic_launcher.png':
      '3c34e1f298d0c9ea3455d46db6b7759c8211a49e9ec6e44b635fc5c87dfb4180',
  'ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-1024x1024@1x.png':
      '7770183009e914112de7d8ef1d235a6a30c5834424858e0d2f8253f6b8d31926',
  'macos/Runner/Assets.xcassets/AppIcon.appiconset/app_icon_512.png':
      '0a91c6c1bf242e54ee179e34629e9ef3e8a6d286c0fce01e302280a8be9277e6',
  'windows/runner/resources/app_icon.ico':
      'c098d3fc85cacff98b8e69811b48e9f0d852fcee278132d794411d978869cbf8',
  'web/icons/Icon-512.png':
      'baccb205ae45f0b421be1657259b4943ac40c95094ab877f3bcbe12cd544dcbe',
  'web/favicon.png':
      '7ab2525f4b86b65d3e4c70358a17e5a1aaf6f437f99cbcc046dad73d59bb9015',
};

(int, int) _readPngDimensions(Uint8List bytes) {
  expect(bytes.length, greaterThanOrEqualTo(24));
  expect(bytes.sublist(0, 8), _pngMagic);
  final header = ByteData.sublistView(bytes, 16, 24);
  return (header.getUint32(0, Endian.big), header.getUint32(4, Endian.big));
}

void main() {
  group('M15.3 — 6-Platform Branded Icons, OS Hardening & Offline OFL Fonts', () {
    test('all 6-platform branded icons have valid magic bytes, exact dimensions, and non-stock SHA-256',
        () {
      final expectedPngs = <String, int>{
        // Android mipmaps
        'android/app/src/main/res/mipmap-mdpi/ic_launcher.png': 48,
        'android/app/src/main/res/mipmap-hdpi/ic_launcher.png': 72,
        'android/app/src/main/res/mipmap-xhdpi/ic_launcher.png': 96,
        'android/app/src/main/res/mipmap-xxhdpi/ic_launcher.png': 144,
        'android/app/src/main/res/mipmap-xxxhdpi/ic_launcher.png': 192,
        // iOS AppIcon.appiconset
        'ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-20x20@1x.png': 20,
        'ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-20x20@2x.png': 40,
        'ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-20x20@3x.png': 60,
        'ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-29x29@1x.png': 29,
        'ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-29x29@2x.png': 58,
        'ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-29x29@3x.png': 87,
        'ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-40x40@1x.png': 40,
        'ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-40x40@2x.png': 80,
        'ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-40x40@3x.png': 120,
        'ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-60x60@2x.png': 120,
        'ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-60x60@3x.png': 180,
        'ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-76x76@1x.png': 76,
        'ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-76x76@2x.png': 152,
        'ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-83.5x83.5@2x.png': 167,
        'ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-1024x1024@1x.png': 1024,
        // macOS AppIcon.appiconset
        'macos/Runner/Assets.xcassets/AppIcon.appiconset/app_icon_16.png': 16,
        'macos/Runner/Assets.xcassets/AppIcon.appiconset/app_icon_32.png': 32,
        'macos/Runner/Assets.xcassets/AppIcon.appiconset/app_icon_64.png': 64,
        'macos/Runner/Assets.xcassets/AppIcon.appiconset/app_icon_128.png': 128,
        'macos/Runner/Assets.xcassets/AppIcon.appiconset/app_icon_256.png': 256,
        'macos/Runner/Assets.xcassets/AppIcon.appiconset/app_icon_512.png': 512,
        'macos/Runner/Assets.xcassets/AppIcon.appiconset/app_icon_1024.png': 1024,
        // Web PWA & favicon
        'web/favicon.png': 16,
        'web/icons/Icon-192.png': 192,
        'web/icons/Icon-512.png': 512,
        'web/icons/Icon-maskable-192.png': 192,
        'web/icons/Icon-maskable-512.png': 512,
      };

      for (final entry in expectedPngs.entries) {
        final file = File(entry.key);
        expect(file.existsSync(), isTrue, reason: 'Missing icon: ${entry.key}');
        final bytes = file.readAsBytesSync();
        final (width, height) = _readPngDimensions(bytes);
        expect(width, entry.value, reason: 'Width mismatch for ${entry.key}');
        expect(height, entry.value, reason: 'Height mismatch for ${entry.key}');

        final stockHash = _stockFlutterIconHashes[entry.key];
        if (stockHash != null) {
          expect(
            computeSha256Hex(bytes),
            isNot(equals(stockHash)),
            reason: 'Stock Flutter icon was not replaced: ${entry.key}',
          );
        }
      }

      // Windows multi-resolution ICO
      final icoFile = File('windows/runner/resources/app_icon.ico');
      expect(icoFile.existsSync(), isTrue);
      final icoBytes = icoFile.readAsBytesSync();
      expect(icoBytes.length, greaterThan(64));
      expect(icoBytes.sublist(0, 4), _icoMagic);
      final imageCount =
          ByteData.sublistView(icoBytes, 4, 6).getUint16(0, Endian.little);
      expect(imageCount, greaterThanOrEqualTo(4));
      expect(
        computeSha256Hex(icoBytes),
        isNot(equals(_stockFlutterIconHashes['windows/runner/resources/app_icon.ico'])),
      );
    });

    test('OS security and polish hardening markers are present across all 5 targets', () {
      final winMain = File('windows/runner/main.cpp').readAsStringSync();
      expect(
        winMain,
        contains('::SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_DEFAULT_DIRS);'),
      );

      final macWindow =
          File('macos/Runner/MainFlutterWindow.swift').readAsStringSync();
      expect(macWindow, contains('SPDX-License-Identifier: Apache-2.0'));
      expect(macWindow, contains('self.minSize = NSSize(width: 800, height: 500)'));

      final androidManifest =
          File('android/app/src/main/AndroidManifest.xml').readAsStringSync();
      expect(androidManifest, contains('android:largeHeap="true"'));

      final linuxDesktop = File('linux/capstudio.desktop').readAsStringSync();
      expect(linuxDesktop, contains('SPDX-License-Identifier: Apache-2.0'));
      expect(linuxDesktop, contains('[Desktop Entry]'));
      expect(linuxDesktop, contains('Name=CapStudio'));

      final linuxMeta =
          File('linux/com.capstudio.app.metainfo.xml').readAsStringSync();
      expect(linuxMeta, contains('SPDX-License-Identifier: Apache-2.0'));
      expect(linuxMeta, contains('<id>com.capstudio.app</id>'));
      expect(linuxMeta, contains('<project_license>Apache-2.0</project_license>'));
      expect(linuxMeta, contains('version="0.1.0"'));

      final coiSw = File('web/coi-serviceworker.js').readAsStringSync();
      expect(coiSw, contains('SPDX-License-Identifier: Apache-2.0'));
      expect(coiSw, contains('Cross-Origin-Opener-Policy'));
      expect(coiSw, contains('Cross-Origin-Embedder-Policy'));
    });

    test('offline OFL-1.1 Devanagari & Arabic fonts exist with TrueType magic and deduplicated catalog',
        () {
      const requiredFonts = <String>[
        'assets/fonts/NotoSansDevanagari-Variable.ttf',
        'assets/fonts/NotoSansArabic-Variable.ttf',
      ];
      for (final fontPath in requiredFonts) {
        final file = File(fontPath);
        expect(file.existsSync(), isTrue, reason: 'Missing offline font: $fontPath');
        final bytes = file.readAsBytesSync();
        expect(bytes.length, greaterThan(100000));
        expect(bytes.sublist(0, 4), _ttfMagic);
      }

      final license = File('assets/fonts/LICENSE.txt').readAsStringSync();
      expect(license, contains('SIL Open Font License (OFL) Version 1.1'));
      expect(license, contains('Noto Sans Devanagari'));
      expect(license, contains('Noto Sans Arabic'));

      final catalog = jsonDecode(
        File('assets/fonts/font_catalog.json').readAsStringSync(),
      ) as Map<String, dynamic>;
      final fonts = (catalog['fonts'] as List<dynamic>)
          .cast<Map<String, dynamic>>();

      final filenames = <String>{};
      final hashes = <String>{};
      for (final entry in fonts) {
        final fn = entry['filename'] as String;
        final sha = entry['sha256'] as String;
        expect(filenames.add(fn), isTrue, reason: 'Duplicate font filename: $fn');
        expect(hashes.add(sha), isTrue, reason: 'Duplicate font sha256: $sha ($fn)');
      }

      expect(catalog['total_fonts'], fonts.length);
      final bundledNames = fonts
          .where((e) => e['bundled_offline'] == true)
          .map((e) => e['filename'] as String)
          .toSet();
      expect(bundledNames, contains('NotoSansDevanagari-Variable.ttf'));
      expect(bundledNames, contains('NotoSansArabic-Variable.ttf'));
      expect(catalog['bundled_core_fonts'], bundledNames.length);

      final pubspec = File('pubspec.yaml').readAsStringSync();
      expect(pubspec, contains('assets/fonts/NotoSansDevanagari-Variable.ttf'));
      expect(pubspec, contains('assets/fonts/NotoSansArabic-Variable.ttf'));
    });
  });
}
