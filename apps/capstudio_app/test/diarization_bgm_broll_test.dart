// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/features/editor_panels/diarization_bgm_broll_panel.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('DiarizationBgmBrollController — Logic & Invariants', () {
    test('default speaker badges satisfy WCAG-AA (>= 4.5:1) against white text', () {
      final DiarizationBgmBrollController controller = DiarizationBgmBrollController();
      addTearDown(controller.dispose);

      for (final DiarizedSpeaker speaker in controller.speakers) {
        final double ratio = computeWcagContrastRatio(speaker.badgeColor, Colors.white);
        expect(ratio, greaterThanOrEqualTo(4.5), reason: '${speaker.name} badge contrast was $ratio');
      }
    });

    test('speaker rename and per-speaker caption color toggle work cleanly', () {
      final DiarizationBgmBrollController controller = DiarizationBgmBrollController();
      addTearDown(controller.dispose);

      expect(controller.renameSpeaker('spk_1', '   '), isFalse);
      expect(controller.renameSpeaker('spk_1', 'Host Aria'), isTrue);
      expect(controller.speakers.first.name, 'Host Aria');

      final bool before = controller.speakers.first.usePerSpeakerCaptionColor;
      controller.toggleSpeakerCaptionColor('spk_1');
      expect(controller.speakers.first.usePerSpeakerCaptionColor, !before);
    });

    test('BGM mixer clamps ducking dB to [-24, -3] and updates live meter', () {
      final DiarizationBgmBrollController controller = DiarizationBgmBrollController();
      addTearDown(controller.dispose);

      controller.setDuckingDb(-40.0);
      expect(controller.duckingDb, -24.0);
      controller.setDuckingDb(5.0);
      expect(controller.duckingDb, -3.0);

      controller.setBgmVolume(0.8);
      controller.setDuckingDb(-18.0);
      final double activeLevel = controller.liveDuckingMeterLevel;
      controller.setVoiceActive(false);
      expect(controller.liveDuckingMeterLevel, lessThan(activeLevel));
    });

    test('1-tap magnetic B-Roll avoids overlaps across repeated inserts', () {
      final DiarizationBgmBrollController controller = DiarizationBgmBrollController();
      addTearDown(controller.dispose);

      final StockBrollCandidate clip = controller.filteredCandidates.first;
      final MagneticBrollPlacement? p1 = controller.insertMagneticBroll(clip, playheadMs: 1050);
      final MagneticBrollPlacement? p2 = controller.insertMagneticBroll(clip, playheadMs: 1050);

      expect(p1, isNotNull);
      expect(p2, isNotNull);
      expect(p1!.startMs, 1000);
      expect(p1.endMs, 3000);
      expect(p2!.startMs, greaterThanOrEqualTo(p1.endMs + 100));
      expect(controller.lastPlacementFeedback, contains('0 overlaps'));
    });
  });

  group('DiarizationBgmBrollPanel — Interactive UI', () {
    testWidgets('renames speaker, adjusts ducking, and inserts magnetic B-Roll', (WidgetTester tester) async {
      final DiarizationBgmBrollController controller = DiarizationBgmBrollController();
      addTearDown(controller.dispose);

      await tester.pumpWidget(
        MaterialApp(home: Scaffold(body: DiarizationBgmBrollPanel(controller: controller))),
      );

      // Rename Speaker 1 via dialog.
      await tester.tap(find.byKey(const Key('speaker_rename_btn_spk_1')));
      await tester.pumpAndSettle();
      await tester.enterText(find.byKey(const Key('rename_speaker_input_spk_1')), 'Moderator');
      await tester.tap(find.byKey(const Key('rename_speaker_save_spk_1')));
      await tester.pumpAndSettle();
      expect(find.text('Moderator'), findsOneWidget);

      // Toggle per-speaker caption color.
      await tester.tap(find.byKey(const Key('speaker_color_toggle_spk_1')));
      await tester.pumpAndSettle();
      expect(controller.speakers.first.usePerSpeakerCaptionColor, isFalse);

      // Switch BGM track and toggle voice activity.
      await tester.tap(find.byKey(const Key('bgm_track_bgm_tech')));
      await tester.pumpAndSettle();
      expect(controller.selectedBgmTrackId, 'bgm_tech');

      // Switch provider to Pexels, filter, and trigger 1-tap magnetic insert.
      await tester.ensureVisible(find.byKey(const Key('broll_provider_pexels')));
      await tester.tap(find.byKey(const Key('broll_provider_pexels')));
      await tester.pumpAndSettle();
      await tester.enterText(find.byKey(const Key('magnetic_broll_search_field')), 'Neon');
      await tester.pumpAndSettle();
      await tester.ensureVisible(find.byKey(const Key('magnetic_insert_btn_px_01')));
      await tester.tap(find.byKey(const Key('magnetic_insert_btn_px_01')));
      await tester.pumpAndSettle();

      expect(find.byKey(const Key('magnetic_broll_feedback')), findsOneWidget);
      expect(controller.placements.length, 1);
    });
  });

  group('DiarizationBgmBrollPanel — 4-Viewport Zero-Overflow Matrix', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(3840, 2160),
    ];

    for (final Size viewport in viewports) {
      testWidgets(
        'zero RenderFlex overflow at ${viewport.width.toInt()}x${viewport.height.toInt()}',
        (WidgetTester tester) async {
          final DiarizationBgmBrollController controller = DiarizationBgmBrollController();
          addTearDown(controller.dispose);

          tester.view.physicalSize = viewport;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(() {
            tester.view.resetPhysicalSize();
            tester.view.resetDevicePixelRatio();
          });

          await tester.pumpWidget(
            MaterialApp(home: Scaffold(body: DiarizationBgmBrollPanel(controller: controller))),
          );
          await tester.pumpAndSettle();

          expect(tester.takeException(), isNull);
          expect(find.byKey(const Key('speaker_diarization_section')), findsOneWidget);
          expect(find.byKey(const Key('bgm_auto_ducking_card')), findsOneWidget);
          expect(find.byKey(const Key('magnetic_broll_card')), findsOneWidget);
        },
      );
    }
  });
}
