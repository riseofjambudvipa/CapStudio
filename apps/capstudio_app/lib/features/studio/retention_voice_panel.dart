// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors
// =============================================================================
// CapStudio — Viral Retention Coach & Broadcast Voice Enhance Liquid Glass Panel
// Module:      apps/capstudio_app/lib/features/studio/retention_voice_panel.dart
// Purpose:     2-tab Apple Liquid Glass panel for 3s Hook & Retention Coach
//              with 1-tap fixes and Broadcast Voice Enhance DSP controls,
//              backed by live Rust C-ABI FFI with graceful fallback.
// Invariants:  package:material_ui/material_ui.dart only; strictly <350 LOC.
// =============================================================================

import 'package:material_ui/material_ui.dart';
import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import 'retention_voice_controller.dart';

export 'retention_voice_controller.dart';

/// Responsive 2-tab Apple Liquid Glass panel for Retention Coach & Voice Enhance.
class RetentionVoicePanel extends StatefulWidget {
  const RetentionVoicePanel({
    super.key, this.controller, this.engineService, this.initialTab = RetentionVoiceTab.retentionCoach,
  });
  final RetentionVoiceController? controller;
  final CapStudioEngineService? engineService;
  final RetentionVoiceTab initialTab;

  @override
  State<RetentionVoicePanel> createState() => _RetentionVoicePanelState();
}

class _RetentionVoicePanelState extends State<RetentionVoicePanel> {
  late RetentionVoiceTab _tab;
  RetentionVoiceController? _ownedController;

  RetentionVoiceController get _ctrl => widget.controller ?? _ownedController!;

  @override
  void initState() {
    super.initState();
    _tab = widget.initialTab;
    if (widget.controller == null) {
      _ownedController = RetentionVoiceController(engineService: widget.engineService);
    }
  }

