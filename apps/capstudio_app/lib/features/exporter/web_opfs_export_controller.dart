// SPDX-License-Identifier: Apache-2.0

import 'package:material_ui/material_ui.dart';

const int kMaxWebExportWidth = 7680;
const int kMaxWebExportHeight = 4320;
const int kMaxOpfsFilenameLength = 128;

/// Supported browser families for WebGPU/WebCodecs/OPFS negotiation.
enum WebBrowserFamily { chromium, safari26Plus, firefoxAndroid, firefoxDesktop, unknown }

/// Negotiated browser execution pipeline for streaming fMP4 export.
enum WebExecutionMode {
  webGpuWorkerOpfs,
  webGl2WorkerOpfs,
  singleThreadWasmSimdFallback;

  String get label => switch (this) {
    WebExecutionMode.webGpuWorkerOpfs => 'WebGPU + OPFS',
    WebExecutionMode.webGl2WorkerOpfs => 'WebGL2 + OPFS',
    WebExecutionMode.singleThreadWasmSimdFallback => 'WASM SIMD Fallback',
  };

  String get microLabel => switch (this) {
    WebExecutionMode.webGpuWorkerOpfs => 'WebGPU',
    WebExecutionMode.webGl2WorkerOpfs => 'WebGL2',
    WebExecutionMode.singleThreadWasmSimdFallback => 'WASM',
  };
}

/// Lifecycle phase of a web OPFS streaming export job.
enum WebOpfsExportPhase { idle, probing, encoding, flushingOpfs, completed, cancelled, failed }

/// Runtime browser capabilities probed from the host / dedicated worker.
@immutable
class WebExportCapabilities {
  const WebExportCapabilities({
    required this.browserFamily, required this.browserMajorVersion,
    required this.hasWebGpu, required this.hasWebGl2,
    required this.hasWebCodecsVideoEncoder, required this.hasWebCodecsAudioEncoder,
    required this.hasOffscreenCanvas, required this.hasOpfsSyncAccessHandle,
    required this.crossOriginIsolated, required this.hasSharedArrayBuffer,
    required this.hasWasmSimd,
  });

  factory WebExportCapabilities.chromiumFull() => const WebExportCapabilities(
    browserFamily: WebBrowserFamily.chromium, browserMajorVersion: 134,
    hasWebGpu: true, hasWebGl2: true, hasWebCodecsVideoEncoder: true,
    hasWebCodecsAudioEncoder: true, hasOffscreenCanvas: true,
    hasOpfsSyncAccessHandle: true, crossOriginIsolated: true,
    hasSharedArrayBuffer: true, hasWasmSimd: true,
  );

  factory WebExportCapabilities.safari26Plus() => const WebExportCapabilities(
    browserFamily: WebBrowserFamily.safari26Plus, browserMajorVersion: 26,
    hasWebGpu: true, hasWebGl2: true, hasWebCodecsVideoEncoder: true,
    hasWebCodecsAudioEncoder: true, hasOffscreenCanvas: true,
    hasOpfsSyncAccessHandle: true, crossOriginIsolated: true,
    hasSharedArrayBuffer: true, hasWasmSimd: true,
  );

  factory WebExportCapabilities.firefoxAndroid({
    bool hasWebCodecs = true,
    bool crossOriginIsolated = true,
  }) => WebExportCapabilities(
    browserFamily: WebBrowserFamily.firefoxAndroid, browserMajorVersion: 136,
    hasWebGpu: false, hasWebGl2: true, hasWebCodecsVideoEncoder: hasWebCodecs,
    hasWebCodecsAudioEncoder: hasWebCodecs, hasOffscreenCanvas: true,
    hasOpfsSyncAccessHandle: true, crossOriginIsolated: crossOriginIsolated,
    hasSharedArrayBuffer: crossOriginIsolated, hasWasmSimd: true,
  );

  factory WebExportCapabilities.noCoopCoepFallback() => const WebExportCapabilities(
    browserFamily: WebBrowserFamily.chromium, browserMajorVersion: 134,
    hasWebGpu: true, hasWebGl2: true, hasWebCodecsVideoEncoder: true,
    hasWebCodecsAudioEncoder: true, hasOffscreenCanvas: true,
    hasOpfsSyncAccessHandle: true, crossOriginIsolated: false,
    hasSharedArrayBuffer: false, hasWasmSimd: true,
  );

