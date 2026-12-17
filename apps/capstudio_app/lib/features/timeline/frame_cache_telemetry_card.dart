// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors
// =============================================================================
// CapStudio — Compact Live GPU Frame-Cache Telemetry Card
// Module:      apps/capstudio_app/lib/features/timeline/frame_cache_telemetry_card.dart
// Purpose:     Zero-overflow (120x240..3840x2160) telemetry card displaying
//              live Rust FFI vs Offline status, 6-platform selector, scrub
//              velocity toggle (1.0x vs 4.0x), surface-pause safety guard,
//              MiB usage vs 128 MiB cap, and zero-copy GPU handle status.
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import 'frame_cache_ffi_adapter.dart';

/// Compact GPU Frame-Cache Ring telemetry card for [TimelineStudioScreen].
class FrameCacheTelemetryCard extends StatefulWidget {
  /// Creates the live GPU frame-cache telemetry card.
  const FrameCacheTelemetryCard({
    super.key,
    this.engineService,
    this.playheadFrame = 10,
    this.initialPlatform = FrameCachePlatform.linux,
  });

  /// Optional native Rust FFI engine service; falls back to Offline when null/unloaded.
  final CapStudioEngineService? engineService;

  /// Active timeline playhead frame index used for the cache probe.
  final int playheadFrame;

  /// Initial target platform displayed by the selector.
  final FrameCachePlatform initialPlatform;

  @override
  State<FrameCacheTelemetryCard> createState() => _FrameCacheTelemetryCardState();
}

class _FrameCacheTelemetryCardState extends State<FrameCacheTelemetryCard> {
  late FrameCachePlatform _platform;
  double _scrubVelocity = 1.0;
  bool _surfacePaused = false;
  late FrameCacheProbeSnapshot _snapshot;

  @override
  void initState() {
    super.initState();
    _platform = widget.initialPlatform;
    _snapshot = _runProbe();
  }

