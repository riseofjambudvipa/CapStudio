// SPDX-License-Identifier: Apache-2.0
// Milestone 30.5 — Responsive Voice FX & 3-Layer S-Roll Auto-Foley Card.

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';

class VoiceFoleyCard extends StatefulWidget {
  const VoiceFoleyCard({
    super.key,
    required this.engine,
    required this.l10n,
  });

  final CapStudioEngineService engine;
  final CapStudioL10n l10n;

  @override
  State<VoiceFoleyCard> createState() => _VoiceFoleyCardState();
}

class _VoiceFoleyCardState extends State<VoiceFoleyCard> {
  VoiceFxResult? _voiceFx;
  SRollFoleyResult? _foley;

  void _runVoiceFx() {
    setState(() {
      _voiceFx = widget.engine.applyVoiceFx(preset: 'podcast_warm');
    });
  }

  void _runFoley() {
    setState(() {
      _foley = widget.engine.renderSRollFoley(durationMs: 1000);
    });
  }

  @override
  Widget build(BuildContext context) {
    return Card(
      margin: const EdgeInsets.symmetric(vertical: 6),
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(
              widget.l10n.t('m30_voice_foley_title'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: Theme.of(context).textTheme.titleMedium,
            ),
            const SizedBox(height: 4),
            Text(
              widget.l10n.t('m30_voice_foley_sub'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: Theme.of(context).textTheme.bodySmall,
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                FilledButton.tonal(
                  onPressed: _runVoiceFx,
                  child: Text(
                    widget.l10n.t('m30_run_voice_fx'),
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
                FilledButton.tonal(
                  onPressed: _runFoley,
                  child: Text(
                    widget.l10n.t('m30_run_foley'),
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
            if (_voiceFx != null) ...[
              const SizedBox(height: 6),
              Text(
                '${_voiceFx!.preset} • RMS ${_voiceFx!.rmsDb.toStringAsFixed(1)} dB • Peak ${_voiceFx!.peakDb.toStringAsFixed(1)} dB',
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
              ),
            ],
            if (_foley != null) ...[
              const SizedBox(height: 4),
              Text(
                '${_foley!.layers}L Foley • LPF ${_foley!.lpfCutoffHz.toStringAsFixed(0)} Hz • Bed ${_foley!.bedRmsDb.toStringAsFixed(1)} dB',
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
              ),
            ],
          ],
        ),
      ),
    );
  }
}
