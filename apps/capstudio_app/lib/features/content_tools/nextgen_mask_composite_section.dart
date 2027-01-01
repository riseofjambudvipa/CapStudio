// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';

/// Interactive Prompt-to-Mask Behind-Subject Text & Selective Grade Compositor
/// section wired live to C-ABI `#175` (`evalPromptMaskComposite`, enforcing
/// Apache-2.0 SAM 2.1 / bilateral firewall, `<= 128 MiB` RAM ceiling, feathered
/// edge blending, and exact `0-LSB` bypass).
class NextGenMaskCompositeSection extends StatefulWidget {
  const NextGenMaskCompositeSection({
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
  State<NextGenMaskCompositeSection> createState() =>
      _NextGenMaskCompositeSectionState();
}

class _NextGenMaskCompositeSectionState
    extends State<NextGenMaskCompositeSection> {
  static const List<int> _featherPresets = <int>[0, 1, 2];
  static const List<
      ({
        String id,
        String label,
        double bgDesat,
        double bgGain,
        double subjectGain,
        double captionOpacity,
      })> _presets = <({
    String id,
    String label,
    double bgDesat,
    double bgGain,
    double subjectGain,
    double captionOpacity,
  })>[
    (
      id: 'subtle',
      label: 'Subtle',
      bgDesat: 0.35,
      bgGain: 0.85,
      subjectGain: 1.05,
      captionOpacity: 0.85,
    ),
    (
      id: 'cinema_mono',
      label: 'Cinema Mono',
      bgDesat: 1.0,
      bgGain: 0.65,
      subjectGain: 1.12,
      captionOpacity: 0.92,
    ),
    (
      id: 'high_pop',
      label: 'High Pop',
      bgDesat: 0.65,
      bgGain: 0.72,
      subjectGain: 1.25,
      captionOpacity: 1.0,
    ),
  ];

  String _presetId = 'cinema_mono';
  double _bgDesaturate = 1.0;
  double _bgGain = 0.65;
  double _subjectGain = 1.12;
  double _captionOpacity = 0.92;
  int _featherRadius = 1;
  bool _bypass = false;

  void _applyPreset(String id) {
    final p = _presets.firstWhere((e) => e.id == id, orElse: () => _presets.first);
    setState(() {
      _presetId = p.id;
      _bgDesaturate = p.bgDesat;
      _bgGain = p.bgGain;
      _subjectGain = p.subjectGain;
      _captionOpacity = p.captionOpacity;
    });
  }

  void _runMaskComposite() {
    try {
      final Map<String, Object?> res = widget.engine.evalPromptMaskComposite(
        bgDesaturate: _bgDesaturate,
        bgGain: _bgGain,
        subjectGain: _subjectGain,
        captionOpacity: _captionOpacity,
        featherRadius: _featherRadius,
        bypass: _bypass,
      );
      final String mode = res['mode'] == 'dry_run'
          ? 'dry-run'
          : 'fg ${res['foreground_pixels'] ?? 0} px · occluded ${res['caption_occluded_pixels'] ?? 0} px';
      final String bypassTag = _bypass ? ' · 0-LSB bypass' : '';
      widget.onStatus(
        'Behind-Subject Composite (desat ${(_bgDesaturate * 100).round()}%, feather ${_featherRadius}px$bypassTag): $mode',
      );
    } catch (err) {
      widget.onStatus('Behind-Subject Composite blocked: $err');
    }
  }

  @override
  Widget build(BuildContext context) {
    final EdgeInsets pad = widget.compact
        ? const EdgeInsets.all(6)
        : const EdgeInsets.all(8);
    return Container(
      key: const ValueKey<String>('nextgen_mask_composite_section'),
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
              'Behind-Subject Captions & Selective Grade',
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
              for (final p in _presets)
                ChoiceChip(
                  key: ValueKey<String>('mask_comp_preset_${p.id}'),
                  label: Text(p.label, style: const TextStyle(fontSize: 10)),
                  selected: _presetId == p.id,
                  visualDensity: VisualDensity.compact,
                  onSelected: (_) => _applyPreset(p.id),
                ),
            ],
          ),
          const SizedBox(height: 4),
          Wrap(
            spacing: 4,
            runSpacing: 4,
            children: <Widget>[
              for (final int r in _featherPresets)
                ChoiceChip(
                  key: ValueKey<String>('mask_comp_feather_$r'),
                  label: Text('${r}px', style: const TextStyle(fontSize: 10)),
                  selected: _featherRadius == r,
                  visualDensity: VisualDensity.compact,
                  onSelected: (_) => setState(() => _featherRadius = r),
                ),
              FilterChip(
                key: const ValueKey<String>('mask_comp_bypass_chip'),
                label: const Text('0-LSB Bypass', style: TextStyle(fontSize: 10)),
                selected: _bypass,
                visualDensity: VisualDensity.compact,
                onSelected: (bool v) => setState(() => _bypass = v),
              ),
            ],
          ),
          const SizedBox(height: 4),
          Text(
            'BG Desat ${(_bgDesaturate * 100).round()}% · Caption ${(_captionOpacity * 100).round()}%',
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: widget.mutedColor, fontSize: 10),
          ),
          Semantics(
            label: 'Background desaturation',
            child: Slider(
              key: const ValueKey<String>('mask_comp_bg_desat_slider'),
              value: _bgDesaturate,
              min: 0.0,
              max: 1.0,
              divisions: 20,
              label: '${(_bgDesaturate * 100).round()}%',
              semanticFormatterCallback: (double v) => '${(v * 100).round()} percent',
              onChanged: (double v) => setState(() => _bgDesaturate = v),
            ),
          ),
          Semantics(
            label: 'Behind-subject caption opacity',
            child: Slider(
              key: const ValueKey<String>('mask_comp_caption_opacity_slider'),
              value: _captionOpacity,
              min: 0.0,
              max: 1.0,
              divisions: 20,
              label: '${(_captionOpacity * 100).round()}%',
              semanticFormatterCallback: (double v) => '${(v * 100).round()} percent',
              onChanged: (double v) => setState(() => _captionOpacity = v),
            ),
          ),
          Tooltip(
            message: 'Composite behind-subject captions and selective subject/background grade',
            child: SizedBox(
              width: double.infinity,
              child: OutlinedButton(
                key: const ValueKey<String>('run_nextgen_mask_composite_btn'),
                style: OutlinedButton.styleFrom(
                  foregroundColor: widget.textColor,
                  side: BorderSide(color: widget.accentColor),
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                ),
                onPressed: _runMaskComposite,
                child: const Text(
                  'Apply Behind-Subject Composite',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(fontSize: 11, fontWeight: FontWeight.w600),
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}
