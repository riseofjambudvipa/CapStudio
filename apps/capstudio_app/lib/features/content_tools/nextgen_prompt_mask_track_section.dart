// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';

/// Modular Prompt-to-Mask Temporal Object Tracking & SHA-256 Alpha Cache UI
/// wired live to C-ABI `#171` (`evalPromptMaskTrack`), supporting Apache-2.0
/// `SAM 2.1 Hiera-Tiny` propagation, Brox forward-backward occlusion gating,
/// guided-filter edge refinement, scene-cut re-keyframing, and `0-LSB` bypass.
class NextGenPromptMaskTrackSection extends StatefulWidget {
  const NextGenPromptMaskTrackSection({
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
  State<NextGenPromptMaskTrackSection> createState() =>
      _NextGenPromptMaskTrackSectionState();
}

class _NextGenPromptMaskTrackSectionState
    extends State<NextGenPromptMaskTrackSection> {
  static const List<int> _framePresets = <int>[8, 16, 24, 48];

  int _frameCount = 16;
  bool _positivePrompt = true;
  double _occlusionRatio = 0.15;
  int _guidedRadius = 4;
  bool _sceneCutReset = true;
  bool _bypass = false;

  void _runTemporalTrack() {
    final Map<String, Object?> res = widget.engine.evalPromptMaskTrack(
      frameCount: _frameCount,
      positivePrompt: _positivePrompt,
      occlusionReinvokeRatio: _occlusionRatio,
      guidedRadius: _guidedRadius,
      sceneCutReset: _sceneCutReset,
      bypass: _bypass,
    );
    final String mode = res['mode'] == 'dry_run'
        ? 'dry-run'
        : '${res['frame_count'] ?? _frameCount}f · cache ${res['cache_hits_on_replay'] ?? 0} hits';
    final String promptTag = _positivePrompt ? 'FG' : 'BG';
    final String cutTag = _sceneCutReset ? ' · cut-reset' : '';
    final String bypassTag = _bypass ? ' · 0-LSB bypass' : '';
    widget.onStatus(
      'Prompt-to-Mask Track ($promptTag ${_frameCount}f, occ ${(_occlusionRatio * 100).round()}%, '
      'r=$_guidedRadius$cutTag$bypassTag): $mode',
    );
  }

  @override
  Widget build(BuildContext context) {
    final EdgeInsets pad = widget.compact
        ? const EdgeInsets.all(6)
        : const EdgeInsets.all(8);
    return Container(
      key: const ValueKey<String>('nextgen_prompt_mask_track_section'),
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
              'Prompt-to-Mask Temporal Track & SHA-256 Cache',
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
                  key: ValueKey<String>('mask_track_frames_$f'),
                  label: Text('${f}f', style: const TextStyle(fontSize: 10)),
                  selected: _frameCount == f,
                  visualDensity: VisualDensity.compact,
                  onSelected: (_) => setState(() => _frameCount = f),
                ),
              FilterChip(
                key: const ValueKey<String>('mask_track_positive_chip'),
                label: Text(
                  _positivePrompt ? 'FG Prompt' : 'BG Exclude',
                  style: const TextStyle(fontSize: 10),
                ),
                selected: _positivePrompt,
                visualDensity: VisualDensity.compact,
                onSelected: (bool v) => setState(() => _positivePrompt = v),
              ),
              FilterChip(
                key: const ValueKey<String>('mask_track_scene_cut_chip'),
                label: const Text('Cut Reset', style: TextStyle(fontSize: 10)),
                selected: _sceneCutReset,
                visualDensity: VisualDensity.compact,
                onSelected: (bool v) => setState(() => _sceneCutReset = v),
              ),
              FilterChip(
                key: const ValueKey<String>('mask_track_bypass_chip'),
                label: const Text('0-LSB Bypass', style: TextStyle(fontSize: 10)),
                selected: _bypass,
                visualDensity: VisualDensity.compact,
                onSelected: (bool v) => setState(() => _bypass = v),
              ),
            ],
          ),
          const SizedBox(height: 4),
          _buildSlider(
            sliderKey: const ValueKey<String>('mask_track_occlusion_slider'),
            label: 'Occlusion Gate',
            value: _occlusionRatio,
            min: 0.05,
            max: 0.50,
            fmt: (double v) => '${(v * 100).round()}%',
            onChanged: (double v) => setState(() => _occlusionRatio = v),
          ),
          _buildSlider(
            sliderKey: const ValueKey<String>('mask_track_radius_slider'),
            label: 'Guided Radius',
            value: _guidedRadius.toDouble(),
            min: 1.0,
            max: 16.0,
            divisions: 15,
            fmt: (double v) => '${v.round()} px',
            onChanged: (double v) => setState(() => _guidedRadius = v.round()),
          ),
          const SizedBox(height: 4),
          SizedBox(
            width: double.infinity,
            child: ElevatedButton(
              key: const ValueKey<String>('run_prompt_mask_track_btn'),
              onPressed: _runTemporalTrack,
              child: Text(
                widget.compact ? 'Track Mask' : 'Run SAM 2.1 Temporal Track',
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
    int? divisions,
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
            slider: true,
            label: label,
            value: fmt(value),
            child: Slider(
              key: sliderKey,
              value: value.clamp(min, max),
              min: min,
              max: max,
              divisions: divisions,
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
