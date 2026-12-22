// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

export 'editor_panels_effects_models.dart';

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

