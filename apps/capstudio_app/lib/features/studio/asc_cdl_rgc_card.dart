// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// ACES Reference Gamut Compression direction modes.
enum RgcDirectionOption {
  compress('compress', 'Compress'),
  inverse('inverse', 'Inverse');

  const RgcDirectionOption(this.id, this.label);
  final String id;
  final String label;
}

/// Snapshot from live Rust ASC CDL + RGC FFI or Offline fallback.
class AscCdlRgcUiSnapshot {
  const AscCdlRgcUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.wgslValidated,
    required this.compressedPixels,
    required this.maxChannelOut,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final bool wgslValidated;
  final int compressedPixels;
  final double maxChannelOut;
  final String statusLine;
}

/// Invokes `applyAscCdlRgc` on live Rust FFI or falls back cleanly offline.
AscCdlRgcUiSnapshot probeAscCdlRgcFfi({
  required CapStudioEngineService? engineService,
  required bool rgcEnabled,
  required RgcDirectionOption direction,
  required double saturation,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    final String mode = rgcEnabled ? direction.label : 'Bypass';
    return AscCdlRgcUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      wgslValidated: false,
      compressedPixels: 0,
      maxChannelOut: 0.0,
      statusLine:
          'Offline Fallback · $mode · sat ${saturation.toStringAsFixed(2)}',
    );
  }
  try {
    final AscCdlRgcFfiResult res =
        engineService.applyAscCdlRgc(<String, Object?>{
      'width': 16,
      'height': 16,
      'slope': <double>[1.05, 1.0, 0.96],
      'offset': <double>[0.0, 0.0, 0.0],
      'power': <double>[1.0, 1.0, 1.0],
      'saturation': saturation.clamp(0.0, 2.0),
      'rgc_enabled': rgcEnabled,
      'rgc_direction': direction.id,
    });
    if (!res.ok) {
      return AscCdlRgcUiSnapshot(usedNativeFfi: true, ok: false, wgslValidated: false, compressedPixels: 0, maxChannelOut: 0.0, statusLine: 'Error: ${res.error ?? 'ASC CDL FFI failed'}');
    }
    return AscCdlRgcUiSnapshot(usedNativeFfi: true, ok: true, wgslValidated: res.wgslValidated, compressedPixels: res.compressedPixels, maxChannelOut: res.maxChannelOut, statusLine: '● Rust FFI · ${direction.label} · max ${res.maxChannelOut.toStringAsFixed(2)}');
  } catch (e) {
    return AscCdlRgcUiSnapshot(usedNativeFfi: true, ok: false, wgslValidated: false, compressedPixels: 0, maxChannelOut: 0.0, statusLine: 'Error: $e');
  }
}

/// Liquid Glass ASC CDL & ACES RGC card wired to M22.6 Rust FFI.
class AscCdlRgcCard extends StatefulWidget {
  const AscCdlRgcCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<AscCdlRgcCard> createState() => _AscCdlRgcCardState();
}

class _AscCdlRgcCardState extends State<AscCdlRgcCard> {
  bool _rgcEnabled = true;
  RgcDirectionOption _direction = RgcDirectionOption.compress;
  double _saturation = 1.0;
  late AscCdlRgcUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  AscCdlRgcUiSnapshot _compute() => probeAscCdlRgcFfi(
        engineService: widget.engineService,
        rgcEnabled: _rgcEnabled,
        direction: _direction,
        saturation: _saturation,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final String title = l10n.t('m22_cdl_title');
    final String action = l10n.t('m22_cdl_action');
    return Semantics(
      label:
          '$title, ${_rgcEnabled ? _direction.label : "Bypass"}, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m22_asc_cdl_rgc_card'),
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
                  key: const ValueKey<String>('m22_cdl_backend_badge'),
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
                  label: '$action RGC toggle',
                  button: true,
                  toggled: _rgcEnabled,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: const ValueKey<String>('m22_cdl_rgc_toggle'),
                      icon: Icons.gradient_rounded,
                      label: _rgcEnabled ? 'RGC On' : 'Bypass',
                      active: _rgcEnabled,
                      onTap: () {
                        _rgcEnabled = !_rgcEnabled;
                        _refresh();
                      },
                    ),
                  ),
                ),
                ...RgcDirectionOption.values.map((RgcDirectionOption d) {
                  return Semantics(
                    label: '$action ${d.label}',
                    button: true,
                    selected: _direction == d,
                    child: FittedBox(
                      fit: BoxFit.scaleDown,
                      child: StudioGlassActionChip(
                        key: ValueKey<String>('m22_cdl_dir_${d.id}'),
                        icon: Icons.tune_rounded,
                        label: d.label,
                        active: _direction == d,
                        onTap: () {
                          _direction = d;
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
              label: 'Saturation ${_saturation.toStringAsFixed(2)}',
              slider: true,
              child: Slider(
                key: const ValueKey<String>('m22_cdl_sat_slider'),
                value: _saturation,
                min: 0.0,
                max: 2.0,
                onChanged: (double v) {
                  _saturation = v;
                  _refresh();
                },
              ),
            ),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m22_cdl_status'),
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
