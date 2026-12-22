// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// CIE gamut target presets for 3D `.cube` LUT validation.
enum CieGamutTarget {
  rec709('rec709', 'Rec.709'),
  displayP3('p3', 'Display P3'),
  rec2020('rec2020', 'Rec.2020');

  const CieGamutTarget(this.id, this.label);
  final String id;
  final String label;
}

/// Snapshot from live Rust 3D `.cube` LUT & CIE Scope FFI or Offline fallback.
class LutCubeCieUiSnapshot {
  const LutCubeCieUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.lutSize,
    required this.wgslValidated,
    required this.gamutViolations,
    required this.xyNonzeroBins,
    required this.uvNonzeroBins,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final int lutSize;
  final bool wgslValidated;
  final int gamutViolations;
  final int xyNonzeroBins;
  final int uvNonzeroBins;
  final String statusLine;
}

/// Invokes `validateLutCubeCie` on live Rust FFI or falls back offline.
LutCubeCieUiSnapshot probeLutCubeCieFfi({
  required CapStudioEngineService? engineService,
  required CieGamutTarget gamut,
  required int lutSize,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return LutCubeCieUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      lutSize: lutSize,
      wgslValidated: false,
      gamutViolations: 0,
      xyNonzeroBins: 0,
      uvNonzeroBins: 0,
      statusLine: 'Offline Fallback · ${gamut.label} · $lutSize³',
    );
  }
  try {
    final LutCubeCieFfiResult res =
        engineService.validateLutCubeCie(<String, Object?>{
      'gamut': gamut.id,
      'lut_size': lutSize,
    });
    if (!res.ok) {
      return LutCubeCieUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        lutSize: 0,
        wgslValidated: false,
        gamutViolations: 0,
        xyNonzeroBins: 0,
        uvNonzeroBins: 0,
        statusLine: 'Error: ${res.error ?? 'LUT/CIE FFI failed'}',
      );
    }
    return LutCubeCieUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      lutSize: res.lutSize,
      wgslValidated: res.wgslValidated,
      gamutViolations: res.gamutViolations,
      xyNonzeroBins: res.xyNonzeroBins,
      uvNonzeroBins: res.uvNonzeroBins,
      statusLine:
          '● Rust FFI · ${res.lutSize}³ · xy:${res.xyNonzeroBins} uv:${res.uvNonzeroBins}',
    );
  } catch (e) {
    return LutCubeCieUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      lutSize: 0,
      wgslValidated: false,
      gamutViolations: 0,
      xyNonzeroBins: 0,
      uvNonzeroBins: 0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass 3D `.cube` LUT & CIE Scope card wired to M23.6 Rust FFI.
class LutCubeCieCard extends StatefulWidget {
  const LutCubeCieCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<LutCubeCieCard> createState() => _LutCubeCieCardState();
}

class _LutCubeCieCardState extends State<LutCubeCieCard> {
  CieGamutTarget _gamut = CieGamutTarget.rec709;
  int _lutSize = 33;
  late LutCubeCieUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  LutCubeCieUiSnapshot _compute() => probeLutCubeCieFfi(
        engineService: widget.engineService,
        gamut: _gamut,
        lutSize: _lutSize,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final String title = l10n.t('m23_lut_cie_title');
    final String action = l10n.t('m23_lut_cie_action');
    return Semantics(
      label:
          '$title, ${_gamut.label}, $_lutSize cube, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m23_lut_cube_cie_card'),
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
                  key: const ValueKey<String>('m23_lut_cie_backend_badge'),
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
                ...CieGamutTarget.values.map((CieGamutTarget g) {
                  return Semantics(
                    label: '$action ${g.label}',
                    button: true,
                    selected: _gamut == g,
                    child: FittedBox(
                      fit: BoxFit.scaleDown,
                      child: StudioGlassActionChip(
                        key: ValueKey<String>('m23_lut_gamut_${g.id}'),
                        icon: Icons.color_lens_rounded,
                        label: g.label,
                        active: _gamut == g,
                        onTap: () {
                          _gamut = g;
                          _refresh();
                        },
                      ),
                    ),
                  );
                }),
                Semantics(
                  label: '$action cube size toggle',
                  button: true,
                  toggled: _lutSize == 33,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: const ValueKey<String>('m23_lut_size_toggle'),
                      icon: Icons.grid_on_rounded,
                      label: '$_lutSize³',
                      active: _lutSize == 33,
                      onTap: () {
                        _lutSize = _lutSize == 33 ? 17 : 33;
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
              key: const ValueKey<String>('m23_lut_cie_status'),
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
