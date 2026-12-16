// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Real SQLite WAL Project Persistence FFI & Dashboard Test Suite
// Module:      apps/capstudio_app/test/sqlite_project_store_ffi_test.dart
// Purpose:     Verifies real disk-backed SQLite WAL persistence across separate
//              StudioProjectStore instances (restart survival), save/list/load/
//              delete roundtrip, path traversal rejection, in-memory fallback,
//              and StudioHomeDashboard rendering & disk-persisted CRUD.
// Platforms:   Windows, macOS, Linux, Android, iOS
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:io';

import 'package:capstudio_app/features/studio/studio_home_dashboard.dart';
import 'package:capstudio_app/features/studio/studio_project_store.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

String _resolveCompiledBridgePath() {
  final String? envOverride = Platform.environment['CAPSTUDIO_BRIDGE_LIB'];
  if (envOverride != null && File(envOverride).existsSync()) {
    return envOverride;
  }
  final String cargoTarget =
      Platform.environment['CARGO_TARGET_DIR'] ?? '/tmp/cargo_target';
  final String libName = Platform.isWindows
      ? 'capstudio_bridge.dll'
      : Platform.isMacOS
          ? 'libcapstudio_bridge.dylib'
          : 'libcapstudio_bridge.so';
  final List<String> candidates = <String>[
    '$cargoTarget/release/$libName',
    '$cargoTarget/debug/$libName',
  ];
  for (final String candidate in candidates) {
    if (File(candidate).existsSync()) {
      return candidate;
    }
  }
  throw StateError(
    'Compiled $libName not found in $candidates; run cargo build -p capstudio-bridge first.',
  );
}

