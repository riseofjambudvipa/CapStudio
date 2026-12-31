// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';

/// Structured telemetry returned by `capstudio_hdr_pipeline_probe_json`.
class HdrPipelineProbeTelemetry {
  const HdrPipelineProbeTelemetry({
    required this.usedNativeFfi,
    required this.ok,
    required this.wgslValidated,
    required this.withinVramBudget,
    required this.totalVramMib,
    required this.yMin10Bit,
    required this.yMax10Bit,
    required this.highlightPeak,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final bool wgslValidated;
  final bool withinVramBudget;
  final double totalVramMib;
  final int yMin10Bit;
  final int yMax10Bit;
  final double highlightPeak;
  final String statusLine;
}

/// Calls live Rust `capstudio_hdr_pipeline_probe_json` or fails closed to Offline.
HdrPipelineProbeTelemetry probeHdrPipelineFfi({
  required CapStudioEngineService? engineService,
  required String workingSpace,
  required String toneMapper,
  required double targetPeakNits,
  required double exposureEv,
  required double saturation,
  int width = 1920,
  int height = 1080,
  String tier = 'desktop_standard',
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return HdrPipelineProbeTelemetry(
      usedNativeFfi: false,
      ok: false,
      wgslValidated: false,
      withinVramBudget: true,
      totalVramMib: (width * height * 11) / (1024 * 1024),
      yMin10Bit: 64,
      yMax10Bit: 940,
      highlightPeak: 0.92,
      statusLine: 'Offline · $workingSpace · ${targetPeakNits.round()} nits',
    );
  }
  try {
    final Map<String, Object?> raw = engineService.probeHdrPipeline(
      <String, Object?>{
        'width': width,
        'height': height,
        'working_space': workingSpace,
        'tone_mapper': toneMapper,
        'target_peak_nits': targetPeakNits,
        'exposure_ev': exposureEv,
        'saturation': saturation,
        'tier': tier,
      },
    );
    final bool ok = raw['ok'] == true;
    final Map<String, Object?>? rep = raw['report'] is Map<String, Object?>
        ? raw['report']! as Map<String, Object?>
        : null;
    if (!ok || rep == null) {
      final String err = raw['error']?.toString() ?? 'HDR probe failed';
      return HdrPipelineProbeTelemetry(
        usedNativeFfi: true,
        ok: false,
        wgslValidated: false,
        withinVramBudget: false,
        totalVramMib: 0,
        yMin10Bit: 0,
        yMax10Bit: 0,
        highlightPeak: 0,
        statusLine: 'Error: $err',
      );
    }
    final num totalBytes = (rep['total_vram_bytes'] as num?) ?? 0;
    final double vramMib = totalBytes.toDouble() / (1024.0 * 1024.0);
    final int yMin = ((rep['y_min_10bit'] as num?) ?? 64).round();
    final int yMax = ((rep['y_max_10bit'] as num?) ?? 940).round();
    final double peak = ((rep['highlight_rolloff_peak'] as num?) ?? 0.0).toDouble();
    final bool wgslOk = rep['wgsl_validated'] == true;
    final bool budgetOk = rep['within_vram_budget'] == true;
    return HdrPipelineProbeTelemetry(
      usedNativeFfi: true,
      ok: true,
      wgslValidated: wgslOk,
      withinVramBudget: budgetOk,
      totalVramMib: vramMib,
      yMin10Bit: yMin,
      yMax10Bit: yMax,
      highlightPeak: peak,
      statusLine:
          'P010 BT.2020 · ${vramMib.toStringAsFixed(1)} MiB · Y[$yMin..$yMax] · WGSL ${wgslOk ? "OK" : "ERR"}',
    );
  } on Object catch (err) {
    return HdrPipelineProbeTelemetry(
      usedNativeFfi: false,
      ok: false,
      wgslValidated: false,
      withinVramBudget: false,
      totalVramMib: 0,
      yMin10Bit: 0,
      yMax10Bit: 0,
      highlightPeak: 0,
      statusLine: 'Offline · $err',
    );
  }
}

/// Liquid Glass 10-bit `Rgba16Float` -> `P010` BT.2020 HDR & `ACES 2.0`/`AgX` card.
class ProM7HdrCard extends StatefulWidget {
  const ProM7HdrCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<ProM7HdrCard> createState() => _ProM7HdrCardState();
}

class _ProM7HdrCardState extends State<ProM7HdrCard> {
  static const List<(String, String)> _kSpaces = <(String, String)>[
    ('sdr_bt709', 'Rec.709'),
    ('hdr_rec2100_pq', 'Rec.2100 PQ'),
    ('hdr_rec2100_hlg', 'HLG'),
  ];
  static const List<(String, String)> _kMappers = <(String, String)>[
    ('aces2_jmh', 'ACES 2.0'),
    ('ag_x', 'AgX'),
    ('ag_x_punchy', 'AgX Punchy'),
    ('reinhard_extended', 'Reinhard'),
    ('hable_filmic', 'Hable'),
  ];
  static const List<double> _kNits = <double>[100, 600, 1000, 4000];

  String _workingSpace = 'hdr_rec2100_pq';
  String _toneMapper = 'aces2_jmh';
  double _peakNits = 1000.0;
  double _exposureEv = 0.0;
  double _saturation = 1.0;
  late HdrPipelineProbeTelemetry _telemetry;

  @override
  void initState() {
    super.initState();
    _telemetry = _runProbe();
  }

  HdrPipelineProbeTelemetry _runProbe() => probeHdrPipelineFfi(
        engineService: widget.engineService,
        workingSpace: _workingSpace,
        toneMapper: _toneMapper,
        targetPeakNits: _peakNits,
        exposureEv: _exposureEv,
        saturation: _saturation,
      );

  void _sync() => setState(() => _telemetry = _runProbe());

  Widget _chip({
    required Key key,
    required String label,
    required bool active,
    required Color accent,
    required VoidCallback onTap,
  }) {
    return InkWell(
      key: key,
      onTap: onTap,
      borderRadius: BorderRadius.circular(8),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 4),
        decoration: BoxDecoration(
          color: active ? accent.withValues(alpha: 0.22) : StudioTokens.cardBg,
          borderRadius: BorderRadius.circular(8),
          border: Border.all(color: active ? accent : StudioTokens.borderGlass),
        ),
        child: Text(
          label,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(
            color: active ? StudioTokens.textPrimary : StudioTokens.textSecondary,
            fontSize: 10,
            fontWeight: FontWeight.w600,
          ),
        ),
      ),
    );
  }

