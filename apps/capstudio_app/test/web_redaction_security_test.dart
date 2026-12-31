// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_native_bridge_web.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('redactWebText scrubs full multi-line PEM private key blocks and query secrets', () {
    const String pem =
        'key:\n-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQC7\nSECRET_BODY_LINE_2\n-----END PRIVATE KEY-----\nurl: https://example.com/api?api_key=my_secret_123&ok=1';
    final String redacted = CapStudioNativeBridge.redactWebText(pem);
    expect(redacted, isNot(contains('MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQC7')));
    expect(redacted, isNot(contains('SECRET_BODY_LINE_2')));
    expect(redacted, isNot(contains('my_secret_123')));
    expect(redacted, contains('[REDACTED]'));
    expect(redacted, contains('ok=1'));

    // Positive: benign diagnostic message passes through untouched.
    const String benign = 'Exported 120 frames at 60fps';
    expect(CapStudioNativeBridge.redactWebText(benign), equals(benign));
  });
}
