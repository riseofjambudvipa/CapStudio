// SPDX-License-Identifier: Apache-2.0

import 'dart:typed_data';

import 'package:capstudio_app/features/editor/rust_vector_caption_bridge.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

RustCaptionStripPayload _makeStrip({
  String stripId = 'strip_01',
  int width = 32,
  int height = 12,
  bool isRtl = false,
  VelloBridgeParityTarget target = VelloBridgeParityTarget.cpuU8,
}) {
  final Uint8List rgba = Uint8List(width * height * 4);
  for (int i = 0; i < rgba.length; i += 4) {
    rgba[i] = 255;
    rgba[i + 1] = 214;
    rgba[i + 2] = 10;
    rgba[i + 3] = 240;
  }
  return RustCaptionStripPayload.validated(
    stripId: stripId,
    width: width,
    height: height,
    offsetX: 16,
    offsetY: 120,
    canvasWidth: 320,
    canvasHeight: 180,
    rgbaBytes: rgba,
    target: target,
    isRtl: isRtl,
    hasEmoji: true,
  );
}

void main() {
  group('RustVectorCaptionBridge lifecycle & RawImage parity', () {
    testWidgets(
      'uploads Rust RGBA8 strip without CustomPaint and disposes prior ui.Image',
      (WidgetTester tester) async {
        final RustVectorCaptionController controller =
            RustVectorCaptionController();

        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: SizedBox(
                width: 360,
                height: 640,
                child: RustVectorCaptionBridge(controller: controller),
              ),
            ),
          ),
        );

        expect(find.byKey(const Key('rust_vector_caption_bridge_empty')), findsOneWidget);
        expect(find.byKey(const Key('rust_vector_caption_raw_image')), findsNothing);

        await tester.runAsync(() => controller.uploadStrip(_makeStrip(stripId: 'f1')));
        await tester.pump();
        expect(controller.frameGeneration, 1);
        expect(controller.disposedImageCount, 0);
        expect(find.byKey(const Key('rust_vector_caption_raw_image')), findsOneWidget);
        expect(
          find.descendant(
            of: find.byType(RustVectorCaptionBridge),
            matching: find.byType(CustomPaint),
          ),
          findsNothing,
        );

        await tester.runAsync(
          () => controller.uploadStrip(
            _makeStrip(
              stripId: 'f2_rtl',
              isRtl: true,
              target: VelloBridgeParityTarget.cpuF32,
            ),
          ),
        );
        await tester.pump();
        expect(controller.frameGeneration, 2);
        expect(controller.disposedImageCount, 1);
        expect(controller.payload?.isRtl, isTrue);

        controller.clear();
        await tester.pump();
        expect(controller.disposedImageCount, 2);
        expect(controller.image, isNull);

        controller.dispose();
        expect(controller.isDisposed, isTrue);
      },
    );
  });

  group('Fail-closed negative validation', () {
    test('rejects empty ID, zero/oversized dims, negative offset, and bad byte len', () {
      expect(
        () => RustCaptionStripPayload.validated(
          stripId: ' ', width: 4, height: 4, offsetX: 0, offsetY: 0,
          canvasWidth: 64, canvasHeight: 64, rgbaBytes: Uint8List(64),
        ),
        throwsArgumentError,
      );
      expect(
        () => RustCaptionStripPayload.validated(
          stripId: 'z', width: 0, height: 4, offsetX: 0, offsetY: 0,
          canvasWidth: 64, canvasHeight: 64, rgbaBytes: Uint8List(0),
        ),
        throwsArgumentError,
      );
      expect(
        () => RustCaptionStripPayload.validated(
          stripId: 'big', width: kMaxCaptionStripDim + 1, height: 4, offsetX: 0, offsetY: 0,
          canvasWidth: 64, canvasHeight: 64, rgbaBytes: Uint8List(4),
        ),
        throwsArgumentError,
      );
      expect(
        () => RustCaptionStripPayload.validated(
          stripId: 'neg', width: 4, height: 4, offsetX: -1, offsetY: 0,
          canvasWidth: 64, canvasHeight: 64, rgbaBytes: Uint8List(64),
        ),
        throwsArgumentError,
      );
      expect(
        () => RustCaptionStripPayload.validated(
          stripId: 'len', width: 4, height: 4, offsetX: 0, offsetY: 0,
          canvasWidth: 64, canvasHeight: 64, rgbaBytes: Uint8List(12),
        ),
        throwsArgumentError,
      );
    });

    test('uploadStrip after dispose throws StateError', () async {
      final RustVectorCaptionController controller = RustVectorCaptionController();
      controller.dispose();
      await expectLater(() => controller.uploadStrip(_makeStrip()), throwsStateError);
    });
  });

  group('4-viewport zero-overflow verification', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(3840, 2160),
    ];

    for (final Size vp in viewports) {
      testWidgets(
        'zero overflow at ${vp.width.toInt()}x${vp.height.toInt()}',
        (WidgetTester tester) async {
          tester.view.physicalSize = vp;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.reset);

          final RustVectorCaptionController controller = RustVectorCaptionController();
          addTearDown(controller.dispose);
          await tester.runAsync(
            () => controller.uploadStrip(
              _makeStrip(
                stripId: 'vp_${vp.width.toInt()}x${vp.height.toInt()}',
                width: 96,
                height: 24,
              ),
            ),
          );

          await tester.pumpWidget(
            MaterialApp(
              home: Scaffold(
                body: SizedBox.fromSize(
                  size: vp,
                  child: RustVectorCaptionBridge(controller: controller),
                ),
              ),
            ),
          );
          await tester.pump();

          expect(tester.takeException(), isNull);
          final Finder rawFinder = find.byKey(const Key('rust_vector_caption_raw_image'));
          expect(rawFinder, findsOneWidget);
          final Rect rect = tester.getRect(rawFinder);
          expect(rect.left, greaterThanOrEqualTo(0.0));
          expect(rect.top, greaterThanOrEqualTo(0.0));
          expect(rect.right, lessThanOrEqualTo(vp.width + 0.01));
          expect(rect.bottom, lessThanOrEqualTo(vp.height + 0.01));
        },
      );
    }
  });
}
