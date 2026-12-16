// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors
// =============================================================================
// CapStudio — Viral Retention Coach & Broadcast Voice Enhance Liquid Glass Panel
// Module:      apps/capstudio_app/lib/features/studio/retention_voice_panel.dart
// Purpose:     2-tab Apple Liquid Glass panel for 3s Hook & Retention Coach
//              with 1-tap fixes and Broadcast Voice Enhance DSP controls.
// Invariants:  package:material_ui/material_ui.dart only; strictly <450 LOC.
// =============================================================================

import 'package:material_ui/material_ui.dart';
import '../../core/theme/studio_glass.dart';

/// Two primary tabs of [RetentionVoicePanel].
enum RetentionVoiceTab {
  retentionCoach('Retention Coach', Icons.insights_rounded),
  voiceEnhance('Voice Enhance', Icons.graphic_eq_rounded);
  const RetentionVoiceTab(this.label, this.icon);
  final String label;
  final IconData icon;
}

/// Broadcast voice enhancement DSP presets.
enum VoicePreset {
  podcastWarm('Podcast Warm', Icons.podcasts_rounded),
  shortsCrisp('Shorts Crisp', Icons.bolt_rounded),
  noiseGateClean('Noise Gate Clean', Icons.noise_aware_rounded),
  custom('Custom', Icons.tune_rounded);
  const VoicePreset(this.label, this.icon);
  final String label;
  final IconData icon;
}

/// Actionable 3-second retention improvement suggestion.
class RetentionSuggestion {
  const RetentionSuggestion({
    required this.id, required this.title, required this.detail,
    required this.hookBoost, required this.overallBoost,
    this.deadAirReductionMs = 0, this.wpmDelta = 0, this.applied = false,
  });

  final String id, title, detail;
  final int hookBoost, overallBoost, deadAirReductionMs, wpmDelta;
  final bool applied;

  RetentionSuggestion copyWith({bool? applied}) => RetentionSuggestion(
        id: id, title: title, detail: detail, hookBoost: hookBoost, overallBoost: overallBoost,
        deadAirReductionMs: deadAirReductionMs, wpmDelta: wpmDelta, applied: applied ?? this.applied,
      );
}

const List<RetentionSuggestion> _kDefaultSuggestions = <RetentionSuggestion>[
  RetentionSuggestion(
    id: 'trim_dead_air', title: 'Trim 0.55s Opening Silence',
    detail: 'Remove leading breath pause before word #1 to lock 3s retention.',
    hookBoost: 14, overallBoost: 8, deadAirReductionMs: 550, wpmDelta: 12,
  ),
  RetentionSuggestion(
    id: 'punch_hook_caption', title: 'Add Kinetic 3s Hook Pop',
    detail: 'Trigger spring-scale word highlight at 0.4s for scroll-stop lift.',
    hookBoost: 12, overallBoost: 9, wpmDelta: 8,
  ),
  RetentionSuggestion(
    id: 'tighten_pacing', title: 'Tighten First-3s Cadence',
    detail: 'Compress mid-phrase gap to hit optimal 150–165 WPM hook pace.',
    hookBoost: 8, overallBoost: 7, deadAirReductionMs: 210, wpmDelta: 14,
  ),
];

/// Reactive state controller for Viral Retention Coach & Broadcast Voice Enhance.
class RetentionVoiceController extends ChangeNotifier {
  RetentionVoiceController({
    int baseHookScore = 64, int baseOverallScore = 71, int baseHookWpm = 128, int baseDeadAirMs = 840,
    List<RetentionSuggestion>? initialSuggestions,
  })  : _baseHookScore = baseHookScore.clamp(0, 100),
        _baseOverallScore = baseOverallScore.clamp(0, 100),
        _baseHookWpm = baseHookWpm.clamp(60, 260),
        _baseDeadAirMs = baseDeadAirMs.clamp(0, 10000),
        _suggestions = List<RetentionSuggestion>.from(initialSuggestions ?? _kDefaultSuggestions);

  final int _baseHookScore, _baseOverallScore, _baseHookWpm, _baseDeadAirMs;
  final List<RetentionSuggestion> _suggestions;

