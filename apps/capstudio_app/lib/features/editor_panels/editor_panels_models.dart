// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

/// Active studio panel tab in [EditorPanelsScreen].
enum EditorPanelTab {
  bRoll('B-Roll & Stock', 'B-Roll'),
  transitionsZoom('Transitions & Zoom', 'Motion'),
  hookTitle('Hook Title', 'Hook'),
  wgslEffects('WGSL & Color', 'WGSL');

  const EditorPanelTab(this.label, this.shortLabel);

  /// Full label for standard and desktop layouts.
  final String label;

  /// Compact label for micro (`120x240`) layouts.
  final String shortLabel;
}

/// Media asset type in the offline/stock catalog.
enum StockMediaKind {
  video('Video'),
  image('Image'),
  motionGraphic('Motion');

  const StockMediaKind(this.label);

  /// Human-readable media kind label.
  final String label;
}

/// Safe-zone vertical placement for Hook Title overlays.
enum HookSafeZone {
  topSafe('Top Safe', 0.14),
  upperThird('Upper Third', 0.28),
  centerSafe('Center', 0.50),
  lowerThird('Lower Third', 0.74);

  const HookSafeZone(this.label, this.normalizedY);

  /// Human-readable safe-zone label.
  final String label;

  /// Normalized vertical position in `[0.0, 1.0]`.
  final double normalizedY;
}

/// Immutable multi-track B-Roll clip placement on the timeline.
class BRollClip {
  /// Creates a B-Roll clip placement.
  const BRollClip({
    required this.id,
    required this.title,
    required this.trackIndex,
    required this.startMs,
    required this.durationMs,
    this.stockAssetId,
    this.isPictureInPicture = false,
  });

  final String id;
  final String title;
  final int trackIndex;
  final int startMs;
  final int durationMs;
  final String? stockAssetId;
  final bool isPictureInPicture;

  /// Exclusive end timestamp in milliseconds.
  int get endMs => startMs + durationMs;

  /// Returns a copy with selectively updated fields.
  BRollClip copyWith({
    String? title,
    int? trackIndex,
    int? startMs,
    int? durationMs,
    String? stockAssetId,
    bool? isPictureInPicture,
  }) {
    return BRollClip(
      id: id,
      title: title ?? this.title,
      trackIndex: trackIndex ?? this.trackIndex,
      startMs: startMs ?? this.startMs,
      durationMs: durationMs ?? this.durationMs,
      stockAssetId: stockAssetId ?? this.stockAssetId,
      isPictureInPicture: isPictureInPicture ?? this.isPictureInPicture,
    );
  }
}

/// Immutable offline/stock media catalog item.
class StockMediaAsset {
  /// Creates a stock media catalog entry.
  const StockMediaAsset({
    required this.id,
    required this.title,
    required this.category,
    required this.kind,
    required this.durationMs,
    required this.aspectRatioLabel,
    required this.tags,
    this.isOfflineBundled = true,
  });

  final String id;
  final String title;
  final String category;
  final StockMediaKind kind;
  final int durationMs;
  final String aspectRatioLabel;
  final List<String> tags;
  final bool isOfflineBundled;
}

/// Immutable transition preset definition.
class TransitionPreset {
  /// Creates a transition preset.
  const TransitionPreset({
    required this.id,
    required this.name,
    required this.description,
    required this.defaultDurationMs,
    required this.icon,
    this.isNew = false,
  });

  final String id;
  final String name;
  final String description;
  final int defaultDurationMs;
  final IconData icon;
  final bool isNew;
}

/// Immutable camera zoom preset definition.
class CameraZoomPreset {
  /// Creates a camera zoom preset.
  const CameraZoomPreset({
    required this.id,
    required this.name,
    required this.category,
    required this.description,
    required this.scale,
    required this.icon,
  });

  final String id;
  final String name;
  final String category;
  final String description;
  final double scale;
  final IconData icon;
}

/// Immutable Hook Title overlay settings.
class HookTitleSettings {
  /// Creates hook title settings.
  const HookTitleSettings({
    this.text = '3 Seconds That Change Everything',
    this.badge = 'HOOK',
    this.durationMs = 3000,
    this.safeZone = HookSafeZone.topSafe,
    this.isEnabled = true,
  });

  final String text;
  final String badge;
  final int durationMs;
  final HookSafeZone safeZone;
  final bool isEnabled;

  /// Returns a copy with selectively updated fields.
  HookTitleSettings copyWith({
    String? text,
    String? badge,
    int? durationMs,
    HookSafeZone? safeZone,
    bool? isEnabled,
  }) {
    return HookTitleSettings(
      text: text ?? this.text,
      badge: badge ?? this.badge,
      durationMs: durationMs ?? this.durationMs,
      safeZone: safeZone ?? this.safeZone,
      isEnabled: isEnabled ?? this.isEnabled,
    );
  }
}

