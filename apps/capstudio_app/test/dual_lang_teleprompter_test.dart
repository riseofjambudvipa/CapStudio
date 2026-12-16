// SPDX-License-Identifier: Apache-2.0

import 'dart:io';

import 'package:capstudio_app/features/editor/dual_lang_teleprompter.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/exporter/subtitle_ffi_bridge.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('DualLanguageCaptionController — Dual Captions & Offline Translation', () {
    test('manages stacked/primaryOnly/secondaryOnly modes, ratio clamping, and CaptionWord export', () {
      final DualLanguageCaptionController ctrl = DualLanguageCaptionController(enableNativeFfi: false);
      expect(ctrl.primaryLanguage, equals('English'));
      expect(ctrl.secondaryLanguage, equals('Hindi/Hinglish'));
      expect(ctrl.displayMode, equals(DualCaptionDisplayMode.stacked));
      expect(ctrl.lines.length, greaterThanOrEqualTo(2));

      ctrl.setFontSizeRatio(0.2);
      expect(ctrl.fontSizeRatio, closeTo(0.6, 1e-6));
      ctrl.setFontSizeRatio(1.9);
      expect(ctrl.fontSizeRatio, closeTo(1.0, 1e-6));
      ctrl.setFontSizeRatio(double.nan);
      expect(ctrl.fontSizeRatio, closeTo(0.78, 1e-6));

      ctrl.setDisplayMode(DualCaptionDisplayMode.primaryOnly);
      expect(ctrl.displayMode, equals(DualCaptionDisplayMode.primaryOnly));
      ctrl.setDisplayMode(DualCaptionDisplayMode.secondaryOnly);
      expect(ctrl.displayMode, equals(DualCaptionDisplayMode.secondaryOnly));

      final List<CaptionWord> exported = ctrl.exportPrimaryWords();
      expect(exported, isNotEmpty);
      expect(exported.first.text, equals('Build'));
    });

    test('deterministic offline glossary translation supports English <-> Hindi/Hinglish and custom overrides', () {
      final DualLanguageCaptionController ctrl = DualLanguageCaptionController(enableNativeFfi: false);
      final String first = ctrl.translateOffline('Hello friends, build fast video captions today!');
      final String second = ctrl.translateOffline('Hello friends, build fast video captions today!');
      expect(first, equals(second));
      expect(first, equals('Namaste doston, banao tez video captions aaj!'));

      ctrl.addGlossaryEntry('capstudio', 'CapStudio Pro');
      expect(ctrl.translateOffline('Welcome in CapStudio'), equals('Swagat hai mein CapStudio Pro'));
      expect(ctrl.translateOffline('   '), isEmpty);
    });
  });

  group('DualLanguageCaptionController — SRT/VTT/ASS Import & Path Traversal Guard', () {
    test('imports valid SRT, VTT, and ASS text with auto-translated secondary lines', () {
      final DualLanguageCaptionController ctrl = DualLanguageCaptionController(enableNativeFfi: false);

      const String srt = '''
1
00:00:00,000 --> 00:00:01,500
Hello friends

2
00:00:01,600 --> 00:00:03,200
Build fast captions now
''';
      final SubtitleImportResult srtRes = ctrl.importSubtitleText(content: srt, format: 'srt');
      expect(srtRes.ok, isTrue);
      expect(srtRes.cueCount, equals(2));
      expect(ctrl.lines.first.primaryText, equals('Hello friends'));
      expect(ctrl.lines.first.secondaryText, equals('Namaste doston'));

      const String vtt = '''
WEBVTT

00:00.200 --> 00:01.800
Welcome creators today
''';
      final SubtitleImportResult vttRes = ctrl.importSubtitleText(content: vtt, format: 'vtt');
      expect(vttRes.ok, isTrue);
      expect(vttRes.cueCount, equals(1));
      expect(ctrl.lines.first.startMs, equals(200));
      expect(ctrl.lines.first.secondaryText, equals('Swagat hai creators aaj'));

      const String ass = '''
[Script Info]
Title: Demo
[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
Dialogue: 0,0:00:00.50,0:00:02.25,Default,,0,0,0,,{\\b1}Watch\\Nnow
''';
      final SubtitleImportResult assRes = ctrl.importSubtitleText(content: ass, format: 'ass');
      expect(assRes.ok, isTrue);
      expect(assRes.cueCount, equals(1));
      expect(ctrl.lines.first.primaryText, equals('Watch now'));
      expect(ctrl.lines.first.secondaryText, equals('Dekho abhi'));
    });

    test('imports real SRT file from temp directory and rejects unsafe traversal or malformed inputs', () {
      final DualLanguageCaptionController ctrl = DualLanguageCaptionController(enableNativeFfi: false);
      final Directory tempDir = Directory.systemTemp.createTempSync('capstudio_m11_4_');
      addTearDown(() => tempDir.deleteSync(recursive: true));

      final File srtFile = File('${tempDir.path}${Platform.pathSeparator}sample.srt')
        ..writeAsStringSync('1\n00:00:00,000 --> 00:00:01,000\nStart now\n');
      final SubtitleImportResult okRes = ctrl.importSubtitleFile(filePath: srtFile.path);
      expect(okRes.ok, isTrue);
      expect(ctrl.lines.single.primaryText, equals('Start now'));

      const List<String> unsafePaths = <String>[
        '../secret.srt',
        'sub/../../etc/passwd.srt',
        r'sub\..\..\secret.vtt',
        'file:///tmp/demo.srt',
        'demo.srt\x00.txt',
        'script.exe',
        '',
      ];
      for (final String bad in unsafePaths) {
        expect(DualLanguageCaptionController.isSafeSubtitlePath(bad), isFalse, reason: bad);
        final SubtitleImportResult denied = ctrl.importSubtitleFile(filePath: bad);
        expect(denied.ok, isFalse);
        expect(denied.error, contains('Blocked unsafe'));
      }

      expect(ctrl.importSubtitleText(content: 'abc', format: 'txt').ok, isFalse);
      expect(ctrl.importSubtitleText(content: '   ', format: 'srt').ok, isFalse);
      expect(ctrl.importSubtitleText(content: 'not valid srt', format: 'srt').ok, isFalse);
    });
  });

  group('VoiceTeleprompterController — Fuzzy Monotonic Tracking & Mirror Mode', () {
    test('tracks noisy ASR words monotonically and ignores unrelated speech', () {
      final VoiceTeleprompterController tp = VoiceTeleprompterController(
        initialScript: 'Welcome back creators today we build fast offline kinetic captions in CapStudio',
      );
      expect(normalizedLevenshteinSimilarity('captions', 'captions'), equals(1.0));
      expect(normalizedLevenshteinSimilarity('captions', 'capshons'), closeTo(0.75, 1e-6));
      expect(normalizedLevenshteinSimilarity('captions', ''), equals(0.0));

      final TeleprompterMatchUpdate m1 = tp.advanceWithAsr('today we bild');
      expect(m1.matched, isTrue);
      final int idx1 = tp.currentWordIndex;
      expect(idx1, greaterThanOrEqualTo(4));

      final TeleprompterMatchUpdate noise = tp.advanceWithAsr('banana helicopter umbrella');
      expect(noise.matched, isFalse);
      expect(tp.currentWordIndex, equals(idx1));

      final TeleprompterMatchUpdate backRead = tp.advanceWithAsr('welcome back creators');
      expect(backRead.matched, isFalse);
      expect(tp.currentWordIndex, equals(idx1));

      final TeleprompterMatchUpdate m2 = tp.advanceWithAsr('kinetic capshons in capstudio');
      expect(m2.matched, isTrue);
      expect(tp.currentWordIndex, greaterThan(idx1));
      expect(tp.progressRatio, closeTo(1.0, 1e-6));

      tp.setScrollSpeed(0.1);
      expect(tp.scrollSpeed, closeTo(0.5, 1e-6));
      tp.setScrollSpeed(9.9);
      expect(tp.scrollSpeed, closeTo(2.5, 1e-6));
      tp.setFontSize(4.0);
      expect(tp.fontSize, closeTo(14.0, 1e-6));
      tp.setFontSize(120.0);
      expect(tp.fontSize, closeTo(64.0, 1e-6));
      expect(tp.mirrorHorizontal, isFalse);
      tp.toggleMirrorHorizontal();
      expect(tp.mirrorHorizontal, isTrue);

      tp.reset();
      expect(tp.currentWordIndex, equals(0));
    });
  });

  group('DualLangTeleprompterPanel — 4-Viewport Zero-Overflow & Mirror UI Tests', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(3840, 2160),
    ];

    for (final Size viewport in viewports) {
      testWidgets(
        'renders all 3 tabs with zero overflow at ${viewport.width.toInt()}x${viewport.height.toInt()}',
        (WidgetTester tester) async {
          tester.view.physicalSize = viewport;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
          final void Function(FlutterErrorDetails)? prevHandler = FlutterError.onError;
          FlutterError.onError = (FlutterErrorDetails d) => errors.add(d);

          try {
            final DualLanguageCaptionController capCtrl =
                DualLanguageCaptionController(enableNativeFfi: false);
            final VoiceTeleprompterController tpCtrl = VoiceTeleprompterController();

            for (final DualLangTeleprompterTab tab in DualLangTeleprompterTab.values) {
              await tester.pumpWidget(
                MaterialApp(
                  home: Scaffold(
                    body: DualLangTeleprompterPanel(
                      captionController: capCtrl,
                      teleprompterController: tpCtrl,
                      initialTab: tab,
                    ),
                  ),
                ),
              );
              await tester.pump();
              expect(find.byType(DualLangTeleprompterPanel), findsOneWidget);
            }

            tpCtrl.setMirrorHorizontal(true);
            await tester.pump();
            final Transform flipped = tester.widget<Transform>(
              find.ancestor(
                of: find.byKey(const ValueKey<String>('dlt_teleprompter_glass')),
                matching: find.byType(Transform),
              ).first,
            );
            expect(flipped.transform.storage[0], closeTo(-1.0, 1e-6));
          } finally {
            FlutterError.onError = prevHandler;
          }
          expect(errors, isEmpty, reason: 'Zero RenderFlex overflow allowed');
        },
      );
    }
  });
}
