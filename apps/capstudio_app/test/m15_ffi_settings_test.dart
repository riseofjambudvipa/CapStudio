// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors
//
// Module:     apps/capstudio_app/test/m15_ffi_settings_test.dart
// Purpose:    FFI bridge settings persistence, subtitle roundtrip, and denoise/matting tests.
// Platforms:  Windows, macOS, Linux
// Invariants: Verifies schema v3 persistence, path traversal rejection, and symbol completeness.
// License:    Apache-2.0 (Zero-GPL; see LICENSE and NOTICE)

import 'dart:io';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:flutter_test/flutter_test.dart';

String _resolveCompiledBridgePath() {
  final String? envOverride = Platform.environment['CAPSTUDIO_BRIDGE_LIB'];
  if (envOverride != null && File(envOverride).existsSync()) {
    return envOverride;
  }
  final String cargoTarget =
      Platform.environment['CARGO_TARGET_DIR'] ?? '/tmp/cargo_target';
  final List<String> candidates = <String>[
    '$cargoTarget/release/libcapstudio_bridge.so',
    '$cargoTarget/debug/libcapstudio_bridge.so',
  ];
  for (final String candidate in candidates) {
    if (File(candidate).existsSync()) {
      return candidate;
    }
  }
  throw StateError(
    'Compiled libcapstudio_bridge.so not found in $candidates; run cargo build -p capstudio-bridge first.',
  );
}

