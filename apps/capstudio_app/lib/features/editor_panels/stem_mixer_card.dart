// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';

/// Verified Zero-GPL permissive neural audio model option mirroring Rust
/// `capstudio_audio::PermissiveAudioModelRegistry`.
class StemMixerModelOption {
  const StemMixerModelOption({
    required this.modelId,
    required this.label,
    required this.spdxLicense,
    required this.ramMib,
    required this.sampleRateHz,
  });

  final String modelId;
  final String label;
  final String spdxLicense;
  final int ramMib;
  final int sampleRateHz;
}

const List<StemMixerModelOption> kStemMixerModelOptions = <StemMixerModelOption>[
  StemMixerModelOption(
    modelId: 'MossFormer2_SE_48K',
    label: 'MossFormer2 48K SE',
    spdxLicense: 'Apache-2.0',
    ramMib: 112,
    sampleRateHz: 48000,
  ),
  StemMixerModelOption(
    modelId: 'MossFormer2_SS_16K',
    label: 'MossFormer2 16K SS',
    spdxLicense: 'Apache-2.0',
    ramMib: 96,
    sampleRateHz: 16000,
  ),
  StemMixerModelOption(
    modelId: 'MossFormer2_SR_48K',
    label: 'MossFormer2 48K SR',
    spdxLicense: 'Apache-2.0',
    ramMib: 116,
    sampleRateHz: 48000,
  ),
  StemMixerModelOption(
    modelId: 'DeepFilterNet3',
    label: 'DeepFilterNet3',
    spdxLicense: 'MIT OR Apache-2.0',
    ramMib: 64,
    sampleRateHz: 48000,
  ),
  StemMixerModelOption(
    modelId: 'GTCRN',
    label: 'GTCRN 16K',
    spdxLicense: 'MIT',
    ramMib: 24,
    sampleRateHz: 16000,
  ),
];

/// Structured result returned by `capstudio_stem_mixer_probe_json`.
class StemMixerProbeResult {
  const StemMixerProbeResult({
    required this.ok,
    required this.usedNativeFfi,
    required this.modelId,
    required this.spdxLicense,
    required this.estimatedRamMib,
    required this.preMakeupLufs,
    required this.outputLufs,
    required this.appliedMakeupGainDb,
    required this.peakDbfs,
    required this.clippedSamples,
    required this.statusMessage,
    this.error,
  });

  final bool ok;
  final bool usedNativeFfi;
  final String modelId;
  final String spdxLicense;
  final int estimatedRamMib;
  final double preMakeupLufs;
  final double outputLufs;
  final double appliedMakeupGainDb;
  final double peakDbfs;
  final int clippedSamples;
  final String statusMessage;
  final String? error;
}

