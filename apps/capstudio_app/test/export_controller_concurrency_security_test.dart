// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter_test/flutter_test.dart';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/features/exporter/export_studio_controller.dart';

class _ThrowingEngineService extends CapStudioEngineService {
  int startCalls = 0;
  int cancelCalls = 0;

  @override
  bool get isNativeLoaded => true;

  @override
  Future<ExportJobStatus> startExportJob({
    required String outputPath,
    Map<String, Object?> params = const <String, Object?>{},
  }) async {
    startCalls++;
    if (startCalls == 1) {
      throw StateError('Simulated FFI failure');
    }
    return const ExportJobStatus(
      ok: false,
      jobId: 0,
      state: ExportJobState.failed,
      error: 'Clean retry failure',
    );
  }

  @override
  Future<ExportJobStatus> cancelExportJob(int jobId) async {
    cancelCalls++;
    return ExportJobStatus(
      ok: true,
      jobId: jobId,
      state: ExportJobState.cancelled,
    );
  }
}

void main() {
  test('ExportStudioController clears _isRealExportRunning after exception (no permanent deadlock)', () async {
    final _ThrowingEngineService engine = _ThrowingEngineService();
    final ExportStudioController ctrl = ExportStudioController(engineService: engine);

    final ExportJobStatus first = await ctrl.runRealMp4Export(
      outputPath: 'out.mp4',
      params: const <String, Object?>{},
    );
    expect(first.ok, isFalse);
    expect(ctrl.isRealExportRunning, isFalse);

    final ExportJobStatus second = await ctrl.runRealMp4Export(
      outputPath: 'out.mp4',
      params: const <String, Object?>{},
    );
    expect(engine.startCalls, 2);
    expect(second.error, contains('Clean retry failure'));
    ctrl.dispose();
  });

  test('pollRealMp4ExportJob stops immediately and cancels job when isCancelled returns true', () async {
    final _ThrowingEngineService engine = _ThrowingEngineService();
    const ExportJobStatus started = ExportJobStatus(
      ok: true,
      jobId: 42,
      state: ExportJobState.running,
    );
    final ExportJobStatus res = await pollRealMp4ExportJob(
      service: engine,
      started: started,
      pollInterval: const Duration(milliseconds: 5),
      timeout: const Duration(seconds: 5),
      isCancelled: () => true,
      onUpdate: (_) {},
    );
    expect(res.state, ExportJobState.cancelled);
    expect(engine.cancelCalls, 1);
  });
}
