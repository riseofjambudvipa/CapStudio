// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Milestone 7 Apple Liquid Glass Pro NLE & On-Device AI Inspector
// Module:      apps/capstudio_app/lib/features/studio/pro_m7_inspector.dart
// Purpose:     Tabbed Liquid Glass inspector for Keyframe Curves (Bézier /
//              Analytical Spring), 3D .cube LUTs & WGSL Transitions, EBU R128
//              Loudness + Sidechain Ducking, and 9:16 Smart Auto-Reframe.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <500 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:math' as math;
import 'package:material_ui/material_ui.dart';
import '../../core/theme/studio_glass.dart';

/// Four Milestone 7 Pro NLE & AI inspector sections.
enum ProM7Tab {
  curves('Curves', Icons.show_chart_rounded),
  lutFx('LUT & FX', Icons.palette_outlined),
  audio('Audio', Icons.graphic_eq_rounded),
  reframe('Reframe', Icons.crop_portrait_rounded);

  const ProM7Tab(this.label, this.icon);
  final String label;
  final IconData icon;
}

class _CurvePreset {
  const _CurvePreset(this.id, this.label, this.isSpring, {this.y1 = 0.1, this.y2 = 1.0, this.k = 180, this.c = 14});
  final String id, label;
  final bool isSpring;
  final double y1, y2, k, c;
}

class _LutPreset {
  const _LutPreset(this.id, this.title, this.gridSize, this.swatch);
  final String id, title;
  final int gridSize;
  final List<Color> swatch;
  int get vramKiB => (gridSize * gridSize * gridSize * 8 + 1023) ~/ 1024;
}

class _TxItem {
  const _TxItem(this.id, this.name, this.detail, this.icon);
  final String id, name, detail;
  final IconData icon;
}

const List<_CurvePreset> _kCurves = <_CurvePreset>[
  _CurvePreset('ease_out', 'Ease Out', false, y1: 1.0, y2: 1.0),
  _CurvePreset('ease_io', 'Ease In-Out', false, y1: 0.0, y2: 1.0),
  _CurvePreset('spring_snap', 'Snappy Spring', true, k: 260, c: 22),
  _CurvePreset('spring_bounce', 'Bouncy Spring', true, k: 180, c: 10),
];

const List<_LutPreset> _kLuts = <_LutPreset>[
  _LutPreset('identity', 'Neutral Rec.709', 33, <Color>[Color(0xFF64748B), Color(0xFF94A3B8)]),
  _LutPreset('cinema_warm', 'Cinema Warm', 33, <Color>[Color(0xFFF59E0B), Color(0xFFEA580C)]),
  _LutPreset('teal_orange', 'Teal & Orange', 33, <Color>[Color(0xFF06B6D4), Color(0xFFF97316)]),
  _LutPreset('noir_matte', 'Noir Matte', 17, <Color>[Color(0xFF334155), Color(0xFF6366F1)]),
];

const List<_TxItem> _kTx = <_TxItem>[
  _TxItem('crossfade', 'Crossfade', 'Linear-light dissolve', Icons.blur_linear_rounded),
  _TxItem('directional_wipe', 'Directional Wipe', 'Feathered 2D sweep', Icons.view_carousel_outlined),
  _TxItem('zoom_blur', 'Zoom Blur', 'Radial motion pull', Icons.zoom_in_map_rounded),
  _TxItem('whip_pan', 'Whip Pan', 'High-speed smear', Icons.fast_forward_rounded),
];

/// Cohesive Apple Liquid Glass inspector for Milestone 7 Pro NLE & On-Device AI controls.
class ProM7Inspector extends StatefulWidget {
  const ProM7Inspector({super.key, this.initialTab = ProM7Tab.curves});
  final ProM7Tab initialTab;

  @override
  State<ProM7Inspector> createState() => _ProM7InspectorState();
}

class _ProM7InspectorState extends State<ProM7Inspector> {
  late ProM7Tab _tab;
  int _curveIdx = 0;
  double _curveTension = 0.65;
  int _lutIdx = 1;
  double _lutIntensity = 0.85;
  String _txId = 'crossfade';
  int _lufsTarget = -14;
  double _duckingDb = -12.0;
  bool _reframeOn = true;
  double _smoothness = 0.72;
  bool _shotSnap = true;

