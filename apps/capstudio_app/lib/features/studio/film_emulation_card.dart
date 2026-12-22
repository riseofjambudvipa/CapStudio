// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';

/// Film emulation stock presets routed to `capstudio_film_emulation_preview_json`.
enum FilmStockPreset {
  kodak2383('kodak_2383', 'Kodak 2383', 0.08, 0.45, 0.30, 0.90),
  portra400('portra_400', 'Portra 400', 0.05, 0.28, 0.18, 0.45),
  triX400('tri_x_400', 'Tri-X 400', 0.22, 0.15, 0.42, 0.30),
  cleanDigital('clean_digital', 'Clean', 0.0, 0.0, 0.0, 0.0);

  const FilmStockPreset(
    this.id,
    this.label,
    this.grain,
    this.halation,
    this.vignette,
    this.aberration,
  );

  final String id;
  final String label;
  final double grain;
  final double halation;
  final double vignette;
  final double aberration;
}

/// Telemetry snapshot from live Rust film emulation FFI or Offline fallback.
class FilmEmulationUiSnapshot {
  const FilmEmulationUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.wgslValidated,
    required this.meanLuma,
    required this.outputRgbaLen,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final bool wgslValidated;
  final double meanLuma;
  final int outputRgbaLen;
  final String statusLine;
}

/// Invokes `previewFilmEmulation` on live Rust FFI or falls back cleanly offline.
FilmEmulationUiSnapshot probeFilmEmulationFfi({
  required CapStudioEngineService? engineService,
  required FilmStockPreset preset,
  required double grainAmount,
  required double halationIntensity,
  required double vignetteStrength,
  required double chromaticAberrationPx,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return FilmEmulationUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      wgslValidated: false,
      meanLuma: 0.48,
      outputRgbaLen: 0,
      statusLine: 'Offline Fallback · ${preset.label} · grain ${(grainAmount * 100).round()}%',
    );
  }
  try {
    final FilmEmulationPreviewResult res = engineService.previewFilmEmulation(<String, Object?>{
      'width': 16,
      'height': 16,
      'use_test_pattern': true,
      'uniforms': <String, Object?>{
        'halation_threshold': 0.72,
        'halation_intensity': halationIntensity,
        'halation_radius_px': 4.0,
        'grain_amount': grainAmount,
        'grain_size': 1.2,
        'grain_seed': 1337,
        'vignette_strength': vignetteStrength,
        'vignette_roundness': 1.0,
        'vignette_feather': 0.55,
        'chromatic_aberration_px': chromaticAberrationPx,
      },
    });
    if (!res.ok) {
      return FilmEmulationUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        wgslValidated: false,
        meanLuma: 0.0,
        outputRgbaLen: 0,
        statusLine: 'Error: ${res.error ?? 'Film emulation FFI failed'}',
      );
    }
    return FilmEmulationUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      wgslValidated: res.wgslValidated,
      meanLuma: res.meanLuma,
      outputRgbaLen: res.outputRgbaLen,
      statusLine:
          '● Rust FFI · ${res.wgslValidated ? 'WGSL OK' : 'WGSL Err'} · luma ${res.meanLuma.toStringAsFixed(2)}',
    );
  } catch (e) {
    return FilmEmulationUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      wgslValidated: false,
      meanLuma: 0.0,
      outputRgbaLen: 0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Film Emulation card wired to M19 Rust FFI.
class FilmEmulationCard extends StatefulWidget {
  const FilmEmulationCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<FilmEmulationCard> createState() => _FilmEmulationCardState();
}

class _FilmEmulationCardState extends State<FilmEmulationCard> {
  FilmStockPreset _preset = FilmStockPreset.kodak2383;
  double _grain = FilmStockPreset.kodak2383.grain;
  double _halation = FilmStockPreset.kodak2383.halation;
  double _vignette = FilmStockPreset.kodak2383.vignette;
  double _aberration = FilmStockPreset.kodak2383.aberration;
  late FilmEmulationUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  FilmEmulationUiSnapshot _compute() => probeFilmEmulationFfi(
        engineService: widget.engineService,
        preset: _preset,
        grainAmount: _grain,
        halationIntensity: _halation,
        vignetteStrength: _vignette,
        chromaticAberrationPx: _aberration,
      );

  void _refresh() => setState(() => _snap = _compute());

  void _applyPreset(FilmStockPreset p) {
    _preset = p;
    _grain = p.grain;
    _halation = p.halation;
    _vignette = p.vignette;
    _aberration = p.aberration;
    _refresh();
  }

  @override
  Widget build(BuildContext context) {
    return Semantics(
      label: 'Film Emulation controls, ${_preset.label} preset, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m19_film_emulation_card'),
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
                const Text(
                  'Film Emulation',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: StudioTokens.textPrimary, fontSize: 11.5, fontWeight: FontWeight.w700),
                ),
                Wrap(
                  spacing: 4,
                  runSpacing: 4,
                  children: <Widget>[
                    StudioBadgePill(
                      key: const ValueKey<String>('m19_film_wgsl_badge'),
                      label: _snap.wgslValidated ? 'WGSL Valid' : 'WGSL Idle',
                      accent: _snap.wgslValidated ? StudioTokens.accentCyan : StudioTokens.textMuted,
                    ),
                    StudioBadgePill(
                      key: const ValueKey<String>('m19_film_backend_badge'),
                      label: _snap.usedNativeFfi ? 'Live Rust FFI' : 'Offline Fallback',
                      accent: _snap.ok ? StudioTokens.accentMint : StudioTokens.accentAmber,
                    ),
                  ],
                ),
              ],
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: FilmStockPreset.values.map((FilmStockPreset p) {
                return FittedBox(
                  fit: BoxFit.scaleDown,
                  child: StudioGlassActionChip(
                    key: ValueKey<String>('m19_film_preset_${p.id}'),
                    icon: Icons.movie_filter_rounded,
                    label: p.label,
                    active: _preset == p,
                    onTap: () => _applyPreset(p),
                  ),
                );
              }).toList(growable: false),
            ),
            const SizedBox(height: 6),
            _slider('Grain', '${(_grain * 100).round()}%', 'm19_film_grain_slider', _grain, 0.0, 1.0, (double v) {
              _grain = v;
              _refresh();
            }),
            _slider('Halation', _halation.toStringAsFixed(2), 'm19_film_halation_slider', _halation, 0.0, 2.0, (double v) {
              _halation = v;
              _refresh();
            }),
            _slider('Vignette', '${(_vignette * 100).round()}%', 'm19_film_vignette_slider', _vignette, 0.0, 1.0, (double v) {
              _vignette = v;
              _refresh();
            }),
            _slider('Chromatic Ab.', '${_aberration.toStringAsFixed(1)}px', 'm19_film_aberration_slider', _aberration, 0.0, 8.0, (double v) {
              _aberration = v;
              _refresh();
            }),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m19_film_status'),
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

  Widget _slider(
    String label,
    String val,
    String keyId,
    double value,
    double min,
    double max,
    ValueChanged<double> onChanged,
  ) =>
      Semantics(
        label: '$label $val',
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Row(
              children: <Widget>[
                Expanded(
                  child: Text(
                    label,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 10, fontWeight: FontWeight.w600),
                  ),
                ),
                const SizedBox(width: 6),
                Text(val, style: const TextStyle(color: StudioTokens.accentCyan, fontSize: 10, fontWeight: FontWeight.w700)),
              ],
            ),
            Slider(key: ValueKey<String>(keyId), value: value, min: min, max: max, onChanged: onChanged),
          ],
        ),
      );
}
