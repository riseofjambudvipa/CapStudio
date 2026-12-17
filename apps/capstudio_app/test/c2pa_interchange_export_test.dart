// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';

import 'package:capstudio_app/features/exporter/c2pa_interchange_card.dart';
import 'package:capstudio_app/features/exporter/c2pa_interchange_model.dart';
import 'package:capstudio_app/features/exporter/export_studio_screen.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('C2paInterchangeGenerator — OTIO, FCPXML 1.11 & C2PA 2.5 Manifest', () {
    test('generates deterministic OTIO JSON and C2PA 2.5 c2pa.hash.bmff.v3 claim', () {
      const C2paInterchangeConfig cfg = C2paInterchangeConfig(
        c2paEnabled: true,
        containsSyntheticMedia: false,
        creatorName: 'Ada Lovelace',
        projectTitle: 'Launch Documentary',
        interchangeFormat: NleInterchangeFormat.otio,
        timebase: SmpteTimebase.fps23976,
        durationSeconds: 30.0,
        width: 3840,
        height: 2160,
        outputFilename: 'launch_doc.otio',
      );

      final C2paInterchangeArtifact first = C2paInterchangeGenerator.generateArtifact(cfg);
      final C2paInterchangeArtifact second = C2paInterchangeGenerator.generateArtifact(cfg);

      expect(first.isValid, isTrue);
      expect(first.errors, isEmpty);
      expect(first.payload, isNotNull);
      expect(first.c2paClaimJson, isNotNull);
      expect(first.payload, equals(second.payload));
      expect(first.c2paClaimJson, equals(second.c2paClaimJson));

      final Map<String, dynamic> otio = jsonDecode(first.payload!) as Map<String, dynamic>;
      expect(otio['OTIO_SCHEMA'], equals('Timeline.1'));
      expect(otio['name'], equals('Launch Documentary'));
      final Map<String, dynamic> meta =
          (otio['metadata'] as Map<String, dynamic>)['capstudio'] as Map<String, dynamic>;
      expect(meta['creator'], equals('Ada Lovelace'));
      expect(meta['c2pa_hash_assertion'], equals('c2pa.hash.bmff.v3'));
      expect(meta['timebase'], equals('23.976'));
      expect(meta['drop_frame'], isFalse);

      final Map<String, dynamic> claim = jsonDecode(first.c2paClaimJson!) as Map<String, dynamic>;
      expect(claim['spec_version'], equals('2.5'));
      final List<dynamic> assertions = claim['assertions'] as List<dynamic>;
      expect(
        assertions.any((dynamic a) => (a as Map<String, dynamic>)['label'] == 'c2pa.hash.bmff.v3'),
        isTrue,
      );
      expect(first.c2paClaimJson!, contains('digitalCapture'));
      expect(first.c2paClaimJson!, contains('Ada Lovelace'));
    });

    test('generates deterministic FCPXML 1.11 with 29.97 DF and AI synthetic disclosure', () {
      const C2paInterchangeConfig cfg = C2paInterchangeConfig(
        c2paEnabled: true,
        containsSyntheticMedia: true,
        creatorName: 'Studio & Co <AI>',
        projectTitle: 'Broadcast "Promo" 29.97',
        interchangeFormat: NleInterchangeFormat.fcpxml111,
        timebase: SmpteTimebase.fps2997df,
        durationSeconds: 10.0,
        width: 1920,
        height: 1080,
        outputFilename: 'broadcast_promo.fcpxml',
        clips: <InterchangeClipSpec>[
          InterchangeClipSpec(
            id: 'c1',
            name: 'Intro <A&B>',
            mediaRelativePath: 'media/intro_shot.mov',
            startSeconds: 0.0,
            durationSeconds: 10.0,
          ),
        ],
      );

      final C2paInterchangeArtifact a1 = C2paInterchangeGenerator.generateArtifact(cfg);
      final C2paInterchangeArtifact a2 = C2paInterchangeGenerator.generateArtifact(cfg);

      expect(a1.isValid, isTrue);
      expect(a1.payload, equals(a2.payload));
      expect(a1.payload, contains('<fcpxml version="1.11">'));
      expect(a1.payload, contains('frameDuration="1001/30000s"'));
      expect(a1.payload, contains('tcFormat="DF"'));
      expect(a1.payload, contains('Studio &amp; Co &lt;AI&gt;'));
      expect(a1.payload, contains('Intro &lt;A&amp;B&gt;'));
      expect(a1.payload, contains('value="c2pa.hash.bmff.v3"'));
      expect(a1.payload, contains('com.capstudio.c2pa.containsSyntheticMedia" value="true"'));
      expect(a1.c2paClaimJson, contains('trainedAlgorithmicMedia'));

      // Unsigned mode still produces valid FCPXML but omits C2PA claim JSON.
      final C2paInterchangeArtifact unsigned =
          C2paInterchangeGenerator.generateArtifact(cfg.copyWith(c2paEnabled: false));
      expect(unsigned.isValid, isTrue);
      expect(unsigned.payload, isNotNull);
      expect(unsigned.c2paClaimJson, isNull);
    });

    test('fails closed on empty creator, empty title, invalid timebase, and path traversal', () {
      const C2paInterchangeConfig base = C2paInterchangeConfig();

      final C2paInterchangeArtifact emptyCreator =
          C2paInterchangeGenerator.generateArtifact(base.copyWith(creatorName: '   '));
      expect(emptyCreator.isValid, isFalse);
      expect(emptyCreator.payload, isNull);
      expect(emptyCreator.c2paClaimJson, isNull);

      final C2paInterchangeArtifact emptyTitle =
          C2paInterchangeGenerator.generateArtifact(base.copyWith(projectTitle: ''));
      expect(emptyTitle.isValid, isFalse);
      expect(emptyTitle.payload, isNull);

      final C2paInterchangeArtifact badTimebase =
          C2paInterchangeGenerator.generateArtifact(base, timebaseIdOverride: '47.95');
      expect(badTimebase.isValid, isFalse);
      expect(badTimebase.payload, isNull);
      expect(badTimebase.errors.join(' '), contains('47.95'));

      for (final String badPath in const <String>[
        '../escape.otio',
        'nested/../../escape.otio',
        '/etc/passwd',
        r'C:\Windows\system.ini',
        r'dir\file.otio',
        '',
      ]) {
        final C2paInterchangeArtifact badOut =
            C2paInterchangeGenerator.generateArtifact(base.copyWith(outputFilename: badPath));
        expect(badOut.isValid, isFalse, reason: 'Expected rejection for outputFilename "$badPath"');
        expect(badOut.payload, isNull);
      }

      final C2paInterchangeArtifact badClipPath = C2paInterchangeGenerator.generateArtifact(
        base.copyWith(
          clips: const <InterchangeClipSpec>[
            InterchangeClipSpec(
              id: 'evil',
              name: 'Clip',
              mediaRelativePath: '../../secret.mp4',
              startSeconds: 0,
              durationSeconds: 5,
            ),
          ],
        ),
      );
      expect(badClipPath.isValid, isFalse);
      expect(badClipPath.payload, isNull);
    });
  });

  group('C2paInterchangeCard — Interactive E2E', () {
    testWidgets(
      'toggles C2PA 2.5, synthetic media, creator assertion, FCPXML 1.11, and 29.97 DF preview',
      (WidgetTester tester) async {
        tester.view.physicalSize = const Size(1280, 720);
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        final C2paInterchangeController controller = C2paInterchangeController();
        addTearDown(controller.dispose);

        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: SingleChildScrollView(
                padding: const EdgeInsets.all(16),
                child: C2paInterchangeCard(controller: controller),
              ),
            ),
          ),
        );
        await tester.pumpAndSettle();

        expect(find.byKey(const Key('c2pa_interchange_card')), findsOneWidget);
        expect(find.text('C2PA 2.5 · Ready'), findsOneWidget);

        // Toggle C2PA off then back on.
        await tester.tap(find.byKey(const Key('c2pa_enabled_switch')));
        await tester.pumpAndSettle();
        expect(controller.config.c2paEnabled, isFalse);
        expect(find.text('C2PA Off'), findsOneWidget);

        await tester.tap(find.byKey(const Key('c2pa_enabled_switch')));
        await tester.pumpAndSettle();
        expect(controller.config.c2paEnabled, isTrue);

        // Enable synthetic media disclosure.
        await tester.tap(find.byKey(const Key('c2pa_synthetic_media_switch')));
        await tester.pumpAndSettle();
        expect(controller.config.containsSyntheticMedia, isTrue);
        expect(find.text('C2PA 2.5 · AI'), findsOneWidget);

        // Fail-closed validation when creator field is cleared, then recover.
        await tester.enterText(find.byKey(const Key('c2pa_creator_field')), '   ');
        await tester.pumpAndSettle();
        expect(find.text('Claim Blocked'), findsOneWidget);

        await tester.enterText(find.byKey(const Key('c2pa_creator_field')), 'Grace Hopper');
        await tester.pumpAndSettle();
        expect(controller.config.creatorName, equals('Grace Hopper'));
        expect(find.text('C2PA 2.5 · AI'), findsOneWidget);

        // Switch to Final Cut Pro .fcpxml 1.11 and 29.97 DF timebase, then preview & validate.
        await tester.tap(find.byKey(const Key('nle_format_fcpxml111')));
        await tester.tap(find.byKey(const Key('nle_timebase_29.97_df')));
        await tester.tap(find.byKey(const Key('nle_preview_validate_button')));
        await tester.pumpAndSettle();

        expect(controller.config.interchangeFormat, equals(NleInterchangeFormat.fcpxml111));
        expect(controller.config.timebase, equals(SmpteTimebase.fps2997df));
        expect(controller.lastPreview?.isValid, isTrue);
        expect(find.byKey(const Key('nle_preview_summary')), findsOneWidget);
        expect(find.textContaining('FCPXML · 29.97 DF'), findsOneWidget);
        expect(find.textContaining('<fcpxml version="1.11">'), findsOneWidget);
        expect(tester.takeException(), isNull);
      },
    );
  });

  group('4-Viewport Zero-Overflow Matrix (120x240 .. 3840x2160)', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(3840, 2160),
    ];

    for (final Size size in viewports) {
      testWidgets(
        'C2paInterchangeCard renders with zero overflow at ${size.width.toInt()}x${size.height.toInt()}',
        (WidgetTester tester) async {
          tester.view.physicalSize = size;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          final C2paInterchangeController ctrl = C2paInterchangeController();
          ctrl.previewAndValidate();
          addTearDown(ctrl.dispose);

          await tester.pumpWidget(
            MaterialApp(
              home: Scaffold(
                body: SingleChildScrollView(
                  padding: EdgeInsets.all(size.width < 260 ? 4 : 16),
                  child: C2paInterchangeCard(controller: ctrl),
                ),
              ),
            ),
          );
          await tester.pumpAndSettle();

          expect(find.byKey(const Key('c2pa_interchange_card')), findsOneWidget);
          expect(find.byKey(const Key('nle_preview_summary')), findsOneWidget);
          expect(tester.takeException(), isNull);
        },
      );

      testWidgets(
        'ExportStudioScreen with C2paInterchangeCard has zero overflow at '
        '${size.width.toInt()}x${size.height.toInt()}',
        (WidgetTester tester) async {
          tester.view.physicalSize = size;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          await tester.pumpWidget(
            const MaterialApp(home: ExportStudioScreen()),
          );
          await tester.pumpAndSettle();

          expect(find.byType(C2paInterchangeCard), findsOneWidget);
          expect(find.byKey(const Key('c2pa_interchange_card')), findsOneWidget);
          expect(tester.takeException(), isNull);
        },
      );
    }
  });
}
