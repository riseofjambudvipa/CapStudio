// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import 'm24_visual_cards.dart';
import '../editor/widgets/m26_visual_cards.dart';
import 'm25_visual_cards.dart';
import 'm27_visual_cards.dart';
import 'asc_cdl_rgc_card.dart';
import 'assist_overlay_card.dart';
import 'camera_idt_lut_card.dart';
import 'chroma_key_card.dart';
import 'color_match_card.dart';
import 'film_emulation_card.dart';
import 'hsl_power_window_card.dart';
import 'lut_cube_cie_card.dart';
import 'optical_flow_slowmo_card.dart';
import 'parallax_25d_card.dart';
import 'planar_homography_card.dart';
import 'pro_m7_ffi_adapter.dart';
import 'pro_m7_hdr_card.dart';
import 'pro_m7_inspector_helpers.dart';
import 'video_scopes_card.dart';

/// 3D LUT preset metadata for the LUT & FX tab.
class ProM7LutPreset {
  const ProM7LutPreset(this.id, this.title, this.gridSize, this.swatch);
  final String id;
  final String title;
  final int gridSize;
  final List<Color> swatch;
  int get vramKiB => (gridSize * gridSize * gridSize * 8 + 1023) ~/ 1024;
}

/// WGSL GPU transition preset metadata for the LUT & FX tab.
class ProM7TxItem {
  const ProM7TxItem(this.id, this.name, this.detail, this.icon);
  final String id;
  final String name;
  final String detail;
  final IconData icon;
}

/// Built-in 3D LUT presets.
const List<ProM7LutPreset> kProM7Luts = <ProM7LutPreset>[
  ProM7LutPreset('identity', 'Neutral Rec.709', 33, <Color>[Color(0xFF64748B), Color(0xFF94A3B8)]),
  ProM7LutPreset('cinema_warm', 'Cinema Warm', 33, <Color>[Color(0xFFF59E0B), Color(0xFFEA580C)]),
  ProM7LutPreset('teal_orange', 'Teal & Orange', 33, <Color>[Color(0xFF06B6D4), Color(0xFFF97316)]),
  ProM7LutPreset('noir_matte', 'Noir Matte', 17, <Color>[Color(0xFF334155), Color(0xFF6366F1)]),
];

/// Built-in linear-light WGSL transitions.
const List<ProM7TxItem> kProM7Tx = <ProM7TxItem>[
  ProM7TxItem('crossfade', 'Crossfade', 'Linear-light dissolve', Icons.blur_linear_rounded),
  ProM7TxItem('directional_wipe', 'Directional Wipe', 'Feathered 2D sweep', Icons.view_carousel_outlined),
  ProM7TxItem('zoom_blur', 'Zoom Blur', 'Radial motion pull', Icons.zoom_in_map_rounded),
  ProM7TxItem('whip_pan', 'Whip Pan', 'High-speed smear', Icons.fast_forward_rounded),
];

