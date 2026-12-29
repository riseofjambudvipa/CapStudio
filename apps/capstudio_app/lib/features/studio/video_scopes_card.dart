// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import 'video_scopes_painter.dart';

export 'video_scopes_painter.dart'
    show VideoScopeMode, VideoScopesPainter, VideoScopesSnapshot;

List<double> _numList(Object? raw) {
  if (raw is! List<Object?>) return const <double>[];
  return raw
      .map((Object? e) => (e is num) ? e.toDouble() : 0.0)
      .toList(growable: false);
}

List<int> _intList(Object? raw) {
  if (raw is! List<Object?>) return const <int>[];
  return raw
      .map((Object? e) => (e is num) ? e.round() : 0)
      .toList(growable: false);
}

VideoScopesSnapshot _emptyScopes({
  required bool usedNativeFfi,
  required String colorSpace,
  required String statusLine,
}) =>
    VideoScopesSnapshot(
      usedNativeFfi: usedNativeFfi,
      ok: false,
      colorSpace: colorSpace,
      lumaAvg: const <double>[],
      lumaMin: const <double>[],
      lumaMax: const <double>[],
      paradeR: const <double>[],
      paradeG: const <double>[],
      paradeB: const <double>[],
      histR: const <double>[],
      histG: const <double>[],
      histB: const <double>[],
      histLuma: const <double>[],
      vectorSize: 0,
      vectorDensity: const <int>[],
      skinTonePct: 0,
      peakSaturation: 0,
      peakLumaIre: 0,
      avgLumaIre: 0,
      broadcastSafe: false,
      statusLine: statusLine,
    );

