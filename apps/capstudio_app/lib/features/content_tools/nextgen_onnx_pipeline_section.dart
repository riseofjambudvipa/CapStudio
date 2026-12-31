// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';

/// Interactive Unified Next-Gen ONNX Sequential LRU Pipeline Planner UI wired
/// live to C-ABI `#174` (`evalNextGenOnnxPlan`, orchestrating all 7
/// commercial-safe Apache-2.0/MIT models under `<= 128 MiB` mobile RAM cap
/// with strict license firewall and exact `0-LSB` bypass).
class NextGenOnnxPipelineSection extends StatefulWidget {
  const NextGenOnnxPipelineSection({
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
  State<NextGenOnnxPipelineSection> createState() =>
      _NextGenOnnxPipelineSectionState();
}

class _NextGenOnnxPipelineSectionState
    extends State<NextGenOnnxPipelineSection> {
  static const List<int> _ramPresetsMib = <int>[96, 118, 128];
  static const List<({String id, String label, List<Map<String, Object?>>? stages})>
      _presets = <({String id, String label, List<Map<String, Object?>>? stages})>[
    (id: 'all7', label: 'All 7 Models', stages: null),
    (
      id: 'vision',
      label: 'Vision Trio',
      stages: <Map<String, Object?>>[
        <String, Object?>{'model_id': 'siglip2-base-patch16-256-int8', 'license': 'Apache-2.0'},
        <String, Object?>{'model_id': 'sam2.1-hiera-tiny-int8', 'license': 'Apache-2.0'},
        <String, Object?>{'model_id': 'video-depth-anything-small-int8', 'license': 'Apache-2.0'},
      ],
    ),
    (
      id: 'audio',
      label: 'Audio + Speech',
      stages: <Map<String, Object?>>[
        <String, Object?>{'model_id': 'htdemucs-int8', 'license': 'MIT'},
        <String, Object?>{'model_id': 'voxtral-mini-4b-realtime-int8', 'license': 'Apache-2.0'},
      ],
    ),
    (
      id: '3d_lip',
      label: '3DGS + Lip-Sync',
      stages: <Map<String, Object?>>[
        <String, Object?>{'model_id': 'gsplat-3dgs-tile', 'license': 'Apache-2.0'},
        <String, Object?>{'model_id': 'musetalk-1.5-int8', 'license': 'Apache-2.0'},
      ],
    ),
  ];

  String _presetId = 'all7';
  int _ramCeilingMib = 128;
  bool _bypass = false;

  void _runOnnxPlan() {
    final ({String id, String label, List<Map<String, Object?>>? stages}) active =
        _presets.firstWhere(
          (p) => p.id == _presetId,
          orElse: () => _presets.first,
        );
    try {
      final Map<String, Object?> res = widget.engine.evalNextGenOnnxPlan(
        ramCeilingMib: _ramCeilingMib,
        bypass: _bypass,
        stages: active.stages,
      );
      final String mode = res['mode'] == 'dry_run'
          ? 'dry-run'
          : 'peak ${res['peak_ram_mib'] ?? 0} MiB · ${res['eviction_count'] ?? 0} evictions';
      final String bypassTag = _bypass ? ' · 0-LSB bypass' : '';
      widget.onStatus(
        'ONNX LRU Plan (${active.label}, cap ${_ramCeilingMib}MiB$bypassTag): $mode',
      );
    } catch (err) {
      widget.onStatus('ONNX LRU Plan blocked: $err');
    }
  }

  @override
  Widget build(BuildContext context) {
    final EdgeInsets pad = widget.compact
        ? const EdgeInsets.all(6)
        : const EdgeInsets.all(8);
    return Container(
      key: const ValueKey<String>('nextgen_onnx_pipeline_section'),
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
              'Unified ONNX LRU Mobile Pipeline (<= 128 MiB)',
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
                  key: ValueKey<String>('onnx_preset_${p.id}'),
                  label: Text(p.label, style: const TextStyle(fontSize: 10)),
                  selected: _presetId == p.id,
                  visualDensity: VisualDensity.compact,
                  onSelected: (_) => setState(() => _presetId = p.id),
                ),
            ],
          ),
          const SizedBox(height: 4),
          Wrap(
            spacing: 4,
            runSpacing: 4,
            children: <Widget>[
              for (final int mib in _ramPresetsMib)
                ChoiceChip(
                  key: ValueKey<String>('onnx_ram_$mib'),
                  label: Text('$mib MiB', style: const TextStyle(fontSize: 10)),
                  selected: _ramCeilingMib == mib,
                  visualDensity: VisualDensity.compact,
                  onSelected: (_) => setState(() => _ramCeilingMib = mib),
                ),
              FilterChip(
                key: const ValueKey<String>('onnx_bypass_chip'),
                label: const Text('0-LSB Bypass', style: TextStyle(fontSize: 10)),
                selected: _bypass,
                visualDensity: VisualDensity.compact,
                onSelected: (bool v) => setState(() => _bypass = v),
              ),
            ],
          ),
          const SizedBox(height: 6),
          Tooltip(
            message: 'Plan sequential LRU ONNX execution under mobile RAM ceiling',
            child: SizedBox(
              width: double.infinity,
              child: OutlinedButton(
                key: const ValueKey<String>('run_nextgen_onnx_plan_btn'),
                style: OutlinedButton.styleFrom(
                  foregroundColor: widget.textColor,
                  side: BorderSide(color: widget.accentColor),
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                ),
                onPressed: _runOnnxPlan,
                child: const Text(
                  'Plan ONNX LRU Pipeline',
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
