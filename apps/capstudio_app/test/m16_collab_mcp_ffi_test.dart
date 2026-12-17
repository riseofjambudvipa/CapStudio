// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';

import 'package:capstudio_app/core/ffi/capstudio_ai_offline_ffi.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/features/settings/settings_controller.dart';
import 'package:capstudio_app/features/settings/settings_screen.dart';
import 'package:capstudio_app/features/studio_manager/studio_manager_collab_views.dart';
import 'package:capstudio_app/features/studio_manager/studio_manager_controller.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';

String _resolveBridgePath() {
  final String? envOverride = Platform.environment['CAPSTUDIO_BRIDGE_LIB'];
  if (envOverride != null && File(envOverride).existsSync()) {
    return envOverride;
  }
  final String cargoTarget =
      Platform.environment['CARGO_TARGET_DIR'] ?? '/tmp/cargo_target';
  for (final String p in <String>[
    '$cargoTarget/release/libcapstudio_bridge.so',
    '$cargoTarget/debug/libcapstudio_bridge.so',
  ]) {
    if (File(p).existsSync()) return p;
  }
  throw StateError('libcapstudio_bridge.so not found');
}

void main() {
  late CapStudioNativeBridge bridge;

  setUpAll(() {
    bridge = CapStudioNativeBridge.open(libraryPath: _resolveBridgePath());
  });

  test('Live FFI: Loro 1.0 two-peer CRDT convergence & fail-closed guards', () {
    final Map<String, Object?> peerA = bridge.collabReviewBranch(<String, Object?>{
      'action': 'add_comment',
      'branch_name': 'review/m16-final',
      'peer_id': 11,
      'timeline_ms': 2400,
      'author': 'EditorA',
      'body': 'Tighten lower-third entry by 4 frames',
    });
    expect(peerA['ok'], isTrue);
    expect(peerA['open_count'], 1);
    final String snapA = peerA['snapshot_hex']! as String;
    final String commentAId = peerA['created_comment_id']! as String;

    final Map<String, Object?> peerB = bridge.collabReviewBranch(<String, Object?>{
      'action': 'add_comment',
      'branch_name': 'review/m16-final',
      'peer_id': 22,
      'snapshot_hex': snapA,
      'timeline_ms': 5100,
      'author': 'ColoristB',
      'body': 'Verify AgX highlight roll-off',
    });
    expect(peerB['ok'], isTrue);
    expect(peerB['open_count'], 2);
    final String deltaB = peerB['delta_hex']! as String;

    final Map<String, Object?> resolvedA = bridge.collabReviewBranch(
      <String, Object?>{
        'action': 'set_resolved',
        'peer_id': 11,
        'snapshot_hex': snapA,
        'comment_id': commentAId,
        'resolved': true,
      },
    );
    expect(resolvedA['ok'], isTrue);
    expect(resolvedA['resolved_count'], 1);

    final Map<String, Object?> mergedA = bridge.collabReviewBranch(
      <String, Object?>{
        'action': 'merge_delta',
        'peer_id': 11,
        'snapshot_hex': resolvedA['snapshot_hex'],
        'delta_hex': deltaB,
      },
    );
    expect(mergedA['ok'], isTrue);
    expect(mergedA['open_count'], 1);
    expect(mergedA['resolved_count'], 1);

    // Negative fail-closed cases.
    final Map<String, Object?> badHex = bridge.collabReviewBranch(<String, Object?>{
      'action': 'merge_delta',
      'delta_hex': 'not-valid-hex',
    });
    expect(badHex['ok'], isFalse);

    final Map<String, Object?> emptyBody = bridge.collabReviewBranch(
      <String, Object?>{
        'action': 'add_comment',
        'timeline_ms': 100,
        'author': 'QA',
        'body': '   ',
      },
    );
    expect(emptyBody['ok'], isFalse);
  });

  test('Live FFI: MCP 2026-07-28 server/discover, ETag 304 & tasks lifecycle', () {
    final Map<String, Object?> initial = bridge.mcpTelemetry(<String, Object?>{
      'max_active_tasks': 8,
      'tasks': <Map<String, Object?>>[
        <String, Object?>{
          'tool_name': 'timeline.transcribe',
          'target_state': 'running',
          'progress_pct': 75,
        },
        <String, Object?>{
          'tool_name': 'export.hdr10',
          'target_state': 'completed',
          'progress_pct': 100,
        },
      ],
    });
    expect(initial['ok'], isTrue);
    final Map<String, Object?> discover =
        (initial['discover']! as Map<Object?, Object?>).cast<String, Object?>();
    expect(discover['protocolVersion'], '2026-07-28');
    expect(discover['stateless'], isTrue);

    final Map<String, Object?> toolsList =
        (initial['tools_list']! as Map<Object?, Object?>)
            .cast<String, Object?>();
    expect(toolsList['notModified'], isFalse);
    final String etag = toolsList['etag']! as String;

    final Map<String, Object?> cached = bridge.mcpTelemetry(<String, Object?>{
      'if_none_match': etag,
      'max_active_tasks': 8,
      'tasks': const <Object?>[],
    });
    expect(cached['ok'], isTrue);
    final Map<String, Object?> cachedTools =
        (cached['tools_list']! as Map<Object?, Object?>)
            .cast<String, Object?>();
    expect(cachedTools['notModified'], isTrue);

    // Negative: zero capacity fails closed.
    final Map<String, Object?> badCap = bridge.mcpTelemetry(<String, Object?>{
      'max_active_tasks': 0,
      'tasks': const <Object?>[],
    });
    expect(badCap['ok'], isFalse);
  });

  testWidgets(
    'LoroReviewBranchCard and McpTelemetryCard render cleanly at 120x240, 360x640, and 1920x1080',
    (WidgetTester tester) async {
      final List<Size> viewports = <Size>[
        const Size(120, 240),
        const Size(360, 640),
        const Size(1920, 1080),
      ];

      for (final Size size in viewports) {
        tester.view.physicalSize = size;
        tester.view.devicePixelRatio = 1.0;

        final StudioManagerController collabCtrl = StudioManagerController();
        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: SingleChildScrollView(
                child: CollaborationCommentsView(
                  controller: collabCtrl,
                  isMicro: size.width < 260,
                ),
              ),
            ),
          ),
        );
        await tester.pumpAndSettle();
        expect(find.byKey(const Key('loro_review_branch_card')), findsOneWidget);
        expect(tester.takeException(), isNull);
        collabCtrl.dispose();

        final StudioSettingsController settingsCtrl = StudioSettingsController();
        await tester.pumpWidget(
          StudioSettingsScreen(
            controller: settingsCtrl,
            initialTab: SettingsSectionTab.localMcp,
          ),
        );
        await tester.pumpAndSettle();
        expect(find.byKey(const Key('mcp_telemetry_card')), findsOneWidget);
        expect(find.byKey(const Key('mcp_protocol_badge')), findsOneWidget);

        // Probe ETag 304 cache hit in UI.
        await tester.ensureVisible(find.byKey(const Key('mcp_probe_etag_btn')));
        await tester.tap(find.byKey(const Key('mcp_probe_etag_btn')));
        await tester.pumpAndSettle();
        expect(find.text('304 Cache Hit'), findsOneWidget);
        expect(tester.takeException(), isNull);
        settingsCtrl.dispose();
      }
      addTearDown(tester.view.reset);
    },
  );
}