/// Invokes `capstudio_stem_mixer_probe_json` via [CapStudioEngineService] when loaded,
/// failing closed cleanly when the native library is unavailable.
StemMixerProbeResult probeStemMixerFfi({
  required CapStudioEngineService? engineService,
  required StemMixerModelOption model,
  required double dryWetMix,
  required double voiceGainDb,
  required double musicGainDb,
  required double targetLufs,
  required double ceilingDbfs,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return StemMixerProbeResult(
      ok: false,
      usedNativeFfi: false,
      modelId: model.modelId,
      spdxLicense: model.spdxLicense,
      estimatedRamMib: model.ramMib,
      preMakeupLufs: -120.0,
      outputLufs: -120.0,
      appliedMakeupGainDb: 0.0,
      peakDbfs: -120.0,
      clippedSamples: 0,
      error: 'Native Rust FFI bridge unavailable (offline fail-closed).',
      statusMessage: 'Offline fail-closed: Rust stem mixer unavailable for ${model.label}.',
    );
  }

  try {
    final Map<String, Object?> resp = engineService.probeStemMixer(<String, Object?>{
      'model_id': model.modelId,
      'sample_rate_hz': model.sampleRateHz,
      'dry_wet_mix': dryWetMix.clamp(0.0, 1.0),
      'voice_gain_db': voiceGainDb.clamp(-24.0, 12.0),
      'music_gain_db': musicGainDb.clamp(-48.0, 6.0),
      'target_lufs': targetLufs.clamp(-24.0, -10.0),
      'ceiling_dbfs': ceilingDbfs.clamp(-3.0, -0.1),
    });
    if (resp['ok'] != true) {
      final String err = (resp['error'] ?? 'Stem mixer probe rejected').toString();
      return StemMixerProbeResult(
        ok: false,
        usedNativeFfi: true,
        modelId: model.modelId,
        spdxLicense: model.spdxLicense,
        estimatedRamMib: model.ramMib,
        preMakeupLufs: -120.0,
        outputLufs: -120.0,
        appliedMakeupGainDb: 0.0,
        peakDbfs: -120.0,
        clippedSamples: 0,
        error: err,
        statusMessage: 'Rust FFI rejected: $err',
      );
    }
    final Map<String, Object?> sel =
        (resp['selected_model'] as Map<String, Object?>?) ?? const <String, Object?>{};
    final Map<String, Object?> rep =
        (resp['report'] as Map<String, Object?>?) ?? const <String, Object?>{};
    final String selId = (sel['model_id'] ?? model.modelId).toString();
    final String selSpdx = (sel['spdx_license'] ?? model.spdxLicense).toString();
    final int selRam = ((sel['estimated_ram_mib'] as num?) ?? model.ramMib).toInt();
    final double preLufs = ((rep['pre_makeup_lufs'] as num?) ?? -120.0).toDouble();
    final double outLufs = ((rep['output_lufs'] as num?) ?? -120.0).toDouble();
    final double makeupDb = ((rep['applied_makeup_gain_db'] as num?) ?? 0.0).toDouble();
    final double peakDbfs = ((rep['peak_dbfs'] as num?) ?? -120.0).toDouble();
    final int clipped = ((rep['clipped_samples'] as num?) ?? 0).toInt();
    return StemMixerProbeResult(
      ok: true,
      usedNativeFfi: true,
      modelId: selId,
      spdxLicense: selSpdx,
      estimatedRamMib: selRam,
      preMakeupLufs: preLufs,
      outputLufs: outLufs,
      appliedMakeupGainDb: makeupDb,
      peakDbfs: peakDbfs,
      clippedSamples: clipped,
      statusMessage:
          'Rust FFI OK: $selId ($selSpdx · $selRam MiB) · ${outLufs.toStringAsFixed(1)} LUFS · '
          'Makeup ${makeupDb >= 0 ? "+" : ""}${makeupDb.toStringAsFixed(1)} dB · '
          'Peak ${peakDbfs.toStringAsFixed(1)} dBFS',
    );
  } catch (e) {
    return StemMixerProbeResult(
      ok: false,
      usedNativeFfi: false,
      modelId: model.modelId,
      spdxLicense: model.spdxLicense,
      estimatedRamMib: model.ramMib,
      preMakeupLufs: -120.0,
      outputLufs: -120.0,
      appliedMakeupGainDb: 0.0,
      peakDbfs: -120.0,
      clippedSamples: 0,
      error: e.toString(),
      statusMessage: 'Stem mixer FFI error (fail-closed): $e',
    );
  }
}

/// Responsive Liquid Glass card for Milestone 16.2b MossFormer2 Dereverb &
/// LUFS-Locked 3-Stem Mixer controls inside [DenoiseDepthPanel].
class StemMixerCard extends StatefulWidget {
  const StemMixerCard({
    super.key,
    required this.isMicro,
    this.engineService,
  });

  final bool isMicro;
  final CapStudioEngineService? engineService;

  @override
  State<StemMixerCard> createState() => _StemMixerCardState();
}

class _StemMixerCardState extends State<StemMixerCard> {
  StemMixerModelOption _selectedModel = kStemMixerModelOptions.first;
  double _dryWetMix = 0.85;
  double _voiceGainDb = 0.0;
  double _musicGainDb = -14.0;
  double _targetLufs = -14.0;
  double _ceilingDbfs = -1.0;
  late StemMixerProbeResult _result;

  @override
  void initState() {
    super.initState();
    _result = _evaluate();
  }