  final WebBrowserFamily browserFamily;
  final int browserMajorVersion;
  final bool hasWebGpu;
  final bool hasWebGl2;
  final bool hasWebCodecsVideoEncoder;
  final bool hasWebCodecsAudioEncoder;
  final bool hasOffscreenCanvas;
  final bool hasOpfsSyncAccessHandle;
  final bool crossOriginIsolated;
  final bool hasSharedArrayBuffer;
  final bool hasWasmSimd;
}

/// Deterministic browser probe result matching the Rust `BrowserProbeResult` matrix.
@immutable
class BrowserProbeResult {
  const BrowserProbeResult({
    required this.mode, required this.browserFamily,
    required this.usesOpfsSyncHandle, required this.usesWebCodecsHardware,
    required this.requiresSingleThreadFallback, required this.preferredVideoCodec,
    required this.preferredAudioCodec, this.fallbackReason,
  });

  factory BrowserProbeResult.negotiate(WebExportCapabilities caps) {
    final bool safari = caps.browserFamily == WebBrowserFamily.safari26Plus;
    final String videoCodec = safari ? 'avc1.640028' : 'av01.0.08M.08';
    final String audioCodec = safari ? 'mp4a.40.2' : 'opus';
    BrowserProbeResult fallback(String reason) => BrowserProbeResult(
      mode: WebExecutionMode.singleThreadWasmSimdFallback, browserFamily: caps.browserFamily,
      usesOpfsSyncHandle: false, usesWebCodecsHardware: false, requiresSingleThreadFallback: true,
      preferredVideoCodec: 'avc1.42001f', preferredAudioCodec: audioCodec, fallbackReason: reason,
    );

    if (!(caps.crossOriginIsolated && caps.hasSharedArrayBuffer)) {
      return fallback('COOP/COEP or SharedArrayBuffer unavailable; using single-threaded WASM SIMD');
    }
    if (!(caps.hasOffscreenCanvas && caps.hasOpfsSyncAccessHandle && caps.hasWebCodecsVideoEncoder)) {
      return fallback('WebCodecs or OPFS sync access unavailable; using single-threaded WASM SIMD');
    }
    if (caps.hasWebGpu) {
      return BrowserProbeResult(
        mode: WebExecutionMode.webGpuWorkerOpfs, browserFamily: caps.browserFamily,
        usesOpfsSyncHandle: true, usesWebCodecsHardware: true,
        requiresSingleThreadFallback: false,
        preferredVideoCodec: videoCodec, preferredAudioCodec: audioCodec,
      );
    }
    if (caps.hasWebGl2) {
      return BrowserProbeResult(
        mode: WebExecutionMode.webGl2WorkerOpfs, browserFamily: caps.browserFamily,
        usesOpfsSyncHandle: true, usesWebCodecsHardware: true,
        requiresSingleThreadFallback: false,
        preferredVideoCodec: videoCodec, preferredAudioCodec: audioCodec,
        fallbackReason: 'WebGPU unavailable; using WebGL2 + WebCodecs + OPFS worker',
      );
    }
    return fallback('GPU canvas unavailable; using single-threaded WASM SIMD');
  }

  final WebExecutionMode mode;
  final WebBrowserFamily browserFamily;
  final bool usesOpfsSyncHandle;
  final bool usesWebCodecsHardware;
  final bool requiresSingleThreadFallback;
  final String preferredVideoCodec;
  final String preferredAudioCodec;
  final String? fallbackReason;
}

