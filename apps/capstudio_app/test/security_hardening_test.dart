// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_native_bridge_web.dart';
import 'package:capstudio_app/features/settings/settings_controller.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('StudioSettingsController generates unpredictable 256-bit MCP Bearer tokens', () {
    final StudioSettingsController a = StudioSettingsController(autoHydrate: false);
    final StudioSettingsController b = StudioSettingsController(autoHydrate: false);

    expect(a.mcpToken, startsWith('cap_mcp_g1_'));
    expect(a.mcpToken.length, greaterThanOrEqualTo(75));
    expect(a.mcpToken, isNot(equals(b.mcpToken)));

    final String before = a.mcpToken;
    a.rotateMcpToken();
    expect(a.mcpToken, startsWith('cap_mcp_g2_'));
    expect(a.mcpToken, isNot(equals(before)));
  });

  test('Web native bridge redactText scrubs API keys, Bearer tokens, and user paths', () {
    expect(CapStudioNativeBridge.redactWebText('clean status message'), equals('clean status message'));

    const String raw =
        'Header Bearer superSecretToken123 key=sk-live-123456 aws=AKIAIOSFODNN7EXAMPLE path=/home/alice/project.mp4';
    final String scrubbed = CapStudioNativeBridge.redactWebText(raw);
    expect(scrubbed, isNot(contains('superSecretToken123')));
    expect(scrubbed, isNot(contains('sk-live-123456')));
    expect(scrubbed, isNot(contains('AKIAIOSFODNN7EXAMPLE')));
    expect(scrubbed, isNot(contains('/home/alice/project.mp4')));
  });
}
