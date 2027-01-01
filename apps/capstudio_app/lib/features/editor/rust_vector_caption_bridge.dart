// SPDX-License-Identifier: Apache-2.0

import 'dart:async';
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:material_ui/material_ui.dart';

/// Maximum permitted caption strip dimension (8K UHD ceiling, matching Rust).
const int kMaxCaptionStripDim = 8192;

/// Execution parity target mirrored from `capstudio_text::VelloParityTarget`.
enum VelloBridgeParityTarget {
  /// Fixed-point 8-bit integer CPU pipeline.
  cpuU8,

  /// Normalized 32-bit float CPU reference pipeline.
  cpuF32,

  /// WebGL2 / GPU fragment-equivalent normalized float pipeline.
  gpuWebGl2,
}

/// Immutable, validated RGBA8 sparse-strip payload produced by Rust's
/// `SparseStripRasterizer`.
class RustCaptionStripPayload {
  RustCaptionStripPayload._({
    required this.stripId,
    required this.width,
    required this.height,
    required this.offsetX,
    required this.offsetY,
    required this.canvasWidth,
    required this.canvasHeight,
    required this.rgbaBytes,
    required this.target,
    required this.isRtl,
    required this.hasEmoji,
  });

  /// Creates and validates a Rust-rasterized caption strip payload.
  ///
  /// Throws [ArgumentError] on empty IDs, zero/oversized dimensions, negative
  /// offsets, or mismatched `RGBA8` byte lengths.
  factory RustCaptionStripPayload.validated({
    required String stripId,
    required int width,
    required int height,
    required int offsetX,
    required int offsetY,
    required int canvasWidth,
    required int canvasHeight,
    required Uint8List rgbaBytes,
    VelloBridgeParityTarget target = VelloBridgeParityTarget.cpuU8,
    bool isRtl = false,
    bool hasEmoji = false,
  }) {
    if (stripId.trim().isEmpty) {
      throw ArgumentError.value(stripId, 'stripId', 'must not be empty');
    }
    if (width <= 0 ||
        height <= 0 ||
        width > kMaxCaptionStripDim ||
        height > kMaxCaptionStripDim) {
      throw ArgumentError(
        'Invalid caption strip dimensions ${width}x$height '
        '(must be 1..=$kMaxCaptionStripDim)',
      );
    }
    if (canvasWidth <= 0 ||
        canvasHeight <= 0 ||
        canvasWidth > kMaxCaptionStripDim ||
        canvasHeight > kMaxCaptionStripDim) {
      throw ArgumentError(
        'Invalid caption canvas dimensions ${canvasWidth}x$canvasHeight '
        '(must be 1..=$kMaxCaptionStripDim)',
      );
    }
    if (offsetX < 0 || offsetY < 0) {
      throw ArgumentError(
        'Caption strip offsets ($offsetX, $offsetY) must be >= 0',
      );
    }
    final int expectedBytes = width * height * 4;
    if (rgbaBytes.length != expectedBytes) {
      throw ArgumentError.value(
        rgbaBytes.length,
        'rgbaBytes.length',
        'expected $expectedBytes bytes for ${width}x$height RGBA8 strip',
      );
    }
    return RustCaptionStripPayload._(
      stripId: stripId,
      width: width,
      height: height,
      offsetX: offsetX,
      offsetY: offsetY,
      canvasWidth: canvasWidth,
      canvasHeight: canvasHeight,
      rgbaBytes: Uint8List.fromList(rgbaBytes),
      target: target,
      isRtl: isRtl,
      hasEmoji: hasEmoji,
    );
  }

  /// Unique strip identifier.
  final String stripId;

  /// Rasterized strip width in pixels.
  final int width;

  /// Rasterized strip height in pixels.
  final int height;

  /// Strip origin X on the logical caption canvas.
  final int offsetX;

  /// Strip origin Y on the logical caption canvas.
  final int offsetY;

  /// Logical caption canvas width in pixels.
  final int canvasWidth;

  /// Logical caption canvas height in pixels.
  final int canvasHeight;

  /// Tightly packed straight `RGBA8` pixels (`width * height * 4`).
  final Uint8List rgbaBytes;

  /// Parity target used by Rust to rasterize this strip.
  final VelloBridgeParityTarget target;

  /// Whether the underlying `TextRunContract` resolved to RTL direction.
  final bool isRtl;

  /// Whether PNG or COLR-v1 emoji strips were composited into this buffer.
  final bool hasEmoji;
}

/// Manages decoding and GPU/Skia lifecycle (`dispose()`) of Rust-rasterized
/// `ui.Image` caption strips for 1:1 preview == export parity.
class RustVectorCaptionController extends ChangeNotifier {
  ui.Image? _image;
  RustCaptionStripPayload? _payload;
  int _frameGeneration = 0;
  int _uploadRequestId = 0;
  int _disposedImageCount = 0;
  bool _disposed = false;

  /// Currently decoded Rust caption strip image, or `null` when empty.
  ui.Image? get image => _image;

  /// Metadata of the currently uploaded Rust caption strip.
  RustCaptionStripPayload? get payload => _payload;

