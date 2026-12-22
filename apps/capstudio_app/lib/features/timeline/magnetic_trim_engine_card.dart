// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// Magnetic timeline trim modes.
enum TrimModeOption {
  ripple('ripple', 'Ripple'),
  roll('roll', 'Roll'),
  slip('slip', 'Slip'),
  slide('slide', 'Slide');

  const TrimModeOption(this.id, this.label);
  final String id;
  final String label;
}

/// Snapshot from live Rust Magnetic Trim Engine FFI or Offline fallback.
class MagneticTrimUiSnapshot {
  const MagneticTrimUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.syncPreserved,
    required this.magneticSnapped,
    required this.deltaMs,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final bool syncPreserved;
  final bool magneticSnapped;
  final int deltaMs;
  final String statusLine;
}

/// Invokes `applyTimelineTrimOp` on live Rust FFI or falls back offline.
MagneticTrimUiSnapshot probeMagneticTrimEngineFfi({
  required CapStudioEngineService? engineService,
  required TrimModeOption mode,
  required bool magneticSnap,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return MagneticTrimUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      syncPreserved: true,
      magneticSnapped: magneticSnap,
      deltaMs: 0,
      statusLine:
          'Offline Fallback · ${mode.label} · ${magneticSnap ? "Snap On" : "Free"}',
    );
  }
  try {
    final TimelineTrimOpResult res =
        engineService.applyTimelineTrimOp(<String, Object?>{
      'mode': mode.id,
      'magnetic_snap': magneticSnap,
      'delta_ms': -250,
    });
    if (!res.ok) {
      return MagneticTrimUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        syncPreserved: false,
        magneticSnapped: false,
        deltaMs: 0,
        statusLine: 'Error: ${res.error ?? 'Timeline trim FFI failed'}',
      );
    }
    return MagneticTrimUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      syncPreserved: res.syncPreserved,
      magneticSnapped: res.magneticSnapped,
      deltaMs: res.deltaMs,
      statusLine: '● Rust FFI · ${mode.label} · Δ ${res.deltaMs} ms',
    );
  } catch (e) {
    return MagneticTrimUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      syncPreserved: false,
      magneticSnapped: false,
      deltaMs: 0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Magnetic Trim Engine card wired to M21.6 Rust FFI.
class MagneticTrimEngineCard extends StatefulWidget {
  const MagneticTrimEngineCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<MagneticTrimEngineCard> createState() => _MagneticTrimEngineCardState();
}

class _MagneticTrimEngineCardState extends State<MagneticTrimEngineCard> {
  TrimModeOption _mode = TrimModeOption.ripple;
  bool _magneticSnap = true;
  late MagneticTrimUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  MagneticTrimUiSnapshot _compute() => probeMagneticTrimEngineFfi(
        engineService: widget.engineService,
        mode: _mode,
        magneticSnap: _magneticSnap,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final String title = l10n.t('m21_trim_title');
    final String action = l10n.t('m21_trim_action');
    return Semantics(
      label:
          '$title, ${_mode.label}, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m21_magnetic_trim_card'),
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
                  key: const ValueKey<String>('m21_trim_backend_badge'),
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
              children: TrimModeOption.values.map((TrimModeOption m) {
                return Semantics(
                  label: '$action ${m.label}',
                  button: true,
                  selected: _mode == m,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: ValueKey<String>('m21_trim_mode_${m.id}'),
                      icon: Icons.content_cut_rounded,
                      label: m.label,
                      active: _mode == m,
                      onTap: () {
                        _mode = m;
                        _refresh();
                      },
                    ),
                  ),
                );
              }).toList(growable: false),
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: <Widget>[
                Semantics(
                  label: 'Toggle magnetic snap',
                  button: true,
                  selected: _magneticSnap,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: const ValueKey<String>('m21_trim_snap_toggle'),
                      icon: Icons.join_inner_rounded,
                      label: _magneticSnap ? 'Snap On' : 'Snap Off',
                      active: _magneticSnap,
                      onTap: () {
                        _magneticSnap = !_magneticSnap;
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
              key: const ValueKey<String>('m21_trim_status'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: _snap.ok ? StudioTokens.accentMint : StudioTokens.textMuted,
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