  @override
  void initState() {
    super.initState();
    _tab = widget.initialTab;
  }

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (BuildContext _, BoxConstraints constraints) {
        final bool micro = constraints.maxWidth < 210;
        return Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            SingleChildScrollView(
              scrollDirection: Axis.horizontal,
              child: StudioSegmentedControl<ProM7Tab>(
                compact: true,
                selected: _tab,
                onChanged: (ProM7Tab next) => setState(() => _tab = next),
                items: ProM7Tab.values
                    .map((ProM7Tab t) => StudioSegmentItem<ProM7Tab>(
                          value: t,
                          label: t.label,
                          icon: micro ? null : t.icon,
                        ))
                    .toList(growable: false),
              ),
            ),
            SizedBox(height: micro ? 6 : 10),
            Expanded(
              child: SingleChildScrollView(
                padding: EdgeInsets.only(bottom: micro ? 4 : 8),
                child: switch (_tab) {
                  ProM7Tab.curves => _buildCurves(micro),
                  ProM7Tab.lutFx => _buildLutFx(micro),
                  ProM7Tab.audio => _buildAudio(micro),
                  ProM7Tab.reframe => _buildReframe(micro),
                },
              ),
            ),
          ],
        );
      },
    );
  }

  Widget _buildCurves(bool micro) {
    final _CurvePreset p = _kCurves[_curveIdx];
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        _header('Keyframe Curve Editor', p.isSpring ? 'Analytical Spring' : 'Cubic Bézier'),
        const SizedBox(height: 8),
        StudioGlassPanel(
          radius: 14, padding: const EdgeInsets.all(10), blurSigma: 0,
          child: SizedBox(height: micro ? 76 : 124, child: CustomPaint(key: const ValueKey<String>('m7_curve_graph_paint'), painter: _KeyframeCurvePainter(preset: p, tension: _curveTension), size: Size.infinite)),
        ),
        const SizedBox(height: 10),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: List<Widget>.generate(_kCurves.length, (int idx) {
            final _CurvePreset c = _kCurves[idx];
            return _fitChip(key: ValueKey<String>('m7_curve_preset_${c.id}'), icon: c.isSpring ? Icons.waves_rounded : Icons.timeline_rounded, label: c.label, active: _curveIdx == idx, onTap: () => setState(() => _curveIdx = idx));
          }),
        ),
        const SizedBox(height: 10),
        _slider(p.isSpring ? 'Spring Stiffness' : 'Curve Tension', '${(_curveTension * 100).round()}%', const ValueKey<String>('m7_curve_tension_slider'),
          _curveTension, 0.1, 1.0, (double v) => setState(() => _curveTension = v)),
      ],
    );
  }

  Widget _buildLutFx(bool micro) {
    final _LutPreset lut = _kLuts[_lutIdx];
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        _header('3D .cube LUT', '${lut.gridSize}³ · ${lut.vramKiB} KiB'),
        const SizedBox(height: 8),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: List<Widget>.generate(_kLuts.length, (int idx) {
            final _LutPreset item = _kLuts[idx];
            final bool active = idx == _lutIdx;
            return InkWell(
              key: ValueKey<String>('m7_lut_preset_${item.id}'),
              onTap: () => setState(() => _lutIdx = idx),
              borderRadius: BorderRadius.circular(12),
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
                decoration: BoxDecoration(
                  color: active ? StudioTokens.accentCyan.withValues(alpha: 0.16) : Colors.white.withValues(alpha: 0.04),
                  borderRadius: BorderRadius.circular(12),
                  border: Border.all(
                    color: active ? StudioTokens.accentCyan.withValues(alpha: 0.65) : StudioTokens.borderGlass,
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
                          color: active ? StudioTokens.textPrimary : StudioTokens.textSecondary,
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
        _slider('LUT Intensity', '${(_lutIntensity * 100).round()}%', const ValueKey<String>('m7_lut_intensity_slider'),
          _lutIntensity, 0.0, 1.0, (double v) => setState(() => _lutIntensity = v)),
        const SizedBox(height: 10),
        _header('WGSL GPU Transitions', 'Linear-Light'),
        const SizedBox(height: 8),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: _kTx.map((_TxItem tx) {
            final bool active = tx.id == _txId;
            return SizedBox(
              width: micro ? 96 : 138,
              child: InkWell(
                key: ValueKey<String>('m7_tx_${tx.id}'),
                onTap: () => setState(() => _txId = tx.id),
                borderRadius: BorderRadius.circular(12),
                child: StudioGlassPanel(
                  radius: 12,
                  padding: const EdgeInsets.all(8),
                  blurSigma: 0,
                  borderColor: active ? StudioTokens.accentCyan : StudioTokens.borderGlass,
                  color: active ? StudioTokens.accentIndigo.withValues(alpha: 0.22) : StudioTokens.cardBg,
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Icon(tx.icon, size: 15, color: active ? StudioTokens.accentCyan : StudioTokens.textMuted),
                      const SizedBox(height: 4),
                      Text(tx.name, maxLines: 1, overflow: TextOverflow.ellipsis,
                          style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 11, fontWeight: FontWeight.w600)),
                      Text(tx.detail, maxLines: 1, overflow: TextOverflow.ellipsis,
                          style: const TextStyle(color: StudioTokens.textMuted, fontSize: 9.5)),
                    ],
                  ),
                ),
              ),
            );
          }).toList(growable: false),
        ),
      ],
    );
  }

  Widget _buildAudio(bool micro) {
    final double meterFill = ((_lufsTarget + 30.0) / 20.0).clamp(0.15, 0.95);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        _header('EBU R128 Loudness', '2-Pass Master'),
        const SizedBox(height: 8),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: const <int>[-14, -16, -23].map((int lufs) {
            return _fitChip(key: ValueKey<String>('m7_lufs_${lufs.abs()}'), icon: Icons.volume_up_rounded, label: '$lufs LUFS', active: _lufsTarget == lufs, accent: StudioTokens.accentMint, onTap: () => setState(() => _lufsTarget = lufs));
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
            StudioBadgePill(label: '2.2 kHz Voice Carve', accent: StudioTokens.accentCyan, icon: Icons.record_voice_over_outlined),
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
                'Target $_lufsTarget.0 LUFS · True Peak ≤ -1.0 dBTP',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 10.5, fontWeight: FontWeight.w600),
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
        _slider('Sidechain Ducking', '${_duckingDb.toStringAsFixed(0)} dB', const ValueKey<String>('m7_ducking_depth_slider'),
          _duckingDb, -24.0, 0.0, (double v) => setState(() => _duckingDb = v)),
      ],
    );
  }

  Widget _buildReframe(bool micro) {
    final double cx = 0.5 + ((_smoothness - 0.5) * 0.25);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        _header('9:16 Smart Auto-Reframe', '1-Euro Tracker'),
        const SizedBox(height: 8),
        _toggle('9:16 Auto-Reframe', _reframeOn, const ValueKey<String>('m7_reframe_enable_switch'),
            (bool v) => setState(() => _reframeOn = v)),
        _toggle('Shot-Boundary Snap', _shotSnap, const ValueKey<String>('m7_reframe_snap_switch'),
            (bool v) => setState(() => _shotSnap = v)),
        const SizedBox(height: 6),
        _slider('1-Euro Smoothness', '${(_smoothness * 100).round()}%', const ValueKey<String>('m7_reframe_smoothness_slider'),
          _smoothness, 0.1, 1.0, (double v) => setState(() => _smoothness = v)),
        const SizedBox(height: 8),
        StudioGlassPanel(
          radius: 14, padding: const EdgeInsets.all(10), blurSigma: 0,
          child: SizedBox(height: micro ? 68 : 104, child: CustomPaint(key: const ValueKey<String>('m7_reframe_crop_indicator'), painter: _ReframeCropPainter(enabled: _reframeOn, cropCenterX: cx, snapActive: _shotSnap), size: Size.infinite)),
        ),
      ],
    );
  }

  Widget _fitChip({required Key key, required IconData icon, required String label, required bool active, Color accent = StudioTokens.accentCyan, required VoidCallback onTap}) =>
      FittedBox(fit: BoxFit.scaleDown, alignment: Alignment.centerLeft, child: StudioGlassActionChip(key: key, icon: icon, label: label, active: active, accent: accent, onTap: onTap));

  Widget _header(String title, String badge) => Wrap(
        alignment: WrapAlignment.spaceBetween,
        crossAxisAlignment: WrapCrossAlignment.center,
        spacing: 6,
        runSpacing: 4,
        children: <Widget>[
          Text(title, maxLines: 1, overflow: TextOverflow.ellipsis,
              style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 12, fontWeight: FontWeight.w700)),
          StudioBadgePill(label: badge, accent: StudioTokens.accentCyan),
        ],
      );

  Widget _slider(String label, String val, Key key, double value, double min, double max, ValueChanged<double> onChanged) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Row(
          children: <Widget>[
            Expanded(
              child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis,
                  style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 10.5, fontWeight: FontWeight.w600)),
            ),
            const SizedBox(width: 6),
            Text(val, style: const TextStyle(color: StudioTokens.accentCyan, fontSize: 10.5, fontWeight: FontWeight.w700)),
          ],
        ),
        SliderTheme(
          data: SliderTheme.of(context).copyWith(
            trackHeight: 3,
            thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 6),
            overlayShape: const RoundSliderOverlayShape(overlayRadius: 12),
            activeTrackColor: StudioTokens.accentCyan,
            inactiveTrackColor: Colors.white.withValues(alpha: 0.12),
            thumbColor: StudioTokens.textPrimary,
          ),
          child: Slider(key: key, value: value, min: min, max: max, onChanged: onChanged),
        ),
      ],
    );
  }

  Widget _toggle(String label, bool value, Key key, ValueChanged<bool> onChanged) => Row(
        children: <Widget>[
          Expanded(
            child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis,
                style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 11, fontWeight: FontWeight.w600)),
          ),
          Switch(key: key, value: value, activeThumbColor: StudioTokens.accentCyan, onChanged: onChanged),
        ],
      );
}

