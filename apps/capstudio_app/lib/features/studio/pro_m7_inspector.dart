// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// CapStudio — Apple Liquid Glass Pro NLE & On-Device AI Inspector (M7–M19).

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import 'pro_m7_ffi_adapter.dart';
import 'pro_m7_inspector_audio_tab.dart';
import 'pro_m7_inspector_curves_reframe_tabs.dart';
import 'pro_m7_inspector_lutfx_tab.dart';
import 'retention_voice_panel.dart';

/// Five Pro NLE & AI inspector sections including Voice & Coach.
enum ProM7Tab {
  curves('Curves', Icons.show_chart_rounded),
  lutFx('LUT & FX', Icons.palette_outlined),
  audio('Audio', Icons.graphic_eq_rounded),
  reframe('Reframe', Icons.crop_portrait_rounded),
  voiceCoach('Voice & Coach', Icons.record_voice_over_rounded);

  const ProM7Tab(this.label, this.icon);
  final String label;
  final IconData icon;
}

/// Cohesive Apple Liquid Glass inspector for Pro NLE & On-Device AI controls.
class ProM7Inspector extends StatefulWidget {
  const ProM7Inspector({
    super.key,
    this.initialTab = ProM7Tab.curves,
    this.engineService,
  });

  final ProM7Tab initialTab;
  final CapStudioEngineService? engineService;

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
  late final ProM7FfiAdapter _ffi;
  late ProM7CurveTelemetry _curveTelemetry;
  late ProM7LutFxTelemetry _lutFxTelemetry;
  late ProM7AudioTelemetry _audioTelemetry;
  late ProM7ReframeTelemetry _reframeTelemetry;

  @override
  void initState() {
    super.initState();
    _tab = widget.initialTab;
    _ffi = ProM7FfiAdapter(widget.engineService);
    _syncCurve();
    _syncLutFx();
    _syncAudio();
    _syncReframe();
  }

  void _syncCurve() =>
      _curveTelemetry = _ffi.evalCurve(kProM7Curves[_curveIdx], _curveTension);
  void _syncLutFx() => _lutFxTelemetry = _ffi.evaluateLutAndTransitions(
        lutTitle: kProM7Luts[_lutIdx].title,
        intensity: _lutIntensity,
        transitionId: _txId,
      );
  void _syncAudio() => _audioTelemetry = _ffi.previewAudioMastering(
        lufsTarget: _lufsTarget,
        duckingDb: _duckingDb,
      );
  void _syncReframe() => _reframeTelemetry = _ffi.previewAutoReframe(
        enabled: _reframeOn,
        smoothness: _smoothness,
        shotSnap: _shotSnap,
      );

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
              child: _tab == ProM7Tab.voiceCoach
                  ? RetentionVoicePanel(
                      key: const ValueKey<String>('m7_retention_voice_panel'),
                      engineService: widget.engineService,
                    )
                  : SingleChildScrollView(
                      key: ValueKey<ProM7Tab>(_tab),
                      padding: EdgeInsets.only(bottom: micro ? 4 : 8),
                      child: switch (_tab) {
                        ProM7Tab.curves => buildProM7CurvesTab(
                            context,
                            micro: micro,
                            curveIdx: _curveIdx,
                            curveTension: _curveTension,
                            curveTelemetry: _curveTelemetry,
                            engineService: widget.engineService,
                            onCurveSelected: (int idx) => setState(() {
                              _curveIdx = idx;
                              _syncCurve();
                            }),
                            onTensionChanged: (double v) => setState(() {
                              _curveTension = v;
                              _syncCurve();
                            }),
                          ),
                        ProM7Tab.lutFx => buildProM7LutFxTab(
                            context,
                            micro: micro,
                            lutIdx: _lutIdx,
                            lutIntensity: _lutIntensity,
                            txId: _txId,
                            lutFxTelemetry: _lutFxTelemetry,
                            engineService: widget.engineService,
                            onLutSelected: (int idx) => setState(() {
                              _lutIdx = idx;
                              _syncLutFx();
                            }),
                            onLutIntensityChanged: (double v) => setState(() {
                              _lutIntensity = v;
                              _syncLutFx();
                            }),
                            onTxSelected: (String id) => setState(() {
                              _txId = id;
                              _syncLutFx();
                            }),
                          ),
                        ProM7Tab.audio => buildProM7AudioTab(
                            context,
                            micro: micro,
                            lufsTarget: _lufsTarget,
                            duckingDb: _duckingDb,
                            audioTelemetry: _audioTelemetry,
                            engineService: widget.engineService,
                            onLufsSelected: (int lufs) => setState(() {
                              _lufsTarget = lufs;
                              _syncAudio();
                            }),
                            onDuckingChanged: (double v) => setState(() {
                              _duckingDb = v;
                              _syncAudio();
                            }),
                          ),
                        ProM7Tab.reframe => buildProM7ReframeTab(
                            context,
                            micro: micro,
                            reframeOn: _reframeOn,
                            shotSnap: _shotSnap,
                            smoothness: _smoothness,
                            reframeTelemetry: _reframeTelemetry,
                            engineService: widget.engineService,
                            onReframeChanged: (bool v) => setState(() {
                              _reframeOn = v;
                              _syncReframe();
                            }),
                            onShotSnapChanged: (bool v) => setState(() {
                              _shotSnap = v;
                              _syncReframe();
                            }),
                            onSmoothnessChanged: (double v) => setState(() {
                              _smoothness = v;
                              _syncReframe();
                            }),
                          ),
                        ProM7Tab.voiceCoach => const SizedBox.shrink(),
                      },
                    ),
            ),
          ],
        );
      },
    );
  }
}
