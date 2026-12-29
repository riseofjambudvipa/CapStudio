// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';

/// Interactive studio card exposing CapStudio's local Apache-2.0 Next-Gen Vision
/// engines: CineFocus Depth-of-Field, IntelliSearch Hybrid RRF, and Prompt-to-Mask.
class NextGenVisionStudioCard extends StatefulWidget {
  const NextGenVisionStudioCard({
    super.key,
    required this.engine,
    required this.l10n,
  });

  final CapStudioEngineService engine;
  final CapStudioL10n l10n;

  @override
  State<NextGenVisionStudioCard> createState() => _NextGenVisionStudioCardState();
}

class _NextGenVisionStudioCardState extends State<NextGenVisionStudioCard> {
  double _focusDepth = 0.35;
  final double _apertureFstop = 2.0;
  final TextEditingController _queryController = TextEditingController(
    text: 'sunset beach',
  );
  String _statusLine = 'Ready — 100% local Apache-2.0 vision engines';

  @override
  void dispose() {
    _queryController.dispose();
    super.dispose();
  }

  void _runCineFocus() {
    final Map<String, Object?> res = widget.engine.evalCineFocus(
      focusDepth: _focusDepth,
      apertureFstop: _apertureFstop,
    );
    setState(() {
      _statusLine = 'CineFocus (f/${_apertureFstop.toStringAsFixed(1)}): '
          '${res['model_id'] ?? res['mode'] ?? 'evaluated'}';
    });
  }

  void _runIntelliSearch() {
    final String q = _queryController.text.trim().isEmpty
        ? 'sunset beach'
        : _queryController.text.trim();
    final Map<String, Object?> res = widget.engine.evalIntelliSearch(query: q);
    setState(() {
      _statusLine = 'IntelliSearch ("$q"): '
          '${res['model_id'] ?? res['mode'] ?? 'searched'}';
    });
  }

  void _runPromptToMask() {
    final Map<String, Object?> res = widget.engine.evalPromptToMask(
      pointXNorm: 0.5,
      pointYNorm: 0.5,
      frames: 3,
    );
    setState(() {
      _statusLine = 'Prompt-to-Mask (SAM 2.1 Tiny): '
          '${res['frames_propagated'] ?? res['mode'] ?? 'propagated'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    return Container(
      key: const ValueKey<String>('nextgen_vision_studio_card'),
      padding: const EdgeInsets.all(10),
      decoration: BoxDecoration(
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: Colors.white24),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          const Text(
            'Next-Gen Vision Studio (CineFocus · IntelliSearch · Prompt-to-Mask)',
            style: TextStyle(fontWeight: FontWeight.w700, fontSize: 12),
          ),
          const SizedBox(height: 8),
          Row(
            children: <Widget>[
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: <Widget>[
                    Text(
                      'Focus Depth: ${_focusDepth.toStringAsFixed(2)}  |  f/${_apertureFstop.toStringAsFixed(1)}',
                      style: const TextStyle(fontSize: 11),
                    ),
                    Slider(
                      key: const ValueKey<String>('cine_focus_depth_slider'),
                      value: _focusDepth,
                      min: 0.05,
                      max: 0.95,
                      onChanged: (double v) => setState(() => _focusDepth = v),
                    ),
                  ],
                ),
              ),
              ElevatedButton(
                key: const ValueKey<String>('run_cine_focus_btn'),
                onPressed: _runCineFocus,
                child: const Text('CineFocus', style: TextStyle(fontSize: 11)),
              ),
            ],
          ),
          const SizedBox(height: 6),
          Row(
            children: <Widget>[
              Expanded(
                child: TextField(
                  key: const ValueKey<String>('intelli_search_query_field'),
                  controller: _queryController,
                  decoration: const InputDecoration(
                    isDense: true,
                    hintText: 'Search clips by scene or dialogue...',
                    border: OutlineInputBorder(),
                  ),
                ),
              ),
              const SizedBox(width: 6),
              ElevatedButton(
                key: const ValueKey<String>('run_intelli_search_btn'),
                onPressed: _runIntelliSearch,
                child: const Text('IntelliSearch', style: TextStyle(fontSize: 11)),
              ),
            ],
          ),
          const SizedBox(height: 8),
          Row(
            children: <Widget>[
              Expanded(
                child: Text(
                  _statusLine,
                  key: const ValueKey<String>('nextgen_vision_status_text'),
                  style: const TextStyle(fontSize: 11),
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
              const SizedBox(width: 6),
              ElevatedButton(
                key: const ValueKey<String>('run_prompt_mask_btn'),
                onPressed: _runPromptToMask,
                child: const Text('Prompt-to-Mask', style: TextStyle(fontSize: 11)),
              ),
            ],
          ),
        ],
      ),
    );
  }
}
