// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/features/settings/settings_controller.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('isSafeDbPath rejects percent-encoded traversal and accepts safe relative paths', () {
    expect(StudioSettingsController.isSafeDbPath('data/%2e%2e/secret.db'), isFalse);
    expect(StudioSettingsController.isSafeDbPath('data/%2E%2E/secret.db'), isFalse);
    expect(StudioSettingsController.isSafeDbPath('data/../secret.db'), isFalse);
    expect(StudioSettingsController.isSafeDbPath(':memory:'), isFalse);
    expect(StudioSettingsController.isSafeDbPath('capstudio_projects.db'), isTrue);
  });

  test('normalizeRedactedPreview never passes through unmasked short dot secrets', () {
    expect(StudioSettingsController.normalizeRedactedPreview('sk...1234'), '****');
    expect(StudioSettingsController.normalizeRedactedPreview('****abcd'), '****abcd');
    expect(StudioSettingsController.normalizeRedactedPreview('sk-or-v1-1234567890abcdef'), '****cdef');
  });
}