/// Calls live Rust `capstudio_compute_video_scopes_json` or fails closed to Offline.
VideoScopesSnapshot computeVideoScopesFfi({
  required CapStudioEngineService? engineService,
  String colorSpace = 'rec709',
  int width = 56,
  int height = 16,
  int columns = 28,
  int bins = 32,
  int vectorscopeSize = 24,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    final List<double> wave =
        List<double>.generate(16, (int i) => 72.0 - (i * 3.8), growable: false);
    return VideoScopesSnapshot(
      usedNativeFfi: false,
      ok: false,
      colorSpace: colorSpace,
      lumaAvg: wave,
      lumaMin: wave.map((double v) => (v - 6.0).clamp(0.0, 100.0)).toList(),
      lumaMax: wave.map((double v) => (v + 6.0).clamp(0.0, 100.0)).toList(),
      paradeR: wave.map((double v) => v / 100.0).toList(),
      paradeG: wave.map((double v) => (v * 0.85) / 100.0).toList(),
      paradeB: wave.map((double v) => (v * 0.7) / 100.0).toList(),
      histR: const <double>[0.1, 0.35, 0.6, 0.25, 0.15, 0.45, 0.8, 0.2],
      histG: const <double>[0.15, 0.25, 0.5, 0.4, 0.2, 0.55, 0.7, 0.1],
      histB: const <double>[0.2, 0.4, 0.3, 0.2, 0.35, 0.5, 0.6, 0.15],
      histLuma: const <double>[0.15, 0.3, 0.5, 0.35, 0.25, 0.5, 0.75, 0.2],
      vectorSize: 16,
      vectorDensity: List<int>.filled(256, 0),
      skinTonePct: 0.0,
      peakSaturation: 0.0,
      peakLumaIre: 75.0,
      avgLumaIre: 44.0,
      broadcastSafe: true,
      statusLine: 'Offline · ${colorSpace.toUpperCase()} preview',
    );
  }
  try {
    final Map<String, Object?> raw = engineService.computeVideoScopes(
      <String, Object?>{
        'width': width,
        'height': height,
        'use_smpte_bars': true,
        'color_space': colorSpace,
        'columns': columns,
        'bins': bins,
        'vectorscope_size': vectorscopeSize,
      },
    );
    final Map<String, Object?>? data = raw['data'] is Map<Object?, Object?>
        ? (raw['data']! as Map<Object?, Object?>).cast<String, Object?>()
        : null;
    if (raw['ok'] != true || data == null) {
      return _emptyScopes(
        usedNativeFfi: true,
        colorSpace: colorSpace,
        statusLine: 'Error: ${raw['error'] ?? 'Video scopes FFI failed'}',
      );
    }

    final List<Object?> wfRaw =
        (data['luma_waveform'] as List<Object?>?) ?? const <Object?>[];
    final List<double> avg = <double>[];
    final List<double> minV = <double>[];
    final List<double> maxV = <double>[];
    for (final Object? entry in wfRaw) {
      if (entry is Map<Object?, Object?>) {
        avg.add(((entry['avg_ire'] as num?) ?? 0).toDouble());
        minV.add(((entry['min_ire'] as num?) ?? 0).toDouble());
        maxV.add(((entry['max_ire'] as num?) ?? 0).toDouble());
      }
    }

    List<double> extractParade(Object? listRaw) {
      if (listRaw is! List<Object?>) return const <double>[];
      return listRaw
          .map((Object? e) => e is Map<Object?, Object?>
              ? ((e['avg'] as num?) ?? 0).toDouble()
              : 0.0)
          .toList(growable: false);
    }

    final Map<String, Object?> parade =
        (data['rgb_parade'] as Map<Object?, Object?>?)?.cast<String, Object?>() ??
            const <String, Object?>{};
    final Map<String, Object?> hist =
        (data['histogram'] as Map<Object?, Object?>?)?.cast<String, Object?>() ??
            const <String, Object?>{};
    final Map<String, Object?> vec =
        (data['vectorscope'] as Map<Object?, Object?>?)?.cast<String, Object?>() ??
            const <String, Object?>{};
    final Map<String, Object?> gamut =
        (data['gamut_stats'] as Map<Object?, Object?>?)?.cast<String, Object?>() ??
            const <String, Object?>{};

    final double peakIre = ((gamut['peak_luma_ire'] as num?) ?? 0).toDouble();
    final double avgIre = ((gamut['avg_luma_ire'] as num?) ?? 0).toDouble();
    final bool safe = gamut['broadcast_safe'] == true;
    final String cs = data['color_space']?.toString() ?? colorSpace;

    return VideoScopesSnapshot(
      usedNativeFfi: true,
      ok: true,
      colorSpace: cs,
      lumaAvg: avg,
      lumaMin: minV,
      lumaMax: maxV,
      paradeR: extractParade(parade['r']),
      paradeG: extractParade(parade['g']),
      paradeB: extractParade(parade['b']),
      histR: _numList(hist['r_norm']),
      histG: _numList(hist['g_norm']),
      histB: _numList(hist['b_norm']),
      histLuma: _numList(hist['luma_norm']),
      vectorSize: ((vec['size'] as num?) ?? 0).round(),
      vectorDensity: _intList(vec['density_grid']),
      skinTonePct: ((vec['skin_tone_alignment_pct'] as num?) ?? 0).toDouble(),
      peakSaturation: ((vec['peak_saturation'] as num?) ?? 0).toDouble(),
      peakLumaIre: peakIre,
      avgLumaIre: avgIre,
      broadcastSafe: safe,
      statusLine:
          '${cs.toUpperCase()} · Peak ${peakIre.toStringAsFixed(1)} IRE · Avg ${avgIre.toStringAsFixed(1)} IRE · ${safe ? "Legal" : "Gamut Warn"}',
    );
  } on Object catch (err) {
    return _emptyScopes(
      usedNativeFfi: false,
      colorSpace: colorSpace,
      statusLine: 'Offline · $err',
    );
  }
}

/// Milestone 17.6 Liquid Glass Broadcast Video Scopes HUD card.
class VideoScopesCard extends StatefulWidget {
  const VideoScopesCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<VideoScopesCard> createState() => _VideoScopesCardState();
}