void main() {
  late String libPath;
  late CapStudioEngineService service;

  setUpAll(() {
    libPath = _resolveCompiledBridgePath();
    service = CapStudioEngineService();
    expect(
      service.initialize(libraryPath: libPath),
      isTrue,
      reason: service.lastError,
    );
  });

  tearDownAll(() {
    service.dispose();
  });

  test('Centralizes all 96/96 capstudio-bridge C-ABI symbols', () {
    expect(service.engineInfo.boundSymbolCount, 96);
    expect(service.engineInfo.totalExportedSymbols, 96);
    expect(CapStudioNativeBridge.boundSymbolNames.toSet().length, 96);
    expect(
      CapStudioNativeBridge.boundSymbolNames,
      containsAll(<String>[
        'capstudio_storage_save_project_json',
        'capstudio_storage_load_project_json',
        'capstudio_storage_list_projects_json',
        'capstudio_storage_delete_project_json',
        'capstudio_storage_set_setting_json',
        'capstudio_storage_get_setting_json',
        'capstudio_subtitles_export_json',
        'capstudio_subtitles_import_json',
        'capstudio_denoise_matting_probe_json',
        'capstudio_depth_behind_subject_probe_json',
      ]),
    );
  });

  test('SQLite WAL app_settings persists across DB reopen and rejects invalid inputs', () {
    final Directory tmpDir =
        Directory.systemTemp.createTempSync('capstudio_m15_settings_');
    addTearDown(() => tmpDir.deleteSync(recursive: true));
    final String dbPath = '${tmpDir.path}/nested/app_settings.db';

    final StorageSetSettingResult s1 = service.setSetting(
      dbPath: dbPath,
      key: 'ui.theme',
      valueJson: '"studio_dark"',
      updatedAtMs: 1765900001000,
    );
    expect(s1.ok, isTrue, reason: s1.error);
    expect(s1.journalMode, 'wal');
    expect(s1.schemaVersion, 3);
    expect(s1.updatedAtMs, 1765900001000);

    final StorageSetSettingResult s2 = service.setSetting(
      dbPath: dbPath,
      key: 'export.default_preset',
      valueJson: '{"codec":"av01","fps":60}',
    );
    expect(s2.ok, isTrue, reason: s2.error);
    expect(s2.updatedAtMs, greaterThan(0));

    // Reopen through a fresh native bridge instance to prove disk WAL persistence.
    final CapStudioNativeBridge reopened =
        CapStudioNativeBridge.open(libraryPath: libPath);
    final StorageGetSettingResult gotOne = reopened.getSetting(
      dbPath: dbPath,
      key: 'ui.theme',
    );
    expect(gotOne.ok, isTrue, reason: gotOne.error);
    expect(gotOne.found, isTrue);
    expect(gotOne.valueJson, '"studio_dark"');

    final StorageGetSettingResult gotMissing = reopened.getSetting(
      dbPath: dbPath,
      key: 'nonexistent.key',
    );
    expect(gotMissing.ok, isTrue);
    expect(gotMissing.found, isFalse);
    expect(gotMissing.valueJson, isNull);

    // Omitting key returns all settings as a map + ordered entries.
    final StorageGetSettingResult gotAll = reopened.getSetting(dbPath: dbPath);
    expect(gotAll.ok, isTrue, reason: gotAll.error);
    expect(gotAll.count, 2);
    expect(gotAll.settings['ui.theme'], '"studio_dark"');
    expect(
      gotAll.settings['export.default_preset'],
      '{"codec":"av01","fps":60}',
    );
    expect(gotAll.entries.length, 2);

    // Negative: traversal, SQLite URI, invalid key, invalid JSON.
    for (final String badPath in <String>[
      '../escape.db',
      'a/../../escape.db',
      ':memory:',
      'file:memdb1?mode=memory',
    ]) {
      final StorageSetSettingResult badSet = service.setSetting(
        dbPath: badPath,
        key: 'k',
        valueJson: 'true',
      );
      expect(badSet.ok, isFalse, reason: 'expected rejection for $badPath');
      final StorageGetSettingResult badGet =
          service.getSetting(dbPath: badPath);
      expect(badGet.ok, isFalse, reason: 'expected rejection for $badPath');
    }

    expect(
      service
          .setSetting(dbPath: dbPath, key: '   ', valueJson: 'true')
          .ok,
      isFalse,
    );
    expect(
      service
          .setSetting(dbPath: dbPath, key: 'ui.theme', valueJson: '{invalid')
          .ok,
      isFalse,
    );
  });

  test('Centralized storage CRUD and subtitle export/import roundtrip + negative guards', () {
    final Directory tmpDir =
        Directory.systemTemp.createTempSync('capstudio_m15_storage_sub_');
    addTearDown(() => tmpDir.deleteSync(recursive: true));
    final String dbPath = '${tmpDir.path}/projects.db';

    final StorageSaveProjectResult saved = service.saveStorageProject(
      dbPath: dbPath,
      project: <String, Object?>{
        'id': 'proj-m15',
        'name': 'M15 Launch Cut',
        'timeline_payload': <String, Object?>{
          'tracks': 2,
          'fps': <String, Object?>{'num': 30000, 'den': 1001},
        },
        'updated_at_epoch_ms': 1765900002000,
      },
    );
    expect(saved.ok, isTrue, reason: saved.error);
    expect(saved.journalMode, 'wal');
    expect(saved.schemaVersion, 3);

    final StorageListProjectsResult listed = service.listStorageProjects(dbPath);
    expect(listed.ok, isTrue);
    expect(listed.count, 1);
    expect(listed.projects.first.id, 'proj-m15');

    final StorageLoadProjectResult loaded = service.loadStorageProject(
      dbPath: dbPath,
      projectId: 'proj-m15',
    );
    expect(loaded.ok, isTrue);
    expect(loaded.name, 'M15 Launch Cut');
    expect(loaded.timelinePayload['tracks'], 2);

    final StorageDeleteProjectResult deleted = service.deleteStorageProject(
      dbPath: dbPath,
      projectId: 'proj-m15',
    );
    expect(deleted.ok, isTrue);
    expect(deleted.deleted, isTrue);

    expect(
      service
          .loadStorageProject(dbPath: dbPath, projectId: 'proj-m15')
          .ok,
      isFalse,
    );
    expect(service.listStorageProjects('../escape.db').ok, isFalse);

    // Subtitle export (.srt) to disk + import roundtrip.
    final String srtPath = '${tmpDir.path}/captions.srt';
    final SubtitleExportResult exported = service.exportSubtitles(
      payload: <String, Object?>{
        'words': <Map<String, Object?>>[
          <String, Object?>{
            'text': 'Hello',
            'start_ms': 100,
            'end_ms': 450,
            'confidence': 0.99,
          },
          <String, Object?>{
            'text': 'CapStudio',
            'start_ms': 480,
            'end_ms': 950,
            'confidence': 0.98,
          },
        ],
      },
      format: 'srt',
      outputPath: srtPath,
    );
    expect(exported.ok, isTrue, reason: exported.error);
    expect(exported.format, 'srt');
    expect(exported.cueCount, 1);
    expect(exported.bytesWritten, greaterThan(0));
    expect(File(srtPath).existsSync(), isTrue);

    final SubtitleImportResult imported = service.importSubtitles(
      subtitleText: exported.content,
      format: 'srt',
    );
    expect(imported.ok, isTrue, reason: imported.error);
    expect(imported.cueCount, 1);
    expect(imported.cues.first['text'], contains('CapStudio'));

    // Negative: unsupported format & path traversal fail closed.
    expect(
      service
          .exportSubtitles(
            payload: const <Object?>[],
            format: 'txt',
          )
          .ok,
      isFalse,
    );
    expect(
      service
          .exportSubtitles(
            payload: <Map<String, Object?>>[
              <String, Object?>{'text': 'Hi', 'start_ms': 0, 'end_ms': 200},
            ],
            format: 'srt',
            outputPath: '../escape.srt',
          )
          .ok,
      isFalse,
    );
  });

  test('Centralized M14.3 denoise/matting and depth-behind-subject probes (positive + negative)', () {
    final Map<String, Object?> dmOk = service.probeDenoiseMatting(
      <String, Object?>{
        'include_default_models': true,
        'sample_rate_hz_hint': 48000,
        'matting_mode_hint': <String, Object?>{
          'is_export': true,
          'is_object_cutout': false,
        },
        'ema_probe': <String, Object?>{
          'prev_matte': <int>[0, 128, 255, 64],
          'curr_matte': <int>[255, 128, 0, 192],
          'alpha': 0.5,
          'include_smoothed_matte': true,
        },
      },
    );
    expect(dmOk['ok'], isTrue, reason: dmOk.toString());
    expect((dmOk['registered_model_count']! as num).toInt(), greaterThan(0));
    expect(dmOk['recommended_denoiser'], isNotNull);
    expect(dmOk['recommended_matting'], isNotNull);
    final Map<String, Object?> ema = dmOk['ema_result']! as Map<String, Object?>;
    expect(ema['pixel_count'], 4);

    // Negative: GPL-3.0 custom model must be blocked by SpdxModelLicenseFirewall.
    final Map<String, Object?> dmGpl = service.probeDenoiseMatting(
      <String, Object?>{
        'include_default_models': false,
        'custom_models': <Map<String, Object?>>[
          <String, Object?>{
            'model_id': 'banned_gpl_model',
            'task': 'speech_denoise',
            'license_spdx': 'GPL-3.0-only',
            'weight_mib': 10.0,
            'estimated_ram_mb': 32,
            'sha256_hex':
                '0000000000000000000000000000000000000000000000000000000000000000',
            'sample_rate_hz': 48000,
          },
        ],
      },
    );
    expect(dmGpl['ok'], isFalse);
    expect(dmGpl['error'], isNotNull);

    // Positive: 2x2 3-layer depth-behind-subject WGSL + CPU parity probe.
    final Map<String, Object?> depthOk = service.probeDepthBehindSubject(
      <String, Object?>{
        'width': 2,
        'height': 2,
        'bg_rgba': <int>[
          10, 20, 30, 255, 10, 20, 30, 255, //
          10, 20, 30, 255, 10, 20, 30, 255,
        ],
        'caption_rgba': <int>[
          255, 255, 0, 200, 255, 255, 0, 200, //
          255, 255, 0, 200, 255, 255, 0, 200,
        ],
        'fg_rgba': <int>[
          200, 40, 40, 255, 200, 40, 40, 255, //
          200, 40, 40, 255, 200, 40, 40, 255,
        ],
        'matte_r8': <int>[255, 255, 0, 0],
        'include_output_rgba': true,
      },
    );
    expect(depthOk['ok'], isTrue, reason: depthOk.toString());
    expect(depthOk['wgsl_validated'], isTrue);
    final Map<String, Object?> stats =
        depthOk['pixel_stats']! as Map<String, Object?>;
    expect(stats['pixel_count'], 4);
    expect(stats['foreground_pixel_count'], 2);
    expect(stats['background_pixel_count'], 2);
    expect(stats['opaque_alpha_verified'], isTrue);

    // Negative: zero dimensions fail closed.
    final Map<String, Object?> depthBad = service.probeDepthBehindSubject(
      <String, Object?>{
        'width': 0,
        'height': 0,
        'bg_rgba': const <int>[],
        'caption_rgba': const <int>[],
        'fg_rgba': const <int>[],
        'matte_r8': const <int>[],
      },
    );
    expect(depthBad['ok'], isFalse);
  });
}
