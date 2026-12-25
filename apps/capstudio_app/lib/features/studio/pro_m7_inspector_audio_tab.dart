// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import 'ambisonics_foa_card.dart';
import 'audio_reactive_fft_card.dart';
import 'beat_sync_montage_card.dart';
import 'caption_compliance_card.dart';
import 'm24_pro_cards.dart';
import '../editor/widgets/m26_pro_cards.dart';
import 'm25_pro_cards.dart';
import 'm27_pro_cards.dart';
import 'dynamic_eq_isolate_card.dart';
import 'loudness_compliance_card.dart';
import 'multiband_dynamics_card.dart';
import 'parametric_eq_deesser_card.dart';
import 'pro_m7_ffi_adapter.dart';
import 'pro_m7_inspector_helpers.dart';
import 'spatial_binaural_card.dart';

/// Builds the Audio tab content including the M19 `MultibandDynamicsCard`.
Widget buildProM7AudioTab(
  BuildContext context, {
  required bool micro,
  required int lufsTarget,
  required double duckingDb,
  required ProM7AudioTelemetry audioTelemetry,
  required CapStudioEngineService? engineService,
  required ValueChanged<int> onLufsSelected,
  required ValueChanged<double> onDuckingChanged,
}) {
  final double meterFill = ((lufsTarget + 30.0) / 20.0).clamp(0.15, 0.95);
  return Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: <Widget>[
      buildProM7Header('EBU R128 Loudness', '2-Pass Master'),
      const SizedBox(height: 8),
      Wrap(
        spacing: 6,
        runSpacing: 6,
        children: const <int>[-14, -16, -23].map((int lufs) {
          return buildProM7FitChip(
            key: ValueKey<String>('m7_lufs_${lufs.abs()}'),
            icon: Icons.volume_up_rounded,
            label: '$lufs LUFS',
            active: lufsTarget == lufs,
            accent: StudioTokens.accentMint,
            onTap: () => onLufsSelected(lufs),
          );
        }).toList(growable: false),
      ),
      const SizedBox(height: 8),
      const Wrap(
        spacing: 6,
        runSpacing: 6,
        children: <Widget>[
          StudioBadgePill(
            key: ValueKey<String>('m7_brickwall_ceiling_badge'),
            label: '-1.0 dBTP Brickwall',
            accent: StudioTokens.accentAmber,
            icon: Icons.shield_outlined,
          ),
          StudioBadgePill(
            label: '2.2 kHz Voice Carve',
            accent: StudioTokens.accentCyan,
            icon: Icons.record_voice_over_outlined,
          ),
        ],
      ),
      const SizedBox(height: 10),
      StudioGlassPanel(
        radius: 12,
        padding: const EdgeInsets.all(10),
        blurSigma: 0,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Text(
              'Target $lufsTarget.0 LUFS · True Peak ≤ -1.0 dBTP',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: const TextStyle(
                color: StudioTokens.textSecondary,
                fontSize: 10.5,
                fontWeight: FontWeight.w600,
              ),
            ),
            const SizedBox(height: 6),
            ClipRRect(
              borderRadius: BorderRadius.circular(999),
              child: SizedBox(
                height: micro ? 6 : 8,
                child: LinearProgressIndicator(
                  value: meterFill,
                  backgroundColor: Colors.white.withValues(alpha: 0.08),
                  valueColor: const AlwaysStoppedAnimation<Color>(StudioTokens.accentMint),
                ),
              ),
            ),
          ],
        ),
      ),
      const SizedBox(height: 10),
      buildProM7Slider(
        context,
        label: 'Sidechain Ducking',
        valueText: '${duckingDb.toStringAsFixed(0)} dB',
        key: const ValueKey<String>('m7_ducking_depth_slider'),
        value: duckingDb,
        min: -24.0,
        max: 0.0,
        onChanged: onDuckingChanged,
      ),
      buildProM7FfiLine(
        const ValueKey<String>('m7_audio_ffi_status'),
        audioTelemetry.statusLabel,
        audioTelemetry.usedNativeFfi,
      ),
      const SizedBox(height: 10),
      BeatSyncMontageCard(engineService: engineService),
      const SizedBox(height: 10),
      ParametricEqDeesserCard(engineService: engineService),
      const SizedBox(height: 10),
      MultibandDynamicsCard(engineService: engineService),
      const SizedBox(height: 10),
      SpatialBinauralCard(engineService: engineService),
      const SizedBox(height: 10),
      LoudnessComplianceCard(engineService: engineService),
      const SizedBox(height: 10),
      AudioReactiveFftCard(engineService: engineService),
      const SizedBox(height: 10),
      AmbisonicsFoaCard(engineService: engineService),
      const SizedBox(height: 10),
      DynamicEqIsolateCard(engineService: engineService),
      const SizedBox(height: 10),
      CaptionComplianceCard(engineService: engineService),
      const SizedBox(height: 10),
      PhaseVocoderStretchCard(engineService: engineService),
      const SizedBox(height: 10),
      BwfIxmlMetaCard(engineService: engineService),
      const SizedBox(height: 10),
      FdnReverbCard(engineService: engineService),
      const SizedBox(height: 10),
      AleDailiesCard(engineService: engineService),
      const SizedBox(height: 10),
      M26AudioRestoreCard(engineService: engineService),
      const SizedBox(height: 10),
      M26TempoMapCard(engineService: engineService),
      const SizedBox(height: 10),
      TruePeakLimiterCard(engineService: engineService),
      const SizedBox(height: 10),
      AdmBwfValidateCard(engineService: engineService),
    ],
  );
}
