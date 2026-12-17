// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors
// Live 6-platform <128 MiB NV12 4K60 Frame-Cache Ring C-ABI FFI Adapter.

import '../../core/ffi/capstudio_engine_service.dart';

/// Active execution backend for the NV12 frame-cache telemetry probe.
enum FrameCacheBackend {
  rustNativeFfi('Rust FFI'),
  offline('Offline');

  const FrameCacheBackend(this.label);
  final String label;
}

/// Supported CapStudio hardware-decode target platforms.
enum FrameCachePlatform {
  linux('linux', 'Linux', 'Linux', 'VA-API (DRM_PRIME_2 DMA-BUF export)',
      'Vulkan VK_EXT_external_memory_dma_buf (EGL fallback)', 'VaApiDmaBuf'),
  macos('macos', 'MacOs', 'macOS', 'VideoToolbox (VTDecompressionSession)',
      'Metal IOSurfaceRef (R8Unorm Y + Rg8Unorm UV)', 'VideoToolboxIoSurface'),
  windows('windows', 'Windows', 'Windows', 'Media Foundation (IMFDXGIDeviceManager + D3D11)',
      'D3D12 OpenSharedHandle (NV12 Y/UV subresource views)', 'MediaFoundationDxgi'),
  android('android', 'Android', 'Android', 'AMediaCodec -> AImageReader (USAGE_GPU_SAMPLED_IMAGE)',
      'Vulkan VK_ANDROID_external_memory_android_hardware_buffer', 'AMediaCodecHardwareBuffer'),
  ios('ios', 'Ios', 'iOS', 'VideoToolbox (VTDecompressionSession)',
      'Metal IOSurfaceRef (R8Unorm Y + Rg8Unorm UV)', 'VideoToolboxIoSurface'),
  web('web', 'Web', 'Web', 'WebCodecs (web_sys::VideoDecoder)',
      'WebGPU GPUDevice::importExternalTexture (texture_external)', 'WebCodecsVideoFrame');

  const FrameCachePlatform(this.id, this.rustVariant, this.label,
      this.hardwareDecoder, this.gpuImportPath, this.zeroCopyHandleKind);

  final String id;
  final String rustVariant;
  final String label;
  final String hardwareDecoder;
  final String gpuImportPath;
  final String zeroCopyHandleKind;

  bool get isMobileSurfaceGuarded => this == android || this == ios;

  static FrameCachePlatform fromId(String id) {
    final String key = id.trim().toLowerCase();
    for (final FrameCachePlatform p in FrameCachePlatform.values) {
      if (p.id == key || p.rustVariant.toLowerCase() == key) return p;
    }
    return FrameCachePlatform.linux;
  }
}

/// Telemetry snapshot returned from a live Rust FFI or offline frame-cache probe.
class FrameCacheProbeSnapshot {
  const FrameCacheProbeSnapshot({
    required this.backend, required this.platform, required this.ok,
    required this.within128MibBudget, required this.cacheHit, required this.surfacePaused,
    required this.scrubVelocity, required this.scrubMode, required this.preferredTier,
    required this.cancelPendingBpDecodes, required this.activeBytes, required this.hardCapBytes,
    required this.playback4kSlots, required this.scrub540pSlots, required this.evictedCount,
    required this.generation, required this.hardwareDecoder, required this.gpuImportPath,
    required this.zeroCopyHandleStatus, required this.isZeroCopyHandle, this.error,
  });

  final FrameCacheBackend backend;
  final FrameCachePlatform platform;
  final bool ok;
  final bool within128MibBudget;
  final bool cacheHit;
  final bool surfacePaused;
  final double scrubVelocity;
  final String scrubMode;
  final String preferredTier;
  final bool cancelPendingBpDecodes;
  final int activeBytes;
  final int hardCapBytes;
  final int playback4kSlots;
  final int scrub540pSlots;
  final int evictedCount;
  final int generation;
  final String hardwareDecoder;
  final String gpuImportPath;
  final String zeroCopyHandleStatus;
  final bool isZeroCopyHandle;
  final String? error;

