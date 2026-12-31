// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';

/// Modular CineFocus Keyframe Rack-Focus Pull & Depth-Normal Relighting UI
/// wired live to C-ABI `#170` (`evalCineFocusRack`), supporting Apache-2.0
/// `Video Depth Anything Small` smoothstep focus pulls, directional key-light
/// azimuth sweeps, scene-cut depth resets, and `0-LSB` bypass.
class NextGenCineFocusRackSection extends StatefulWidget {
  const NextGenCineFocusRackSection({
    super.key,
    required this.engine,
    required this.compact,
    required this.textColor,
    required this.mutedColor,
    required this.borderColor,
    required this.accentColor,
    required this.onStatus,
  });

  final CapStudioEngineService engine;
  final bool compact;
  final Color textColor;
  final Color mutedColor;
  final Color borderColor;
  final Color accentColor;
  final ValueChanged<String> onStatus;

  @override
  State<NextGenCineFocusRackSection> createState() =>
      _NextGenCineFocusRackSectionState();
}

class _NextGenCineFocusRackSectionState
    extends State<NextGenCineFocusRackSection> {
  static const List<int> _framePresets = <int>[12, 24, 60];
  static const List<double> _fStops = <double>[1.4, 2.0, 2.8];

  int _frameCount = 12;
  double _apertureFstop = 2.0;
  double _startDepth = 0.25;
  double _endDepth = 0.78;
  double _relightIntensity = 0.55;
  bool _sceneCutReset = false;
  bool _bypass = false;

  void _runRackFocus() {
    final Map<String, Object?> res = widget.engine.evalCineFocusRack(
      frameCount: _frameCount,
      startFocusDepth: _startDepth,
      endFocusDepth: _endDepth,
      apertureFstop: _apertureFstop,
      relightIntensity: _relightIntensity,
      bypass: _bypass,
      sceneCutReset: _sceneCutReset,
    );
    final String mode = res['mode'] == 'dry_run'
        ? 'dry-run'
        : '${res['frame_count'] ?? _frameCount}f · WGSL ${res['wgsl_validated'] == true ? 'OK' : 'NA'}';
    final String cutTag = _sceneCutReset ? ' · cut-reset' : '';
    final String bypassTag = _bypass ? ' · 0-LSB bypass' : '';
    widget.onStatus(
      'CineFocus Rack (${_frameCount}f, f/${_apertureFstop.toStringAsFixed(1)}, '
      '${_startDepth.toStringAsFixed(2)}->${_endDepth.toStringAsFixed(2)}$cutTag$bypassTag): $mode',
    );
  }

  @override
  Widget build(BuildContext context) {
    final EdgeInsets pad = widget.compact
        ? const EdgeInsets.all(6)
        : const EdgeInsets.all(8);
    return Container(
      key: const ValueKey<String>('nextgen_cine_focus_rack_section'),
      padding: pad,
      decoration: BoxDecoration(
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: widget.borderColor),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Semantics(
            header: true,
            child: Text(
              'CineFocus Keyframe Rack-Focus & Relight',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: widget.textColor,
                fontWeight: FontWeight.w600,
                fontSize: 11,
              ),
            ),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 4,
            runSpacing: 4,
            children: <Widget>[
              for (final int f in _framePresets)
                ChoiceChip(
                  key: ValueKey<String>('rack_frames_$f'),
                  label: Text('${f}f', style: const TextStyle(fontSize: 10)),
                  selected: _frameCount == f,
                  visualDensity: VisualDensity.compact,
                  onSelected: (_) => setState(() => _frameCount = f),
                ),
              for (final double fs in _fStops)
                ChoiceChip(
                  key: ValueKey<String>('rack_fstop_$fs'),
                  label: Text(
                    'f/${fs.toStringAsFixed(1)}',
                    style: const TextStyle(fontSize: 10),
                  ),
                  selected: (_apertureFstop - fs).abs() < 0.05,
                  visualDensity: VisualDensity.compact,
                  onSelected: (_) => setState(() => _apertureFstop = fs),
                ),
              FilterChip(
                key: const ValueKey<String>('rack_scene_cut_chip'),
                label: const Text('Cut Reset', style: TextStyle(fontSize: 10)),
                selected: _sceneCutReset,
                visualDensity: VisualDensity.compact,
                onSelected: (bool v) => setState(() => _sceneCutReset = v),
              ),
              FilterChip(
                key: const ValueKey<String>('rack_bypass_chip'),
                label: const Text('0-LSB Bypass', style: TextStyle(fontSize: 10)),
                selected: _bypass,
                visualDensity: VisualDensity.compact,
                onSelected: (bool v) => setState(() => _bypass = v),
              ),
            ],
          ),
          const SizedBox(height: 4),
          _buildSlider(
            sliderKey: const ValueKey<String>('rack_start_depth_slider'),
            label: 'Start Depth',
            value: _startDepth,
            min: 0.0,
            max: 1.0,
            fmt: (double v) => '${(v * 100).round()}%',
            onChanged: (double v) => setState(() => _startDepth = v),
          ),
          _buildSlider(
            sliderKey: const ValueKey<String>('rack_end_depth_slider'),
            label: 'End Depth',
            value: _endDepth,
            min: 0.0,
            max: 1.0,
            fmt: (double v) => '${(v * 100).round()}%',
            onChanged: (double v) => setState(() => _endDepth = v),
          ),
          _buildSlider(
            sliderKey: const ValueKey<String>('rack_relight_slider'),
            label: 'Relight',
            value: _relightIntensity,
            min: 0.0,
            max: 2.0,
            fmt: (double v) => '${v.toStringAsFixed(2)}x',
            onChanged: (double v) => setState(() => _relightIntensity = v),
          ),
          const SizedBox(height: 4),
          SizedBox(
            width: double.infinity,
            child: ElevatedButton(
              key: const ValueKey<String>('run_cine_focus_rack_btn'),
              onPressed: _runRackFocus,
              child: Text(
                widget.compact ? 'Run Rack Pull' : 'Run CineFocus Rack-Focus Pull',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: const TextStyle(fontSize: 11),
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildSlider({
    required Key sliderKey,
    required String label,
    required double value,
    required double min,
    required double max,
    required String Function(double) fmt,
    required ValueChanged<double> onChanged,
  }) {
    return Row(
      children: <Widget>[
        Flexible(
          child: Text(
            '$label: ${fmt(value)}',
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: widget.mutedColor, fontSize: 10),
          ),
        ),
        Expanded(
          flex: 2,
          child: Semantics(
            label: label,
            value: fmt(value),
            child: Slider(
              key: sliderKey,
              value: value.clamp(min, max),
              min: min,
              max: max,
              activeColor: widget.accentColor,
              semanticFormatterCallback: fmt,
              onChanged: onChanged,
            ),
          ),
        ),
      ],
    );
  }
}