/// Immutable WGSL color grading & post-processing shader parameters.
class WgslColorEffects {
  /// Creates WGSL shader effect parameters.
  const WgslColorEffects({
    this.exposure = 0.0,
    this.contrast = 1.0,
    this.saturation = 1.0,
    this.vignette = 0.0,
    this.grain = 0.0,
    this.lutPreset = 'None',
  });

  final double exposure;
  final double contrast;
  final double saturation;
  final double vignette;
  final double grain;
  final String lutPreset;

  /// Whether all shader parameters match their neutral default values.
  bool get isDefault =>
      exposure == 0.0 &&
      contrast == 1.0 &&
      saturation == 1.0 &&
      vignette == 0.0 &&
      grain == 0.0 &&
      lutPreset == 'None';

  /// Returns a copy with selectively updated parameters.
  WgslColorEffects copyWith({
    double? exposure,
    double? contrast,
    double? saturation,
    double? vignette,
    double? grain,
    String? lutPreset,
  }) {
    return WgslColorEffects(
      exposure: exposure ?? this.exposure,
      contrast: contrast ?? this.contrast,
      saturation: saturation ?? this.saturation,
      vignette: vignette ?? this.vignette,
      grain: grain ?? this.grain,
      lutPreset: lutPreset ?? this.lutPreset,
    );
  }
}

/// Twelve inter-scene video transition presets.
const List<TransitionPreset> kTransitionPresets = <TransitionPreset>[
  TransitionPreset(
    id: 'none',
    name: 'None',
    description: 'Direct cut without transition',
    defaultDurationMs: 0,
    icon: Icons.close,
  ),
  TransitionPreset(
    id: 'dissolve',
    name: 'Dissolve',
    description: 'Smooth cross-fade dissolve',
    defaultDurationMs: 350,
    icon: Icons.blur_linear,
  ),
  TransitionPreset(
    id: 'slide_in_top',
    name: 'Slide In Top',
    description: 'Incoming clip slides from top',
    defaultDurationMs: 300,
    icon: Icons.arrow_downward,
    isNew: true,
  ),
  TransitionPreset(
    id: 'slide_in_bottom',
    name: 'Slide In Bottom',
    description: 'Incoming clip slides from bottom',
    defaultDurationMs: 300,
    icon: Icons.arrow_upward,
    isNew: true,
  ),
  TransitionPreset(
    id: 'slide_in_left',
    name: 'Slide In Left',
    description: 'Incoming clip slides from left',
    defaultDurationMs: 300,
    icon: Icons.arrow_forward,
  ),
  TransitionPreset(
    id: 'slide_in_right',
    name: 'Slide In Right',
    description: 'Incoming clip slides from right',
    defaultDurationMs: 300,
    icon: Icons.arrow_back,
  ),
  TransitionPreset(
    id: 'zoom_blur_in',
    name: 'Zoom Blur In',
    description: 'Radial blur zoom punch into scene',
    defaultDurationMs: 400,
    icon: Icons.zoom_in_map,
    isNew: true,
  ),
  TransitionPreset(
    id: 'zoom_blur_out',
    name: 'Zoom Blur Out',
    description: 'Radial blur zoom pull out of scene',
    defaultDurationMs: 400,
    icon: Icons.zoom_out_map,
  ),
  TransitionPreset(
    id: 'shake_blur',
    name: 'Shake Blur',
    description: 'Impact camera shake transition',
    defaultDurationMs: 250,
    icon: Icons.vibration,
    isNew: true,
  ),
  TransitionPreset(
    id: 'film_burn',
    name: 'Film Burn',
    description: 'Warm analog lens flare burn',
    defaultDurationMs: 500,
    icon: Icons.wb_incandescent_outlined,
  ),
  TransitionPreset(
    id: 'paper_tear',
    name: 'Paper Tear',
    description: 'Textured paper rip reveal',
    defaultDurationMs: 450,
    icon: Icons.content_cut,
  ),
  TransitionPreset(
    id: 'glitch_rgb',
    name: 'Glitch RGB',
    description: 'Digital RGB split displacement cut',
    defaultDurationMs: 280,
    icon: Icons.broken_image_outlined,
  ),
];

