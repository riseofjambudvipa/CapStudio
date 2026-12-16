// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/features/studio_manager/brand_kit_proxy_fonts_panel.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('CustomFontImporter fail-closed magic-byte validation', () {
    test('accepts TTF (00 01 00 00 and true) and OTF (OTTO) headers', () {
      final CustomFontImporter importer = CustomFontImporter();

      final FontValidationResult ttfNum = importer.registerFont(
        familyName: 'CreatorSans',
        bytes: Uint8List.fromList(<int>[0x00, 0x01, 0x00, 0x00, 0x10, 0x20]),
      );
      expect(ttfNum.isValid, isTrue);
      expect(ttfNum.format, 'TTF');

      final FontValidationResult ttfTrue = importer.registerFont(
        familyName: 'AppleTrue',
        bytes: Uint8List.fromList(<int>[0x74, 0x72, 0x75, 0x65, 0x00]),
      );
      expect(ttfTrue.isValid, isTrue);
      expect(ttfTrue.format, 'TTF');

      final FontValidationResult otf = importer.registerFont(
        familyName: 'EditorialSerif',
        bytes: Uint8List.fromList(<int>[0x4F, 0x54, 0x54, 0x4F, 0x99]),
      );
      expect(otf.isValid, isTrue);
      expect(otf.format, 'OTF');
      expect(importer.registeredFonts.length, 3);
    });

    test('rejects invalid magic bytes, truncated payloads, and empty names', () {
      final CustomFontImporter importer = CustomFontImporter();

      final FontValidationResult shortPayload = importer.registerFont(
        familyName: 'Broken',
        bytes: Uint8List.fromList(<int>[0x00, 0x01]),
      );
      expect(shortPayload.isValid, isFalse);

      final FontValidationResult pngHeader = importer.registerFont(
        familyName: 'FakePng',
        bytes: Uint8List.fromList(<int>[0x89, 0x50, 0x4E, 0x47, 0x0D]),
      );
      expect(pngHeader.isValid, isFalse);
      expect(importer.lastError, contains('Unsupported font header'));

      final FontValidationResult emptyName = importer.registerFont(
        familyName: '   ',
        bytes: Uint8List.fromList(<int>[0x4F, 0x54, 0x54, 0x4F]),
      );
      expect(emptyName.isValid, isFalse);
      expect(importer.registeredFonts, isEmpty);
    });
  });

  group('Validators & WCAG-AA contrast', () {
    test('path traversal guard rejects .. and NUL bytes', () {
      expect(isSafeMediaPath('recovered/clip.mp4'), isTrue);
      expect(isSafeMediaPath('../secret.mp4'), isFalse);
      expect(isSafeMediaPath('a/../../b.mp4'), isFalse);
      expect(isSafeMediaPath(r'a\..\b.mp4'), isFalse);
      expect(isSafeMediaPath(''), isFalse);
      expect(isSafeMediaPath('bad\u0000path.mp4'), isFalse);
    });

    test('WCAG contrast accurately distinguishes AA pass vs fail', () {
      expect(computeWcagContrastRatio('#000000', '#FFFFFF'), closeTo(21.0, 0.1));
      expect(computeWcagContrastRatio('#777777', '#888888'), lessThan(4.5));
      expect(isValidHexColor('#0F172A'), isTrue);
      expect(isValidHexColor('#FFF'), isFalse);
    });
  });

  group('BrandKitProxyFontsPanel interactive flows', () {
    testWidgets('BrandKit CRUD, Proxy relink guard, Custom Font & CC0 clips', (
      WidgetTester tester,
    ) async {
      tester.view.physicalSize = const Size(1280, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final CustomFontImporter importer = CustomFontImporter();
      Cc0DemoClip? launched;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: BrandKitProxyFontsPanel(
              fontImporter: importer,
              onDemoClipLaunched: (Cc0DemoClip c) => launched = c,
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      // 1. Brand Kit CRUD + invalid hex rejection + WCAG badge.
      expect(find.byKey(const Key('bk_wcag_kit_default')), findsOneWidget);
      await tester.enterText(find.byKey(const Key('bk_primary_field')), 'BADHEX');
      await tester.tap(find.byKey(const Key('bk_save_btn')));
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('bk_error_text')), findsOneWidget);

      await tester.enterText(find.byKey(const Key('bk_primary_field')), '#111827');
      await tester.enterText(find.byKey(const Key('bk_accent_field')), '#FDE047');
      await tester.tap(find.byKey(const Key('bk_save_btn')));
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('bk_item_kit_2')), findsOneWidget);

      await tester.tap(find.byKey(const Key('bk_delete_kit_2')));
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('bk_item_kit_2')), findsNothing);

      // 2. Proxy toggle & relink path-traversal rejection + valid relink.
      await tester.tap(find.byKey(const Key('proxy_540p_switch')));
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('proxy_missing_warning')), findsOneWidget);

      await tester.enterText(
        find.byKey(const Key('proxy_relink_path_field')),
        '../../etc/passwd',
      );
      await tester.tap(find.byKey(const Key('proxy_relink_btn_clip_01')));
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('proxy_relink_error')), findsOneWidget);
      expect(find.text('clip_01: missing'), findsOneWidget);

      await tester.enterText(
        find.byKey(const Key('proxy_relink_path_field')),
        'recovered/clip_01.mp4',
      );
      await tester.tap(find.byKey(const Key('proxy_relink_btn_clip_01')));
      await tester.pumpAndSettle();
      expect(find.text('clip_01: relinked'), findsOneWidget);
      expect(find.byKey(const Key('proxy_missing_warning')), findsNothing);

      // 3. Custom font importer updates UI.
      importer.registerFont(
        familyName: 'NeonDisplay',
        bytes: Uint8List.fromList(<int>[0x4F, 0x54, 0x54, 0x4F, 0x01]),
      );
      await tester.pumpAndSettle();
      expect(find.text('Custom Fonts (1)'), findsOneWidget);
      expect(find.text('NeonDisplay [OTF]'), findsOneWidget);

      // 4. CC0 Demo Clips launcher (3 deterministic 5s clips).
      expect(kCc0DemoClips.length, 3);
      await tester.ensureVisible(
        find.byKey(const Key('cc0_launch_cc0_talking_head_9_16')),
      );
      await tester.tap(find.byKey(const Key('cc0_launch_cc0_talking_head_9_16')));
      await tester.pumpAndSettle();
      expect(launched?.title, 'Talking Head 9:16');
      expect(launched?.durationSeconds, 5);
    });
  });

  group('4-viewport zero-overflow matrix (120x240 to 3840x2160)', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(390, 844),
      Size(1280, 720),
      Size(3840, 2160),
    ];

    for (final Size viewport in viewports) {
      testWidgets(
        'zero RenderFlex overflow at ${viewport.width.toInt()}x${viewport.height.toInt()}',
        (WidgetTester tester) async {
          final List<FlutterErrorDetails> captured = <FlutterErrorDetails>[];
          final FlutterExceptionHandler? prev = FlutterError.onError;
          FlutterError.onError = (FlutterErrorDetails d) => captured.add(d);
          addTearDown(() => FlutterError.onError = prev);

          tester.view.physicalSize = viewport;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          await tester.pumpWidget(
            const MaterialApp(
              home: Scaffold(body: BrandKitProxyFontsPanel()),
            ),
          );
          await tester.pumpAndSettle();

          final List<FlutterErrorDetails> overflows = captured
              .where(
                (FlutterErrorDetails d) =>
                    d.exceptionAsString().contains('RenderFlex overflowed'),
              )
              .toList();
          expect(overflows, isEmpty);
          expect(captured, isEmpty);
          expect(tester.takeException(), isNull);
        },
      );
    }
  });
}
