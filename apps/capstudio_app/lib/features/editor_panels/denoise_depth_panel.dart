// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import 'denoise_depth_ffi_adapter.dart';
import 'stem_mixer_card.dart';

/// Responsive zero-overflow Liquid Glass panel (`120x240` to `3840x2160`) for
/// M14.3 Speech Denoiser & Portrait Matting and 3-Layer Depth-Behind-Subject WGSL.
class DenoiseDepthPanel extends StatefulWidget {
  const DenoiseDepthPanel({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<DenoiseDepthPanel> createState() => _DenoiseDepthPanelState();
}

class _DenoiseDepthPanelState extends State<DenoiseDepthPanel> {
  late DenoiseDepthFfiAdapter _adapter;
  DenoiseMattingPreset _selectedPreset = kPermissiveDenoiseMattingPresets.first;
  double _emaAlpha = 0.35;
  double _edgeFeather = 0.12;
  double _captionOpacity = 0.92;
  bool _captionBehindSubject = true;
  late DenoiseMattingProbeResult _denoiseResult;
  late DepthBehindSubjectProbeResult _depthResult;

  @override
  void initState() {
    super.initState();
    _adapter = DenoiseDepthFfiAdapter(engineService: widget.engineService);
    _denoiseResult = _adapter.probeDenoiseMatting(preset: _selectedPreset, emaAlpha: _emaAlpha);
    _depthResult = _adapter.probeDepthBehindSubject(
      edgeFeather: _edgeFeather,
      captionOpacity: _captionOpacity,
      captionBehindSubject: _captionBehindSubject,
    );
  }

  @override
  void didUpdateWidget(covariant DenoiseDepthPanel oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.engineService != widget.engineService) {
      _adapter = DenoiseDepthFfiAdapter(engineService: widget.engineService);
      _runDenoiseProbe();
      _runDepthProbe();
    }
  }

  void _runDenoiseProbe() {
    setState(() {
      _denoiseResult = _adapter.probeDenoiseMatting(preset: _selectedPreset, emaAlpha: _emaAlpha);
    });
  }

  void _runDepthProbe() {
    setState(() {
      _depthResult = _adapter.probeDepthBehindSubject(
        edgeFeather: _edgeFeather,
        captionOpacity: _captionOpacity,
        captionBehindSubject: _captionBehindSubject,
      );
    });
  }

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (BuildContext context, BoxConstraints constraints) {
        final bool isMicro = constraints.maxWidth < 260;
        final bool isWide = constraints.maxWidth >= 900;
        final double gap = isMicro ? 6 : 12;
        final Widget denoiseCard = _buildDenoiseMattingCard(context, isMicro);
        final Widget depthCard = _buildDepthCompositorCard(context, isMicro);
        final Widget stemMixerCard = StemMixerCard(
          engineService: widget.engineService,
          isMicro: isMicro,
        );
        if (isWide) {
          return Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  Expanded(child: denoiseCard),
                  SizedBox(width: gap),
                  Expanded(child: depthCard),
                ],
              ),
              SizedBox(height: gap),
              stemMixerCard,
            ],
          );
        }
        return Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            denoiseCard,
            SizedBox(height: gap),
            stemMixerCard,
            SizedBox(height: gap),
            depthCard,
          ],
        );
      },
    );
  }

  Widget _buildBadge(Key key, bool isNative, bool isMicro) => Chip(
        key: key,
        label: Text(isNative ? 'Rust FFI' : 'Offline', maxLines: 1, overflow: TextOverflow.ellipsis),
        visualDensity: VisualDensity.compact,
        padding: EdgeInsets.symmetric(horizontal: isMicro ? 2 : 6),
      );

  Widget _buildDenoiseMattingCard(BuildContext context, bool isMicro) {
    final TextTheme text = Theme.of(context).textTheme;
    return StudioGlassPanel(
      key: const Key('denoise_matting_glass_card'),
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
                isMicro ? 'Denoise & Matte' : 'Speech Denoiser & Portrait Matting',
                style: isMicro ? text.labelLarge : text.titleMedium,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
              _buildBadge(const Key('denoise_matting_ffi_badge'), _denoiseResult.usedNativeFfi, isMicro),
            ],
          ),
          SizedBox(height: isMicro ? 4 : 8),
          Wrap(
            spacing: isMicro ? 4 : 6,
            runSpacing: isMicro ? 4 : 6,
            children: <Widget>[
              for (final DenoiseMattingPreset preset in kPermissiveDenoiseMattingPresets)
                ChoiceChip(
                  key: Key('denoise_model_${preset.modelId}'),
                  label: Text(
                    isMicro ? preset.displayName : '${preset.displayName} (${preset.weightMib} MiB · ${preset.licenseSpdx})',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                  selected: _selectedPreset.modelId == preset.modelId,
                  visualDensity: VisualDensity.compact,
                  onSelected: (_) {
                    _selectedPreset = preset;
                    _runDenoiseProbe();
                  },
                ),
            ],
          ),
          SizedBox(height: isMicro ? 4 : 8),
          Text('EMA Alpha: ${_emaAlpha.toStringAsFixed(2)}', style: text.labelMedium, maxLines: 1, overflow: TextOverflow.ellipsis),
          Slider(
            key: const Key('denoise_ema_alpha_slider'),
            value: _emaAlpha,
            min: 0.0,
            max: 1.0,
            divisions: 20,
            label: _emaAlpha.toStringAsFixed(2),
            semanticFormatterCallback: (double v) => 'EMA alpha ${v.toStringAsFixed(2)}',
            onChanged: (double v) => setState(() => _emaAlpha = v),
            onChangeEnd: (_) => _runDenoiseProbe(),
          ),
          Text(
            _denoiseResult.statusMessage,
            key: const Key('denoise_matting_status_text'),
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
                key: const Key('denoise_matting_probe_btn'),
                onPressed: _runDenoiseProbe,
                child: Text(isMicro ? 'Probe' : 'Probe Denoise & Matting'),
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildDepthCompositorCard(BuildContext context, bool isMicro) {
    final TextTheme text = Theme.of(context).textTheme;
    return StudioGlassPanel(
      key: const Key('depth_compositor_glass_card'),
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
                isMicro ? 'Depth WGSL' : '3-Layer Depth-Behind-Subject WGSL',
                style: isMicro ? text.labelLarge : text.titleMedium,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
              _buildBadge(const Key('depth_compositor_ffi_badge'), _depthResult.usedNativeFfi, isMicro),
            ],
          ),
          SizedBox(height: isMicro ? 4 : 8),
          Text('Feather: ${_edgeFeather.toStringAsFixed(2)}', style: text.labelMedium, maxLines: 1, overflow: TextOverflow.ellipsis),
          Slider(
            key: const Key('depth_feather_slider'),
            value: _edgeFeather,
            min: 0.0,
            max: 0.5,
            divisions: 20,
            label: _edgeFeather.toStringAsFixed(2),
            semanticFormatterCallback: (double v) => 'Edge feather ${v.toStringAsFixed(2)}',
            onChanged: (double v) => setState(() => _edgeFeather = v),
            onChangeEnd: (_) => _runDepthProbe(),
          ),
          Text('Caption Opacity: ${(_captionOpacity * 100).round()}%', style: text.labelMedium, maxLines: 1, overflow: TextOverflow.ellipsis),
          Slider(
            key: const Key('depth_opacity_slider'),
            value: _captionOpacity,
            min: 0.0,
            max: 1.0,
            divisions: 20,
            label: '${(_captionOpacity * 100).round()}%',
            semanticFormatterCallback: (double v) => 'Caption opacity ${(v * 100).round()} percent',
            onChanged: (double v) => setState(() => _captionOpacity = v),
            onChangeEnd: (_) => _runDepthProbe(),
          ),
          Wrap(
            spacing: 6,
            runSpacing: 4,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: <Widget>[
              Switch(
                key: const Key('depth_caption_behind_switch'),
                value: _captionBehindSubject,
                materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
                onChanged: (bool val) {
                  _captionBehindSubject = val;
                  _runDepthProbe();
                },
              ),
              Text(
                isMicro ? 'Behind Subject' : 'Caption Behind Subject (BG→Cap→FG)',
                style: text.bodySmall,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
            ],
          ),
          SizedBox(height: isMicro ? 4 : 6),
          Text(
            _depthResult.statusMessage,
            key: const Key('depth_compositor_status_text'),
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
                key: const Key('depth_compositor_probe_btn'),
                onPressed: _runDepthProbe,
                child: Text(isMicro ? 'WGSL' : 'Validate WGSL & CPU Parity'),
              ),
            ],
          ),
        ],
      ),
    );
  }
}
