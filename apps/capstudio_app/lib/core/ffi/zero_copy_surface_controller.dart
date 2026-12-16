// SPDX-License-Identifier: Apache-2.0

import 'dart:ui' show AppLifecycleState;

import 'package:flutter/foundation.dart';

/// Maximum supported zero-copy surface width (8K UHD ceiling).
const int kMaxZeroCopySurfaceWidth = 7680;

/// Maximum supported zero-copy surface height (8K UHD ceiling).
const int kMaxZeroCopySurfaceHeight = 4320;

/// Maximum permitted length for a Web `HtmlElementView` canvas ID.
const int kMaxHtmlCanvasIdLength = 64;

/// Cross-platform zero-copy presentation backend tier.
enum ZeroCopyBackendTier {
  dmabuf,
  iosurface,
  dxgi,
  surfaceProducer,
  webCanvas,
  headlessRgba;

  /// Returns `true` for OS/browser zero-copy GPU tiers and `false` for CPU fallback.
  bool get isZeroCopy => this != ZeroCopyBackendTier.headlessRgba;
}

/// Negotiated Web canvas graphics API when running on Web.
enum WebCanvasGraphicsApi { webgpu, webgl2, headlessRgba }

/// Lifecycle state of a registered cross-platform zero-copy texture surface.
enum ZeroCopySurfaceLifecycleState {
  uninitialized,
  active,
  pausedNeedsRecreate,
  backgroundPaused,
  destroyed,
}

/// Immutable diagnostic snapshot of a [ZeroCopySurfaceController].
@immutable
class ZeroCopySurfaceSnapshot {
  const ZeroCopySurfaceSnapshot({
    required this.surfaceId,
    required this.flutterTextureId,
    required this.width,
    required this.height,
    required this.generation,
    required this.lifecycleState,
    required this.backendTier,
    required this.framesPresented,
    required this.blockedSubmits,
    this.canvasId,
    this.webGraphicsApi,
  });

  final int surfaceId;
  final int flutterTextureId;
  final int width;
  final int height;
  final int generation;
  final ZeroCopySurfaceLifecycleState lifecycleState;
  final ZeroCopyBackendTier backendTier;
  final int framesPresented;
  final int blockedSubmits;
  final String? canvasId;
  final WebCanvasGraphicsApi? webGraphicsApi;

  bool get isZeroCopy => backendTier.isZeroCopy;
  bool get canSubmitGpu =>
      lifecycleState == ZeroCopySurfaceLifecycleState.active && generation > 0;
}

/// Cross-platform controller tracking zero-copy surface lifecycle, generation fencing,
/// backend tier, and iOS/Android background pause/resume safety.
class ZeroCopySurfaceController extends ChangeNotifier {
  static final RegExp _validCanvasIdPattern =
      RegExp(r'^[A-Za-z][A-Za-z0-9_-]{0,63}$');

  int _surfaceId = 0;
  int _flutterTextureId = -1;
  int _width = 0;
  int _height = 0;
  int _generation = 0;
  ZeroCopySurfaceLifecycleState _lifecycleState =
      ZeroCopySurfaceLifecycleState.uninitialized;
  ZeroCopyBackendTier _backendTier = ZeroCopyBackendTier.headlessRgba;
  int _framesPresented = 0;
  int _blockedSubmits = 0;
  String? _canvasId;
  WebCanvasGraphicsApi? _webGraphicsApi;

  /// Validates an `HtmlElementView` canvas ID against XSS and control characters.
  static bool isValidHtmlCanvasId(String canvasId) =>
      canvasId.isNotEmpty &&
      canvasId.length <= kMaxHtmlCanvasIdLength &&
      _validCanvasIdPattern.hasMatch(canvasId);

  /// Validates surface dimensions against the 1..=7680 x 1..=4320 8K ceiling.
  static bool isValidDimensions(int width, int height) =>
      width >= 1 &&
      width <= kMaxZeroCopySurfaceWidth &&
      height >= 1 &&
      height <= kMaxZeroCopySurfaceHeight;

  int get surfaceId => _surfaceId;
  int get flutterTextureId => _flutterTextureId;
  int get width => _width;
  int get height => _height;
  int get generation => _generation;
  ZeroCopySurfaceLifecycleState get lifecycleState => _lifecycleState;
  ZeroCopyBackendTier get backendTier => _backendTier;
  int get framesPresented => _framesPresented;
  int get blockedSubmits => _blockedSubmits;
  String? get canvasId => _canvasId;
  WebCanvasGraphicsApi? get webGraphicsApi => _webGraphicsApi;
  bool get isZeroCopy => _backendTier.isZeroCopy;
  bool get canSubmitGpu =>
      _lifecycleState == ZeroCopySurfaceLifecycleState.active && _generation > 0;