class _VideoScopesCardState extends State<VideoScopesCard> {
  VideoScopeMode _mode = VideoScopeMode.waveform;
  String _colorSpace = 'rec709';
  late VideoScopesSnapshot _snapshot;

  @override
  void initState() {
    super.initState();
    _snapshot = _runScopes();
  }

  VideoScopesSnapshot _runScopes() => computeVideoScopesFfi(
        engineService: widget.engineService,
        colorSpace: _colorSpace,
      );

  void _refresh() => setState(() => _snapshot = _runScopes());

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (BuildContext context, BoxConstraints c) {
        final bool micro = c.maxWidth < 210;
        return StudioGlassPanel(
          key: const ValueKey<String>('m17_video_scopes_card'),
          radius: 14,
          padding: EdgeInsets.all(micro ? 8 : 10),
          blurSigma: 0,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Wrap(
                alignment: WrapAlignment.spaceBetween,
                crossAxisAlignment: WrapCrossAlignment.center,
                spacing: 6,
                runSpacing: 4,
                children: <Widget>[
                  const Text(
                    'Broadcast Video Scopes',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      color: StudioTokens.textPrimary,
                      fontSize: 11.5,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                  StudioBadgePill(
                    key: const ValueKey<String>('m17_scopes_ffi_badge'),
                    label: _snapshot.usedNativeFfi ? '● Rust FFI' : 'Offline',
                    accent: _snapshot.usedNativeFfi
                        ? StudioTokens.accentMint
                        : StudioTokens.textMuted,
                  ),
                ],
              ),
              const SizedBox(height: 6),
              Wrap(
                spacing: 4,
                runSpacing: 4,
                children: VideoScopeMode.values.map((VideoScopeMode m) {
                  return FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: ValueKey<String>('m17_scope_mode_${m.name}'),
                      icon: Icons.analytics_outlined,
                      label: m.label,
                      active: _mode == m,
                      accent: StudioTokens.accentCyan,
                      onTap: () => setState(() => _mode = m),
                    ),
                  );
                }).toList(growable: false),
              ),
              const SizedBox(height: 6),
              Wrap(
                spacing: 4,
                runSpacing: 4,
                children: <Widget>[
                  for (final String cs in const <String>['rec709', 'bt2020'])
                    FittedBox(
                      fit: BoxFit.scaleDown,
                      child: StudioGlassActionChip(
                        key: ValueKey<String>('m17_scope_cs_$cs'),
                        icon: Icons.color_lens_outlined,
                        label: cs == 'rec709' ? 'Rec.709' : 'BT.2020',
                        active: _colorSpace == cs,
                        accent: StudioTokens.accentAmber,
                        onTap: () {
                          _colorSpace = cs;
                          _refresh();
                        },
                      ),
                    ),
                  FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: const ValueKey<String>('m17_scope_refresh_btn'),
                      icon: Icons.refresh_rounded,
                      label: 'SMPTE',
                      active: false,
                      accent: StudioTokens.accentMint,
                      onTap: _refresh,
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 8),
              Container(
                height: micro ? 68 : 108,
                padding: const EdgeInsets.all(6),
                decoration: BoxDecoration(
                  color: Colors.black.withValues(alpha: 0.35),
                  borderRadius: BorderRadius.circular(10),
                  border: Border.all(color: StudioTokens.borderGlass),
                ),
                child: RepaintBoundary(
                  child: CustomPaint(
                    key: const ValueKey<String>('m17_video_scopes_canvas'),
                    painter: VideoScopesPainter(mode: _mode, snapshot: _snapshot),
                    size: Size.infinite,
                  ),
                ),
              ),
              const SizedBox(height: 6),
              Text(
                _snapshot.statusLine,
                key: const ValueKey<String>('m17_scopes_status_line'),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: _snapshot.ok
                      ? StudioTokens.accentMint
                      : StudioTokens.textMuted,
                  fontSize: 10,
                  fontWeight: FontWeight.w600,
                ),
              ),
            ],
          ),
        );
      },
    );
  }
}
