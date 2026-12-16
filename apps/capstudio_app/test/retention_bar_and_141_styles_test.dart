// SPDX-License-Identifier: Apache-2.0

import 'dart:convert';

import 'package:capstudio_app/features/editor/caption_style_parity_ext.dart';
import 'package:capstudio_app/features/editor/caption_style_registry.dart';
import 'package:capstudio_app/features/editor/retention_progress_bar.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('141/141 Caption Style Parity & JSON Import/Export', () {
    test('combines 120 base + 21 extended = 141 unique IDs with zero collisions',
        () {
      expect(CaptionStyleRegistry.allStyles.length, equals(120));
      expect(kExtended21CaptionPresets.length, equals(21));
      expect(CaptionStyleParityCatalog.totalCount, equals(141));
      expect(CaptionStyleParityCatalog.allPresets.length, equals(141));

      final Set<String> baseIds =
          CaptionStyleRegistry.allStyles.map((KineticCaptionStyle s) => s.id).toSet();
      final Set<String> extIds =
          kExtended21CaptionPresets.map((KineticCaptionStyle s) => s.id).toSet();

      expect(baseIds.length, equals(120));
      expect(extIds.length, equals(21));
      expect(baseIds.intersection(extIds), isEmpty);

      final Set<String> combinedIds = CaptionStyleParityCatalog.allPresets
          .map((KineticCaptionStyle s) => s.id)
          .toSet();
      expect(combinedIds.length, equals(141));

      // Verify all 6 creator genres are covered in the 21 extended styles.
      expect(kExtendedPresetGenres.length, equals(21));
      expect(
        kExtendedPresetGenres.values.toSet(),
        equals(ExtendedCaptionGenre.values.toSet()),
      );

      // Lookup works for both base and extended styles.
      expect(
        CaptionStyleParityCatalog.findById('doc_field_notes')?.name,
        equals('Doc Field Notes'),
      );
      expect(
        CaptionStyleParityCatalog.findById('desi_chai_tapri')?.name,
        equals('Desi Chai Tapri'),
      );
      expect(
        CaptionStyleParityCatalog.findById('viral_shorts_hormozi_gold')?.name,
        equals('Hormozi Gold'),
      );
    });

    test('deterministic JSON export and lossless import roundtrip for all 141 styles',
        () {
      for (final KineticCaptionStyle style
          in CaptionStyleParityCatalog.allPresets) {
        final String jsonA = CaptionStyleParityCatalog.exportPresetJson(style);
        final String jsonB = CaptionStyleParityCatalog.exportPresetJson(style);
        expect(jsonA, equals(jsonB), reason: 'Export must be deterministic');

        final KineticCaptionStyle restored =
            CaptionStyleParityCatalog.importPresetJson(jsonA);
        expect(restored.id, equals(style.id));
        expect(restored.name, equals(style.name));
        expect(restored.category, equals(style.category));
        expect(restored.animationPreset, equals(style.animationPreset));
        expect(restored.fillColor.toARGB32(), equals(style.fillColor.toARGB32()));
        expect(
          restored.highlightColor.toARGB32(),
          equals(style.highlightColor.toARGB32()),
        );
        expect(
          restored.strokeColor.toARGB32(),
          equals(style.strokeColor.toARGB32()),
        );
        expect(
          restored.backgroundColor.toARGB32(),
          equals(style.backgroundColor.toARGB32()),
        );
        expect(restored.fontWeight, equals(style.fontWeight));
        expect(restored.defaultSfx, equals(style.defaultSfx));
        expect(restored.uppercaseDefault, equals(style.uppercaseDefault));
        expect(restored.letterSpacing, closeTo(style.letterSpacing, 1e-9));
        expect(restored.strokeWidth, closeTo(style.strokeWidth, 1e-9));
      }
    });

    test('fail-closed JSON import rejects malformed, invalid, and oversized payloads',
        () {
      final String validJson = CaptionStyleParityCatalog.exportPresetJson(
        kExtended21CaptionPresets.first,
      );
      Map<String, dynamic> cloneValid() =>
          Map<String, dynamic>.from(jsonDecode(validJson) as Map<String, dynamic>);

      // Empty & malformed syntax
      expect(
        () => CaptionStyleParityCatalog.importPresetJson(''),
        throwsFormatException,
      );
      expect(
        () => CaptionStyleParityCatalog.importPresetJson('{not valid json'),
        throwsFormatException,
      );
      expect(
        () => CaptionStyleParityCatalog.importPresetJson('[]'),
        throwsFormatException,
      );

      // Oversized payload (> 16 KiB)
      final String oversized =
          '{"schemaVersion":1,"padding":"${'a' * 20000}"}';
      expect(
        () => CaptionStyleParityCatalog.importPresetJson(oversized),
        throwsFormatException,
      );

      // Missing required field
      final Map<String, dynamic> missingName = cloneValid()..remove('name');
      expect(
        () => CaptionStyleParityCatalog.importPresetJson(jsonEncode(missingName)),
        throwsFormatException,
      );

      // Invalid hex colors
      for (final String badColor in <String>['red', '#12345', '#GGGGGG', '']) {
        final Map<String, dynamic> badColorMap = cloneValid()
          ..['fillColor'] = badColor;
        expect(
          () => CaptionStyleParityCatalog.importPresetJson(
            jsonEncode(badColorMap),
          ),
          throwsFormatException,
        );
      }

      // Scale & stroke bounds violation
      final Map<String, dynamic> badStroke = cloneValid()
        ..['strokeWidth'] = 99.0;
      expect(
        () => CaptionStyleParityCatalog.importPresetJson(jsonEncode(badStroke)),
        throwsFormatException,
      );

      final Map<String, dynamic> badScale = cloneValid()..['scale'] = 9.5;
      expect(
        () => CaptionStyleParityCatalog.importPresetJson(jsonEncode(badScale)),
        throwsFormatException,
      );

      // Invalid fontWeight and schemaVersion
      final Map<String, dynamic> badWeight = cloneValid()..['fontWeight'] = 450;
      expect(
        () => CaptionStyleParityCatalog.importPresetJson(jsonEncode(badWeight)),
        throwsFormatException,
      );

      final Map<String, dynamic> badSchema = cloneValid()
        ..['schemaVersion'] = 99;
      expect(
        () => CaptionStyleParityCatalog.importPresetJson(jsonEncode(badSchema)),
        throwsFormatException,
      );
    });
  });

  group('Retention Progress Bar Curve Math', () {
    test('exact endpoints, clamping, and strict monotonicity for all curves',
        () {
      for (final RetentionBarCurve curve in RetentionBarCurve.values) {
        expect(evaluateRetentionProgress(0.0, curve), equals(0.0));
        expect(evaluateRetentionProgress(1.0, curve), equals(1.0));
        expect(evaluateRetentionProgress(-0.5, curve), equals(0.0));
        expect(evaluateRetentionProgress(1.5, curve), equals(1.0));
        expect(evaluateRetentionProgress(double.nan, curve), equals(0.0));

        double previous = -1.0;
        for (int i = 0; i <= 100; i++) {
          final double raw = i / 100.0;
          final double value = evaluateRetentionProgress(raw, curve);
          expect(value, inInclusiveRange(0.0, 1.0));
          expect(
            value,
            greaterThan(previous),
            reason: '${curve.name} must be strictly monotonic at $raw',
          );
          previous = value;
        }
      }
    });

    test('fastStartEased and logarithmicHook advance faster in first 30%', () {
      expect(
        evaluateRetentionProgress(0.25, RetentionBarCurve.fastStartEased),
        greaterThan(0.25),
      );
      expect(
        evaluateRetentionProgress(0.25, RetentionBarCurve.logarithmicHook),
        greaterThan(0.25),
      );
      expect(
        evaluateRetentionProgress(0.25, RetentionBarCurve.linear),
        closeTo(0.25, 1e-9),
      );
    });
  });

  group('RetentionProgressBarOverlay Viewport Rendering', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(3840, 2160),
    ];

    for (final Size viewport in viewports) {
      testWidgets(
          'renders cleanly with zero overflow at ${viewport.width.toInt()}x${viewport.height.toInt()}',
          (WidgetTester tester) async {
        tester.view.physicalSize = viewport;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
        final void Function(FlutterErrorDetails)? priorOnError =
            FlutterError.onError;
        FlutterError.onError = (FlutterErrorDetails details) {
          errors.add(details);
        };
        addTearDown(() {
          FlutterError.onError = priorOnError;
        });

        for (final RetentionBarEdge edge in RetentionBarEdge.values) {
          await tester.pumpWidget(
            MaterialApp(
              home: Scaffold(
                body: RetentionProgressBarOverlay(
                  progress: 0.35,
                  config: RetentionProgressBarConfig(
                    enabled: true,
                    heightPx: 6.0,
                    edge: edge,
                    glowIntensity: 0.6,
                    curve: RetentionBarCurve.fastStartEased,
                  ),
                  child: const ColoredBox(color: Color(0xFF09090B)),
                ),
              ),
            ),
          );
          await tester.pump();

          expect(find.byType(RetentionProgressBarOverlay), findsOneWidget);
          expect(find.byType(RepaintBoundary), findsWidgets);
          expect(find.byType(CustomPaint), findsWidgets);
        }

        expect(errors, isEmpty, reason: 'Zero layout/render overflow allowed');
      });
    }

    testWidgets('disabled config omits progress bar painter',
        (WidgetTester tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: RetentionProgressBarOverlay(
              progress: 0.5,
              config: RetentionProgressBarConfig(enabled: false),
            ),
          ),
        ),
      );
      expect(find.byType(SizedBox), findsOneWidget);
    });
  });
}