  /// Returns an immutable [ZeroCopySurfaceSnapshot] of the current state.
  ZeroCopySurfaceSnapshot get snapshot => ZeroCopySurfaceSnapshot(
        surfaceId: _surfaceId,
        flutterTextureId: _flutterTextureId,
        width: _width,
        height: _height,
        generation: _generation,
        lifecycleState: _lifecycleState,
        backendTier: _backendTier,
        framesPresented: _framesPresented,
        blockedSubmits: _blockedSubmits,
        canvasId: _canvasId,
        webGraphicsApi: _webGraphicsApi,
      );

  /// Initializes the controller for a desktop, mobile, or headless backend tier.
  void initialize({
    required int width,
    required int height,
    required ZeroCopyBackendTier backendTier,
    int surfaceId = 1,
    int flutterTextureId = 0,
    String? canvasId,
  }) {
    if (_lifecycleState == ZeroCopySurfaceLifecycleState.destroyed) {
      throw StateError('Cannot initialize a destroyed ZeroCopySurfaceController');
    }
    if (!isValidDimensions(width, height)) {
      throw ArgumentError('Invalid surface dimensions: ${width}x$height');
    }
    if (backendTier == ZeroCopyBackendTier.webCanvas &&
        (canvasId == null || !isValidHtmlCanvasId(canvasId))) {
      throw ArgumentError('Invalid HtmlElementView canvasId: $canvasId');
    }
    _surfaceId = surfaceId;
    _flutterTextureId = flutterTextureId;
    _width = width;
    _height = height;
    _backendTier = backendTier;
    _canvasId = canvasId;
    _webGraphicsApi = backendTier == ZeroCopyBackendTier.webCanvas
        ? WebCanvasGraphicsApi.webgpu
        : null;
    _generation = _generation == 0 ? 1 : _generation + 1;
    _lifecycleState = ZeroCopySurfaceLifecycleState.active;
    notifyListeners();
  }

  /// Negotiates a Web surface (`WebGPU -> WebGL2 -> headlessRgba`) with strict
  /// `HtmlElementView` canvas ID validation.
  WebCanvasGraphicsApi negotiateWebCanvas({
    required String canvasId,
    required int width,
    required int height,
    required bool hasWebGpu,
    required bool hasWebGl2,
    int surfaceId = 1,
  }) {
    if (_lifecycleState == ZeroCopySurfaceLifecycleState.destroyed) {
      throw StateError('Cannot negotiate Web canvas on a destroyed controller');
    }
    if (!isValidHtmlCanvasId(canvasId)) {
      throw ArgumentError('Invalid HtmlElementView canvasId: $canvasId');
    }
    if (!isValidDimensions(width, height)) {
      throw ArgumentError('Invalid surface dimensions: ${width}x$height');
    }

    final api = hasWebGpu
        ? WebCanvasGraphicsApi.webgpu
        : (hasWebGl2
            ? WebCanvasGraphicsApi.webgl2
            : WebCanvasGraphicsApi.headlessRgba);
    _surfaceId = surfaceId;
    _flutterTextureId = -1;
    _width = width;
    _height = height;
    _canvasId = canvasId;
    _backendTier = api == WebCanvasGraphicsApi.headlessRgba
        ? ZeroCopyBackendTier.headlessRgba
        : ZeroCopyBackendTier.webCanvas;
    _webGraphicsApi = api;
    _generation = _generation == 0 ? 1 : _generation + 1;
    _lifecycleState = ZeroCopySurfaceLifecycleState.active;
    notifyListeners();
    return api;
  }

  /// Handles Android `SurfaceProducer.Callback.onSurfaceCleanup()`.
  void onAndroidSurfaceCleanup() {
    if (_lifecycleState == ZeroCopySurfaceLifecycleState.destroyed ||
        _lifecycleState == ZeroCopySurfaceLifecycleState.uninitialized ||
        _lifecycleState == ZeroCopySurfaceLifecycleState.pausedNeedsRecreate) {
      return;
    }
    _lifecycleState = ZeroCopySurfaceLifecycleState.pausedNeedsRecreate;
    notifyListeners();
  }

