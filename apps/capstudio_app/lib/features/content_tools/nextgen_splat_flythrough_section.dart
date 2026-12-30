// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_palettes.dart';

/// Interactive 3D/4D Gaussian Splatting Catmull-Rom camera fly-through section
/// backed by local Apache-2.0 `gsplat` FFI (`capstudio_gaussian_splat_flythrough_json`).
class NextGenSplatFlythroughSection extends StatefulWidget {
  const NextGenSplatFlythroughSection({
    super.key,
    required this.engine,
    required this.palette,
    required this.compact,
    required this.accentInk,
    required this.onStatus,
  });

  final CapStudioEngineService engine;
  final StudioPalette palette;
  final bool compact;
  final Color accentInk;
  final ValueChanged<String> onStatus;

  @override
  State<NextGenSplatFlythroughSection> createState() =>
      _NextGenSplatFlythroughSectionState();
}

class _NextGenSplatFlythroughSectionState
    extends State<NextGenSplatFlythroughSection> {
  static const List<int> _framePresets = <int>[12, 24, 60];
  static const List<int> _splatPresets = <int>[16, 64, 256];

  int _frameCount = 12;
  int _splatCount = 64;
  double _cameraZStart = 0.0;
  double _cameraZEnd = 4.0;
  bool _bypass = false;

  void _runFlythrough() {
    try {
      final Map<String, Object?> res = widget.engine.evalGaussianSplatFlythrough(
        frameCount: _frameCount,
        splatCount: _splatCount,
        cameraZStart: _cameraZStart,
        cameraZEnd: _cameraZEnd,
        bypass: _bypass,
      );
      if (res['mode'] == 'dry_run') {
        widget.onStatus(
          '3DGS Fly-Through [$_frameCount frames · $_splatCount splats · '
          'z=${_cameraZStart.toStringAsFixed(1)}->${_cameraZEnd.toStringAsFixed(1)}m'
          '${_bypass ? ' · 0-LSB bypass' : ''}]: dry-run (Apache-2.0)',
        );
      } else {
        final Object? peakMs = res['estimated_peak_frame_ms'];
        final bool fpsOk = res['meets_100fps_target'] == true;
        final bool vramOk = res['within_mobile_vram_cap'] == true;
        widget.onStatus(
          '3DGS Fly-Through: ${res['frame_count']} frames · '
          '${fpsOk ? "100+ FPS OK" : "${peakMs}ms"} · '
          'VRAM ${vramOk ? "<=128 MiB OK" : "exceeded"}',
        );
      }
    } catch (err) {
      widget.onStatus('3DGS Fly-Through error: $err');
    }
  }

  @override
  Widget build(BuildContext context) {
    final StudioPalette p = widget.palette;
    return Container(
      key: const ValueKey<String>('nextgen_splat_flythrough_section'),
      padding: EdgeInsets.all(widget.compact ? 8 : 10),
      decoration: BoxDecoration(
        color: p.background,
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: p.border),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          Text(
            '3DGS Camera Fly-Through (100+ FPS · gsplat)',
            style: TextStyle(
              color: p.onSurface,
              fontWeight: FontWeight.w700,
              fontSize: 12.5,
            ),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              for (final int frames in _framePresets)
                ChoiceChip(
                  key: ValueKey<String>('splat_flythrough_frames_$frames'),
                  label: Text(
                    '$frames f',
                    style: const TextStyle(fontSize: 11),
                  ),
                  selected: _frameCount == frames,
                  onSelected: (_) => setState(() => _frameCount = frames),
                ),
              for (final int count in _splatPresets)
                ChoiceChip(
                  key: ValueKey<String>('splat_flythrough_splats_$count'),
                  label: Text(
                    '$count splats',
                    style: const TextStyle(fontSize: 11),
                  ),
                  selected: _splatCount == count,
                  onSelected: (_) => setState(() => _splatCount = count),
                ),
              FilterChip(
                key: const ValueKey<String>('splat_flythrough_bypass_chip'),
                label: const Text('0-LSB Bypass', style: TextStyle(fontSize: 11)),
                selected: _bypass,
                onSelected: (bool v) => setState(() => _bypass = v),
              ),
            ],
          ),
          const SizedBox(height: 6),
          _labeledSlider(
            p: p,
            sliderKey: const ValueKey<String>('splat_flythrough_z_start_slider'),
            label: 'Camera Z Start (${_cameraZStart.toStringAsFixed(1)} m)',
            semanticLabel: '3DGS Fly-Through Camera Z Start',
            value: _cameraZStart,
            min: -8.0,
            max: 8.0,
            formatter: (double v) => '${v.toStringAsFixed(1)} meters',
            onChanged: (double v) => setState(() => _cameraZStart = v),
          ),
          _labeledSlider(
            p: p,
            sliderKey: const ValueKey<String>('splat_flythrough_z_end_slider'),
            label: 'Camera Z End (${_cameraZEnd.toStringAsFixed(1)} m)',
            semanticLabel: '3DGS Fly-Through Camera Z End',
            value: _cameraZEnd,
            min: -8.0,
            max: 12.0,
            formatter: (double v) => '${v.toStringAsFixed(1)} meters',
            onChanged: (double v) => setState(() => _cameraZEnd = v),
          ),
          const SizedBox(height: 6),
          Align(
            alignment: AlignmentDirectional.centerStart,
            child: Tooltip(
              message: 'Evaluate 100+ FPS Catmull-Rom 3DGS camera fly-through',
              child: FilledButton.icon(
                key: const ValueKey<String>('run_splat_flythrough_btn'),
                onPressed: _runFlythrough,
                style: FilledButton.styleFrom(
                  backgroundColor: p.accent,
                  foregroundColor: widget.accentInk,
                ),
                icon: const Icon(Icons.videocam_rounded, size: 16),
                label: const Text('Run Fly-Through'),
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _labeledSlider({
    required StudioPalette p,
    required Key sliderKey,
    required String label,
    required String semanticLabel,
    required double value,
    required double min,
    required double max,
    required SemanticFormatterCallback formatter,
    required ValueChanged<double> onChanged,
  }) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        Text(
          label,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(color: p.secondaryText, fontSize: 11),
        ),
        Semantics(
          label: semanticLabel,
          child: Slider(
            key: sliderKey,
            value: value.clamp(min, max),
            min: min,
            max: max,
            semanticFormatterCallback: formatter,
            onChanged: onChanged,
          ),
        ),
      ],
    );
  }
}