class _KeyframeCurvePainter extends CustomPainter {
  const _KeyframeCurvePainter({required this.preset, required this.tension});
  final _CurvePreset preset;
  final double tension;

  double _sampleY(double t) {
    if (preset.isSpring) {
      final double k = preset.k * (0.5 + tension);
      final double w0 = math.sqrt(k);
      final double zeta = preset.c / (2.0 * w0);
      if (zeta < 1.0) {
        final double wd = w0 * math.sqrt(1.0 - zeta * zeta);
        return 1.0 - math.exp(-zeta * w0 * t) * (math.cos(wd * t) + (zeta * w0 / wd) * math.sin(wd * t));
      }
      return 1.0 - math.exp(-w0 * t) * (1.0 + w0 * t);
    }
    final double u = 1.0 - t;
    final double y1 = (preset.y1 * (0.6 + 0.4 * tension)).clamp(0.0, 1.35);
    final double y2 = (preset.y2 * (0.6 + 0.4 * tension)).clamp(0.0, 1.35);
    return 3 * u * u * t * y1 + 3 * u * t * t * y2 + t * t * t;
  }

  @override
  void paint(Canvas canvas, Size size) {
    if (size.isEmpty) return;
    final Paint grid = Paint()..color = Colors.white.withValues(alpha: 0.08)..strokeWidth = 0.8;
    for (int i = 1; i <= 3; i++) {
      canvas.drawLine(Offset(size.width * i / 4, 0), Offset(size.width * i / 4, size.height), grid);
      canvas.drawLine(Offset(0, size.height * i / 4), Offset(size.width, size.height * i / 4), grid);
    }
    final Path path = Path();
    for (int i = 0; i <= 48; i++) {
      final double t = i / 48;
      final double yNorm = _sampleY(t).clamp(-0.15, 1.25);
      final double px = t * size.width;
      final double py = size.height - ((yNorm + 0.15) / 1.4) * size.height;
      i == 0 ? path.moveTo(px, py) : path.lineTo(px, py);
    }
    canvas.drawPath(path, Paint()..color = StudioTokens.accentCyan..style = PaintingStyle.stroke..strokeWidth = 2.2);
    final Paint dot = Paint()..color = StudioTokens.accentIndigo;
    canvas.drawCircle(Offset(0, size.height - (0.15 / 1.4) * size.height), 3.5, dot);
    canvas.drawCircle(Offset(size.width, size.height - (1.15 / 1.4) * size.height), 3.5, dot);
  }