/// Eight camera zoom presets spanning Ken Burns, Punch-In, and Whip-Zoom.
const List<CameraZoomPreset> kCameraZoomPresets = <CameraZoomPreset>[
  CameraZoomPreset(
    id: 'ken_burns_in',
    name: 'Ken Burns In',
    category: 'Ken Burns',
    description: '1.15x slow continuous push-in',
    scale: 1.15,
    icon: Icons.crop_free,
  ),
  CameraZoomPreset(
    id: 'ken_burns_out',
    name: 'Ken Burns Out',
    category: 'Ken Burns',
    description: '0.90x slow drift zoom out',
    scale: 0.90,
    icon: Icons.fullscreen_exit,
  ),
  CameraZoomPreset(
    id: 'punch_in_fast',
    name: 'Punch-In Fast',
    category: 'Punch-In',
    description: '1.35x rapid linear punch-in',
    scale: 1.35,
    icon: Icons.zoom_in,
  ),
  CameraZoomPreset(
    id: 'crash_zoom',
    name: 'Crash Zoom',
    category: 'Punch-In',
    description: '2.00x dramatic snap zoom',
    scale: 2.00,
    icon: Icons.filter_center_focus,
  ),
  CameraZoomPreset(
    id: 'whip_zoom_in',
    name: 'Whip Zoom In',
    category: 'Whip-Zoom',
    description: '1.65x kinetic whip-pan zoom in',
    scale: 1.65,
    icon: Icons.speed,
  ),
  CameraZoomPreset(
    id: 'whip_zoom_out',
    name: 'Whip Zoom Out',
    category: 'Whip-Zoom',
    description: '0.85x snap whip zoom out to wide',
    scale: 0.85,
    icon: Icons.zoom_out,
  ),
  CameraZoomPreset(
    id: 'smooth_hold',
    name: 'Smooth Hold',
    category: 'Loop',
    description: '1.12x subtle breathing hold',
    scale: 1.12,
    icon: Icons.all_inclusive,
  ),
  CameraZoomPreset(
    id: 'step_in_out',
    name: 'Step In-Out',
    category: 'Multi-Step',
    description: '1.30x step in on keyword then return',
    scale: 1.30,
    icon: Icons.compare_arrows,
  ),
];

/// Available WGSL 3D LUT presets.
const List<String> kWgslLutPresets = <String>[
  'None',
  'Teal & Orange',
  'Kodak 2383',
  'Noir Mono',
  'Warm Sunset',
  'Cyber Neon',
];

/// Offline bundled & stock media catalog for B-Roll placement.
const List<StockMediaAsset> kOfflineStockCatalog = <StockMediaAsset>[
  StockMediaAsset(
    id: 'stk_neon_city',
    title: 'Neon City Timelapse',
    category: 'Cinematic',
    kind: StockMediaKind.video,
    durationMs: 4000,
    aspectRatioLabel: '9:16',
    tags: <String>['city', 'night', 'neon', 'timelapse'],
  ),
  StockMediaAsset(
    id: 'stk_code_macro',
    title: 'Code Terminal Macro',
    category: 'Tech',
    kind: StockMediaKind.video,
    durationMs: 3000,
    aspectRatioLabel: '16:9',
    tags: <String>['code', 'developer', 'tech', 'screen'],
  ),
  StockMediaAsset(
    id: 'stk_mountain_mist',
    title: 'Alpine Sunrise Mist',
    category: 'Nature',
    kind: StockMediaKind.video,
    durationMs: 5000,
    aspectRatioLabel: '16:9',
    tags: <String>['nature', 'mountain', 'sunrise', 'calm'],
  ),
  StockMediaAsset(
    id: 'stk_studio_desk',
    title: 'Minimal Creator Desk',
    category: 'Lifestyle',
    kind: StockMediaKind.image,
    durationMs: 2500,
    aspectRatioLabel: '9:16',
    tags: <String>['desk', 'creator', 'workspace', 'minimal'],
  ),
  StockMediaAsset(
    id: 'stk_chart_pulse',
    title: 'Growth Chart Overlay',
    category: 'Business',
    kind: StockMediaKind.motionGraphic,
    durationMs: 3000,
    aspectRatioLabel: '16:9',
    tags: <String>['finance', 'chart', 'growth', 'kpi'],
  ),
  StockMediaAsset(
    id: 'stk_coffee_pour',
    title: 'Slow-Mo Espresso Pour',
    category: 'Lifestyle',
    kind: StockMediaKind.video,
    durationMs: 3500,
    aspectRatioLabel: '9:16',
    tags: <String>['coffee', 'morning', 'slowmo', 'cafe'],
  ),
  StockMediaAsset(
    id: 'stk_circuit_glow',
    title: 'GPU Shader Wave',
    category: 'Tech',
    kind: StockMediaKind.motionGraphic,
    durationMs: 4000,
    aspectRatioLabel: '16:9',
    tags: <String>['wgsl', 'shader', 'abstract', 'gpu'],
  ),
  StockMediaAsset(
    id: 'stk_forest_drone',
    title: 'Canopy Drone Glide',
    category: 'Nature',
    kind: StockMediaKind.video,
    durationMs: 4500,
    aspectRatioLabel: '16:9',
    tags: <String>['forest', 'drone', 'aerial', 'green'],
  ),
];
