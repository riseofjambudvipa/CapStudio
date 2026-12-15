// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'editor_panels_models.dart';

export 'editor_panels_models.dart';

/// State controller for CapStudio Editor Panels: B-Roll, Stock Media,
/// Transitions, Camera Zooms, Hook Title, and WGSL Color/Effects.
class EditorPanelsController extends ChangeNotifier {
  /// Creates an [EditorPanelsController] with optional initial B-Roll clips.
  EditorPanelsController({List<BRollClip>? initialClips})
    : _bRollClips = List<BRollClip>.of(initialClips ?? _defaultSeedClips);

  static const int maxTracks = 4;
  static const int maxTimelineMs = 300000;
  static const int minClipDurationMs = 200;
  static const int minTransitionDurationMs = 0;
  static const int maxTransitionDurationMs = 2000;
  static const int minHookDurationMs = 500;
  static const int maxHookDurationMs = 15000;

  static const List<BRollClip> _defaultSeedClips = <BRollClip>[
    BRollClip(
      id: 'broll_1',
      title: 'Neon City Timelapse',
      trackIndex: 0,
      startMs: 1000,
      durationMs: 4000,
      stockAssetId: 'stk_neon_city',
    ),
    BRollClip(
      id: 'broll_2',
      title: 'Growth Chart Overlay',
      trackIndex: 1,
      startMs: 2500,
      durationMs: 3000,
      stockAssetId: 'stk_chart_pulse',
      isPictureInPicture: true,
    ),
  ];

  final List<BRollClip> _bRollClips;
  int _nextClipSeq = 100;

  EditorPanelTab _activeTab = EditorPanelTab.bRoll;
  String? _lastValidationError;

  String _stockSearchQuery = '';
  String _stockCategoryFilter = 'All';
  StockMediaKind? _stockKindFilter;

  String _selectedTransitionId = 'dissolve';
  int _transitionDurationMs = 350;
  String _selectedZoomId = 'ken_burns_in';

  HookTitleSettings _hookTitle = const HookTitleSettings();
  WgslColorEffects _wgslEffects = const WgslColorEffects();

  /// Currently selected panel tab.
  EditorPanelTab get activeTab => _activeTab;

  /// Unmodifiable list of placed B-Roll clips sorted by track then start time.
  List<BRollClip> get bRollClips => List<BRollClip>.unmodifiable(_bRollClips);

  /// Most recent validation error message, or `null` when valid.
  String? get lastValidationError => _lastValidationError;

  /// Current stock search query.
  String get stockSearchQuery => _stockSearchQuery;

  /// Current stock category filter (`'All'` or a category name).
  String get stockCategoryFilter => _stockCategoryFilter;

  /// Current stock media kind filter (`null` means all kinds).
  StockMediaKind? get stockKindFilter => _stockKindFilter;

  /// Available stock categories including `'All'`.
  List<String> get stockCategories => const <String>[
    'All',
    'Cinematic',
    'Tech',
    'Nature',
    'Lifestyle',
    'Business',
  ];

  /// Filtered offline/stock catalog matching query, category, and media kind.
  List<StockMediaAsset> get filteredStockAssets {
    final String q = _stockSearchQuery.trim().toLowerCase();
    return kOfflineStockCatalog.where((StockMediaAsset asset) {
      if (_stockCategoryFilter != 'All' &&
          asset.category != _stockCategoryFilter) {
        return false;
      }
      if (_stockKindFilter != null && asset.kind != _stockKindFilter) {
        return false;
      }
      if (q.isEmpty) return true;
      final bool titleHit = asset.title.toLowerCase().contains(q);
      final bool catHit = asset.category.toLowerCase().contains(q);
      final bool tagHit = asset.tags.any((String t) => t.toLowerCase().contains(q));
      return titleHit || catHit || tagHit;
    }).toList(growable: false);
  }

  /// Active transition preset ID.
  String get selectedTransitionId => _selectedTransitionId;

  /// Active transition duration in milliseconds.
  int get transitionDurationMs => _transitionDurationMs;

  /// Active [TransitionPreset] metadata.
  TransitionPreset get selectedTransition => kTransitionPresets.firstWhere(
    (TransitionPreset p) => p.id == _selectedTransitionId,
    orElse: () => kTransitionPresets.first,
  );