  double get activeMib => activeBytes / (1024.0 * 1024.0);
  double get hardCapMib => hardCapBytes / (1024.0 * 1024.0);
}

/// Adapter invoking live Rust `capstudio_frame_cache_probe_json` with `<128 MiB`
/// dual-tier admission, Android/iOS surface-pause fail-closed guard, and offline fallback.
class FrameCacheFfiAdapter {
  const FrameCacheFfiAdapter._();

  static const int hardCapBytes = 128 * 1024 * 1024;
  static const int playback4kMaxSlots = 8;
  static const int scrub540pMaxSlots = 32;
  static const int defaultPlaybackWidth = 3840;
  static const int defaultPlaybackHeight = 2160;
  static const int proxy540pWidth = 960;
  static const int proxy540pHeight = 540;
  static const double fastScrubThreshold = 2.0;

  static int nv12FrameBytes(int width, int height) => (width * height * 3) ~/ 2;

  static String? validateDimensions(int width, int height) {
    if (width <= 0 || height <= 0) return 'NV12 width and height must be non-zero';
    if (width.isOdd || height.isOdd) return 'NV12 requires even width and height';
    if (width > 7680 || height > 4320) return 'Dimensions exceed 8K ceiling (7680x4320)';
    return null;
  }

  /// Builds a valid platform-specific zero-copy decode handle payload for Rust FFI.
  static Map<String, Object?> buildZeroCopyHandle(
    FrameCachePlatform platform, {
    required int width, required int slotIndex, required int ptsNum,
  }) {
    final int idx = slotIndex + 1;
    return switch (platform) {
      FrameCachePlatform.linux => <String, Object?>{'VaApiDmaBuf': <String, Object?>{
          'dma_buf_fd': 10 + idx, 'va_surface_id': idx, 'drm_modifier': 0, 'y_stride': width, 'uv_stride': width}},
      FrameCachePlatform.macos || FrameCachePlatform.ios => <String, Object?>{'VideoToolboxIoSurface': <String, Object?>{
          'cv_pixel_buffer_ptr': 0x10000 + (idx * 64), 'iosurface_id': 100 + idx, 'y_stride': width, 'uv_stride': width}},
      FrameCachePlatform.windows => <String, Object?>{'MediaFoundationDxgi': <String, Object?>{
          'shared_handle': 0x20000 + (idx * 64), 'fence_value': idx, 'y_stride': width, 'uv_stride': width}},
      FrameCachePlatform.android => <String, Object?>{'AMediaCodecHardwareBuffer': <String, Object?>{
          'ahb_ptr': 0x30000 + (idx * 64), 'acquire_sync_fd': -1, 'y_stride': width, 'uv_stride': width}},
      FrameCachePlatform.web => <String, Object?>{'WebCodecsVideoFrame': <String, Object?>{
          'frame_id': 500 + idx, 'timestamp_us': (ptsNum + slotIndex) * 16667}},
    };
  }