void main() {
  late String libPath;

  setUpAll(() {
    libPath = _resolveCompiledBridgePath();
  });

  group('Real SQLite WAL Project Persistence (Rust C-ABI FFI)', () {
    test('persists across two separate StudioProjectStore instances (app restart survival)', () {
      final Directory tempDir = Directory.systemTemp.createTempSync(
        'capstudio_sqlite_restart_',
      );
      addTearDown(() => tempDir.deleteSync(recursive: true));

      final String dbFile =
          '${tempDir.path}${Platform.pathSeparator}nested${Platform.pathSeparator}projects.db';

      // Instance 1: save projects to disk in SQLite WAL mode.
      final StudioProjectStore storeA = StudioProjectStore(
        dbPath: dbFile,
        libraryPath: libPath,
      );
      expect(storeA.isNativeActive, isTrue);
      expect(storeA.storageBackendLabel, equals('SQLite WAL'));

      storeA.saveProject(
        id: 'proj-restart-1',
        name: 'Launch Keynote 4K',
        timelinePayload: <String, Object?>{
          'aspect_ratio': '16:9',
          'fps': <String, int>{'num': 60, 'den': 1},
          'tracks': 4,
        },
        updatedAtEpochMs: 1765800000000,
      );
      expect(storeA.journalMode, equals('wal'));
      expect(storeA.schemaVersion, greaterThanOrEqualTo(1));
      expect(File(dbFile).existsSync(), isTrue);
      storeA.dispose();

      // Instance 2: fresh instance simulating full application restart.
      final StudioProjectStore storeB = StudioProjectStore(
        dbPath: dbFile,
        libraryPath: libPath,
      );
      addTearDown(storeB.dispose);

      expect(storeB.isNativeActive, isTrue);
      expect(storeB.projects.length, equals(1));
      expect(storeB.projects.first.id, equals('proj-restart-1'));
      expect(storeB.projects.first.name, equals('Launch Keynote 4K'));

      final StudioProjectRecord? reloaded =
          storeB.loadProjectById('proj-restart-1');
      expect(reloaded, isNotNull);
      expect(reloaded!.name, equals('Launch Keynote 4K'));
      expect(reloaded.timelinePayload['aspect_ratio'], equals('16:9'));
      expect(reloaded.timelinePayload['tracks'], equals(4));
      final Map<String, Object?> fps =
          reloaded.timelinePayload['fps']! as Map<String, Object?>;
      expect(fps['num'], equals(60));
    });

    test('save -> list -> load -> update -> delete roundtrip with ordering', () {
      final Directory tempDir = Directory.systemTemp.createTempSync(
        'capstudio_sqlite_roundtrip_',
      );
      addTearDown(() => tempDir.deleteSync(recursive: true));

      final String dbFile =
          '${tempDir.path}${Platform.pathSeparator}roundtrip.db';
      final StudioProjectStore store = StudioProjectStore(
        dbPath: dbFile,
        libraryPath: libPath,
      );
      addTearDown(store.dispose);

      expect(store.isNativeActive, isTrue);
      expect(store.projects, isEmpty);

      store.saveProject(
        id: 'proj-alpha',
        name: 'Alpha Cut',
        timelinePayload: <String, Object?>{
          'fps': <String, int>{'num': 30000, 'den': 1001},
          'tracks': 2,
        },
        updatedAtEpochMs: 1765800000000,
      );
      store.saveProject(
        id: 'proj-beta',
        name: 'Beta Trailer',
        timelinePayload: <String, Object?>{
          'fps': <String, int>{'num': 60, 'den': 1},
          'tracks': 4,
        },
        updatedAtEpochMs: 1765900000000,
      );

      final List<StudioProjectSummary> listed = store.loadProjects();
      expect(listed.length, equals(2));
      // Most recently updated first.
      expect(listed[0].id, equals('proj-beta'));
      expect(listed[1].id, equals('proj-alpha'));

      // Upsert existing project with newer timestamp and updated title.
      store.saveProject(
        id: 'proj-alpha',
        name: 'Alpha Cut v2',
        timelinePayload: <String, Object?>{'tracks': 6},
        updatedAtEpochMs: 1765950000000,
      );
      expect(store.projects.first.id, equals('proj-alpha'));
      expect(store.projects.first.name, equals('Alpha Cut v2'));

      final StudioProjectRecord? loadedAlpha =
          store.loadProjectById('proj-alpha');
      expect(loadedAlpha, isNotNull);
      expect(loadedAlpha!.timelinePayload['tracks'], equals(6));

      // Delete proj-alpha and verify removal.
      expect(store.deleteProject('proj-alpha'), isTrue);
      expect(store.loadProjectById('proj-alpha'), isNull);
      expect(store.deleteProject('proj-alpha'), isFalse);
      expect(store.projects.length, equals(1));
      expect(store.projects.first.id, equals('proj-beta'));
    });

    test('rejects path traversal segments, SQLite URIs, and blank db paths', () {
      const List<String> badPaths = <String>[
        '../escape.db',
        'nested/../../escape.db',
        r'nested\..\escape.db',
        ':memory:',
        'file:memdb1?mode=memory',
        '   ',
      ];

      for (final String bad in badPaths) {
        final StudioProjectStore store = StudioProjectStore(
          dbPath: bad,
          libraryPath: libPath,
          autoLoad: false,
        );
        expect(store.isNativeActive, isTrue);
        expect(
          () => store.saveProject(
            id: 'proj-bad',
            name: 'Should Fail',
          ),
          throwsA(isA<StudioStorageException>()),
          reason: 'Expected saveProject rejection for "$bad"',
        );
        expect(
          store.loadProjects,
          throwsA(isA<StudioStorageException>()),
          reason: 'Expected loadProjects rejection for "$bad"',
        );
        expect(
          () => store.loadProjectById('proj-bad'),
          throwsA(isA<StudioStorageException>()),
          reason: 'Expected loadProjectById rejection for "$bad"',
        );
        expect(
          () => store.deleteProject('proj-bad'),
          throwsA(isA<StudioStorageException>()),
          reason: 'Expected deleteProject rejection for "$bad"',
        );
        store.dispose();
      }
    });

    test('falls back cleanly to in-memory storage when native library is missing', () {
      final StudioProjectStore fallback = StudioProjectStore(
        dbPath: 'unused_fallback.db',
        libraryPath: '/nonexistent/path/libcapstudio_bridge_missing.so',
      );
      addTearDown(fallback.dispose);

      expect(fallback.isNativeActive, isFalse);
      expect(fallback.storageBackendLabel, equals('In-Memory'));

      final StudioProjectRecord saved = fallback.saveProject(
        id: 'mem-1',
        name: 'Memory Draft',
        timelinePayload: <String, Object?>{'tracks': 1},
      );
      expect(saved.id, equals('mem-1'));
      expect(fallback.projects.length, equals(1));
      expect(fallback.loadProjectById('mem-1')?.name, equals('Memory Draft'));
      expect(fallback.deleteProject('mem-1'), isTrue);
      expect(fallback.projects, isEmpty);
    });
  });

  group('StudioHomeDashboard SQLite WAL Integration', () {
    testWidgets(
      'renders SQLite WAL badge, displays persisted projects, creates and deletes directly on disk',
      (WidgetTester tester) async {
        tester.view.physicalSize = const Size(1280, 720);
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        final Directory tempDir = Directory.systemTemp.createTempSync(
          'capstudio_home_dash_',
        );
        addTearDown(() => tempDir.deleteSync(recursive: true));
        final String dbFile =
            '${tempDir.path}${Platform.pathSeparator}dashboard.db';

        final StudioProjectStore store = StudioProjectStore(
          dbPath: dbFile,
          libraryPath: libPath,
        );
        addTearDown(store.dispose);

        store.saveProject(
          id: 'dash-proj-1',
          name: 'Documentary Cut #1',
          timelinePayload: <String, Object?>{'aspect_ratio': '16:9'},
          updatedAtEpochMs: 1765800000000,
        );

        StudioProjectSummary? openedProject;
        final List<StudioHomeAction> actions = <StudioHomeAction>[];

        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: StudioHomeDashboard(
                onAction: actions.add,
                projectStore: store,
                onOpenProject: (StudioProjectSummary p) => openedProject = p,
              ),
            ),
          ),
        );
        await tester.pumpAndSettle();

        expect(
          find.byKey(const ValueKey<String>('home_sqlite_wal_badge')),
          findsOneWidget,
        );
        expect(find.text('SQLite WAL'), findsWidgets);
        expect(find.text('Documentary Cut #1'), findsOneWidget);

        // Tap persisted project card to open editor.
        final Finder card = find.byKey(
          const ValueKey<String>('home_project_card_dash-proj-1'),
        );
        await tester.ensureVisible(card);
        await tester.tap(card);
        await tester.pumpAndSettle();
        expect(openedProject?.id, equals('dash-proj-1'));
        expect(actions, contains(StudioHomeAction.openEditor));

        // Tap New Project CTA and verify persistence on disk via fresh store.
        final Finder newBtn = find.byKey(
          const ValueKey<String>('home_new_project_btn'),
        );
        await tester.ensureVisible(newBtn);
        await tester.tap(newBtn);
        await tester.pumpAndSettle();
        expect(store.projects.length, equals(2));

        final StudioProjectStore verifyCreated = StudioProjectStore(
          dbPath: dbFile,
          libraryPath: libPath,
        );
        expect(verifyCreated.projects.length, equals(2));
        verifyCreated.dispose();

        // Tap delete button on dash-proj-1 and verify deletion from UI and disk.
        final Finder delBtn = find.byKey(
          const ValueKey<String>('home_delete_project_dash-proj-1'),
        );
        await tester.ensureVisible(delBtn);
        await tester.tap(delBtn);
        await tester.pumpAndSettle();

        expect(find.text('Documentary Cut #1'), findsNothing);
        expect(store.projects.length, equals(1));

        final StudioProjectStore verifyDeleted = StudioProjectStore(
          dbPath: dbFile,
          libraryPath: libPath,
        );
        expect(verifyDeleted.projects.length, equals(1));
        expect(verifyDeleted.loadProjectById('dash-proj-1'), isNull);
        verifyDeleted.dispose();
      },
    );

    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(3840, 2160),
    ];

    for (final Size vp in viewports) {
      testWidgets(
        'StudioHomeDashboard with SQLite WAL store has zero overflow at ${vp.width.toInt()}x${vp.height.toInt()}',
        (WidgetTester tester) async {
          final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
          final FlutterExceptionHandler? prev = FlutterError.onError;
          FlutterError.onError = errors.add;

          tester.view.physicalSize = vp;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          final Directory tempDir = Directory.systemTemp.createTempSync(
            'capstudio_home_vp_',
          );
          addTearDown(() => tempDir.deleteSync(recursive: true));

          final StudioProjectStore store = StudioProjectStore(
            dbPath: '${tempDir.path}${Platform.pathSeparator}vp.db',
            libraryPath: libPath,
          );
          addTearDown(store.dispose);
          store.saveProject(
            id: 'vp-proj-1',
            name: 'Ultra Wide Cinematic Documentary Sequence #42',
          );

          try {
            await tester.pumpWidget(
              MaterialApp(
                home: Scaffold(
                  body: StudioHomeDashboard(
                    onAction: (_) {},
                    projectStore: store,
                  ),
                ),
              ),
            );
            await tester.pumpAndSettle();
          } finally {
            FlutterError.onError = prev;
          }

          expect(errors, isEmpty);
          expect(tester.takeException(), isNull);
        },
      );
    }
  });
}