  @override
  bool shouldRepaint(covariant _KeyframeCurvePainter old) => old.preset.id != preset.id || old.tension != tension;
}

class _ReframeCropPainter extends CustomPainter {
  const _ReframeCropPainter({required this.enabled, required this.cropCenterX, required this.snapActive});
  final bool enabled, snapActive;
  final double cropCenterX;

  @override
  void paint(Canvas canvas, Size size) {
    if (size.isEmpty) return;
    final Rect src = Rect.fromLTWH(2, 2, size.width - 4, size.height - 4);
    canvas.drawRRect(RRect.fromRectAndRadius(src, const Radius.circular(8)), Paint()..color = Colors.white.withValues(alpha: 0.05));
    final double cropW = (src.height * 9 / 16).clamp(18.0, src.width);
    final double cx = (src.left + src.width * cropCenterX).clamp(src.left + cropW / 2, src.right - cropW / 2);
    final Rect crop = Rect.fromCenter(center: Offset(cx, src.center.dy), width: cropW, height: src.height - 4);
    final Color c = enabled ? StudioTokens.accentCyan : StudioTokens.textMuted;
    canvas.drawRRect(RRect.fromRectAndRadius(crop, const Radius.circular(6)), Paint()..color = c.withValues(alpha: enabled ? 0.16 : 0.06));
    canvas.drawRRect(RRect.fromRectAndRadius(crop, const Radius.circular(6)), Paint()..color = c..style = PaintingStyle.stroke..strokeWidth = 1.6);
    if (enabled) {
      canvas.drawCircle(crop.center, snapActive ? 4.0 : 2.5, Paint()..color = snapActive ? StudioTokens.accentMint : StudioTokens.accentAmber);
    }
  }

  @override
  bool shouldRepaint(covariant _ReframeCropPainter old) =>
      old.enabled != enabled || old.cropCenterX != cropCenterX || old.snapActive != snapActive;
}