  /// Executes a live Rust `probeFrameCache` call or deterministic offline fallback.
  static FrameCacheProbeSnapshot probe({
    required CapStudioEngineService? engine,
    required FrameCachePlatform platform,
    double scrubVelocity = 1.0,
    bool surfacePaused = false,
    int width = defaultPlaybackWidth,
    int height = defaultPlaybackHeight,
    int playheadFrame = 10,
    String clipId = 'clip-timeline-uhd',
    int playbackSlotCount = 1,
    int scrubSlotCount = 1,
  }) {
    final int safePlayhead = playheadFrame < 0 ? 0 : playheadFrame;
    final int slots4k = playbackSlotCount.clamp(1, playback4kMaxSlots);
    final int slots540p = scrubSlotCount.clamp(1, scrub540pMaxSlots);
    final bool fast = !scrubVelocity.isFinite || scrubVelocity.abs() > fastScrubThreshold;
    final String mode = fast ? 'FastScrubProxy540p' : 'RealtimePlayback4k';
    final String tier = fast ? 'ScrubProxy540p' : 'Playback4k';

    if (engine == null || !engine.isNativeLoaded) {
      return _offline(platform, scrubVelocity, surfacePaused, width, height, slots4k, slots540p, fast, mode, tier);
    }

    final List<Map<String, Object?>> admissions = <Map<String, Object?>>[
      for (int i = 0; i < slots4k; i++)
        _admission(clipId, safePlayhead + i, 'Playback4k', width, height,
            buildZeroCopyHandle(platform, width: width, slotIndex: i, ptsNum: safePlayhead + i), isKeyframe: i == 0),
      for (int i = 0; i < slots540p; i++)
        _admission(clipId, safePlayhead + i, 'ScrubProxy540p', proxy540pWidth, proxy540pHeight,
            buildZeroCopyHandle(platform, width: proxy540pWidth, slotIndex: slots4k + i, ptsNum: safePlayhead + i),
            isKeyframe: true),
    ];

    try {
      final Map<String, Object?> resp = engine.probeFrameCache(<String, Object?>{
        'platform': platform.rustVariant, 'velocity_x': scrubVelocity, 'playhead_frame': safePlayhead,
        'clip_id': clipId, 'pts_num': safePlayhead, 'pts_den': 60, 'submission_id': 1,
        'admissions': admissions, 'simulate_surface_pause': surfacePaused,
      });

      if (resp['ok'] != true) {
        return _failClosed(
          backend: FrameCacheBackend.rustNativeFfi, platform: platform, scrubVelocity: scrubVelocity,
          surfacePaused: surfacePaused, mode: mode, tier: tier, fast: fast,
          status: surfacePaused ? 'Paused · fail-closed (${platform.label} handles drained)' : 'Rejected · fail-closed',
          error: (resp['error'] as String?) ?? 'Rust frame-cache probe rejected',
        );
      }

      final Map<String, Object?> importSpec = _map(resp['import_spec']);
      final Map<String, Object?> outcome = _map(resp['outcome']);
      final Map<String, Object?> decision = _map(outcome['decision']);
      final Map<String, Object?> stats = _map(resp['stats']);
      final Map<String, Object?> handleMap = _map(_map(resp['cached_frame'])['handle']);
      final String handleKey = handleMap.isNotEmpty ? handleMap.keys.first : platform.zeroCopyHandleKind;
      final bool zeroCopy = handleKey != 'SoftwareNv12Staging';
      final int activeBytes = (stats['active_bytes'] as num?)?.toInt() ?? 0;
      final int capBytes = (stats['hard_cap_bytes'] as num?)?.toInt() ?? hardCapBytes;
      final bool withinBudget = resp['within_128mib_budget'] == true &&
          activeBytes <= hardCapBytes && capBytes <= hardCapBytes;

      return FrameCacheProbeSnapshot(
        backend: FrameCacheBackend.rustNativeFfi, platform: platform, ok: withinBudget,
        within128MibBudget: withinBudget, cacheHit: outcome['cache_hit'] == true, surfacePaused: false,
        scrubVelocity: scrubVelocity, scrubMode: (decision['mode'] as String?) ?? mode,
        preferredTier: (decision['preferred_tier'] as String?) ?? tier,
        cancelPendingBpDecodes: decision['cancel_pending_bp_decodes'] == true,
        activeBytes: activeBytes, hardCapBytes: capBytes,
        playback4kSlots: (stats['playback_4k_slots'] as num?)?.toInt() ?? 0,
        scrub540pSlots: (stats['scrub_540p_slots'] as num?)?.toInt() ?? 0,
        evictedCount: (resp['evicted_count'] as num?)?.toInt() ?? 0,
        generation: (outcome['generation'] as num?)?.toInt() ?? 1,
        hardwareDecoder: (importSpec['hardware_decoder'] as String?) ?? platform.hardwareDecoder,
        gpuImportPath: (importSpec['gpu_import_path'] as String?) ?? platform.gpuImportPath,
        zeroCopyHandleStatus: zeroCopy ? 'Zero-copy $handleKey active' : 'SoftwareNv12Staging fallback',
        isZeroCopyHandle: zeroCopy,
        error: withinBudget ? null : 'Frame cache exceeded 128 MiB budget',
      );
    } catch (e) {
      return _offline(platform, scrubVelocity, surfacePaused, width, height,
          slots4k, slots540p, fast, mode, tier, errorOverride: 'FFI probe exception: $e');
    }
  }