  /// Active camera zoom preset ID.
  String get selectedZoomId => _selectedZoomId;

  /// Active [CameraZoomPreset] metadata.
  CameraZoomPreset get selectedZoom => kCameraZoomPresets.firstWhere(
    (CameraZoomPreset p) => p.id == _selectedZoomId,
    orElse: () => kCameraZoomPresets.first,
  );

  /// Current Hook Title overlay configuration.
  HookTitleSettings get hookTitle => _hookTitle;

  /// Current WGSL shader & color grading settings.
  WgslColorEffects get wgslEffects => _wgslEffects;

  /// Switches the active panel tab.
  void selectTab(EditorPanelTab tab) {
    if (_activeTab == tab) return;
    _activeTab = tab;
    notifyListeners();
  }

  /// Clears any displayed validation error.
  void clearValidationError() {
    if (_lastValidationError == null) return;
    _lastValidationError = null;
    notifyListeners();
  }

  bool _hasOverlap({
    required int trackIndex,
    required int startMs,
    required int endMs,
    String? excludeClipId,
  }) {
    for (final BRollClip clip in _bRollClips) {
      if (clip.id == excludeClipId || clip.trackIndex != trackIndex) continue;
      if (startMs < clip.endMs && endMs > clip.startMs) return true;
    }
    return false;
  }

  void _sortClips() {
    _bRollClips.sort((BRollClip a, BRollClip b) {
      final int trackCmp = a.trackIndex.compareTo(b.trackIndex);
      return trackCmp != 0 ? trackCmp : a.startMs.compareTo(b.startMs);
    });
  }

  /// Adds a B-Roll clip after validating bounds and per-track overlap.
  BRollClip? addBRollClip({
    required String title,
    required int trackIndex,
    required int startMs,
    required int durationMs,
    String? stockAssetId,
    bool isPictureInPicture = false,
  }) {
    final String cleanTitle = title.trim();
    if (cleanTitle.isEmpty) {
      _lastValidationError = 'Clip title cannot be empty.';
      notifyListeners();
      return null;
    }
    if (trackIndex < 0 || trackIndex >= maxTracks) {
      _lastValidationError = 'Track index must be between 0 and ${maxTracks - 1}.';
      notifyListeners();
      return null;
    }
    if (startMs < 0 || durationMs < minClipDurationMs) {
      _lastValidationError = 'Start must be >= 0 ms and duration >= $minClipDurationMs ms.';
      notifyListeners();
      return null;
    }
    final int endMs = startMs + durationMs;
    if (endMs > maxTimelineMs) {
      _lastValidationError = 'Clip exceeds maximum timeline length ($maxTimelineMs ms).';
      notifyListeners();
      return null;
    }
    if (_hasOverlap(trackIndex: trackIndex, startMs: startMs, endMs: endMs)) {
      _lastValidationError = 'Clip overlaps an existing B-Roll clip on Track ${trackIndex + 1}.';
      notifyListeners();
      return null;
    }
    final BRollClip clip = BRollClip(
      id: 'broll_${++_nextClipSeq}',
      title: cleanTitle,
      trackIndex: trackIndex,
      startMs: startMs,
      durationMs: durationMs,
      stockAssetId: stockAssetId,
      isPictureInPicture: isPictureInPicture,
    );
    _bRollClips.add(clip);
    _sortClips();
    _lastValidationError = null;
    notifyListeners();
    return clip;
  }

  /// Moves an existing B-Roll clip to [newTrackIndex] and [newStartMs].
  bool moveBRollClip(
    String clipId, {
    required int newTrackIndex,
    required int newStartMs,
  }) {
    final int idx = _bRollClips.indexWhere((BRollClip c) => c.id == clipId);
    if (idx < 0) {
      _lastValidationError = 'B-Roll clip not found.';
      notifyListeners();
      return false;
    }
    final BRollClip existing = _bRollClips[idx];
    final int newEndMs = newStartMs + existing.durationMs;
    if (newTrackIndex < 0 || newTrackIndex >= maxTracks) {
      _lastValidationError = 'Target track out of bounds.';
      notifyListeners();
      return false;
    }
    if (newStartMs < 0 || newEndMs > maxTimelineMs) {
      _lastValidationError = 'Target position out of timeline bounds.';
      notifyListeners();
      return false;
    }
    if (_hasOverlap(
      trackIndex: newTrackIndex,
      startMs: newStartMs,
      endMs: newEndMs,
      excludeClipId: clipId,
    )) {
      _lastValidationError = 'Target slot overlaps another clip on Track ${newTrackIndex + 1}.';
      notifyListeners();
      return false;
    }
    _bRollClips[idx] = existing.copyWith(
      trackIndex: newTrackIndex,
      startMs: newStartMs,
    );
    _sortClips();
    _lastValidationError = null;
    notifyListeners();
    return true;
  }

