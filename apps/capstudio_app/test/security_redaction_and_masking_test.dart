// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/features/ai_studio/ai_studio_controller.dart';
import 'package:capstudio_app/features/diagnostics/diagnostics_controller.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('AiStudioController maskedApiKey security bounds', () {
    test('fully masks short keys under 16 chars and partially masks long keys', () {
      final AiStudioController ctrl = AiStudioController();
      addTearDown(ctrl.dispose);

      expect(ctrl.maskedApiKey, 'Not configured');

      ctrl.setByokApiKey('short_12345');
      expect(ctrl.maskedApiKey, '••••••');
      expect(ctrl.maskedApiKey, isNot(contains('short')));
      expect(ctrl.maskedApiKey, isNot(contains('12345')));

      ctrl.setByokApiKey('sk-or-v1-1234567890abcdef');
      expect(ctrl.maskedApiKey, 'sk-o••••cdef');
    });
  });

  group('DiagnosticRedactor expanded secret and path coverage', () {
    test('redacts auth headers, tokens, PEM blocks, and file URIs while preserving benign logs', () {
      const DiagnosticRedactor redactor = DiagnosticRedactor();
      const String sample =
          'Basic dXNlcjpwYXNz Token tok_999999 ghp_AbCdEf1234567890 '
          'AIzaSyD1234567890 AKIAIOSFODNN7EXAMPLE hf_abcdef123456 '
          'file:///home/alice/project.csproj C:/Users/alice/clip.mp4 '
          '-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBg\n-----END PRIVATE KEY-----';

      final DiagnosticRedactionResult res = redactor.redact(sample);
      expect(res.redactionCount, greaterThanOrEqualTo(8));
      expect(res.redactedText, isNot(contains('dXNlcjpwYXNz')));
      expect(res.redactedText, isNot(contains('ghp_')));
      expect(res.redactedText, isNot(contains('AIza')));
      expect(res.redactedText, isNot(contains('AKIA')));
      expect(res.redactedText, isNot(contains('hf_')));
      expect(res.redactedText, isNot(contains('MIIEvQIBADANBg')));
      expect(res.redactedText, isNot(contains('alice')));

      final DiagnosticRedactionResult clean = redactor.redact('Timeline rendered 120 frames at 60fps');
      expect(clean.redactionCount, 0);
      expect(clean.redactedText, 'Timeline rendered 120 frames at 60fps');
    });
  });
}