  static Map<String, Object?> _map(Object? v) =>
      v is Map<String, Object?> ? v : const <String, Object?>{};

  static Map<String, Object?> _admission(
    String clipId, int ptsNum, String tier, int w, int h, Map<String, Object?> handle, {required bool isKeyframe}
  ) => <String, Object?>{
        'key': <String, Object?>{'clip_id': clipId, 'pts_num': ptsNum, 'pts_den': 60, 'tier': tier},
        'width': w, 'height': h, 'format': 'Nv12Biplanar8',
        'handle': handle, 'frame_index': ptsNum, 'is_keyframe': isKeyframe, 'submission_id': 1,
      };

  static FrameCacheProbeSnapshot _failClosed({
    required FrameCacheBackend backend, required FrameCachePlatform platform,
    required double scrubVelocity, required bool surfacePaused, required String mode,
    required String tier, required bool fast, required String status, required String error,
  }) => FrameCacheProbeSnapshot(
        backend: backend, platform: platform, ok: false, within128MibBudget: true,
        cacheHit: false, surfacePaused: surfacePaused, scrubVelocity: scrubVelocity,
        scrubMode: mode, preferredTier: tier, cancelPendingBpDecodes: fast,
        activeBytes: 0, hardCapBytes: hardCapBytes, playback4kSlots: 0, scrub540pSlots: 0,
        evictedCount: 0, generation: surfacePaused ? 2 : 1,
        hardwareDecoder: platform.hardwareDecoder, gpuImportPath: platform.gpuImportPath,
        zeroCopyHandleStatus: status, isZeroCopyHandle: false, error: error,
      );

  static FrameCacheProbeSnapshot _offline(
    FrameCachePlatform platform, double scrubVelocity, bool surfacePaused,
    int width, int height, int slots4k, int slots540p,
    bool fast, String mode, String tier, {String? errorOverride}
  ) {
    if (surfacePaused) {
      final String msg = platform.isMobileSurfaceGuarded
          ? '${platform.label} surface paused (fail-closed mobile guard)'
          : '${platform.label} surface paused (fail-closed)';
      return _failClosed(
        backend: FrameCacheBackend.offline, platform: platform, scrubVelocity: scrubVelocity,
        surfacePaused: true, mode: mode, tier: tier, fast: fast,
        status: 'Paused · fail-closed (offline)', error: errorOverride ?? msg,
      );
    }
    final String? dimErr = validateDimensions(width, height);
    if (dimErr != null) {
      return _failClosed(
        backend: FrameCacheBackend.offline, platform: platform, scrubVelocity: scrubVelocity,
        surfacePaused: false, mode: mode, tier: tier, fast: fast,
        status: 'Invalid dimensions (offline)', error: dimErr,
      );
    }
    final int totalBytes = nv12FrameBytes(width, height) * slots4k +
        nv12FrameBytes(proxy540pWidth, proxy540pHeight) * slots540p;
    final bool within = totalBytes <= hardCapBytes;
    return FrameCacheProbeSnapshot(
      backend: FrameCacheBackend.offline, platform: platform, ok: within,
      within128MibBudget: within, cacheHit: within, surfacePaused: false,
      scrubVelocity: scrubVelocity, scrubMode: mode, preferredTier: tier,
      cancelPendingBpDecodes: fast, activeBytes: within ? totalBytes : hardCapBytes,
      hardCapBytes: hardCapBytes, playback4kSlots: within ? slots4k : 0,
      scrub540pSlots: within ? slots540p : 0, evictedCount: 0, generation: 1,
      hardwareDecoder: platform.hardwareDecoder, gpuImportPath: platform.gpuImportPath,
      zeroCopyHandleStatus: 'Offline · ${platform.zeroCopyHandleKind} simulated',
      isZeroCopyHandle: false,
      error: errorOverride ?? (within ? null : 'Offline dual-tier estimate exceeded 128 MiB'),
    );
  }
}
