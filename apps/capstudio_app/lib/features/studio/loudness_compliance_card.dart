// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';

/// Broadcast/streaming loudness compliance gate profiles.
enum LoudnessProfileOption {
  ebuR128('ebu_r128', 'EBU -23', -23.0),
  atscA85('atsc_a85', 'ATSC -24', -24.0),
  streaming('streaming', 'Stream -14', -14.0);

  const LoudnessProfileOption(this.id, this.label, this.targetLufs);
  final String id;
  final String label;
  final double targetLufs;
}

/// Snapshot from live Rust Loudness Compliance FFI or Offline fallback.
class LoudnessComplianceUiSnapshot {
  const LoudnessComplianceUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.compliant,
    required this.integratedLufs,
    required this.truePeakDbtp,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final bool compliant;
  final double integratedLufs;
  final double truePeakDbtp;
  final String statusLine;
}

/// Invokes `checkLoudnessCompliance` on live Rust FFI or falls back offline.
LoudnessComplianceUiSnapshot probeLoudnessComplianceFfi({
  required CapStudioEngineService? engineService,
  required LoudnessProfileOption profile,
  required double ceilingDbtp,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return LoudnessComplianceUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      compliant: false,
      integratedLufs: profile.targetLufs,
      truePeakDbtp: ceilingDbtp,
      statusLine:
          'Offline Fallback · ${profile.label} · ${ceilingDbtp.toStringAsFixed(1)} dBTP',
    );
  }
  try {
    final LoudnessComplianceResult res =
        engineService.checkLoudnessCompliance(<String, Object?>{
      'profile': profile.id,
      'target_lufs': profile.targetLufs,
      'true_peak_ceiling_dbtp': ceilingDbtp,
      'use_test_pattern': true,
    });
    if (!res.ok) {
      return LoudnessComplianceUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        compliant: false,
        integratedLufs: 0.0,
        truePeakDbtp: 0.0,
        statusLine: 'Error: ${res.error ?? 'Loudness compliance FFI failed'}',
      );
    }
    return LoudnessComplianceUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      compliant: res.compliant,
      integratedLufs: res.integratedLufs,
      truePeakDbtp: res.truePeakDbtp,
      statusLine:
          '● Rust FFI · ${profile.label} · ${res.integratedLufs.toStringAsFixed(1)} LUFS',
    );
  } catch (e) {
    return LoudnessComplianceUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      compliant: false,
      integratedLufs: 0.0,
      truePeakDbtp: 0.0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Loudness Compliance Gate card wired to M21.6 Rust FFI.
class LoudnessComplianceCard extends StatefulWidget {
  const LoudnessComplianceCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<LoudnessComplianceCard> createState() => _LoudnessComplianceCardState();
}

class _LoudnessComplianceCardState extends State<LoudnessComplianceCard> {
  LoudnessProfileOption _profile = LoudnessProfileOption.ebuR128;
  double _ceilingDbtp = -1.0;
  late LoudnessComplianceUiSnapshot _snap;
  String? _r128GuardSummary;
  bool _r128GuardOk = false;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  LoudnessComplianceUiSnapshot _compute() => probeLoudnessComplianceFfi(
        engineService: widget.engineService,
        profile: _profile,
        ceilingDbtp: _ceilingDbtp,
      );

  void _refresh() => setState(() => _snap = _compute());

  void _runR128Guard() {
    final CapStudioEngineService? svc = widget.engineService;
    if (svc == null) {
      setState(() {
        _r128GuardOk = false;
        _r128GuardSummary = 'R128 Guard · Offline (${_profile.targetLufs.toStringAsFixed(0)} LUFS)';
      });
      return;
    }
    final Map<String, Object?> res = svc.evalBroadcastR128Guard(targetLufs: _profile.targetLufs);
    final bool ok = res['ok'] == true;
    final String mode = (res['mode'] ?? (ok ? 'native_ffi' : 'dry_run')).toString();
    setState(() {
      _r128GuardOk = ok;
      _r128GuardSummary = 'R128 Guard · $mode · ${_profile.targetLufs.toStringAsFixed(0)} LUFS';
    });
  }

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Color mintInk = adaptiveAccentInk(context, StudioTokens.accentMint);
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final String title = l10n.t('m21_loudness_title');
    final String action = l10n.t('m21_loudness_action');
    return Semantics(
      label:
          '$title, ${_profile.label}, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m21_loudness_compliance_card'),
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
                  style: TextStyle(
                    color: glass.textPrimary,
                    fontSize: 11.5,
                    fontWeight: FontWeight.w700,
                  ),
                ),
                StudioBadgePill(
                  key: const ValueKey<String>('m21_loudness_backend_badge'),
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
              children: LoudnessProfileOption.values
                  .map((LoudnessProfileOption p) {
                return Semantics(
                  label: '$action ${p.label}',
                  button: true,
                  selected: _profile == p,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: ValueKey<String>('m21_loudness_profile_${p.id}'),
                      icon: Icons.verified_user_outlined,
                      label: p.label,
                      active: _profile == p,
                      onTap: () {
                        _profile = p;
                        _refresh();
                      },
                    ),
                  ),
                );
              }).toList(growable: false),
            ),
            const SizedBox(height: 6),
            Semantics(
              label: 'True peak ceiling ${_ceilingDbtp.toStringAsFixed(1)} dBTP',
              slider: true,
              child: Slider(
                key: const ValueKey<String>('m21_loudness_ceiling_slider'),
                value: _ceilingDbtp,
                min: -3.0,
                max: 0.0,
                semanticFormatterCallback: (double v) => '${v.toStringAsFixed(1)} dBTP',
                onChanged: (double v) {
                  _ceilingDbtp = v;
                  _refresh();
                },
              ),
            ),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m21_loudness_status'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: _snap.ok ? mintInk : glass.textSecondary,
                fontSize: 10,
                fontWeight: FontWeight.w600,
              ),
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 4,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                Semantics(
                  button: true,
                  label: 'Run Broadcast R128 Loudness Guard',
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    alignment: AlignmentDirectional.centerStart,
                    child: StudioGlassActionChip(
                      key: const ValueKey<String>('loudness_r128_guard_btn'),
                      icon: Icons.shield_outlined,
                      label: 'R128 Guard',
                      active: _r128GuardOk,
                      onTap: _runR128Guard,
                    ),
                  ),
                ),
                if (_r128GuardSummary != null)
                  Text(
                    _r128GuardSummary!,
                    key: const ValueKey<String>('loudness_r128_guard_status'),
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      color: _r128GuardOk ? mintInk : glass.textSecondary,
                      fontSize: 10,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
