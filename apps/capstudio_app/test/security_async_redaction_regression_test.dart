// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:async';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/features/diagnostics/diagnostics_controller.dart';
import 'package:capstudio_app/features/exporter/export_studio_controller.dart';
import 'package:capstudio_app/features/studio_manager/studio_manager_controller.dart';
import 'package:capstudio_app/features/studio_manager/studio_manager_pack_downloads.dart';
import 'package:flutter_test/flutter_test.dart';

class _StubExportEngine extends CapStudioEngineService {
  int startCalls = 0;
  final Completer<ExportJobStatus> startCompleter = Completer<ExportJobStatus>();

  @override
  bool get isNativeLoaded => true;

  @override
  Future<ExportJobStatus> startExportJob({
    required String outputPath,
    Map<String, Object?> params = const <String, Object?>{},
  }) {
    startCalls += 1;
    return startCompleter.future;
  }
}

void main() {
  group('EmojiPackDownloadCoordinator cancel+retry race', () {
    test('cancelled transfer cannot clobber or install over retried transfer', () async {
      final StudioManagerController studio = StudioManagerController();
      final Completer<void> firstDone = Completer<void>();
      final Completer<void> secondDone = Completer<void>();
      int runCount = 0;

      final EmojiPackDownloadCoordinator coordinator = EmojiPackDownloadCoordinator(
        controller: studio,
        transferRunner: (
          DownloadablePack pack,
          void Function(PackTransferProgress) onProgress,
          bool Function() isCancelled,
        ) async {
          final int run = ++runCount;
          onProgress(const PackTransferProgress(phase: PackTransferPhase.downloading, progress01: 0.2));
          if (run == 1) {
            await firstDone.future;
            // Stale transfer tries to emit progress after cancel + retry.
            onProgress(const PackTransferProgress(phase: PackTransferPhase.extracting, progress01: 0.95));
            expect(isCancelled(), isTrue);
          } else {
            await secondDone.future;
            onProgress(const PackTransferProgress(phase: PackTransferPhase.verifying, progress01: 0.85));
            expect(isCancelled(), isFalse);
          }
        },
      );

      final String packId = coordinator.emojiPacks.first.id;
      final Future<bool> firstFuture = coordinator.installPack(packId);
      await Future<void>.delayed(Duration.zero);

      // Cancel run #1, then immediately retry run #2 while run #1 is still suspended.
      coordinator.cancelPack(packId);
      expect(coordinator.progressFor(packId).phase, PackTransferPhase.cancelled);

      final Future<bool> secondFuture = coordinator.installPack(packId);
      await Future<void>.delayed(Duration.zero);

      // Negative: waking run #1 must NOT install or overwrite run #2's active progress.
      firstDone.complete();
      expect(await firstFuture, isFalse);
      expect(coordinator.progressFor(packId).phase, PackTransferPhase.downloading);

      // Positive: run #2 finishes cleanly and installs the pack.
      secondDone.complete();
      expect(await secondFuture, isTrue);
      expect(coordinator.progressFor(packId).phase, PackTransferPhase.installed);

      coordinator.dispose();
      studio.dispose();
    });
  });

  group('ExportStudioController re-entrancy & dispose guards', () {
    test('blocks overlapping export calls and rejects disposed controller', () async {
      final _StubExportEngine engine = _StubExportEngine();
      final ExportStudioController ctrl = ExportStudioController(engineService: engine);

      final Future<ExportJobStatus> first = ctrl.runRealMp4Export(outputPath: '/tmp/out1.mp4');
      await Future<void>.delayed(Duration.zero);

      // Negative: concurrent second call must be rejected immediately without invoking native start.
      final ExportJobStatus overlap = await ctrl.runRealMp4Export(outputPath: '/tmp/out2.mp4');
      expect(overlap.ok, isFalse);
      expect(overlap.error, contains('already running'));
      expect(engine.startCalls, 1);

      // Dispose while first export is still awaiting native start.
      ctrl.dispose();
      engine.startCompleter.complete(
        const ExportJobStatus(ok: true, jobId: 7, state: ExportJobState.running),
      );
      final ExportJobStatus afterDispose = await first;
      expect(afterDispose.ok, isFalse);

      // Negative: subsequent call on disposed controller fails cleanly.
      final ExportJobStatus postDispose = await ctrl.runRealMp4Export(outputPath: '/tmp/out3.mp4');
      expect(postDispose.ok, isFalse);
      expect(postDispose.error, contains('disposed'));
    });
  });

  group('DiagnosticRedactor quoted & query-string secret redaction', () {
    test('scrubs quoted secrets with spaces and URL query tokens while keeping safe text', () {
      const DiagnosticRedactor redactor = DiagnosticRedactor();

      // Positive: clean text stays untouched.
      final DiagnosticRedactionResult clean = redactor.redact('Render complete: 1920x1080 @ 60fps');
      expect(clean.redactionCount, 0);
      expect(clean.redactedText, 'Render complete: 1920x1080 @ 60fps');

      // Negative: quoted secret with spaces + URL query token must both be redacted.
      final DiagnosticRedactionResult scrubbed = redactor.redact(
        'config password="my super secret pass" url=https://example.test/hook?token=abc987&mode=fast',
      );
      expect(scrubbed.redactionCount, greaterThanOrEqualTo(2));
      expect(scrubbed.redactedText, isNot(contains('my super secret pass')));
      expect(scrubbed.redactedText, isNot(contains('abc987')));
      expect(scrubbed.redactedText, contains('&mode=fast'));
    });
  });
}