/// Builds the LUT & FX tab content including M19 `FilmEmulationCard` and `AssistOverlayCard`.
Widget buildProM7LutFxTab(
  BuildContext context, {
  required bool micro,
  required int lutIdx,
  required double lutIntensity,
  required String txId,
  required ProM7LutFxTelemetry lutFxTelemetry,
  required CapStudioEngineService? engineService,
  required ValueChanged<int> onLutSelected,
  required ValueChanged<double> onLutIntensityChanged,
  required ValueChanged<String> onTxSelected,
}) {
  final ProM7LutPreset lut = kProM7Luts[lutIdx];
  return Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: <Widget>[
      buildProM7Header('3D .cube LUT', '${lut.gridSize}³ · ${lut.vramKiB} KiB'),
      const SizedBox(height: 8),
      Wrap(
        spacing: 6,
        runSpacing: 6,
        children: List<Widget>.generate(kProM7Luts.length, (int idx) {
          final StudioGlassTheme glass = StudioGlassTheme.of(context);
          final Color cyanInk = adaptiveAccentInk(context, StudioTokens.accentCyan);
          final ProM7LutPreset item = kProM7Luts[idx];
          final bool active = idx == lutIdx;
          return InkWell(
            key: ValueKey<String>('m7_lut_preset_${item.id}'),
            onTap: () => onLutSelected(idx),
            borderRadius: BorderRadius.circular(12),
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
              decoration: BoxDecoration(
                color: active ? cyanInk.withValues(alpha: 0.16) : glass.elevatedSurface,
                borderRadius: BorderRadius.circular(12),
                border: Border.all(
                  color: active ? cyanInk.withValues(alpha: 0.65) : glass.borderGlass,
                ),
              ),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                children: <Widget>[
                  Container(
                    width: 12,
                    height: 12,
                    decoration: BoxDecoration(shape: BoxShape.circle, gradient: LinearGradient(colors: item.swatch)),
                  ),
                  const SizedBox(width: 6),
                  Flexible(
                    child: Text(
                      item.title,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: active ? glass.textPrimary : glass.textSecondary,
                        fontSize: 10.5,
                        fontWeight: FontWeight.w600,
                      ),
                    ),
                  ),
                ],
              ),
            ),
          );
        }),
      ),
      const SizedBox(height: 8),
      buildProM7Slider(
        context,
        label: 'LUT Intensity',
        valueText: '${(lutIntensity * 100).round()}%',
        key: const ValueKey<String>('m7_lut_intensity_slider'),
        value: lutIntensity,
        min: 0.0,
        max: 1.0,
        onChanged: onLutIntensityChanged,
      ),
      const SizedBox(height: 10),
      buildProM7Header('WGSL GPU Transitions', 'Linear-Light'),
      const SizedBox(height: 8),
      Wrap(
        spacing: 6,
        runSpacing: 6,
        children: kProM7Tx.map((ProM7TxItem tx) {
          final bool active = tx.id == txId;
          return SizedBox(
            width: micro ? 96 : 138,
            child: InkWell(
              key: ValueKey<String>('m7_tx_${tx.id}'),
              onTap: () => onTxSelected(tx.id),
              borderRadius: BorderRadius.circular(12),
              child: StudioGlassPanel(
                radius: 12,
                padding: const EdgeInsets.all(8),
                blurSigma: 0,
                borderColor: active ? adaptiveAccentInk(context, StudioTokens.accentCyan) : StudioGlassTheme.of(context).borderGlass,
                color: active ? StudioTokens.accentIndigo.withValues(alpha: 0.18) : StudioGlassTheme.of(context).elevatedSurface,
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: <Widget>[
                    Icon(tx.icon, size: 15, color: active ? adaptiveAccentInk(context, StudioTokens.accentCyan) : StudioGlassTheme.of(context).textMuted),
                    const SizedBox(height: 4),
                    Text(
                      tx.name,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(color: StudioGlassTheme.of(context).textPrimary, fontSize: 11, fontWeight: FontWeight.w600),
                    ),
                    Text(
                      tx.detail,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(color: StudioGlassTheme.of(context).textMuted, fontSize: 9.5),
                    ),
                  ],
                ),
              ),
            ),
          );
        }).toList(growable: false),
      ),
      const SizedBox(height: 6),
      buildProM7FfiLine(
        const ValueKey<String>('m7_lutfx_ffi_status'),
        lutFxTelemetry.statusLabel,
        lutFxTelemetry.usedNativeFfi,
      ),
      const SizedBox(height: 10),
      ProM7HdrCard(engineService: engineService),
      const SizedBox(height: 10),
      FilmEmulationCard(engineService: engineService),
      const SizedBox(height: 10),
      AssistOverlayCard(engineService: engineService),
      const SizedBox(height: 10),
      VideoScopesCard(engineService: engineService),
      const SizedBox(height: 10),
      ChromaKeyCard(engineService: engineService),
      const SizedBox(height: 10),
      ColorMatchCard(engineService: engineService),
      const SizedBox(height: 10),
      HslPowerWindowCard(engineService: engineService),
      const SizedBox(height: 10),
      CameraIdtLutCard(engineService: engineService),
      const SizedBox(height: 10),
      Parallax25DCard(engineService: engineService),
      const SizedBox(height: 10),
      OpticalFlowSlowMoCard(engineService: engineService),
      const SizedBox(height: 10),
      AscCdlRgcCard(engineService: engineService),
      const SizedBox(height: 10),
      PlanarHomographyCard(engineService: engineService),
      const SizedBox(height: 10),
      LutCubeCieCard(engineService: engineService),
      const SizedBox(height: 10),
      GuidedMatteRefineCard(engineService: engineService),
      const SizedBox(height: 10),
      HueCurvesGradeCard(engineService: engineService),
      const SizedBox(height: 10),
      RotoBezierMaskCard(engineService: engineService),
      const SizedBox(height: 10),
      M26ColorWheelsCard(engineService: engineService),
      const SizedBox(height: 10),
      M26TeleaInpaintCard(engineService: engineService),
      const SizedBox(height: 10),
      AnamorphicGlowBlurCard(engineService: engineService),
      const SizedBox(height: 10),
      KalmanBoxTrackCard(engineService: engineService),
    ],
  );
}
