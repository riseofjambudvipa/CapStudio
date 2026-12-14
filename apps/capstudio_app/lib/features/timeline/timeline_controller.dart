// SPDX-License-Identifier: Apache-2.0

import 'package:material_ui/material_ui.dart';

/// Read-only visual clip span rendered on a timeline track.
class TimelineClipView {
  /// Creates a visual clip span with normalized start/end (`0.0..=1.0`).
  const TimelineClipView({
    required this.id,
    required this.label,
    required this.startFraction,
    required this.endFraction,
    required this.colorValue,
  });

  /// Stable clip identifier.
  final String id;

  /// Human-readable clip title.
  final String label;

  /// Normalized start position (`0.0..=1.0`).
  final double startFraction;

  /// Normalized end position (`0.0..=1.0`).
  final double endFraction;

  /// ARGB color value for the clip pill.
  final int colorValue;
}

/// Read-only visual track lane containing clips.
class TimelineTrackView {
  /// Creates a track lane view model.
  const TimelineTrackView({
    required this.id,
    required this.label,
    required this.clips,
  });

  /// Stable track identifier.
  final String id;

  /// Track display label (`V1`, `A1`, `SFX`).
  final String label;

  /// Ordered clips on this track.
  final List<TimelineClipView> clips;
}

/// Captiono-style live sound-synced kinetic caption preset card for the gallery.
class CaptionStyleOption {
  /// Creates a caption style option.
  const CaptionStyleOption({
    required this.id,
    required this.name,
    required this.sfxBadge,
    required this.sampleLine,
    required this.highlightColorValue,
  });

  /// Preset identifier.
  final String id;

  /// Display title.
  final String name;

  /// Short SFX trigger badge (`Soft Pop SFX`, `Keystroke SFX`, etc.).
  final String sfxBadge;

  /// Preview caption line.
  final String sampleLine;

  /// Highlight ARGB color.
  final int highlightColorValue;
}

/// Built-in Captiono-style sound-synced caption gallery presets.
const List<CaptionStyleOption> kCaptionStyleGallery = <CaptionStyleOption>[
  CaptionStyleOption(
    id: 'hormozi-pop',
    name: 'Hormozi Pop',
    sfxBadge: 'Soft Pop SFX',
    sampleLine: 'BUILD FAST IN RUST',
    highlightColorValue: 0xFFFFE600,
  ),
  CaptionStyleOption(
    id: 'editorial-typewriter',
    name: 'Editorial Typewriter',
    sfxBadge: 'Keystroke SFX',
    sampleLine: 'Verified Evidence Wall...',
    highlightColorValue: 0xFFFF5A36,
  ),
  CaptionStyleOption(
    id: 'neon-karaoke',
    name: 'Neon Karaoke',
    sfxBadge: 'Whoosh SFX',
    sampleLine: 'Zero-Drift 120fps',
    highlightColorValue: 0xFF00F5D4,
  ),
  CaptionStyleOption(
    id: 'giant-behind',
    name: 'Giant Behind Subject',
    sfxBadge: 'Accent Whoosh SFX',
    sampleLine: 'FOCUS',
    highlightColorValue: 0xFFFFFFFF,
  ),
];

/// Default tracks shown in the CapStudio timeline shell.
const List<TimelineTrackView> kDefaultTimelineTracks = <TimelineTrackView>[
  TimelineTrackView(
    id: 'v1',
    label: 'V1 Video',
    clips: <TimelineClipView>[
      TimelineClipView(
        id: 'c1',
        label: 'Intro Hook',
        startFraction: 0.0,
        endFraction: 0.36,
        colorValue: 0xFF4F46E5,
      ),
      TimelineClipView(
        id: 'c2',
        label: 'Evidence Wall',
        startFraction: 0.38,
        endFraction: 0.86,
        colorValue: 0xFF0284C7,
      ),
    ],
  ),
  TimelineTrackView(
    id: 'a1',
    label: 'A1 Voice',
    clips: <TimelineClipView>[
      TimelineClipView(
        id: 'a1_c1',
        label: 'Narration (-14 LUFS)',
        startFraction: 0.02,
        endFraction: 0.90,
        colorValue: 0xFF059669,
      ),
    ],
  ),
  TimelineTrackView(
    id: 'sfx',
    label: 'SFX Captions',
    clips: <TimelineClipView>[
      TimelineClipView(
        id: 'sfx_1',
        label: 'Captiono Sync Cues',
        startFraction: 0.05,
        endFraction: 0.82,
        colorValue: 0xFFD97706,
      ),
    ],
  ),
];

/// Thin UI state controller for the CapStudio 120fps Timeline & Caption Gallery.
class TimelineUiController extends ChangeNotifier {
  /// Creates a timeline UI controller with optional custom tracks.
  TimelineUiController({
    List<TimelineTrackView>? tracks,
  }) : tracks = tracks ?? kDefaultTimelineTracks;

  /// Tracks rendered in the timeline lane stack.
  final List<TimelineTrackView> tracks;

  /// Dedicated notifier for 120fps `RepaintBoundary` playhead painting without full rebuilds.
  final ValueNotifier<double> playheadPosition = ValueNotifier<double>(0.15);

  bool _isPlaying = false;
  double _zoom = 1.0;
  String _selectedCaptionStyleId = kCaptionStyleGallery.first.id;

  /// Whether timeline playback is toggled on.
  bool get isPlaying => _isPlaying;

  /// Timeline horizontal zoom multiplier (`0.5..=4.0`).
  double get zoom => _zoom;

  /// Currently selected Captiono-style caption preset ID.
  String get selectedCaptionStyleId => _selectedCaptionStyleId;

  /// Active [CaptionStyleOption] from [kCaptionStyleGallery].
  CaptionStyleOption get activeCaptionStyle => kCaptionStyleGallery.firstWhere(
        (CaptionStyleOption opt) => opt.id == _selectedCaptionStyleId,
        orElse: () => kCaptionStyleGallery.first,
      );

  /// Updates the 120fps playhead notifier cleanly within `0.0..=1.0`.
  void scrubPlayhead(double normalized) {
    final double clamped = normalized.clamp(0.0, 1.0);
    if (clamped != playheadPosition.value) {
      playheadPosition.value = clamped;
    }
  }

  /// Toggles playback state.
  void togglePlayback() {
    _isPlaying = !_isPlaying;
    notifyListeners();
  }

  /// Sets timeline zoom clamped to `0.5..=4.0`.
  void setZoom(double nextZoom) {
    final double clamped = nextZoom.clamp(0.5, 4.0);
    if (clamped == _zoom) {
      return;
    }
    _zoom = clamped;
    notifyListeners();
  }

  /// Selects a sound-synced caption preset in the live preview gallery.
  void selectCaptionStyle(String styleId) {
    if (_selectedCaptionStyleId == styleId) {
      return;
    }
    _selectedCaptionStyleId = styleId;
    notifyListeners();
  }

  @override
  void dispose() {
    playheadPosition.dispose();
    super.dispose();
  }
}
