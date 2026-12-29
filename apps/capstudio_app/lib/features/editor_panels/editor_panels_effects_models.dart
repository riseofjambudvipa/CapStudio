// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'editor_panels_models.dart';

/// Immutable WGSL color grading & post-processing shader parameters.
class WgslColorEffects {
  /// Creates WGSL shader effect parameters.
  const WgslColorEffects({
    this.exposure = 0.0,
    this.contrast = 1.0,
    this.saturation = 1.0,
    this.vignette = 0.0,
    this.grain = 0.0,
    this.temperature = 0.0,
    this.lutPreset = 'None',
  });

  final double exposure;
  final double contrast;
  final double saturation;
  final double vignette;
  final double grain;
  final double temperature;
  final String lutPreset;

  /// Whether all shader parameters match their neutral default values.
  bool get isDefault =>
      exposure == 0.0 &&
      contrast == 1.0 &&
      saturation == 1.0 &&
      vignette == 0.0 &&
      grain == 0.0 &&
      temperature == 0.0 &&
      lutPreset == 'None';

  /// Returns a copy with selectively updated parameters.
  WgslColorEffects copyWith({
    double? exposure,
    double? contrast,
    double? saturation,
    double? vignette,
    double? grain,
    double? temperature,
    String? lutPreset,
  }) {
    return WgslColorEffects(
      exposure: exposure ?? this.exposure,
      contrast: contrast ?? this.contrast,
      saturation: saturation ?? this.saturation,
      vignette: vignette ?? this.vignette,
      grain: grain ?? this.grain,
      temperature: (temperature ?? this.temperature).clamp(-1.0, 1.0).toDouble(),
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
  TransitionPreset(
    id: 'fire_wipe',
    name: 'Fire Wipe',
    description: 'Flame-edge sweep transition between scenes',
    defaultDurationMs: 450,
    icon: Icons.local_fire_department_outlined,
    isNew: true,
  ),
  TransitionPreset(
    id: 'paper_slide',
    name: 'Paper Slide',
    description: 'Tactile layered paper sheet slide',
    defaultDurationMs: 350,
    icon: Icons.layers_outlined,
    isNew: true,
  ),
  TransitionPreset(
    id: 'retro_filter',
    name: 'Retro Filter',
    description: 'Vintage analog tint flash transition',
    defaultDurationMs: 400,
    icon: Icons.filter_vintage_outlined,
    isNew: true,
  ),
  TransitionPreset(
    id: 'vhs',
    name: 'VHS',
    description: 'Analog tape tracking roll cut',
    defaultDurationMs: 380,
    icon: Icons.tv_outlined,
    isNew: true,
  ),
  TransitionPreset(
    id: 'swipe_light',
    name: 'Swipe Light',
    description: 'Directional light leak swipe reveal',
    defaultDurationMs: 320,
    icon: Icons.wb_sunny_outlined,
    isNew: true,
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
