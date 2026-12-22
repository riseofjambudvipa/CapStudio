// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// Snapshot from live Rust Dynamic EQ & Dialogue Isolation FFI or Offline fallback.
class DynamicEqIsolateUiSnapshot {
  const DynamicEqIsolateUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.eqMaxGainReductionDb,
    required this.deessMaxReductionDb,
    required this.snrImprovementDb,
    required this.allFinite,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final double eqMaxGainReductionDb;
  final double deessMaxReductionDb;
  final double snrImprovementDb;
  final bool allFinite;
  final String statusLine;
}

/// Invokes `processDynamicEqIsolate` on live Rust FFI or falls back offline.
DynamicEqIsolateUiSnapshot probeDynamicEqIsolateFfi({
  required CapStudioEngineService? engineService,
  required bool deessEnabled,
  required bool isolateEnabled,
  required double eqThresholdDb,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    final String deess = deessEnabled ? 'De-Ess On' : 'De-Ess Off';
    final String iso = isolateEnabled ? 'Iso On' : 'Iso Off';
    return DynamicEqIsolateUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      eqMaxGainReductionDb: 0.0,
      deessMaxReductionDb: 0.0,
      snrImprovementDb: 0.0,
      allFinite: true,
      statusLine:
          'Offline Fallback · $deess · $iso · ${eqThresholdDb.toStringAsFixed(0)} dB',
    );
  }
  try {
    final DynamicEqIsolateFfiResult res =
        engineService.processDynamicEqIsolate(<String, Object?>{
      'deess_enabled': deessEnabled,
      'isolate_enabled': isolateEnabled,
      'eq_threshold_db': eqThresholdDb.clamp(-40.0, 0.0),
    });
    if (!res.ok) {
      return DynamicEqIsolateUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        eqMaxGainReductionDb: 0.0,
        deessMaxReductionDb: 0.0,
        snrImprovementDb: 0.0,
        allFinite: false,
        statusLine: 'Error: ${res.error ?? 'Dynamic EQ FFI failed'}',
      );
    }
    return DynamicEqIsolateUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      eqMaxGainReductionDb: res.eqMaxGainReductionDb,
      deessMaxReductionDb: res.deessMaxReductionDb,
      snrImprovementDb: res.snrImprovementDb,
      allFinite: res.allFinite,
      statusLine:
          '● Rust FFI · EQ ${res.eqMaxGainReductionDb.toStringAsFixed(1)}dB · +${res.snrImprovementDb.toStringAsFixed(1)}dB SNR',
    );
  } catch (e) {
    return DynamicEqIsolateUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      eqMaxGainReductionDb: 0.0,
      deessMaxReductionDb: 0.0,
      snrImprovementDb: 0.0,
      allFinite: false,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Dynamic EQ, De-Esser & Dialogue Isolation card for M23.6.
class DynamicEqIsolateCard extends StatefulWidget {
  const DynamicEqIsolateCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<DynamicEqIsolateCard> createState() => _DynamicEqIsolateCardState();
}

class _DynamicEqIsolateCardState extends State<DynamicEqIsolateCard> {
  bool _deessEnabled = true;
  bool _isolateEnabled = true;
  double _eqThresholdDb = -18.0;
  late DynamicEqIsolateUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  DynamicEqIsolateUiSnapshot _compute() => probeDynamicEqIsolateFfi(
        engineService: widget.engineService,
        deessEnabled: _deessEnabled,
        isolateEnabled: _isolateEnabled,
        eqThresholdDb: _eqThresholdDb,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final String title = l10n.t('m23_dyneq_title');
    final String action = l10n.t('m23_dyneq_action');
    return Semantics(
      label:
          '$title, ${_deessEnabled ? "De-Ess On" : "De-Ess Off"}, ${_isolateEnabled ? "Iso On" : "Iso Off"}, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m23_dynamic_eq_isolate_card'),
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
                  key: const ValueKey<String>('m23_dyneq_backend_badge'),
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
                  label: '$action de-esser toggle',
                  button: true,
                  toggled: _deessEnabled,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: const ValueKey<String>('m23_dyneq_deess_toggle'),
                      icon: Icons.hearing_rounded,
                      label: _deessEnabled ? 'De-Ess On' : 'De-Ess Off',
                      active: _deessEnabled,
                      onTap: () {
                        _deessEnabled = !_deessEnabled;
                        _refresh();
                      },
                    ),
                  ),
                ),
                Semantics(
                  label: '$action dialogue isolate toggle',
                  button: true,
                  toggled: _isolateEnabled,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: const ValueKey<String>('m23_dyneq_iso_toggle'),
                      icon: Icons.record_voice_over_rounded,
                      label: _isolateEnabled ? 'Iso On' : 'Iso Off',
                      active: _isolateEnabled,
                      onTap: () {
                        _isolateEnabled = !_isolateEnabled;
                        _refresh();
                      },
                    ),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 6),
            Semantics(
              label: 'EQ threshold ${_eqThresholdDb.round()} dB',
              slider: true,
              child: Slider(
                key: const ValueKey<String>('m23_dyneq_threshold_slider'),
                value: _eqThresholdDb,
                min: -40.0,
                max: 0.0,
                onChanged: (double v) {
                  _eqThresholdDb = v;
                  _refresh();
                },
              ),
            ),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m23_dyneq_status'),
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