/// Validates a single-component OPFS filename against traversal and control chars.
bool isValidOpfsFilename(String name) {
  if (name.isEmpty || name.length > kMaxOpfsFilenameLength) return false;
  if (name == '.' || name == '..' || name.contains('..')) return false;
  if (name.contains('/') || name.contains(r'\') || name.contains('\x00')) return false;
  return name.codeUnits.every((int u) => u >= 0x20 && u != 0x7f);
}

/// Typed Flutter controller for WebGPU + WebCodecs + OPFS streaming fMP4 export.
class WebOpfsExportController extends ChangeNotifier {
  WebOpfsExportController({WebExportCapabilities? initialCapabilities}) {
    if (initialCapabilities != null) {
      _probeResult = BrowserProbeResult.negotiate(initialCapabilities);
    }
  }

  BrowserProbeResult? _probeResult;
  WebOpfsExportPhase _phase = WebOpfsExportPhase.idle;
  String _outputFilename = '';
  int _segmentsWritten = 0;
  int _totalSegments = 0;
  int _bytesWritten = 0;
  String? _errorMessage;

  BrowserProbeResult? get probeResult => _probeResult;
  WebOpfsExportPhase get phase => _phase;
  String get outputFilename => _outputFilename;
  int get segmentsWritten => _segmentsWritten;
  int get totalSegments => _totalSegments;
  int get bytesWritten => _bytesWritten;
  String? get errorMessage => _errorMessage;
  bool get isActive => _phase == WebOpfsExportPhase.encoding || _phase == WebOpfsExportPhase.flushingOpfs;
  double get progress => _totalSegments <= 0 ? 0.0 : (_segmentsWritten / _totalSegments).clamp(0.0, 1.0);

  BrowserProbeResult probeCapabilities(WebExportCapabilities capabilities) {
    _phase = WebOpfsExportPhase.probing;
    final BrowserProbeResult result = BrowserProbeResult.negotiate(capabilities);
    _probeResult = result;
    _phase = WebOpfsExportPhase.idle;
    _errorMessage = null;
    notifyListeners();
    return result;
  }

  void startExport({
    required String outputFilename,
    required int width,
    required int height,
    required int totalSegments,
  }) {
    if (!isValidOpfsFilename(outputFilename)) {
      throw ArgumentError.value(outputFilename, 'outputFilename', 'Invalid OPFS filename');
    }
    if (width < 2 || height < 2 || width > kMaxWebExportWidth || height > kMaxWebExportHeight ||
        width.isOdd || height.isOdd) {
      throw ArgumentError('Export dimensions must be even integers within 2x2..${kMaxWebExportWidth}x$kMaxWebExportHeight');
    }
    if (totalSegments <= 0) {
      throw ArgumentError.value(totalSegments, 'totalSegments', 'Must be positive');
    }
    _outputFilename = outputFilename;
    _totalSegments = totalSegments;
    _segmentsWritten = 0;
    _bytesWritten = 0;
    _errorMessage = null;
    _phase = WebOpfsExportPhase.encoding;
    notifyListeners();
  }

  void recordSegmentCommitted({required int segmentIndex, required int byteLength}) {
    if (!isActive) return;
    if (segmentIndex <= 0 || segmentIndex > _totalSegments) {
      throw RangeError.range(segmentIndex, 1, _totalSegments, 'segmentIndex');
    }
    if (byteLength <= 0) {
      throw ArgumentError.value(byteLength, 'byteLength', 'Segment byte length must be positive');
    }
    _segmentsWritten = segmentIndex;
    _bytesWritten += byteLength;
    _phase = _segmentsWritten >= _totalSegments
        ? WebOpfsExportPhase.completed
        : WebOpfsExportPhase.flushingOpfs;
    notifyListeners();
  }

  void cancelExport() {
    if (!isActive) return;
    _phase = WebOpfsExportPhase.cancelled;
    notifyListeners();
  }

  void failExport(String reason) {
    _errorMessage = reason.trim().isEmpty ? 'Export failed' : reason.trim();
    _phase = WebOpfsExportPhase.failed;
    notifyListeners();
  }

  void reset() {
    _phase = WebOpfsExportPhase.idle;
    _segmentsWritten = 0;
    _totalSegments = 0;
    _bytesWritten = 0;
    _errorMessage = null;
    notifyListeners();
  }
}

/// Compact responsive status card for WebGPU + WebCodecs + OPFS streaming export.
class WebOpfsExportStatusCard extends StatelessWidget {
  const WebOpfsExportStatusCard({super.key, required this.controller});

  final WebOpfsExportController controller;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: controller,
      builder: (BuildContext context, _) => LayoutBuilder(
        builder: (BuildContext context, BoxConstraints constraints) {
          final bool isMicro = constraints.maxWidth <= 180;
          final ThemeData theme = Theme.of(context);
          final ColorScheme colors = theme.colorScheme;
          final BrowserProbeResult? probe = controller.probeResult;
          final WebExecutionMode mode = probe?.mode ?? WebExecutionMode.singleThreadWasmSimdFallback;
          final bool isFallback = probe?.requiresSingleThreadFallback ?? true;
          final int pct = (controller.progress * 100).round();
          final String sizeLabel = '${(controller.bytesWritten / 1024).toStringAsFixed(1)} KB';

          return Card(
            key: const Key('web_opfs_export_card'),
            margin: EdgeInsets.all(isMicro ? 2 : 8),
            child: Padding(
              padding: EdgeInsets.all(isMicro ? 6 : 12),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  Row(
                    children: <Widget>[
                      Icon(isFallback ? Icons.memory_rounded : Icons.bolt_rounded,
                          size: isMicro ? 14 : 18, color: isFallback ? colors.tertiary : colors.primary),
                      SizedBox(width: isMicro ? 4 : 8),
                      Expanded(
                        child: Text(isMicro ? 'Web Export' : 'WebGPU + OPFS Export',
                            style: isMicro ? theme.textTheme.labelSmall : theme.textTheme.titleSmall,
                            maxLines: 1, overflow: TextOverflow.ellipsis),
                      ),
                    ],
                  ),
                  SizedBox(height: isMicro ? 4 : 8),
                  Wrap(
                    spacing: 4, runSpacing: 4,
                    children: <Widget>[
                      _pill(const Key('web_opfs_mode_badge'), isMicro ? mode.microLabel : mode.label,
                          isFallback ? colors.tertiaryContainer : colors.primaryContainer,
                          isFallback ? colors.onTertiaryContainer : colors.onPrimaryContainer,
                          theme.textTheme.labelSmall, isMicro),
                      if (isFallback)
                        _pill(const Key('web_opfs_fallback_badge'), isMicro ? '1T' : 'Single-Thread Fallback',
                            colors.errorContainer, colors.onErrorContainer, theme.textTheme.labelSmall, isMicro),
                    ],
                  ),
                  SizedBox(height: isMicro ? 4 : 8),
                  LinearProgressIndicator(
                    key: const Key('web_opfs_progress_bar'),
                    value: controller.totalSegments > 0 ? controller.progress : 0,
                  ),
                  SizedBox(height: isMicro ? 3 : 6),
                  Text(
                    isMicro
                        ? '$pct% (${controller.segmentsWritten}/${controller.totalSegments})'
                        : '$pct% • ${controller.segmentsWritten}/${controller.totalSegments} segs • $sizeLabel',
                    key: const Key('web_opfs_telemetry_text'),
                    style: theme.textTheme.bodySmall?.copyWith(color: colors.onSurfaceVariant),
                    maxLines: 1, overflow: TextOverflow.ellipsis,
                  ),
                  if (controller.isActive) ...<Widget>[
                    SizedBox(height: isMicro ? 4 : 8),
                    Align(
                      alignment: AlignmentDirectional.centerEnd,
                      child: TextButton(
                        key: const Key('web_opfs_cancel_button'),
                        style: TextButton.styleFrom(
                          padding: EdgeInsets.symmetric(horizontal: isMicro ? 4 : 10, vertical: 2),
                          minimumSize: Size(isMicro ? 32 : 56, isMicro ? 24 : 32),
                          tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                        ),
                        onPressed: controller.cancelExport,
                        child: Text(isMicro ? 'Stop' : 'Cancel', maxLines: 1, overflow: TextOverflow.ellipsis),
                      ),
                    ),
                  ],
                ],
              ),
            ),
          );
        },
      ),
    );
  }

  Widget _pill(Key key, String text, Color bg, Color fg, TextStyle? style, bool isMicro) => Container(
    key: key,
    padding: EdgeInsets.symmetric(horizontal: isMicro ? 4 : 8, vertical: 2),
    decoration: BoxDecoration(color: bg, borderRadius: BorderRadius.circular(8)),
    child: Text(text, style: style?.copyWith(color: fg), maxLines: 1, overflow: TextOverflow.ellipsis),
  );
}