  @override
  void didUpdateWidget(covariant StemMixerCard oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.engineService != widget.engineService) {
      _runProbe();
    }
  }

  StemMixerProbeResult _evaluate() => probeStemMixerFfi(
        engineService: widget.engineService,
        model: _selectedModel,
        dryWetMix: _dryWetMix,
        voiceGainDb: _voiceGainDb,
        musicGainDb: _musicGainDb,
        targetLufs: _targetLufs,
        ceilingDbfs: _ceilingDbfs,
      );

  void _runProbe() => setState(() => _result = _evaluate());

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    final bool isMicro = widget.isMicro;
    return StudioGlassPanel(
      key: const Key('stem_mixer_glass_card'),
      padding: EdgeInsets.all(isMicro ? 6 : 12),
      blurSigma: isMicro ? 0 : 12,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Wrap(
            spacing: isMicro ? 4 : 8,
            runSpacing: 4,
            alignment: WrapAlignment.spaceBetween,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: <Widget>[
              Text(
                isMicro ? 'Stem Mixer' : 'MossFormer2 Dereverb & LUFS-Locked Stem Mixer',
                style: isMicro ? text.labelLarge : text.titleMedium,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
              Chip(
                key: const Key('stem_mixer_ffi_badge'),
                label: Text(
                  _result.usedNativeFfi ? 'Rust FFI' : 'Offline',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
                visualDensity: VisualDensity.compact,
                padding: EdgeInsets.symmetric(horizontal: isMicro ? 2 : 6),
              ),
            ],
          ),
          SizedBox(height: isMicro ? 4 : 8),
          Wrap(
            spacing: isMicro ? 4 : 6,
            runSpacing: isMicro ? 4 : 6,
            children: <Widget>[
              for (final StemMixerModelOption opt in kStemMixerModelOptions)
                ChoiceChip(
                  key: Key('stem_model_${opt.modelId}'),
                  label: Text(
                    isMicro ? opt.label : '${opt.label} (${opt.ramMib} MiB · ${opt.spdxLicense})',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                  selected: _selectedModel.modelId == opt.modelId,
                  visualDensity: VisualDensity.compact,
                  onSelected: (_) {
                    _selectedModel = opt;
                    _runProbe();
                  },
                ),
            ],
          ),
          SizedBox(height: isMicro ? 4 : 8),
          _buildSlider(
            text: text,
            key: const Key('stem_dry_wet_slider'),
            label: 'Dry / Wet: ${(_dryWetMix * 100).round()}%',
            value: _dryWetMix,
            min: 0.0,
            max: 1.0,
            divisions: 20,
            onChanged: (double v) => setState(() => _dryWetMix = v),
          ),
          _buildSlider(
            text: text,
            key: const Key('stem_voice_gain_slider'),
            label: 'Voice Gain: ${_voiceGainDb >= 0 ? "+" : ""}${_voiceGainDb.toStringAsFixed(1)} dB',
            value: _voiceGainDb,
            min: -24.0,
            max: 12.0,
            divisions: 36,
            onChanged: (double v) => setState(() => _voiceGainDb = v),
          ),
          _buildSlider(
            text: text,
            key: const Key('stem_music_gain_slider'),
            label: 'Music Stem: ${_musicGainDb >= 0 ? "+" : ""}${_musicGainDb.toStringAsFixed(1)} dB',
            value: _musicGainDb,
            min: -48.0,
            max: 6.0,
            divisions: 54,
            onChanged: (double v) => setState(() => _musicGainDb = v),
          ),
          _buildSlider(
            text: text,
            key: const Key('stem_target_lufs_slider'),
            label: 'Target LUFS: ${_targetLufs.toStringAsFixed(1)} LUFS',
            value: _targetLufs,
            min: -24.0,
            max: -10.0,
            divisions: 28,
            onChanged: (double v) => setState(() => _targetLufs = v),
          ),
          _buildSlider(
            text: text,
            key: const Key('stem_ceiling_dbfs_slider'),
            label: 'Brickwall Ceiling: ${_ceilingDbfs.toStringAsFixed(1)} dBFS',
            value: _ceilingDbfs,
            min: -3.0,
            max: -0.1,
            divisions: 29,
            onChanged: (double v) => setState(() => _ceilingDbfs = v),
          ),
          Text(
            _result.statusMessage,
            key: const Key('stem_mixer_status_text'),
            style: text.bodySmall,
            maxLines: 3,
            overflow: TextOverflow.ellipsis,
          ),
          SizedBox(height: isMicro ? 4 : 8),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              FilledButton(
                key: const Key('stem_mixer_probe_btn'),
                onPressed: _runProbe,
                child: Text(isMicro ? 'Mix' : 'Run LUFS-Locked Stem Mix'),
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildSlider({
    required TextTheme text,
    required Key key,
    required String label,
    required double value,
    required double min,
    required double max,
    required int divisions,
    required ValueChanged<double> onChanged,
  }) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Text(label, style: text.labelMedium, maxLines: 1, overflow: TextOverflow.ellipsis),
        Slider(
          key: key,
          value: value,
          min: min,
          max: max,
          divisions: divisions,
          label: label,
          onChanged: onChanged,
          onChangeEnd: (_) => _runProbe(),
        ),
      ],
    );
  }
}
