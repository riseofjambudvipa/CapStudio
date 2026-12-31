// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_native_bridge_web.dart';
import 'package:capstudio_app/features/diagnostics/diagnostics_controller.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('DiagnosticRedactor & Web redaction security regression', () {
    test('redacts JSON-quoted secrets, unclosed PEMs, provider tokens, and case-insensitive phrases', () {
      const redactor = DiagnosticRedactor(
        sensitivePhrases: <String>['SecretProjectAlpha'],
      );
      const sample =
          '{"api_key": "super-secret-value-123", "password": "pw-999"} '
          'slack=xoxb-1234567890-abcdef gitlab=glpat-abcdef123456 '
          'groq=gsk_1234567890abcdef aws=ASIA1234567890ABCDEF '
          'working on secretprojectalpha '
          '-----BEGIN RSA PRIVATE KEY-----\nMIIEpAIBAAKCAQEAtruncated';

      final result = redactor.redact(sample);
      expect(result.redactedText, isNot(contains('super-secret-value-123')));
      expect(result.redactedText, isNot(contains('pw-999')));
      expect(result.redactedText, isNot(contains('xoxb-1234567890')));
      expect(result.redactedText, isNot(contains('glpat-abcdef123456')));
      expect(result.redactedText, isNot(contains('gsk_1234567890abcdef')));
      expect(result.redactedText, isNot(contains('ASIA1234567890ABCDEF')));
      expect(result.redactedText, isNot(contains('secretprojectalpha')));
      expect(result.redactedText, isNot(contains('MIIEpAIBAAKCAQEAtruncated')));
      expect(result.redactedText, contains('[REDACTED_PROJECT]'));
      expect(result.redactionCount, greaterThanOrEqualTo(6));
    });

    test('redactWebText scrubs JSON and key-value secrets as well as unclosed PEM blocks', () {
      const sample =
          '{"api_key":"web-secret-42","access_token":"tok-77"} '
          'password=my-pass-123 '
          '-----BEGIN PRIVATE KEY-----\npartialKeyMaterial';

      final scrubbed = CapStudioNativeBridge.redactWebText(sample);
      expect(scrubbed, isNot(contains('web-secret-42')));
      expect(scrubbed, isNot(contains('tok-77')));
      expect(scrubbed, isNot(contains('my-pass-123')));
      expect(scrubbed, isNot(contains('partialKeyMaterial')));
      expect(scrubbed, contains('[REDACTED]'));
    });

    test('leaves benign diagnostic text untouched', () {
      const redactor = DiagnosticRedactor();
      const benign = 'Render complete: 1920x1080 @ 60fps in 14.2ms';
      final result = redactor.redact(benign);
      expect(result.redactedText, equals(benign));
      expect(result.redactionCount, equals(0));
      expect(CapStudioNativeBridge.redactWebText(benign), equals(benign));
    });
  });
}