  VoicePreset _voicePreset = VoicePreset.podcastWarm;
  double _noiseReduction = 0.45;
  bool _rumbleHighpassEnabled = true;
  double _presenceBoostDb = 2.5;

  int get hookScore => (_baseHookScore + _sumApplied((RetentionSuggestion s) => s.hookBoost)).clamp(0, 100);
  int get overallScore => (_baseOverallScore + _sumApplied((RetentionSuggestion s) => s.overallBoost)).clamp(0, 100);
  int get hookWpm => (_baseHookWpm + _sumApplied((RetentionSuggestion s) => s.wpmDelta)).clamp(60, 260);
  int get deadAirMs => (_baseDeadAirMs - _sumApplied((RetentionSuggestion s) => s.deadAirReductionMs)).clamp(0, 10000);
  List<RetentionSuggestion> get suggestions => List<RetentionSuggestion>.unmodifiable(_suggestions);
  int get appliedCount => _suggestions.where((RetentionSuggestion s) => s.applied).length;

  VoicePreset get voicePreset => _voicePreset;
  double get noiseReduction => _noiseReduction;
  bool get rumbleHighpassEnabled => _rumbleHighpassEnabled;
  double get presenceBoostDb => _presenceBoostDb;

  double get estimatedSnrGainDb {
    final double nrGain = _noiseReduction * 14.0;
    final double hpfGain = _rumbleHighpassEnabled ? 2.4 : 0.0;
    final double presenceGain = _presenceBoostDb >= 0 ? _presenceBoostDb * 0.35 : _presenceBoostDb * 0.2;
    return double.parse((nrGain + hpfGain + presenceGain).clamp(0.0, 24.0).toStringAsFixed(1));
  }

  int _sumApplied(int Function(RetentionSuggestion) pick) {
    int total = 0;
    for (final RetentionSuggestion s in _suggestions) {
      if (s.applied) total += pick(s);
    }
    return total;
  }

  bool applySuggestion(String id) {
    final int idx = _suggestions.indexWhere((RetentionSuggestion s) => s.id == id);
    if (idx < 0 || _suggestions[idx].applied) return false;
    _suggestions[idx] = _suggestions[idx].copyWith(applied: true);
    notifyListeners();
    return true;
  }

  void resetSuggestions() {
    bool changed = false;
    for (int i = 0; i < _suggestions.length; i++) {
      if (_suggestions[i].applied) {
        _suggestions[i] = _suggestions[i].copyWith(applied: false);
        changed = true;
      }
    }
    if (changed) notifyListeners();
  }

  void selectPreset(VoicePreset preset) {
    _voicePreset = preset;
    switch (preset) {
      case VoicePreset.podcastWarm:
        _noiseReduction = 0.45; _rumbleHighpassEnabled = true; _presenceBoostDb = 2.5;
      case VoicePreset.shortsCrisp:
        _noiseReduction = 0.72; _rumbleHighpassEnabled = true; _presenceBoostDb = 6.0;
      case VoicePreset.noiseGateClean:
        _noiseReduction = 0.90; _rumbleHighpassEnabled = true; _presenceBoostDb = 1.0;
      case VoicePreset.custom:
        break;
    }
    notifyListeners();
  }

  void setNoiseReduction(double value) {
    _noiseReduction = value.clamp(0.0, 1.0);
    _voicePreset = VoicePreset.custom;
    notifyListeners();
  }

  void setRumbleHighpassEnabled(bool enabled) {
    _rumbleHighpassEnabled = enabled;
    _voicePreset = VoicePreset.custom;
    notifyListeners();
  }

  void setPresenceBoostDb(double db) {
    _presenceBoostDb = db.clamp(-6.0, 12.0);
    _voicePreset = VoicePreset.custom;
    notifyListeners();
  }
}