  Widget _sliderRow(
    String label,
    String val,
    Key key,
    double v,
    double min,
    double max,
    ValueChanged<double> onChanged,
  ) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Row(
          children: <Widget>[
            Expanded(
              child: Text(
                label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(color: StudioGlassTheme.of(context).textSecondary, fontSize: 10.5),
              ),
            ),
            Text(
              val,
              style: TextStyle(
                color: adaptiveAccentInk(context),
                fontSize: 10.5,
                fontWeight: FontWeight.w600,
              ),
            ),
          ],
        ),
        SliderTheme(
          data: SliderThemeData(
            trackHeight: 2.5,
            thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 5.5),
            overlayShape: const RoundSliderOverlayShape(overlayRadius: 11),
            activeTrackColor: adaptiveAccentInk(context),
            inactiveTrackColor: StudioGlassTheme.of(context).borderGlass,
            thumbColor: adaptiveAccentInk(context),
          ),
          child: Semantics(
            label: label,
            value: val,
            child: Slider(
              key: key,
              value: v,
              min: min,
              max: max,
              semanticFormatterCallback: (double x) => x.toStringAsFixed(2),
              onChanged: onChanged,
            ),
          ),
        ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme g = StudioGlassTheme.of(context);
    final Color badgeColor =
        _telemetry.usedNativeFfi ? adaptiveAccentInk(context, StudioTokens.accentMint) : g.textMuted;
    return StudioGlassPanel(
      key: const ValueKey<String>('m16_hdr_pipeline_card'),
      radius: 12,
      padding: const EdgeInsets.all(10),
      blurSigma: 0,
      color: g.elevatedSurface,
      borderColor: g.borderGlass,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Row(
            children: <Widget>[
              const Expanded(
                child: Text(
                  '10-Bit HDR · P010 BT.2020',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: StudioTokens.textPrimary,
                    fontSize: 11.5,
                    fontWeight: FontWeight.w700,
                  ),
                ),
              ),
              const SizedBox(width: 4),
              Flexible(
                child: Container(
                  key: const ValueKey<String>('m16_hdr_ffi_badge'),
                  padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                  decoration: BoxDecoration(
                    color: badgeColor.withValues(alpha: 0.18),
                    borderRadius: BorderRadius.circular(6),
                    border: Border.all(color: badgeColor),
                  ),
                  child: Text(
                    _telemetry.usedNativeFfi ? 'Rust FFI' : 'Offline',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      color: badgeColor,
                      fontSize: 9.5,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 5,
            runSpacing: 5,
            children: _kSpaces
                .map(
                  ((String, String) s) => _chip(
                    key: ValueKey<String>('m16_hdr_space_${s.$1}'),
                    label: s.$2,
                    active: _workingSpace == s.$1,
                    accent: StudioTokens.accentCyan,
                    onTap: () {
                      _workingSpace = s.$1;
                      _sync();
                    },
                  ),
                )
                .toList(growable: false),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 5,
            runSpacing: 5,
            children: _kMappers
                .map(
                  ((String, String) m) => _chip(
                    key: ValueKey<String>('m16_hdr_tm_${m.$1}'),
                    label: m.$2,
                    active: _toneMapper == m.$1,
                    accent: StudioTokens.accentIndigo,
                    onTap: () {
                      _toneMapper = m.$1;
                      _sync();
                    },
                  ),
                )
                .toList(growable: false),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 5,
            runSpacing: 5,
            children: _kNits
                .map(
                  (double nits) => _chip(
                    key: ValueKey<String>('m16_hdr_nits_${nits.round()}'),
                    label: '${nits.round()} nits',
                    active: _peakNits == nits,
                    accent: StudioTokens.accentAmber,
                    onTap: () {
                      _peakNits = nits;
                      _sync();
                    },
                  ),
                )
                .toList(growable: false),
          ),
          const SizedBox(height: 6),
          _sliderRow(
            'Exposure',
            '${_exposureEv >= 0 ? "+" : ""}${_exposureEv.toStringAsFixed(1)} EV',
            const ValueKey<String>('m16_hdr_exposure_slider'),
            _exposureEv,
            -4.0,
            4.0,
            (double v) {
              _exposureEv = v;
              _sync();
            },
          ),
          _sliderRow(
            'Saturation',
            '${(_saturation * 100).round()}%',
            const ValueKey<String>('m16_hdr_saturation_slider'),
            _saturation,
            0.0,
            2.0,
            (double v) {
              _saturation = v;
              _sync();
            },
          ),
          const SizedBox(height: 4),
          Text(
            _telemetry.statusLine,
            key: const ValueKey<String>('m16_hdr_status_line'),
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: badgeColor, fontSize: 10),
          ),
        ],
      ),
    );
  }
}
