// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// Multi-cam GCC-PHAT sync sample rate presets.
enum MulticamSampleRatePreset {
  sr48k(48000, '48 kHz'),
  sr44k(44100, '44.1 kHz');

  const MulticamSampleRatePreset(this.hz, this.label);
  final int hz;
  final String label;
}

/// Snapshot from live Rust Multi-Cam Audio Sync FFI or Offline fallback.
class MulticamSyncUiSnapshot {
  const MulticamSyncUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.accepted,
    required this.delaySamples,
    required this.delayMs,
    required this.psr,
    required this.driftPpm,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final bool accepted;
  final int delaySamples;
  final double delayMs;
  final double psr;
  final double driftPpm;
  final String statusLine;
}

/// Invokes `syncMulticamAudio` on live Rust FFI or falls back offline.
MulticamSyncUiSnapshot probeMulticamSyncFfi({
  required CapStudioEngineService? engineService,
  required int sampleRate,
  required double minPsr,
  required bool estimateDrift,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    final String driftLabel = estimateDrift ? 'Drift On' : 'No Drift';
    return MulticamSyncUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      accepted: false,
      delaySamples: 0,
      delayMs: 0.0,
      psr: 0.0,
      driftPpm: 0.0,
      statusLine:
          'Offline Fallback · $sampleRate Hz · $driftLabel · PSR ≥ ${minPsr.toStringAsFixed(1)}',
    );
  }
  try {
    final MulticamSyncFfiResult res =
        engineService.syncMulticamAudio(<String, Object?>{
      'sample_rate': sampleRate,
      'min_psr': minPsr.clamp(1.0, 20.0),
      'estimate_drift': estimateDrift,
    });
    if (!res.ok) {
      return MulticamSyncUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        accepted: false,
        delaySamples: 0,
        delayMs: 0.0,
        psr: 0.0,
        driftPpm: 0.0,
        statusLine: 'Error: ${res.error ?? 'Multicam Sync FFI failed'}',
      );
    }
    return MulticamSyncUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      accepted: res.accepted,
      delaySamples: res.delaySamples,
      delayMs: res.delayMs,
      psr: res.psr,
      driftPpm: res.driftPpm,
      statusLine:
          '● Rust FFI · ${res.status} · ${res.delayMs.toStringAsFixed(1)}ms · PSR ${res.psr.toStringAsFixed(1)}',
    );
  } catch (e) {
    return MulticamSyncUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      accepted: false,
      delaySamples: 0,
      delayMs: 0.0,
      psr: 0.0,
      driftPpm: 0.0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Multi-Cam Audio Sync (GCC-PHAT) card wired to M23.6 Rust FFI.
class MulticamSyncCard extends StatefulWidget {
  const MulticamSyncCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<MulticamSyncCard> createState() => _MulticamSyncCardState();
}

class _MulticamSyncCardState extends State<MulticamSyncCard> {
  MulticamSampleRatePreset _sampleRate = MulticamSampleRatePreset.sr48k;
  bool _estimateDrift = true;
  double _minPsr = 4.0;
  late MulticamSyncUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  MulticamSyncUiSnapshot _compute() => probeMulticamSyncFfi(
        engineService: widget.engineService,
        sampleRate: _sampleRate.hz,
        minPsr: _minPsr,
        estimateDrift: _estimateDrift,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final String title = l10n.t('m23_multicam_title');
    final String action = l10n.t('m23_multicam_action');
    return Semantics(
      label:
          '$title, ${_sampleRate.label}, ${_estimateDrift ? "Drift On" : "No Drift"}, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m23_multicam_sync_card'),
        radius: 14,
        padding: const EdgeInsets.all(10),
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
                Text(
                  title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(
                    color: StudioTokens.textPrimary,
                    fontSize: 11.5,
                    fontWeight: FontWeight.w700,
                  ),
                ),
                StudioBadgePill(
                  key: const ValueKey<String>('m23_multicam_backend_badge'),
                  label: _snap.usedNativeFfi
                      ? 'Live Rust FFI'
                      : 'Offline Fallback',
                  accent: _snap.ok
                      ? StudioTokens.accentMint
                      : StudioTokens.accentAmber,
                ),
              ],
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: <Widget>[
                Semantics(
                  label: '$action drift toggle',
                  button: true,
                  toggled: _estimateDrift,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: const ValueKey<String>('m23_multicam_drift_toggle'),
                      icon: Icons.sync_rounded,
                      label: _estimateDrift ? 'Drift On' : 'No Drift',
                      active: _estimateDrift,
                      onTap: () {
                        _estimateDrift = !_estimateDrift;
                        _refresh();
                      },
                    ),
                  ),
                ),
                ...MulticamSampleRatePreset.values
                    .map((MulticamSampleRatePreset p) {
                  return Semantics(
                    label: '$action ${p.label}',
                    button: true,
                    selected: _sampleRate == p,
                    child: FittedBox(
                      fit: BoxFit.scaleDown,
                      child: StudioGlassActionChip(
                        key: ValueKey<String>('m23_multicam_sr_${p.hz}'),
                        icon: Icons.graphic_eq_rounded,
                        label: p.label,
                        active: _sampleRate == p,
                        onTap: () {
                          _sampleRate = p;
                          _refresh();
                        },
                      ),
                    ),
                  );
                }),
              ],
            ),
            const SizedBox(height: 6),
            Semantics(
              label: 'Minimum PSR ${_minPsr.toStringAsFixed(1)}',
              slider: true,
              child: Slider(
                key: const ValueKey<String>('m23_multicam_psr_slider'),
                value: _minPsr,
                min: 1.0,
                max: 20.0,
                onChanged: (double v) {
                  _minPsr = v;
                  _refresh();
                },
              ),
            ),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m23_multicam_status'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color:
                    _snap.ok ? StudioTokens.accentMint : StudioTokens.textMuted,
                fontSize: 10,
                fontWeight: FontWeight.w600,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