  /// Monotonic counter incremented on every successful strip upload.
  int get frameGeneration => _frameGeneration;

  /// Number of `ui.Image` instances explicitly disposed by this controller.
  int get disposedImageCount => _disposedImageCount;

  /// Whether this controller has been disposed.
  bool get isDisposed => _disposed;

  /// Decodes `payload.rgbaBytes` into a `ui.Image` and disposes any prior image.
  ///
  /// Throws [StateError] if called after [dispose].
  Future<void> uploadStrip(RustCaptionStripPayload payload) async {
    if (_disposed) {
      throw StateError('Cannot upload strip to a disposed RustVectorCaptionController');
    }
    final int requestId = ++_uploadRequestId;

    final Completer<ui.Image> completer = Completer<ui.Image>();
    ui.decodeImageFromPixels(
      payload.rgbaBytes,
      payload.width,
      payload.height,
      ui.PixelFormat.rgba8888,
      (ui.Image decoded) {
        if (!completer.isCompleted) {
          completer.complete(decoded);
        }
      },
    );

    final ui.Image decoded = await completer.future;
    if (_disposed || requestId != _uploadRequestId) {
      decoded.dispose();
      _disposedImageCount += 1;
      return;
    }

    _disposeCurrentImage();
    _image = decoded;
    _payload = payload;
    _frameGeneration += 1;
    notifyListeners();
  }

  /// Clears and disposes the active caption strip image.
  void clear() {
    if (_disposed) {
      return;
    }
    _uploadRequestId += 1;
    final bool hadContent = _image != null || _payload != null;
    _disposeCurrentImage();
    _payload = null;
    if (hadContent) {
      notifyListeners();
    }
  }

  void _disposeCurrentImage() {
    final ui.Image? existing = _image;
    _image = null;
    if (existing != null) {
      existing.dispose();
      _disposedImageCount += 1;
    }
  }

  @override
  void dispose() {
    if (!_disposed) {
      _disposed = true;
      _disposeCurrentImage();
      _payload = null;
    }
    super.dispose();
  }
}

/// Renders Rust-rasterized RGBA8 sparse-strip captions via [RawImage] without
/// Flutter `CustomPainter` stroke/pill painting, guaranteeing 1:1 preview ==
/// export parity and zero overflow from `120x240` micro viewports to 4K.
class RustVectorCaptionBridge extends StatelessWidget {
  /// Creates a bridge widget bound to [controller].
  const RustVectorCaptionBridge({
    super.key,
    required this.controller,
    this.safeZoneAlignment = const Alignment(0.0, 0.72),
    this.filterQuality = FilterQuality.medium,
  });

  /// Controller holding the active Rust-rasterized `ui.Image`.
  final RustVectorCaptionController controller;

  /// Safe-zone alignment inside the preview viewport.
  final Alignment safeZoneAlignment;

  /// Sampling filter quality passed to [RawImage].
  final FilterQuality filterQuality;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: controller,
      builder: (BuildContext context, Widget? _) {
        final ui.Image? image = controller.image;
        final RustCaptionStripPayload? payload = controller.payload;
        if (image == null || payload == null) {
          return const SizedBox.shrink(
            key: Key('rust_vector_caption_bridge_empty'),
          );
        }

        return LayoutBuilder(
          builder: (BuildContext context, BoxConstraints constraints) {
            final double maxW = constraints.maxWidth.isFinite
                ? constraints.maxWidth
                : payload.canvasWidth.toDouble();
            final double maxH = constraints.maxHeight.isFinite
                ? constraints.maxHeight
                : payload.canvasHeight.toDouble();

            final double padX = (maxW * 0.04).clamp(2.0, 24.0);
            final double padY = (maxH * 0.04).clamp(2.0, 24.0);
            final double availW = (maxW - padX * 2).clamp(1.0, maxW);
            final double availH = (maxH - padY * 2).clamp(1.0, maxH);

            final double widthRatio =
                (payload.width / payload.canvasWidth).clamp(0.05, 1.0);
            final double heightRatio =
                (payload.height / payload.canvasHeight).clamp(0.05, 1.0);
            final double targetW = (availW * widthRatio).clamp(1.0, availW);
            final double targetH = (availH * heightRatio).clamp(1.0, availH);

            return Semantics(
              label: 'Rust vector caption ${payload.stripId}',
              textDirection:
                  payload.isRtl ? TextDirection.rtl : TextDirection.ltr,
              child: Padding(
                padding: EdgeInsets.symmetric(horizontal: padX, vertical: padY),
                child: Align(
                  alignment: safeZoneAlignment,
                  child: ConstrainedBox(
                    constraints: BoxConstraints(
                      maxWidth: targetW,
                      maxHeight: targetH,
                    ),
                    child: FittedBox(
                      fit: BoxFit.contain,
                      child: RawImage(
                        key: const Key('rust_vector_caption_raw_image'),
                        image: image,
                        width: payload.width.toDouble(),
                        height: payload.height.toDouble(),
                        fit: BoxFit.contain,
                        filterQuality: filterQuality,
                      ),
                    ),
                  ),
                ),
              ),
            );
          },
        );
      },
    );
  }
}