/// Responsive 2-tab Apple Liquid Glass panel for Retention Coach & Voice Enhance.
class RetentionVoicePanel extends StatefulWidget {
  const RetentionVoicePanel({super.key, this.controller, this.initialTab = RetentionVoiceTab.retentionCoach});
  final RetentionVoiceController? controller;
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
    if (widget.controller == null) _ownedController = RetentionVoiceController();
  }

  @override
  void didUpdateWidget(covariant RetentionVoicePanel oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.controller != widget.controller) {
      if (widget.controller == null && _ownedController == null) {
        _ownedController = RetentionVoiceController();
      } else if (widget.controller != null && _ownedController != null) {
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
              SizedBox(height: micro ? 6 : 10),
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
              alignment: Alignment.centerRight,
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
                  const Text('Estimated SNR Gain', maxLines: 1, overflow: TextOverflow.ellipsis,
                      style: TextStyle(color: StudioTokens.textSecondary, fontSize: 10.5, fontWeight: FontWeight.w600)),
                  Text('+${snr.toStringAsFixed(1)} dB', key: const ValueKey<String>('rv_snr_value_text'),
                      style: const TextStyle(color: StudioTokens.accentMint, fontSize: 12, fontWeight: FontWeight.w700)),
                ],
              ),
              const SizedBox(height: 6),
              _meterBar((snr / 24.0).clamp(0.0, 1.0), StudioTokens.accentMint, micro),
              const SizedBox(height: 6),
              Text('Preset: ${_ctrl.voicePreset.label} · ${_ctrl.rumbleHighpassEnabled ? '80 Hz HPF On' : 'HPF Bypassed'}',
                  maxLines: 1, overflow: TextOverflow.ellipsis,
                  style: const TextStyle(color: StudioTokens.textMuted, fontSize: 10)),
            ],
          ),
        ),
      ],
    );
  }

  Widget _meterBar(double value, Color color, bool micro) => ClipRRect(
        borderRadius: BorderRadius.circular(999),
        child: SizedBox(height: micro ? 6 : 8, child: LinearProgressIndicator(
          value: value, backgroundColor: Colors.white.withValues(alpha: 0.08), valueColor: AlwaysStoppedAnimation<Color>(color),
        )),
      );

  Widget _fitBadge({Key? key, required String label, required Color accent, IconData? icon}) => FittedBox(
        fit: BoxFit.scaleDown, alignment: Alignment.centerLeft,
        child: StudioBadgePill(key: key, label: label, accent: accent, icon: icon),
      );

  Widget _fitChip({
    required Key key, required IconData icon, required String label, required bool active,
    bool enabled = true, Color accent = StudioTokens.accentCyan, required VoidCallback onTap,
  }) => FittedBox(
        fit: BoxFit.scaleDown, alignment: Alignment.centerLeft,
        child: StudioGlassActionChip(
            key: key, icon: icon, label: label, active: active, enabled: enabled, accent: accent, onTap: onTap),
      );

  Widget _header(String title, String badge) => Wrap(
        alignment: WrapAlignment.spaceBetween, crossAxisAlignment: WrapCrossAlignment.center, spacing: 6, runSpacing: 4,
        children: <Widget>[
          Text(title, maxLines: 1, overflow: TextOverflow.ellipsis,
              style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 12, fontWeight: FontWeight.w700)),
          _fitBadge(label: badge, accent: StudioTokens.accentCyan),
        ],
      );

  Widget _slider(String label, String val, Key key, double value, double min, double max, ValueChanged<double> onChanged) =>
      Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Row(children: <Widget>[
            Expanded(child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis,
                style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 10.5, fontWeight: FontWeight.w600))),
            const SizedBox(width: 6),
            Text(val, style: const TextStyle(color: StudioTokens.accentCyan, fontSize: 10.5, fontWeight: FontWeight.w700)),
          ]),
          SliderTheme(
            data: SliderTheme.of(context).copyWith(
              trackHeight: 3, thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 6),
              overlayShape: const RoundSliderOverlayShape(overlayRadius: 12), activeTrackColor: StudioTokens.accentCyan,
              inactiveTrackColor: Colors.white.withValues(alpha: 0.12), thumbColor: StudioTokens.textPrimary,
            ),
            child: Slider(key: key, value: value, min: min, max: max, onChanged: onChanged),
          ),
        ],
      );

  Widget _toggle(String label, bool value, Key key, ValueChanged<bool> onChanged) => Row(
        children: <Widget>[
          Expanded(child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis,
              style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 11, fontWeight: FontWeight.w600))),
          Switch(key: key, value: value, activeThumbColor: StudioTokens.accentCyan, onChanged: onChanged),
        ],
      );
}
