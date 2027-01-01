// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors
//
// Module:     apps/capstudio_app/test/settings_and_worker_hardening_test.dart
// Purpose:    Hardening tests for settings MCP token caching and Web export worker lifecycle.
// Platforms:  Windows, macOS, Linux, Android, iOS, Web
// Invariants: Ensures token cache invalidation and deadlock-free worker session cancellation.
// License:    Apache-2.0 (Zero-GPL; see LICENSE and NOTICE)

import 'dart:io';

import 'package:capstudio_app/features/settings/settings_controller.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('StudioSettingsController invalidates cached MCP token when applyJson updates generation', () {
    final StudioSettingsController ctrl = StudioSettingsController();
    final String gen1Token = ctrl.mcpToken;
    expect(gen1Token, isNotEmpty);

    // Same generation keeps token stable.
    ctrl.applyJson(<String, Object?>{'mcpTokenGeneration': 1}, persist: false);
    expect(ctrl.mcpToken, equals(gen1Token));

    // Updated generation must invalidate cache and regenerate.
    ctrl.applyJson(<String, Object?>{'mcpTokenGeneration': 2}, persist: false);
    expect(ctrl.mcpTokenGeneration, equals(2));
    expect(ctrl.mcpToken, isNot(equals(gen1Token)));
  });

  test('capstudio_export_worker.js avoids cancelSession deadlock and startup cleanup race', () {
    final File worker = File('web/capstudio_export_worker.js');
    expect(worker.existsSync(), isTrue);
    final String src = worker.readAsStringSync();

    // Ensure safeCommitEncodedChunk marks session.cancelled = true to stop further chunks
    // and queues cancelSession via enqueueCancel() without deadlocking.
    final int commitIdx = src.indexOf('function safeCommitEncodedChunk');
    final int startIdx = src.indexOf('async function startSession');
    expect(commitIdx, greaterThan(0));
    expect(startIdx, greaterThan(commitIdx));
    final String commitBody = src.substring(commitIdx, startIdx);
    expect(commitBody.contains('session.cancelled = true'), isTrue);
    expect(commitBody.contains('enqueueCancel()'), isTrue);
    expect(commitBody.contains('void cancelSession()'), isFalse);

    // Ensure sessionStarting is cleared inside finally after OPFS cleanup.
    expect(src.contains('finally {\n          sessionStarting = false;'), isTrue);
  });
}