  @override
  void didUpdateWidget(covariant FrameCacheTelemetryCard oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.engineService != widget.engineService ||
        oldWidget.playheadFrame != widget.playheadFrame) {
      _snapshot = _runProbe();
    }
  }

  FrameCacheProbeSnapshot _runProbe() {
    return FrameCacheFfiAdapter.probe(
      engine: widget.engineService,
      platform: _platform,
      scrubVelocity: _scrubVelocity,
      surfacePaused: _surfacePaused,
      playheadFrame: widget.playheadFrame,
    );
  }

  void _selectPlatform(FrameCachePlatform next) {
    if (_platform == next) return;
    setState(() {
      _platform = next;
      _snapshot = _runProbe();
    });
  }

  void _selectVelocity(double velocity) {
    if (_scrubVelocity == velocity) return;
    setState(() {
      _scrubVelocity = velocity;
      _snapshot = _runProbe();
    });
  }

  void _toggleSurfacePause() {
    setState(() {
      _surfacePaused = !_surfacePaused;
      _snapshot = _runProbe();
    });
  }

  @override
  Widget build(BuildContext context) {
    final ColorScheme colors = Theme.of(context).colorScheme;
    final TextTheme textTheme = Theme.of(context).textTheme;
    final bool isLive = _snapshot.backend == FrameCacheBackend.rustNativeFfi;
    final double ratio = (_snapshot.activeMib / _snapshot.hardCapMib).clamp(0.0, 1.0);

    return LayoutBuilder(
      builder: (BuildContext context, BoxConstraints constraints) {
        final bool isMicro = constraints.maxWidth < 260;

        return Container(
          key: const Key('frame_cache_telemetry_card'),
          padding: EdgeInsets.all(isMicro ? 6 : 12),
          decoration: BoxDecoration(
            color: colors.surfaceContainerHigh,
            borderRadius: BorderRadius.circular(8),
            border: Border.all(
              color: _snapshot.surfacePaused
                  ? colors.error
                  : (isLive ? colors.primary : colors.outlineVariant),
            ),
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Wrap(
                spacing: 6,
                runSpacing: 4,
                crossAxisAlignment: WrapCrossAlignment.center,
                alignment: WrapAlignment.spaceBetween,
                children: <Widget>[
                  Text(
                    'GPU Frame-Cache Ring',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: isMicro ? textTheme.labelLarge : textTheme.titleSmall,
                  ),
                  Container(
                    key: const Key('frame_cache_backend_badge'),
                    padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                    decoration: BoxDecoration(
                      color: isLive
                          ? colors.primaryContainer
                          : colors.surfaceContainerHighest,
                      borderRadius: BorderRadius.circular(6),
                    ),
                    child: Text(
                      _snapshot.backend.label,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: textTheme.labelSmall?.copyWith(
                        color: isLive
                            ? colors.onPrimaryContainer
                            : colors.onSurfaceVariant,
                        fontWeight: FontWeight.w600,
                      ),
                    ),
                  ),
                ],
              ),
              SizedBox(height: isMicro ? 4 : 8),
              Wrap(
                spacing: 4,
                runSpacing: 4,
                children: <Widget>[
                  for (final FrameCachePlatform p in FrameCachePlatform.values)
                    ChoiceChip(
                      key: Key('frame_cache_platform_${p.id}'),
                      label: Text(
                        p.label,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
                      visualDensity: VisualDensity.compact,
                      selected: _platform == p,
                      onSelected: (_) => _selectPlatform(p),
                    ),
                ],
              ),
              SizedBox(height: isMicro ? 4 : 8),
              Wrap(
                spacing: 6,
                runSpacing: 4,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: <Widget>[
                  ChoiceChip(
                    key: const Key('frame_cache_velocity_1x'),
                    label: const Text('1.0x'),
                    visualDensity: VisualDensity.compact,
                    selected: _scrubVelocity <= FrameCacheFfiAdapter.fastScrubThreshold,
                    onSelected: (_) => _selectVelocity(1.0),
                  ),
                  ChoiceChip(
                    key: const Key('frame_cache_velocity_4x'),
                    label: const Text('4.0x'),
                    visualDensity: VisualDensity.compact,
                    selected: _scrubVelocity > FrameCacheFfiAdapter.fastScrubThreshold,
                    onSelected: (_) => _selectVelocity(4.0),
                  ),
                  FilterChip(
                    key: const Key('frame_cache_surface_pause_toggle'),
                    label: Text(
                      _surfacePaused ? 'Paused' : 'Surface Pause',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                    visualDensity: VisualDensity.compact,
                    selected: _surfacePaused,
                    onSelected: (_) => _toggleSurfacePause(),
                  ),
                ],
              ),
              SizedBox(height: isMicro ? 4 : 8),
              Text(
                '${_snapshot.activeMib.toStringAsFixed(2)} / '
                '${_snapshot.hardCapMib.toStringAsFixed(0)} MiB'
                ' · 4K:${_snapshot.playback4kSlots} · 540p:${_snapshot.scrub540pSlots}',
                key: const Key('frame_cache_mib_usage'),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: textTheme.labelMedium?.copyWith(fontWeight: FontWeight.w600),
              ),
              const SizedBox(height: 4),
              LinearProgressIndicator(
                key: const Key('frame_cache_mib_bar'),
                value: ratio,
                minHeight: isMicro ? 4 : 6,
                backgroundColor: colors.surfaceContainerHighest,
                color: _snapshot.within128MibBudget ? colors.primary : colors.error,
              ),
              const SizedBox(height: 6),
              Text(
                '${_snapshot.zeroCopyHandleStatus} · ${_snapshot.preferredTier}',
                key: const Key('frame_cache_handle_status'),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: textTheme.labelSmall?.copyWith(
                  color: _snapshot.ok ? colors.onSurfaceVariant : colors.error,
                ),
              ),
              if (!isMicro) ...<Widget>[
                const SizedBox(height: 2),
                Text(
                  '${_snapshot.hardwareDecoder} -> ${_snapshot.gpuImportPath}',
                  key: const Key('frame_cache_import_spec'),
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                  style: textTheme.bodySmall?.copyWith(
                    color: colors.onSurfaceVariant,
                  ),
                ),
              ],
              if (_snapshot.error != null) ...<Widget>[
                const SizedBox(height: 4),
                Text(
                  _snapshot.error!,
                  key: const Key('frame_cache_error_banner'),
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                  style: textTheme.labelSmall?.copyWith(
                    color: colors.error,
                    fontWeight: FontWeight.w600,
                  ),
                ),
              ],
            ],
          ),
        );
      },
    );
  }
}