  /// Removes a B-Roll clip by [clipId].
  bool removeBRollClip(String clipId) {
    final int before = _bRollClips.length;
    _bRollClips.removeWhere((BRollClip c) => c.id == clipId);
    if (_bRollClips.length == before) {
      _lastValidationError = 'B-Roll clip not found.';
      notifyListeners();
      return false;
    }
    _lastValidationError = null;
    notifyListeners();
    return true;
  }

  /// Places a [StockMediaAsset] at [startMs] or the next available slot on [trackIndex].
  BRollClip? placeStockAsset(
    StockMediaAsset asset, {
    int trackIndex = 0,
    int? startMs,
    bool isPictureInPicture = false,
  }) {
    int targetStart = startMs ?? 0;
    if (startMs == null && trackIndex >= 0 && trackIndex < maxTracks) {
      for (final BRollClip clip in _bRollClips) {
        if (clip.trackIndex == trackIndex && clip.endMs > targetStart) {
          targetStart = clip.endMs;
        }
      }
    }
    return addBRollClip(
      title: asset.title,
      trackIndex: trackIndex,
      startMs: targetStart,
      durationMs: asset.durationMs,
      stockAssetId: asset.id,
      isPictureInPicture: isPictureInPicture,
    );
  }

  /// Updates stock media search text.
  void setStockSearchQuery(String query) {
    if (_stockSearchQuery == query) return;
    _stockSearchQuery = query;
    notifyListeners();
  }

  /// Updates stock media category filter.
  void setStockCategory(String category) {
    if (_stockCategoryFilter == category) return;
    _stockCategoryFilter = category;
    notifyListeners();
  }

  /// Updates stock media kind filter (`null` shows all).
  void setStockKind(StockMediaKind? kind) {
    if (_stockKindFilter == kind) return;
    _stockKindFilter = kind;
    notifyListeners();
  }

  /// Selects a transition preset by [id]; returns `false` if unknown.
  bool selectTransition(String id) {
    final int idx = kTransitionPresets.indexWhere((TransitionPreset p) => p.id == id);
    if (idx < 0) return false;
    _selectedTransitionId = id;
    _transitionDurationMs = kTransitionPresets[idx].defaultDurationMs;
    notifyListeners();
    return true;
  }

  /// Sets transition duration in milliseconds, clamped to `[0, 2000]`.
  void setTransitionDurationMs(int ms) {
    final int clamped = _selectedTransitionId == 'none'
        ? 0
        : ms.clamp(minTransitionDurationMs, maxTransitionDurationMs);
    if (_transitionDurationMs == clamped) return;
    _transitionDurationMs = clamped;
    notifyListeners();
  }

  /// Selects a camera zoom preset by [id]; returns `false` if unknown.
  bool selectZoom(String id) {
    if (!kCameraZoomPresets.any((CameraZoomPreset p) => p.id == id)) {
      return false;
    }
    _selectedZoomId = id;
    notifyListeners();
    return true;
  }

  /// Updates Hook Title text; rejects empty/whitespace-only input.
  bool setHookText(String text) {
    final String trimmed = text.trim();
    if (trimmed.isEmpty) {
      _lastValidationError = 'Hook title text cannot be empty.';
      notifyListeners();
      return false;
    }
    final String clamped = trimmed.length > 120 ? trimmed.substring(0, 120) : trimmed;
    _hookTitle = _hookTitle.copyWith(text: clamped);
    _lastValidationError = null;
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
    final int clamped = ms.clamp(minHookDurationMs, maxHookDurationMs);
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
    _lastValidationError = null;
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
}
