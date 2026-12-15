// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/features/exporter/export_studio_cards.dart';
import 'package:capstudio_app/features/exporter/export_studio_controller.dart';
import 'package:capstudio_app/features/exporter/export_studio_screen.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('ExportStudioController — Audio Mastering, Auto-Reframe & Estimator', () {
    test('enforces LUFS targets, ducking dB bounds, and true-peak ceiling bounds', () {
      final ExportStudioController ctrl = ExportStudioController();
      addTearDown(ctrl.dispose);

      // Default LUFS and bounds.
      expect(ctrl.lufsTarget, equals(AudioLufsTarget.lufsMinus14));
      expect(ctrl.duckingDb, equals(-12.0));
      expect(ctrl.truePeakCeilingDb, equals(-1.0));

      // Positive LUFS switches.
      ctrl.setLufsTarget(AudioLufsTarget.lufsMinus16);
      expect(ctrl.lufsTarget.lufs, equals(-16.0));
      ctrl.setLufsTarget(AudioLufsTarget.lufsMinus24);
      expect(ctrl.lufsTarget.lufs, equals(-24.0));

      // Negative/out-of-range clamping for ducking dB [-24.0, 0.0].
      ctrl.setDuckingDb(-99.5);
      expect(ctrl.duckingDb, equals(ExportStudioController.minDuckingDb));
      ctrl.setDuckingDb(15.0);
      expect(ctrl.duckingDb, equals(ExportStudioController.maxDuckingDb));

      // Negative/out-of-range clamping for true-peak ceiling [-3.0, -0.1].
      ctrl.setTruePeakCeilingDb(-12.0);
      expect(ctrl.truePeakCeilingDb, equals(ExportStudioController.minTruePeakDb));
      ctrl.setTruePeakCeilingDb(3.0);
      expect(ctrl.truePeakCeilingDb, equals(ExportStudioController.maxTruePeakDb));

      // Advisory warning triggers when true-peak > -0.5 dBTP.
      expect(ctrl.validateExportConfig(), isNotEmpty);
    });

    test('computes Auto-Reframe dimensions and deterministic bitrate/size estimates', () {
      final ExportStudioController ctrl = ExportStudioController(durationSeconds: 60.0);
      addTearDown(ctrl.dispose);

      // 1080p60 across all 4 Auto-Reframe aspect ratios.
      expect(AutoReframeAspect.landscape16x9.resolveDimensions(ExportPreset.p1080p60),
          equals((1920, 1080)));
      expect(AutoReframeAspect.vertical9x16.resolveDimensions(ExportPreset.p1080p60),
          equals((1080, 1920)));
      expect(AutoReframeAspect.square1x1.resolveDimensions(ExportPreset.p1080p60),
          equals((1080, 1080)));
      expect(AutoReframeAspect.portrait4x5.resolveDimensions(ExportPreset.p1080p60),
          equals((1080, 1350)));

      // 4K30 and Draft 720p dimensions.
      expect(AutoReframeAspect.landscape16x9.resolveDimensions(ExportPreset.p4k30),
          equals((3840, 2160)));
      expect(AutoReframeAspect.portrait4x5.resolveDimensions(ExportPreset.draft720p),
          equals((720, 900)));

      // Codec efficiency ordering: H.264 > HEVC > AV1.
      final ExportEstimate h264 = ExportStudioController.estimateFor(
        preset: ExportPreset.p1080p60,
        codec: CodecProfile.h264,
        aspectRatio: AutoReframeAspect.landscape16x9,
        durationSeconds: 60.0,
      );
      final ExportEstimate hevc = ExportStudioController.estimateFor(
        preset: ExportPreset.p1080p60,
        codec: CodecProfile.hevc,
        aspectRatio: AutoReframeAspect.landscape16x9,
        durationSeconds: 60.0,
      );
      final ExportEstimate av1 = ExportStudioController.estimateFor(
        preset: ExportPreset.p1080p60,
        codec: CodecProfile.av1,
        aspectRatio: AutoReframeAspect.landscape16x9,
        durationSeconds: 60.0,
      );
      expect(h264.estimatedSizeMb, greaterThan(hevc.estimatedSizeMb));
      expect(hevc.estimatedSizeMb, greaterThan(av1.estimatedSizeMb));

      // Negative: non-positive duration clamps cleanly to 1.0s without zero/NaN.
      final ExportEstimate minDur = ExportStudioController.estimateFor(
        preset: ExportPreset.draft720p,
        codec: CodecProfile.h264,
        aspectRatio: AutoReframeAspect.square1x1,
        durationSeconds: -50.0,
      );
      expect(minDur.estimatedSizeMb, greaterThan(0.0));
      expect(minDur.estimatedSizeMb.isFinite, isTrue);

      // Selecting Shorts 9:16 automatically switches Auto-Reframe to 9:16.
      ctrl.setPreset(ExportPreset.shorts9x16);
      expect(ctrl.aspectRatio, equals(AutoReframeAspect.vertical9x16));
      expect(ctrl.resolvedDimensions, equals((1080, 1920)));
    });
  });

  group('ExportStudioController — Subtitles, .capstudio Bundle & Batch Queue', () {
    test('generates .srt/.vtt/.ass previews and validates .capstudio bundle manifests', () {
      final ExportStudioController ctrl = ExportStudioController(
        projectName: 'Milestone 5 Demo',
        durationSeconds: 120.0,
      );
      addTearDown(ctrl.dispose);

      ctrl.setSubtitleFormat(SubtitleExportFormat.srt);
      expect(ctrl.buildSubtitlePreview(), contains('00:00:00,000 --> 00:00:02,500'));
      ctrl.setSubtitleFormat(SubtitleExportFormat.vtt);
      expect(ctrl.buildSubtitlePreview(), startsWith('WEBVTT'));
      ctrl.setSubtitleFormat(SubtitleExportFormat.ass);
      expect(ctrl.buildSubtitlePreview(), contains('[Script Info]'));

      // Positive: build & validate round-trip manifest without OS paths.
      ctrl.setPreset(ExportPreset.p4k30);
      ctrl.setCodec(CodecProfile.hevc);
      ctrl.setAspectRatio(AutoReframeAspect.portrait4x5);
      ctrl.setLufsTarget(AudioLufsTarget.lufsMinus16);
      ctrl.setBurnInSubtitles(false);
      final String manifest = ctrl.buildBundleManifestJson();
      expect(manifest, isNot(contains('/home/')));
      expect(manifest, isNot(contains('C:\\')));

      final BundleValidationResult valid =
          ExportStudioController.validateBundleManifest(manifest);
      expect(valid.isValid, isTrue);
      expect(valid.errors, isEmpty);
      expect(valid.projectName, equals('Milestone 5 Demo'));

      // Positive: import manifest into a fresh controller.
      final ExportStudioController restored = ExportStudioController();
      addTearDown(restored.dispose);
      final BundleValidationResult imported = restored.importBundleManifest(manifest);
      expect(imported.isValid, isTrue);
      expect(restored.projectName, equals('Milestone 5 Demo'));
      expect(restored.preset, equals(ExportPreset.p4k30));
      expect(restored.codec, equals(CodecProfile.hevc));
      expect(restored.aspectRatio, equals(AutoReframeAspect.portrait4x5));
      expect(restored.lufsTarget, equals(AudioLufsTarget.lufsMinus16));
      expect(restored.burnInSubtitles, isFalse);

      // Negative cases: empty, malformed JSON, array root, wrong format/version/fields.
      expect(ExportStudioController.validateBundleManifest('   ').isValid, isFalse);
      expect(ExportStudioController.validateBundleManifest('{bad json').isValid, isFalse);
      expect(ExportStudioController.validateBundleManifest('[1, 2, 3]').isValid, isFalse);
      final BundleValidationResult badFields = ExportStudioController.validateBundleManifest(
        '{"format":"other","schemaVersion":99,"projectName":"","durationSeconds":0}',
      );
      expect(badFields.isValid, isFalse);
      expect(badFields.errors.length, greaterThanOrEqualTo(4));
    });

    test('supports full Batch Export queue CRUD and dry-run completion', () {
      final ExportStudioController ctrl = ExportStudioController();
      addTearDown(ctrl.dispose);

      // Negative: blank job label rejected.
      expect(ctrl.addBatchJob(label: '   '), isNull);
      expect(ctrl.batchQueue, isEmpty);

      // Positive: add current config + social pack.
      final BatchExportJob first = ctrl.addCurrentConfigToBatch();
      expect(ctrl.batchQueue.length, equals(1));
      ctrl.addSocialPackToBatch();
      expect(ctrl.batchQueue.length, equals(4));

      // Positive & negative update.
      expect(ctrl.updateBatchJob(first.id, label: 'Renamed Master'), isTrue);
      expect(ctrl.batchQueue.first.label, equals('Renamed Master'));
      expect(ctrl.updateBatchJob('missing_id', label: 'X'), isFalse);
      expect(ctrl.updateBatchJob(first.id, label: '   '), isFalse);

      // Positive & negative reorder.
      expect(ctrl.moveBatchJob(3, 0), isTrue);
      expect(ctrl.batchQueue.first.label, equals('Feed Square 1:1'));
      expect(ctrl.moveBatchJob(-1, 0), isFalse);
      expect(ctrl.moveBatchJob(0, 99), isFalse);

      // Dry-run completes all queued jobs.
      ctrl.runDryRunExport();
      expect(ctrl.dryRunProgress, equals(1.0));
      expect(
        ctrl.batchQueue.every((BatchExportJob j) => j.status == BatchJobStatus.completed),
        isTrue,
      );

      // Positive & negative remove, then clear.
      expect(ctrl.removeBatchJob(first.id), isTrue);
      expect(ctrl.removeBatchJob('missing_id'), isFalse);
      ctrl.clearBatchQueue();
      expect(ctrl.batchQueue, isEmpty);
    });
  });

  for (final Size size in const <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1280, 720),
    Size(1920, 1080),
    Size(3840, 2160),
  ]) {
    testWidgets(
      'ExportStudioScreen renders with zero RenderFlex overflow at '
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

        expect(find.byKey(const Key('export_studio_header')), findsOneWidget);
        expect(find.byType(AudioMasteringCard), findsOneWidget);
        expect(find.byType(AutoReframeCard), findsOneWidget);
        expect(find.byType(SubtitleAndBundleCard), findsOneWidget);
        expect(find.byType(BatchExportQueueCard), findsOneWidget);
        expect(find.byKey(const Key('export_dry_run_card')), findsOneWidget);
        expect(tester.takeException(), isNull);
      },
    );
  }

  testWidgets(
    'ExportStudioScreen interacts with presets, Auto-Reframe, bundle dialog, batch sheet, and dry-run',
    (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final ExportStudioController controller = ExportStudioController();
      addTearDown(controller.dispose);

      await tester.pumpWidget(
        MaterialApp(home: ExportStudioScreen(controller: controller)),
      );
      await tester.pumpAndSettle();

      // Switch preset & codec.
      await tester.tap(find.byKey(const Key('export_preset_p4k30')));
      await tester.tap(find.byKey(const Key('export_codec_av1')));
      await tester.pumpAndSettle();
      expect(controller.preset, equals(ExportPreset.p4k30));
      expect(controller.codec, equals(CodecProfile.av1));

      // Switch Auto-Reframe to 4:5 and LUFS to -24.
      await tester.ensureVisible(find.byKey(const Key('export_aspect_4:5')));
      await tester.tap(find.byKey(const Key('export_aspect_4:5')));
      await tester.ensureVisible(find.byKey(const Key('export_lufs_-24')));
      await tester.tap(find.byKey(const Key('export_lufs_-24')));
      await tester.pumpAndSettle();
      expect(controller.aspectRatio, equals(AutoReframeAspect.portrait4x5));
      expect(controller.lufsTarget, equals(AudioLufsTarget.lufsMinus24));

      // Queue social pack and open Batch Export Queue sheet.
      await tester.ensureVisible(find.byKey(const Key('export_batch_add_pack_button')));
      await tester.tap(find.byKey(const Key('export_batch_add_pack_button')));
      await tester.pumpAndSettle();
      expect(controller.batchQueue.length, equals(3));

      await tester.ensureVisible(find.byKey(const Key('export_batch_open_sheet_button')));
      await tester.tap(find.byKey(const Key('export_batch_open_sheet_button')));
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('export_batch_queue_sheet')), findsOneWidget);
      Navigator.of(tester.element(find.byKey(const Key('export_batch_queue_sheet')))).pop();
      await tester.pumpAndSettle();

      // Open .capstudio bundle dialog and verify validation summary.
      await tester.ensureVisible(find.byKey(const Key('export_bundle_manifest_button')));
      await tester.tap(find.byKey(const Key('export_bundle_manifest_button')));
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('export_bundle_dialog')), findsOneWidget);
      expect(find.byKey(const Key('export_bundle_validation_summary')), findsOneWidget);
      Navigator.of(tester.element(find.byKey(const Key('export_bundle_dialog')))).pop();
      await tester.pumpAndSettle();

      // Run dry-run export.
      await tester.ensureVisible(find.byKey(const Key('export_run_dry_run_button')));
      await tester.tap(find.byKey(const Key('export_run_dry_run_button')));
      await tester.pumpAndSettle();
      expect(controller.dryRunProgress, equals(1.0));
      expect(tester.takeException(), isNull);
    },
  );
}
