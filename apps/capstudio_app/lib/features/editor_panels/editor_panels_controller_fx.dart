// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

part of 'editor_panels_controller.dart';

mixin _EditorPanelsFxMixin on ChangeNotifier {
  HookTitleSettings _hookTitle = const HookTitleSettings();
  WgslColorEffects _wgslEffects = const WgslColorEffects();

  void _setValidationError(String? error);

  /// Current Hook Title overlay configuration.
  HookTitleSettings get hookTitle => _hookTitle;

  /// Current WGSL shader & color grading settings.
  WgslColorEffects get wgslEffects => _wgslEffects;

  /// Updates Hook Title text; rejects empty/whitespace-only input.
  bool setHookText(String text) {
    final String trimmed = text.trim();
    if (trimmed.isEmpty) {
      _setValidationError('Hook title text cannot be empty.');
      notifyListeners();
      return false;
    }
    final String clamped = trimmed.length > 120 ? trimmed.substring(0, 120) : trimmed;
    _hookTitle = _hookTitle.copyWith(text: clamped);
    _setValidationError(null);
    notifyListeners();
    return true;
  }

  /// Updates Hook Title badge label (max 32 chars).
  void setHookBadge(String badge) {
    final String trimmed = badge.trim();
    final String clamped = trimmed.length > 32 ? trimmed.substring(0, 32) : trimmed;
    _hookTitle = _hookTitle.copyWith(badge: clamped);
    notifyListeners();
  }

  /// Updates Hook Title duration in ms, clamped to `[500, 15000]`.
  void setHookDurationMs(int ms) {
    final int clamped = ms.clamp(EditorPanelsController.minHookDurationMs, EditorPanelsController.maxHookDurationMs);
    _hookTitle = _hookTitle.copyWith(durationMs: clamped);
    notifyListeners();
  }

  /// Updates Hook Title safe-zone position.
  void setHookSafeZone(HookSafeZone zone) {
    _hookTitle = _hookTitle.copyWith(safeZone: zone);
    notifyListeners();
  }

  /// Toggles Hook Title overlay visibility.
  void setHookEnabled(bool enabled) {
    _hookTitle = _hookTitle.copyWith(isEnabled: enabled);
    notifyListeners();
  }

  /// Resets Hook Title overlay to defaults.
  void resetHookTitle() {
    _hookTitle = const HookTitleSettings();
    _setValidationError(null);
    notifyListeners();
  }

  double? _sanitize(double value, double min, double max) {
    if (!value.isFinite) return null;
    return value.clamp(min, max).toDouble();
  }

  /// Sets WGSL exposure in `[-2.0, 2.0]`.
  void setExposure(double value) {
    final double? v = _sanitize(value, -2.0, 2.0);
    if (v == null) return;
    _wgslEffects = _wgslEffects.copyWith(exposure: v);
    notifyListeners();
  }

  /// Sets WGSL contrast in `[0.0, 2.0]`.
  void setContrast(double value) {
    final double? v = _sanitize(value, 0.0, 2.0);
    if (v == null) return;
    _wgslEffects = _wgslEffects.copyWith(contrast: v);
    notifyListeners();
  }

  /// Sets WGSL saturation in `[0.0, 2.0]`.
  void setSaturation(double value) {
    final double? v = _sanitize(value, 0.0, 2.0);
    if (v == null) return;
    _wgslEffects = _wgslEffects.copyWith(saturation: v);
    notifyListeners();
  }

  /// Sets WGSL vignette intensity in `[0.0, 1.0]`.
  void setVignette(double value) {
    final double? v = _sanitize(value, 0.0, 1.0);
    if (v == null) return;
    _wgslEffects = _wgslEffects.copyWith(vignette: v);
    notifyListeners();
  }

  /// Sets WGSL film grain intensity in `[0.0, 1.0]`.
  void setGrain(double value) {
    final double? v = _sanitize(value, 0.0, 1.0);
    if (v == null) return;
    _wgslEffects = _wgslEffects.copyWith(grain: v);
    notifyListeners();
  }

  /// Sets WGSL warmth/temperature in `[-1.0, 1.0]`.
  void setTemperature(double value) {
    final double? v = _sanitize(value, -1.0, 1.0);
    if (v == null) return;
    _wgslEffects = _wgslEffects.copyWith(temperature: v);
    notifyListeners();
  }

  /// Selects a WGSL LUT preset; returns `false` if not in [kWgslLutPresets].
  bool setLutPreset(String preset) {
    if (!kWgslLutPresets.contains(preset)) return false;
    _wgslEffects = _wgslEffects.copyWith(lutPreset: preset);
    notifyListeners();
    return true;
  }

  /// Resets all WGSL color & effects parameters to neutral defaults.
  void resetWgslEffects() {
    _wgslEffects = const WgslColorEffects();
    notifyListeners();
  }

  String _selectedSfxCue = 'whoosh';
  String _selectedEmphasisAnim = 'punch_in';

  /// Currently selected quick SFX trigger cue ID.
  String get selectedSfxCue => _selectedSfxCue;

  /// Currently selected emphasis animation preset ID.
  String get selectedEmphasisAnim => _selectedEmphasisAnim;

  /// Updates the selected quick SFX trigger cue ID.
  void setSelectedSfxCue(String cue) {
    final String normalized = cue.trim();
    if (normalized.isEmpty || normalized == _selectedSfxCue) return;
    _selectedSfxCue = normalized;
    notifyListeners();
  }

  /// Updates the selected emphasis animation preset ID.
  void setSelectedEmphasisAnim(String anim) {
    final String normalized = anim.trim();
    if (normalized.isEmpty || normalized == _selectedEmphasisAnim) return;
    _selectedEmphasisAnim = normalized;
    notifyListeners();
  }
}
