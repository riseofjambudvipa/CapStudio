// SPDX-License-Identifier: Apache-2.0

import 'package:capstudio_app/features/settings/settings_controller.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('StudioSettingsController security hardening', () {
    test('sanitizeExportFolder blocks traversal, absolute, drive, UNC, and URI paths', () {
      const List<String> unsafeInputs = <String>[
        '',
        '   ',
        '../outside',
        'exports/%2e%2e/secret',
        '/etc/passwd',
        r'\Windows\System32',
        r'\\server\share\exports',
        r'C:\Users\Admin\Desktop',
        'file:///tmp/exports',
      ];
      for (final String bad in unsafeInputs) {
        expect(
          StudioSettingsController.sanitizeExportFolder(bad),
          StudioSettingsController.kDefaultExportFolder,
          reason: 'Expected $bad to fall back to default export folder',
        );
      }

      expect(
        StudioSettingsController.sanitizeExportFolder('exports/project_alpha'),
        'exports/project_alpha',
      );
    });

    test('redactSecret hides short secrets completely and exposes at most last 4 chars', () {
      expect(StudioSettingsController.redactSecret(''), '');
      expect(StudioSettingsController.redactSecret('short123'), '****');
      expect(StudioSettingsController.redactSecret('123456789012345'), '****');
      expect(
        StudioSettingsController.redactSecret('sk-live-1234567890abcdef'),
        '****cdef',
      );
    });
  });
}