  @override
  void didUpdateWidget(covariant RetentionVoicePanel oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.controller != widget.controller || oldWidget.engineService != widget.engineService) {
      if (widget.controller == null) {
        _ownedController?.dispose();
        _ownedController = RetentionVoiceController(engineService: widget.engineService);
      } else if (_ownedController != null) {
        _ownedController!.dispose();
        _ownedController = null;
      }
    }
  }

  @override
  void dispose() {
    _ownedController?.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: _ctrl,
      builder: (BuildContext _, Widget? _) => LayoutBuilder(
        builder: (BuildContext _, BoxConstraints constraints) {
          final bool micro = constraints.maxWidth < 210;
          final bool native = _ctrl.engineBackend == StudioProBackend.rustNativeFfi;
          return Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              SingleChildScrollView(
                scrollDirection: Axis.horizontal,
                child: StudioSegmentedControl<RetentionVoiceTab>(
                  key: const ValueKey<String>('rv_tab_control'), compact: true, selected: _tab,
                  onChanged: (RetentionVoiceTab next) => setState(() => _tab = next),
                  items: RetentionVoiceTab.values
                      .map((RetentionVoiceTab t) => StudioSegmentItem<RetentionVoiceTab>(
                            value: t, label: t.label, icon: micro ? null : t.icon,
                          ))
                      .toList(growable: false),
                ),
              ),
              SizedBox(height: micro ? 4 : 6),
              Wrap(
                alignment: WrapAlignment.spaceBetween, crossAxisAlignment: WrapCrossAlignment.center, spacing: 6, runSpacing: 4,
                children: <Widget>[
                  _fitBadge(
                    key: const ValueKey<String>('rv_engine_backend_badge'),
                    label: _ctrl.engineBackend.label,
                    accent: native ? StudioTokens.accentMint : StudioTokens.accentAmber,
                    icon: native ? Icons.memory_rounded : Icons.offline_bolt_rounded,
                  ),
                  _fitChip(
                    key: const ValueKey<String>('rv_sync_rust_btn'),
                    icon: Icons.sync_rounded,
                    label: _tab == RetentionVoiceTab.retentionCoach ? 'Analyze' : 'Preview DSP',
                    active: false, accent: StudioTokens.accentCyan,
                    onTap: () => _tab == RetentionVoiceTab.retentionCoach
                        ? _ctrl.syncRetentionFromEngine()
                        : _ctrl.syncVoicePreviewFromEngine(),
                  ),
                ],
              ),
              SizedBox(height: micro ? 6 : 8),
              Expanded(
                child: SingleChildScrollView(
                  padding: EdgeInsets.only(bottom: micro ? 4 : 8),
                  child: switch (_tab) {
                    RetentionVoiceTab.retentionCoach => _buildRetentionCoach(micro),
                    RetentionVoiceTab.voiceEnhance => _buildVoiceEnhance(micro),
                  },
                ),
              ),
            ],
          );
        },
      ),
    );
  }

  Widget _buildRetentionCoach(bool micro) {
    final int hook = _ctrl.hookScore;
    final Color accent = hook >= 80
        ? StudioTokens.accentMint
        : (hook >= 65 ? StudioTokens.accentCyan : StudioTokens.accentAmber);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        _header('3s Hook & Retention', 'Overall ${_ctrl.overallScore}/100'),
        const SizedBox(height: 8),
        StudioGlassPanel(
          radius: 14, padding: EdgeInsets.all(micro ? 8 : 10), blurSigma: 0,
          borderColor: accent.withValues(alpha: 0.45),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Wrap(
                alignment: WrapAlignment.spaceBetween, crossAxisAlignment: WrapCrossAlignment.center, spacing: 6, runSpacing: 6,
                children: <Widget>[
                  _fitBadge(key: const ValueKey<String>('rv_hook_score_badge'), label: 'Hook Score $hook/100',
                      accent: accent, icon: Icons.bolt_rounded),
                  if (_ctrl.appliedCount > 0)
                    _fitChip(key: const ValueKey<String>('rv_reset_suggestions'), icon: Icons.restart_alt_rounded,
                        label: 'Reset', active: false, accent: StudioTokens.accentAmber, onTap: _ctrl.resetSuggestions),
                ],
              ),
              const SizedBox(height: 8),
              _meterBar(hook / 100.0, accent, micro),
              const SizedBox(height: 8),
              Wrap(spacing: 6, runSpacing: 6, children: <Widget>[
                _fitBadge(label: '3s Pace: ${_ctrl.hookWpm} WPM', accent: StudioTokens.accentCyan),
                _fitBadge(label: 'Dead Air: ${_ctrl.deadAirMs} ms', accent: StudioTokens.accentAmber),
                _fitBadge(label: 'Fixes: ${_ctrl.appliedCount}/${_ctrl.suggestions.length}', accent: StudioTokens.accentMint),
              ]),
            ],
          ),
        ),
        const SizedBox(height: 10),
        _header('Actionable Fixes', '1-Tap Apply'),
        const SizedBox(height: 8),
        for (final RetentionSuggestion s in _ctrl.suggestions) ...<Widget>[
          _buildSuggestionCard(s, micro),
          const SizedBox(height: 8),
        ],
      ],
    );
  }

  Widget _buildSuggestionCard(RetentionSuggestion s, bool micro) => StudioGlassPanel(
        key: ValueKey<String>('rv_suggestion_${s.id}'),
        radius: 12, padding: EdgeInsets.all(micro ? 8 : 10), blurSigma: 0,
        borderColor: s.applied ? StudioTokens.accentMint.withValues(alpha: 0.5) : StudioTokens.borderGlass,
        color: s.applied ? StudioTokens.accentMint.withValues(alpha: 0.08) : StudioTokens.cardBg,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Wrap(
              alignment: WrapAlignment.spaceBetween, crossAxisAlignment: WrapCrossAlignment.center, spacing: 6, runSpacing: 4,
              children: <Widget>[
                Text(s.title, maxLines: 1, overflow: TextOverflow.ellipsis,
                    style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 11, fontWeight: FontWeight.w700)),
                _fitBadge(label: '+${s.hookBoost} Hook', accent: s.applied ? StudioTokens.accentMint : StudioTokens.accentCyan),
              ],
            ),
            const SizedBox(height: 4),
            Text(s.detail, maxLines: 2, overflow: TextOverflow.ellipsis,
                style: const TextStyle(color: StudioTokens.textMuted, fontSize: 10)),
            const SizedBox(height: 8),
            Align(
              alignment: AlignmentDirectional.centerEnd,
              child: _fitChip(
                key: ValueKey<String>('rv_apply_${s.id}'),
                icon: s.applied ? Icons.check_circle_rounded : Icons.auto_fix_high_rounded,
                label: s.applied ? 'Applied' : 'Apply', active: s.applied, enabled: !s.applied,
                accent: s.applied ? StudioTokens.accentMint : StudioTokens.accentCyan,
                onTap: () => _ctrl.applySuggestion(s.id),
              ),
            ),
          ],
        ),
      );

  Widget _buildVoiceEnhance(bool micro) {
    final double snr = _ctrl.estimatedSnrGainDb;
    final String presence = '${_ctrl.presenceBoostDb >= 0 ? '+' : ''}${_ctrl.presenceBoostDb.toStringAsFixed(1)} dB';
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        _header('Broadcast Voice Enhance', '+${snr.toStringAsFixed(1)} dB SNR'),
        const SizedBox(height: 8),
        Wrap(
          spacing: 6, runSpacing: 6,
          children: VoicePreset.values.map((VoicePreset preset) => _fitChip(
                key: ValueKey<String>('rv_preset_${preset.name}'),
                icon: preset.icon, label: preset.label, active: _ctrl.voicePreset == preset,
                onTap: () => _ctrl.selectPreset(preset),
              )).toList(growable: false),
        ),
        const SizedBox(height: 10),
        _slider('Noise Reduction', '${(_ctrl.noiseReduction * 100).round()}%',
            const ValueKey<String>('rv_noise_reduction_slider'), _ctrl.noiseReduction, 0.0, 1.0, _ctrl.setNoiseReduction),
        _toggle('80 Hz Rumble HPF', _ctrl.rumbleHighpassEnabled,
            const ValueKey<String>('rv_rumble_hpf_switch'), _ctrl.setRumbleHighpassEnabled),
        _slider('Presence Boost', presence,
            const ValueKey<String>('rv_presence_boost_slider'), _ctrl.presenceBoostDb, -6.0, 12.0, _ctrl.setPresenceBoostDb),
        const SizedBox(height: 8),
        StudioGlassPanel(
          key: const ValueKey<String>('rv_snr_readout_card'),
          radius: 12, padding: EdgeInsets.all(micro ? 8 : 10), blurSigma: 0,
          borderColor: StudioTokens.accentMint.withValues(alpha: 0.4),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Wrap(
                alignment: WrapAlignment.spaceBetween, crossAxisAlignment: WrapCrossAlignment.center, spacing: 6, runSpacing: 4,
                children: <Widget>[
                  Text('Estimated SNR Gain', maxLines: 1, overflow: TextOverflow.ellipsis,
                      style: TextStyle(color: StudioGlassTheme.of(context).textSecondary, fontSize: 10.5, fontWeight: FontWeight.w600)),
                  Text('+${snr.toStringAsFixed(1)} dB', key: const ValueKey<String>('rv_snr_value_text'),
                      style: TextStyle(color: adaptiveAccentInk(context, StudioTokens.accentMint), fontSize: 12, fontWeight: FontWeight.w700)),
                ],
              ),
              const SizedBox(height: 6),
              _meterBar((snr / 24.0).clamp(0.0, 1.0), StudioTokens.accentMint, micro),
              const SizedBox(height: 6),
              Text(
                'Preset: ${_ctrl.voicePreset.label} · ${_ctrl.rumbleHighpassEnabled ? '80 Hz HPF On' : 'HPF Bypassed'}'
                '${_ctrl.nativePeakDbfs != null ? ' · Peak ${_ctrl.nativePeakDbfs!.toStringAsFixed(1)} dBFS' : ''}',
                maxLines: 1, overflow: TextOverflow.ellipsis,
                style: TextStyle(color: StudioGlassTheme.of(context).textMuted, fontSize: 10),
              ),
            ],
          ),
        ),
      ],
    );
  }

  Widget _meterBar(double value, Color color, bool micro) => ClipRRect(
        borderRadius: BorderRadius.circular(999),
        child: SizedBox(height: micro ? 6 : 8, child: LinearProgressIndicator(
          value: value, backgroundColor: StudioGlassTheme.of(context).borderGlass, valueColor: AlwaysStoppedAnimation<Color>(adaptiveAccentInk(context, color)),
        )),
      );

  Widget _fitBadge({Key? key, required String label, required Color accent, IconData? icon}) => FittedBox(
        fit: BoxFit.scaleDown, alignment: AlignmentDirectional.centerStart,
        child: StudioBadgePill(key: key, label: label, accent: accent, icon: icon),
      );

  Widget _fitChip({
    required Key key, required IconData icon, required String label, required bool active,
    bool enabled = true, Color accent = StudioTokens.accentCyan, required VoidCallback onTap,
  }) => FittedBox(
        fit: BoxFit.scaleDown, alignment: AlignmentDirectional.centerStart,
        child: StudioGlassActionChip(
            key: key, icon: icon, label: label, active: active, enabled: enabled, accent: accent, onTap: onTap),
      );

  Widget _header(String title, String badge) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    return Wrap(
      alignment: WrapAlignment.spaceBetween, crossAxisAlignment: WrapCrossAlignment.center, spacing: 6, runSpacing: 4,
      children: <Widget>[
        Text(title, maxLines: 1, overflow: TextOverflow.ellipsis,
            style: TextStyle(color: glass.textPrimary, fontSize: 12, fontWeight: FontWeight.w700)),
        _fitBadge(label: badge, accent: StudioTokens.accentCyan),
      ],
    );
  }

  Widget _slider(String label, String val, Key key, double value, double min, double max, ValueChanged<double> onChanged) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Color ink = adaptiveAccentInk(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Row(children: <Widget>[
          Expanded(child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis,
              style: TextStyle(color: glass.textSecondary, fontSize: 10.5, fontWeight: FontWeight.w600))),
          const SizedBox(width: 6),
          Text(val, style: TextStyle(color: ink, fontSize: 10.5, fontWeight: FontWeight.w700)),
        ]),
        Semantics(
          label: label,
          value: val,
          slider: true,
          child: SliderTheme(
            data: SliderTheme.of(context).copyWith(
              trackHeight: 3, thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 6),
              overlayShape: const RoundSliderOverlayShape(overlayRadius: 12), activeTrackColor: ink,
              inactiveTrackColor: glass.borderGlass, thumbColor: glass.textPrimary,
            ),
            child: Slider(
              key: key,
              value: value,
              min: min,
              max: max,
              semanticFormatterCallback: (double v) => max <= 1.0 ? '${(v * 100).round()} percent' : '${v.toStringAsFixed(1)} decibels',
              onChanged: onChanged,
            ),
          ),
        ),
      ],
    );
  }

  Widget _toggle(String label, bool value, Key key, ValueChanged<bool> onChanged) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    return Row(
      children: <Widget>[
        Expanded(child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis,
            style: TextStyle(color: glass.textSecondary, fontSize: 11, fontWeight: FontWeight.w600))),
        Switch(key: key, value: value, activeThumbColor: adaptiveAccentInk(context), onChanged: onChanged),
      ],
    );
  }
}
