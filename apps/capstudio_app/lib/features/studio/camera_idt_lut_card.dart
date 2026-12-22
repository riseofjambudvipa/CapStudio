// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';

/// Camera log IDT profiles matching Rust `CameraLogProfile` (`snake_case`).
enum CameraLogProfileOption {
  sonySLog3('sony_s_log3', 'S-Log3'),
  arriLogC4('arri_log_c4', 'LogC4'),
  panasonicVLog('panasonic_v_log', 'V-Log'),
  linear('linear', 'Linear');

  const CameraLogProfileOption(this.id, this.label);

  final String id;
  final String label;
}

const String _kIdentityCube3d =
    'LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n';

/// Telemetry snapshot from live Rust Camera IDT/LUT FFI or Offline fallback.
class CameraIdtLutUiSnapshot {
  const CameraIdtLutUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.wgslValidated,
    required this.has3dLut,
    required this.meanLuma,
    required this.outputRgbaLen,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final bool wgslValidated;
  final bool has3dLut;
  final double meanLuma;
  final int outputRgbaLen;
  final String statusLine;
}

/// Invokes `previewCameraIdtLut` on live Rust FFI or falls back cleanly offline.
CameraIdtLutUiSnapshot probeCameraIdtLutFfi({
  required CapStudioEngineService? engineService,
  required CameraLogProfileOption profile,
  required double exposureEv,
  required double lutStrength,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return CameraIdtLutUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      wgslValidated: false,
      has3dLut: lutStrength > 0.0,
      meanLuma: 0.45,
      outputRgbaLen: 0,
      statusLine:
          'Offline Fallback · ${profile.label} · LUT ${(lutStrength * 100).round()}%',
    );
  }
  try {
    final CameraIdtLutPreviewResult res =
        engineService.previewCameraIdtLut(<String, Object?>{
      'width': 16,
      'height': 16,
      'use_test_pattern': true,
      'log_profile': profile.id,
      'exposure_ev': exposureEv,
      'intensity': lutStrength.clamp(0.0, 1.0),
      if (lutStrength > 0.0) 'cube_lut_3d_text': _kIdentityCube3d,
    });
    if (!res.ok) {
      return CameraIdtLutUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        wgslValidated: false,
        has3dLut: false,
        meanLuma: 0.0,
        outputRgbaLen: 0,
        statusLine: 'Error: ${res.error ?? 'Camera IDT/LUT FFI failed'}',
      );
    }
    return CameraIdtLutUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      wgslValidated: res.wgslValidated,
      has3dLut: res.has3dLut,
      meanLuma: res.meanLuma,
      outputRgbaLen: res.outputRgbaLen,
      statusLine:
          '● Rust FFI · ${profile.label} · luma ${res.meanLuma.toStringAsFixed(2)}',
    );
  } catch (e) {
    return CameraIdtLutUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      wgslValidated: false,
      has3dLut: false,
      meanLuma: 0.0,
      outputRgbaLen: 0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Camera Log IDT + 3D Tetrahedral LUT card wired to M20 Rust FFI.
class CameraIdtLutCard extends StatefulWidget {
  const CameraIdtLutCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<CameraIdtLutCard> createState() => _CameraIdtLutCardState();
}

class _CameraIdtLutCardState extends State<CameraIdtLutCard> {
  CameraLogProfileOption _profile = CameraLogProfileOption.sonySLog3;
  double _exposureEv = 0.0;
  double _lutStrength = 0.85;
  late CameraIdtLutUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  CameraIdtLutUiSnapshot _compute() => probeCameraIdtLutFfi(
        engineService: widget.engineService,
        profile: _profile,
        exposureEv: _exposureEv,
        lutStrength: _lutStrength,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    return Semantics(
      label:
          'Camera IDT and 3D LUT controls, ${_profile.label}, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m20_camera_idt_lut_card'),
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
                  'Camera IDT & 3D LUT',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: StudioTokens.textPrimary,
                    fontSize: 11.5,
                    fontWeight: FontWeight.w700,
                  ),
                ),
                Wrap(
                  spacing: 4,
                  runSpacing: 4,
                  children: <Widget>[
                    StudioBadgePill(
                      key: const ValueKey<String>('m20_idt_wgsl_badge'),
                      label: _snap.wgslValidated ? 'WGSL OK' : 'WGSL Idle',
                      accent: _snap.wgslValidated
                          ? StudioTokens.accentCyan
                          : StudioTokens.textMuted,
                    ),
                    StudioBadgePill(
                      key: const ValueKey<String>('m20_idt_backend_badge'),
                      label: _snap.usedNativeFfi
                          ? 'Live Rust FFI'
                          : 'Offline Fallback',
                      accent: _snap.ok
                          ? StudioTokens.accentMint
                          : StudioTokens.accentAmber,
                    ),
                  ],
                ),
              ],
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: CameraLogProfileOption.values.map((CameraLogProfileOption p) {
                return Semantics(
                  label: 'Select camera log profile ${p.label}',
                  button: true,
                  selected: _profile == p,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: ValueKey<String>('m20_idt_profile_${p.id}'),
                      icon: Icons.camera_enhance_outlined,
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
            _slider(
              '3D LUT Strength',
              '${(_lutStrength * 100).round()}%',
              'm20_idt_lut_strength_slider',
              _lutStrength,
              0.0,
              1.0,
              (double v) {
                _lutStrength = v;
                _refresh();
              },
            ),
            _slider(
              'Exposure Trim',
              '${_exposureEv >= 0 ? '+' : ''}${_exposureEv.toStringAsFixed(1)} EV',
              'm20_idt_exposure_slider',
              _exposureEv,
              -3.0,
              3.0,
              (double v) {
                _exposureEv = v;
                _refresh();
              },
            ),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m20_idt_status'),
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
        slider: true,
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
                    style: const TextStyle(
                      color: StudioTokens.textSecondary,
                      fontSize: 10,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                ),
                const SizedBox(width: 6),
                Text(
                  val,
                  style: const TextStyle(
                    color: StudioTokens.accentCyan,
                    fontSize: 10,
                    fontWeight: FontWeight.w700,
                  ),
                ),
              ],
            ),
            Slider(
              key: ValueKey<String>(keyId),
              value: value,
              min: min,
              max: max,
              onChanged: onChanged,
            ),
          ],
        ),
      );
}
