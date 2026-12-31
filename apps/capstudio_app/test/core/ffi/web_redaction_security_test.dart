// SPDX-License-Identifier: Apache-2.0

import 'package:capstudio_app/core/ffi/capstudio_native_bridge_web.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('redactWebText scrubs quoted secrets, quoted home paths, and short Bearer tokens', () {
    final String quotedSecret = CapStudioNativeBridge.redactWebText(
      'config password="my secret pass 123" ok',
    );
    expect(quotedSecret, isNot(contains('my secret pass 123')));
    expect(quotedSecret, contains('[REDACTED]'));

    final String quotedHome = CapStudioNativeBridge.redactWebText(
      'opened "/Users/Alice Smith/My Videos/clip.mp4" cleanly',
    );
    expect(quotedHome, isNot(contains('Alice Smith')));
    expect(quotedHome, contains('[REDACTED]'));

    final String shortBearer = CapStudioNativeBridge.redactWebText(
      'Authorization: Bearer abc12',
    );
    expect(shortBearer, isNot(contains('abc12')));
    expect(shortBearer, contains('Bearer [REDACTED]'));

    final String safe = CapStudioNativeBridge.redactWebText(
      'Timeline rendered 240 frames at 60fps',
    );
    expect(safe, equals('Timeline rendered 240 frames at 60fps'));
  });
}