  /// Handles Android `SurfaceProducer.Callback.onSurfaceAvailable(width, height)`.
  void onAndroidSurfaceAvailable({required int width, required int height}) {
    if (_lifecycleState == ZeroCopySurfaceLifecycleState.destroyed) {
      throw StateError('Cannot resume a destroyed Android surface');
    }
    if (!isValidDimensions(width, height)) {
      throw ArgumentError('Invalid Android surface dimensions: ${width}x$height');
    }
    _width = width;
    _height = height;
    _generation += 1;
    _lifecycleState = ZeroCopySurfaceLifecycleState.active;
    notifyListeners();
  }

  /// Handles iOS `UIApplicationWillResignActive` / `DidEnterBackground`.
  void onIosWillResignActive() {
    if (_lifecycleState == ZeroCopySurfaceLifecycleState.destroyed ||
        _lifecycleState == ZeroCopySurfaceLifecycleState.uninitialized ||
        _lifecycleState == ZeroCopySurfaceLifecycleState.backgroundPaused) {
      return;
    }
    _lifecycleState = ZeroCopySurfaceLifecycleState.backgroundPaused;
    notifyListeners();
  }

  /// Handles iOS `UIApplicationDidBecomeActive`, bumping generation on resume.
  void onIosDidBecomeActive({int? width, int? height}) {
    if (_lifecycleState == ZeroCopySurfaceLifecycleState.destroyed) {
      throw StateError('Cannot resume a destroyed iOS Metal surface');
    }
    final nextWidth = width ?? _width;
    final nextHeight = height ?? _height;
    if (!isValidDimensions(nextWidth, nextHeight)) {
      throw ArgumentError('Invalid iOS surface dimensions: ${nextWidth}x$nextHeight');
    }
    _width = nextWidth;
    _height = nextHeight;
    _generation += 1;
    _lifecycleState = ZeroCopySurfaceLifecycleState.active;
    notifyListeners();
  }

  /// Bridges Flutter [AppLifecycleState] transitions into platform-safe pause/resume.
  void handleAppLifecycleState(
    AppLifecycleState state, {
    bool isIos = false,
    bool isAndroid = false,
    int? resumeWidth,
    int? resumeHeight,
  }) {
    if (_lifecycleState == ZeroCopySurfaceLifecycleState.destroyed ||
        _lifecycleState == ZeroCopySurfaceLifecycleState.uninitialized) {
      return;
    }
    switch (state) {
      case AppLifecycleState.inactive:
      case AppLifecycleState.hidden:
      case AppLifecycleState.paused:
        if (isIos) {
          onIosWillResignActive();
        } else if (isAndroid) {
          onAndroidSurfaceCleanup();
        }
      case AppLifecycleState.resumed:
        final w = resumeWidth ?? _width;
        final h = resumeHeight ?? _height;
        if (isIos &&
            _lifecycleState == ZeroCopySurfaceLifecycleState.backgroundPaused) {
          onIosDidBecomeActive(width: w, height: h);
        } else if (isAndroid &&
            _lifecycleState == ZeroCopySurfaceLifecycleState.pausedNeedsRecreate) {
          onAndroidSurfaceAvailable(width: w, height: h);
        }
      case AppLifecycleState.detached:
        destroy();
    }
  }

  /// Resizes an active surface without bumping generation.
  void resize({required int width, required int height}) {
    if (_lifecycleState != ZeroCopySurfaceLifecycleState.active) {
      throw StateError('Cannot resize surface while in state ${_lifecycleState.name}');
    }
    if (!isValidDimensions(width, height)) {
      throw ArgumentError('Invalid surface dimensions: ${width}x$height');
    }
    _width = width;
    _height = height;
    notifyListeners();
  }

  /// Attempts to present a frame fenced to [expectedGeneration].
  bool tryPresentFrame({int? expectedGeneration}) {
    final targetGen = expectedGeneration ?? _generation;
    if (!canSubmitGpu || targetGen != _generation) {
      _blockedSubmits += 1;
      notifyListeners();
      return false;
    }
    _framesPresented += 1;
    notifyListeners();
    return true;
  }

  /// Permanently destroys the surface; all subsequent presents and resumes fail closed.
  void destroy() {
    if (_lifecycleState == ZeroCopySurfaceLifecycleState.destroyed) {
      return;
    }
    _lifecycleState = ZeroCopySurfaceLifecycleState.destroyed;
    notifyListeners();
  }
}
