// SPDX-License-Identifier: Apache-2.0

import 'dart:ui' show AppLifecycleState;

import 'package:capstudio_app/core/ffi/zero_copy_surface_controller.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('ZeroCopySurfaceController backend tiers', () {
    test('recognizes all 6 backend tiers and zero-copy status', () {
      final zeroCopyTiers = <ZeroCopyBackendTier>[
        ZeroCopyBackendTier.dmabuf,
        ZeroCopyBackendTier.iosurface,
        ZeroCopyBackendTier.dxgi,
        ZeroCopyBackendTier.surfaceProducer,
        ZeroCopyBackendTier.webCanvas,
      ];

      for (final tier in zeroCopyTiers) {
        final controller = ZeroCopySurfaceController();
        controller.initialize(
          width: 1920,
          height: 1080,
          backendTier: tier,
          canvasId: tier == ZeroCopyBackendTier.webCanvas
              ? 'capstudio_canvas_01'
              : null,
        );
        expect(controller.backendTier, tier);
        expect(controller.isZeroCopy, isTrue);
        expect(controller.canSubmitGpu, isTrue);
        expect(controller.generation, 1);
        controller.dispose();
      }

      final headless = ZeroCopySurfaceController();
      headless.initialize(
        width: 1280,
        height: 720,
        backendTier: ZeroCopyBackendTier.headlessRgba,
      );
      expect(headless.isZeroCopy, isFalse);
      expect(headless.canSubmitGpu, isTrue);
      headless.dispose();
    });

    test('rejects invalid dimensions and emits ChangeNotifier updates', () {
      final controller = ZeroCopySurfaceController();
      var notifications = 0;
      controller.addListener(() => notifications += 1);

      expect(
        () => controller.initialize(
          width: 0,
          height: 1080,
          backendTier: ZeroCopyBackendTier.dmabuf,
        ),
        throwsArgumentError,
      );
      expect(
        () => controller.initialize(
          width: kMaxZeroCopySurfaceWidth + 1,
          height: 1080,
          backendTier: ZeroCopyBackendTier.dxgi,
        ),
        throwsArgumentError,
      );
      expect(notifications, 0);

      controller.initialize(
        width: 1280,
        height: 720,
        backendTier: ZeroCopyBackendTier.dmabuf,
      );
      controller.resize(width: 1920, height: 1080);
      expect(controller.width, 1920);
      expect(controller.height, 1080);
      expect(controller.generation, 1);
      expect(notifications, 2);
      controller.dispose();
    });
  });

  group('Android SurfaceProducer lifecycle', () {
    test('blocks presents on cleanup and bumps generation on available', () {
      final controller = ZeroCopySurfaceController();
      controller.initialize(
        width: 1080,
        height: 1920,
        backendTier: ZeroCopyBackendTier.surfaceProducer,
        surfaceId: 7,
        flutterTextureId: 42,
      );

      expect(controller.tryPresentFrame(expectedGeneration: 1), isTrue);
      expect(controller.framesPresented, 1);

      // Android onSurfaceCleanup pauses surface and blocks GPU writes.
      controller.onAndroidSurfaceCleanup();
      expect(
        controller.lifecycleState,
        ZeroCopySurfaceLifecycleState.pausedNeedsRecreate,
      );
      expect(controller.canSubmitGpu, isFalse);
      expect(controller.tryPresentFrame(expectedGeneration: 1), isFalse);
      expect(controller.blockedSubmits, 1);

      // Android onSurfaceAvailable bumps generation to 2 and re-enables writes.
      controller.onAndroidSurfaceAvailable(width: 1920, height: 1080);
      expect(controller.lifecycleState, ZeroCopySurfaceLifecycleState.active);
      expect(controller.generation, 2);
      expect(controller.width, 1920);
      expect(controller.height, 1080);

      // Stale generation 1 is rejected; active generation 2 succeeds.
      expect(controller.tryPresentFrame(expectedGeneration: 1), isFalse);
      expect(controller.blockedSubmits, 2);
      expect(controller.tryPresentFrame(expectedGeneration: 2), isTrue);
      expect(controller.framesPresented, 2);
      controller.dispose();
    });

    test('handleAppLifecycleState pauses and resumes Android cleanly', () {
      final controller = ZeroCopySurfaceController();
      controller.initialize(
        width: 1080,
        height: 1920,
        backendTier: ZeroCopyBackendTier.surfaceProducer,
      );

      controller.handleAppLifecycleState(
        AppLifecycleState.paused,
        isAndroid: true,
      );
      expect(
        controller.lifecycleState,
        ZeroCopySurfaceLifecycleState.pausedNeedsRecreate,
      );
      expect(controller.tryPresentFrame(), isFalse);

      controller.handleAppLifecycleState(
        AppLifecycleState.resumed,
        isAndroid: true,
      );
      expect(controller.lifecycleState, ZeroCopySurfaceLifecycleState.active);
      expect(controller.generation, 2);
      expect(controller.tryPresentFrame(), isTrue);
      controller.dispose();
    });
  });

  group('iOS Metal background-pause guard', () {
    test('blocks GPU submits while backgrounded and bumps generation on resume', () {
      final controller = ZeroCopySurfaceController();
      controller.initialize(
        width: 1170,
        height: 2532,
        backendTier: ZeroCopyBackendTier.iosurface,
        surfaceId: 9,
        flutterTextureId: 99,
      );

      expect(controller.tryPresentFrame(expectedGeneration: 1), isTrue);

      // UIApplicationWillResignActive blocks Metal submits.
      controller.onIosWillResignActive();
      expect(
        controller.lifecycleState,
        ZeroCopySurfaceLifecycleState.backgroundPaused,
      );
      expect(controller.canSubmitGpu, isFalse);
      expect(controller.tryPresentFrame(expectedGeneration: 1), isFalse);
      expect(controller.blockedSubmits, 1);

      // Idempotent resign stays paused without bumping generation.
      controller.onIosWillResignActive();
      expect(controller.generation, 1);

      // UIApplicationDidBecomeActive bumps generation to 2 and resumes.
      controller.onIosDidBecomeActive();
      expect(controller.lifecycleState, ZeroCopySurfaceLifecycleState.active);
      expect(controller.generation, 2);
      expect(controller.tryPresentFrame(expectedGeneration: 1), isFalse);
      expect(controller.tryPresentFrame(expectedGeneration: 2), isTrue);
      expect(controller.framesPresented, 2);
      controller.dispose();
    });

    test('handleAppLifecycleState guards iOS inactive/paused/resumed/detached', () {
      final controller = ZeroCopySurfaceController();
      controller.initialize(
        width: 1170,
        height: 2532,
        backendTier: ZeroCopyBackendTier.iosurface,
      );

      controller.handleAppLifecycleState(
        AppLifecycleState.inactive,
        isIos: true,
      );
      expect(
        controller.lifecycleState,
        ZeroCopySurfaceLifecycleState.backgroundPaused,
      );
      expect(controller.tryPresentFrame(), isFalse);

      controller.handleAppLifecycleState(
        AppLifecycleState.resumed,
        isIos: true,
      );
      expect(controller.lifecycleState, ZeroCopySurfaceLifecycleState.active);
      expect(controller.generation, 2);

      controller.handleAppLifecycleState(
        AppLifecycleState.detached,
        isIos: true,
      );
      expect(
        controller.lifecycleState,
        ZeroCopySurfaceLifecycleState.destroyed,
      );
      expect(controller.tryPresentFrame(), isFalse);
      expect(() => controller.onIosDidBecomeActive(), throwsStateError);
      controller.dispose();
    });
  });

  group('Web canvas negotiation and XSS validation', () {
    test('negotiates WebGPU -> WebGL2 -> headlessRgba fallback chain', () {
      final controller = ZeroCopySurfaceController();

      final webgpu = controller.negotiateWebCanvas(
        canvasId: 'capstudio_preview-01',
        width: 1920,
        height: 1080,
        hasWebGpu: true,
        hasWebGl2: true,
      );
      expect(webgpu, WebCanvasGraphicsApi.webgpu);
      expect(controller.backendTier, ZeroCopyBackendTier.webCanvas);
      expect(controller.isZeroCopy, isTrue);

      final webgl2 = controller.negotiateWebCanvas(
        canvasId: 'capstudio_preview-01',
        width: 1280,
        height: 720,
        hasWebGpu: false,
        hasWebGl2: true,
      );
      expect(webgl2, WebCanvasGraphicsApi.webgl2);
      expect(controller.backendTier, ZeroCopyBackendTier.webCanvas);
      expect(controller.isZeroCopy, isTrue);

      final headless = controller.negotiateWebCanvas(
        canvasId: 'capstudio_fallback',
        width: 640,
        height: 360,
        hasWebGpu: false,
        hasWebGl2: false,
      );
      expect(headless, WebCanvasGraphicsApi.headlessRgba);
      expect(controller.backendTier, ZeroCopyBackendTier.headlessRgba);
      expect(controller.isZeroCopy, isFalse);
      expect(controller.snapshot.canvasId, 'capstudio_fallback');
      controller.dispose();
    });

    test('rejects XSS payloads, control characters, empty, and oversized IDs', () {
      final controller = ZeroCopySurfaceController();
      final invalidIds = <String>[
        '',
        ' ',
        '1leading_digit',
        '<script>alert(1)</script>',
        'canvas" onerror="evil()',
        'canvas\nnewline',
        'canvas\x00null',
        'a' * (kMaxHtmlCanvasIdLength + 1),
      ];

      for (final badId in invalidIds) {
        expect(ZeroCopySurfaceController.isValidHtmlCanvasId(badId), isFalse);
        expect(
          () => controller.negotiateWebCanvas(
            canvasId: badId,
            width: 1280,
            height: 720,
            hasWebGpu: true,
            hasWebGl2: true,
          ),
          throwsArgumentError,
        );
      }
      controller.dispose();
    });
  });
}
