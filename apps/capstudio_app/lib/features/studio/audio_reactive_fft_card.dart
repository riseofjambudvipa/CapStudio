// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// Audio-reactive FFT target band selectors.
enum FftBandOption {
  bass('bass', 'Bass'),
  mid('mid', 'Mid'),
  high('high', 'High');

  const FftBandOption(this.id, this.label);
  final String id;
  final String label;
}

/// Snapshot from live Rust Audio-Reactive FFT FFI or Offline fallback.
class AudioReactiveFftUiSnapshot {
  const AudioReactiveFftUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.bassEnergy,
    required this.midEnergy,
    required this.highEnergy,
    required this.peakHz,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final double bassEnergy;
  final double midEnergy;
  final double highEnergy;
  final double peakHz;
  final String statusLine;
}

/// Invokes `analyzeAudioReactiveFft` on live Rust FFI or falls back offline.
AudioReactiveFftUiSnapshot probeAudioReactiveFftFfi({
  required CapStudioEngineService? engineService,
  required FftBandOption band,
  required double smoothing,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return AudioReactiveFftUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      bassEnergy: 0.0,
      midEnergy: 0.0,
      highEnergy: 0.0,
      peakHz: 0.0,
      statusLine:
          'Offline Fallback · ${band.label} · smooth ${(smoothing * 100).round()}%',
    );
  }
  try {
    final AudioReactiveFftResult res =
        engineService.analyzeAudioReactiveFft(<String, Object?>{
      'fft_size': 1024,
      'target_band': band.id,
      'smoothing': smoothing.clamp(0.0, 0.99),
      'use_test_pattern': true,
    });
    if (!res.ok) {
      return AudioReactiveFftUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        bassEnergy: 0.0,
        midEnergy: 0.0,
        highEnergy: 0.0,
        peakHz: 0.0,
        statusLine: 'Error: ${res.error ?? 'Audio-reactive FFT FFI failed'}',
      );
    }
    return AudioReactiveFftUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      bassEnergy: res.bassEnergy,
      midEnergy: res.midEnergy,
      highEnergy: res.highEnergy,
      peakHz: res.peakHz,
      statusLine:
          '● Rust FFI · ${band.label} · peak ${res.peakHz.toStringAsFixed(0)} Hz',
    );
  } catch (e) {
    return AudioReactiveFftUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      bassEnergy: 0.0,
      midEnergy: 0.0,
      highEnergy: 0.0,
      peakHz: 0.0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Audio-Reactive FFT card wired to M21.6 Rust FFI.
class AudioReactiveFftCard extends StatefulWidget {
  const AudioReactiveFftCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<AudioReactiveFftCard> createState() => _AudioReactiveFftCardState();
}

class _AudioReactiveFftCardState extends State<AudioReactiveFftCard> {
  FftBandOption _band = FftBandOption.bass;
  double _smoothing = 0.65;
  late AudioReactiveFftUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  AudioReactiveFftUiSnapshot _compute() => probeAudioReactiveFftFfi(
        engineService: widget.engineService,
        band: _band,
        smoothing: _smoothing,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final String title = l10n.t('m21_fft_title');
    final String action = l10n.t('m21_fft_action');
    return Semantics(
      label:
          '$title, ${_band.label}, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m21_audio_reactive_fft_card'),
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
                  key: const ValueKey<String>('m21_fft_backend_badge'),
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
              children: FftBandOption.values.map((FftBandOption b) {
                return Semantics(
                  label: '$action ${b.label}',
                  button: true,
                  selected: _band == b,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: ValueKey<String>('m21_fft_band_${b.id}'),
                      icon: Icons.graphic_eq_rounded,
                      label: b.label,
                      active: _band == b,
                      onTap: () {
                        _band = b;
                        _refresh();
                      },
                    ),
                  ),
                );
              }).toList(growable: false),
            ),
            const SizedBox(height: 6),
            Semantics(
              label: 'Envelope smoothing ${(_smoothing * 100).round()}%',
              slider: true,
              child: Slider(
                key: const ValueKey<String>('m21_fft_smoothing_slider'),
                value: _smoothing,
                min: 0.0,
                max: 0.99,
                onChanged: (double v) {
                  _smoothing = v;
                  _refresh();
                },
              ),
            ),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m21_fft_status'),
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
