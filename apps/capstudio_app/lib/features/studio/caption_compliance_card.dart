// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// Broadcast caption compliance standard presets.
enum CaptionStandardPreset {
  bbc('bbc', 'BBC'),
  netflix('netflix', 'Netflix'),
  fcc('fcc', 'FCC'),
  ebuTt('ebu_tt', 'EBU-TT');

  const CaptionStandardPreset(this.id, this.label);
  final String id;
  final String label;
}

/// Snapshot from live Rust Broadcast Caption Compliance FFI or Offline fallback.
class CaptionComplianceUiSnapshot {
  const CaptionComplianceUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.cueCount,
    required this.violationCount,
    required this.fixedCueCount,
    required this.passedAfterFix,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final int cueCount;
  final int violationCount;
  final int fixedCueCount;
  final bool passedAfterFix;
  final String statusLine;
}

/// Invokes `checkCaptionCompliance` on live Rust FFI or falls back offline.
CaptionComplianceUiSnapshot probeCaptionComplianceFfi({
  required CapStudioEngineService? engineService,
  required CaptionStandardPreset standard,
  required bool autoFix,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    final String fix = autoFix ? 'Auto-Fix' : 'Audit Only';
    return CaptionComplianceUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      cueCount: 0,
      violationCount: 0,
      fixedCueCount: 0,
      passedAfterFix: false,
      statusLine: 'Offline Fallback · ${standard.label} · $fix',
    );
  }
  try {
    final CaptionComplianceFfiResult res =
        engineService.checkCaptionCompliance(<String, Object?>{
      'standard': standard.id,
      'auto_fix': autoFix,
    });
    if (!res.ok) {
      return CaptionComplianceUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        cueCount: 0,
        violationCount: 0,
        fixedCueCount: 0,
        passedAfterFix: false,
        statusLine: 'Error: ${res.error ?? 'Caption Compliance FFI failed'}',
      );
    }
    return CaptionComplianceUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      cueCount: res.cueCount,
      violationCount: res.violationCount,
      fixedCueCount: res.fixedCueCount,
      passedAfterFix: res.passedAfterFix,
      statusLine:
          '● Rust FFI · ${res.standard} · ${res.fixedCueCount}/${res.cueCount} fixed',
    );
  } catch (e) {
    return CaptionComplianceUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      cueCount: 0,
      violationCount: 0,
      fixedCueCount: 0,
      passedAfterFix: false,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Broadcast Caption Compliance card wired to M23.6 Rust FFI.
class CaptionComplianceCard extends StatefulWidget {
  const CaptionComplianceCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<CaptionComplianceCard> createState() => _CaptionComplianceCardState();
}

class _CaptionComplianceCardState extends State<CaptionComplianceCard> {
  CaptionStandardPreset _standard = CaptionStandardPreset.bbc;
  bool _autoFix = true;
  late CaptionComplianceUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  CaptionComplianceUiSnapshot _compute() => probeCaptionComplianceFfi(
        engineService: widget.engineService,
        standard: _standard,
        autoFix: _autoFix,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final String title = l10n.t('m23_caption_title');
    final String action = l10n.t('m23_caption_action');
    return Semantics(
      label:
          '$title, ${_standard.label}, ${_autoFix ? "Auto-Fix" : "Audit Only"}, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m23_caption_compliance_card'),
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
                  key: const ValueKey<String>('m23_caption_backend_badge'),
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
                ...CaptionStandardPreset.values.map((CaptionStandardPreset s) {
                  return Semantics(
                    label: '$action ${s.label}',
                    button: true,
                    selected: _standard == s,
                    child: FittedBox(
                      fit: BoxFit.scaleDown,
                      child: StudioGlassActionChip(
                        key: ValueKey<String>('m23_caption_std_${s.id}'),
                        icon: Icons.closed_caption_rounded,
                        label: s.label,
                        active: _standard == s,
                        onTap: () {
                          _standard = s;
                          _refresh();
                        },
                      ),
                    ),
                  );
                }),
                Semantics(
                  label: '$action auto-fix toggle',
                  button: true,
                  toggled: _autoFix,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: const ValueKey<String>('m23_caption_autofix_toggle'),
                      icon: Icons.auto_fix_high_rounded,
                      label: _autoFix ? 'Auto-Fix' : 'Audit Only',
                      active: _autoFix,
                      onTap: () {
                        _autoFix = !_autoFix;
                        _refresh();
                      },
                    ),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 6),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m23_caption_status'),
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
