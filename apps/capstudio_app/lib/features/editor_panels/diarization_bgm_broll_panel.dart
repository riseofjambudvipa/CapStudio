// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;
import 'package:material_ui/material_ui.dart';

/// Supported stock B-Roll providers in the M11.3 panel.
enum StockBrollProvider {
  pexels('Pexels'),
  pixabay('Pixabay'),
  offlineCc0('Offline CC0');

  const StockBrollProvider(this.label);
  final String label;
}

/// Detected speaker entry for diarization badge and caption color controls.
class DiarizedSpeaker {
  const DiarizedSpeaker({required this.id, required this.name, required this.badgeColor, required this.usePerSpeakerCaptionColor});
  final String id;
  final String name;
  final Color badgeColor;
  final bool usePerSpeakerCaptionColor;

  DiarizedSpeaker copyWith({String? name, Color? badgeColor, bool? usePerSpeakerCaptionColor}) => DiarizedSpeaker(
        id: id,
        name: name ?? this.name,
        badgeColor: badgeColor ?? this.badgeColor,
        usePerSpeakerCaptionColor: usePerSpeakerCaptionColor ?? this.usePerSpeakerCaptionColor,
      );
}

/// Royalty-free background music track option.
class BgmTrack {
  const BgmTrack({required this.id, required this.title, required this.bpm, required this.license});
  final String id;
  final String title;
  final int bpm;
  final String license;
}

/// Stock B-Roll clip candidate available for 1-tap magnetic insertion.
class StockBrollCandidate {
  const StockBrollCandidate({required this.id, required this.title, required this.provider, required this.durationMs, required this.license});
  final String id;
  final String title;
  final StockBrollProvider provider;
  final int durationMs;
  final String license;
}

/// Overlap-free magnetic B-Roll placement record.
class MagneticBrollPlacement {
  const MagneticBrollPlacement({required this.clipId, required this.title, required this.startMs, required this.endMs, required this.snappedBoundary});
  final String clipId;
  final String title;
  final int startMs;
  final int endMs;
  final String snappedBoundary;
}

/// Computes WCAG 2.x contrast ratio between [a] and [b].
double computeWcagContrastRatio(Color a, Color b) {
  final double l1 = a.computeLuminance(), l2 = b.computeLuminance();
  return (math.max(l1, l2) + 0.05) / (math.min(l1, l2) + 0.05);
}

/// Controller managing speaker diarization, BGM auto-ducking, and magnetic B-Roll state.
class DiarizationBgmBrollController extends ChangeNotifier {
  DiarizationBgmBrollController({
    List<DiarizedSpeaker>? initialSpeakers,
    List<BgmTrack>? bgmTracks,
    List<StockBrollCandidate>? candidates,
    this.timelineDurationMs = 30000,
    this.beatIntervalMs = 500,
  })  : _speakers = List<DiarizedSpeaker>.of(initialSpeakers ?? _defaultSpeakers),
        bgmTracks = List<BgmTrack>.unmodifiable(bgmTracks ?? _defaultTracks),
        _candidates = List<StockBrollCandidate>.of(candidates ?? _defaultCandidates) {
    _selectedBgmTrackId = this.bgmTracks.first.id;
  }

  static const List<DiarizedSpeaker> _defaultSpeakers = <DiarizedSpeaker>[
    DiarizedSpeaker(id: 'spk_1', name: 'Speaker 1', badgeColor: Color(0xFF3730A3), usePerSpeakerCaptionColor: true),
    DiarizedSpeaker(id: 'spk_2', name: 'Speaker 2', badgeColor: Color(0xFF065F46), usePerSpeakerCaptionColor: true),
    DiarizedSpeaker(id: 'spk_3', name: 'Speaker 3', badgeColor: Color(0xFF9F1239), usePerSpeakerCaptionColor: false),
  ];
  static const List<BgmTrack> _defaultTracks = <BgmTrack>[
    BgmTrack(id: 'bgm_lofi', title: 'Lo-Fi Studio Pulse', bpm: 96, license: 'CC0-1.0'),
    BgmTrack(id: 'bgm_tech', title: 'Minimal Tech Bed', bpm: 120, license: 'CC0-1.0'),
    BgmTrack(id: 'bgm_cinematic', title: 'Warm Cinematic Rise', bpm: 84, license: 'CC0-1.0'),
  ];
  static const List<StockBrollCandidate> _defaultCandidates = <StockBrollCandidate>[
    StockBrollCandidate(id: 'px_01', title: 'Neon City Timelapse', provider: StockBrollProvider.pexels, durationMs: 2500, license: 'Pexels-License'),
    StockBrollCandidate(id: 'pb_01', title: 'Coffee Pour Slow-Mo', provider: StockBrollProvider.pixabay, durationMs: 2000, license: 'Pixabay-Content-License'),
    StockBrollCandidate(id: 'cc0_01', title: 'Creator Desk Setup', provider: StockBrollProvider.offlineCc0, durationMs: 2000, license: 'CC0-1.0'),
  ];

  final int timelineDurationMs, beatIntervalMs;
  final List<DiarizedSpeaker> _speakers;
  final List<BgmTrack> bgmTracks;
  final List<StockBrollCandidate> _candidates;
  final List<MagneticBrollPlacement> _placements = <MagneticBrollPlacement>[];
  late String _selectedBgmTrackId;
  double _bgmVolume = 0.65, _duckingDb = -12.0;
  bool _voiceActive = true;
  StockBrollProvider _selectedProvider = StockBrollProvider.offlineCc0;
  String _searchQuery = '';
  String? _lastPlacementFeedback;

  List<DiarizedSpeaker> get speakers => List<DiarizedSpeaker>.unmodifiable(_speakers);
  String get selectedBgmTrackId => _selectedBgmTrackId;
  double get bgmVolume => _bgmVolume;
  double get duckingDb => _duckingDb;
  bool get voiceActive => _voiceActive;
  StockBrollProvider get selectedProvider => _selectedProvider;
  String get searchQuery => _searchQuery;
  List<MagneticBrollPlacement> get placements => List<MagneticBrollPlacement>.unmodifiable(_placements);
  String? get lastPlacementFeedback => _lastPlacementFeedback;

  double get liveDuckingMeterLevel =>
      !_voiceActive ? 0.08 : ((_duckingDb.abs() / 24.0).clamp(0.12, 1.0) * _bgmVolume.clamp(0.25, 1.0)).clamp(0.0, 1.0);

  List<StockBrollCandidate> get filteredCandidates {
    final String needle = _searchQuery.trim().toLowerCase();
    return _candidates.where((StockBrollCandidate c) => c.provider == _selectedProvider && (needle.isEmpty || c.title.toLowerCase().contains(needle))).toList(growable: false);
  }

  bool renameSpeaker(String speakerId, String newName) {
    final String cleaned = newName.trim();
    final int idx = _speakers.indexWhere((DiarizedSpeaker s) => s.id == speakerId);
    if (cleaned.isEmpty || idx < 0) return false;
    _speakers[idx] = _speakers[idx].copyWith(name: cleaned);
    notifyListeners();
    return true;
  }

  void toggleSpeakerCaptionColor(String speakerId) {
    final int idx = _speakers.indexWhere((DiarizedSpeaker s) => s.id == speakerId);
    if (idx < 0) return;
    _speakers[idx] = _speakers[idx].copyWith(usePerSpeakerCaptionColor: !_speakers[idx].usePerSpeakerCaptionColor);
    notifyListeners();
  }

  void selectBgmTrack(String trackId) {
    if (bgmTracks.every((BgmTrack t) => t.id != trackId)) return;
    _selectedBgmTrackId = trackId;
    notifyListeners();
  }

  void setBgmVolume(double volume) {
    _bgmVolume = volume.clamp(0.0, 1.0);
    notifyListeners();
  }

  void setDuckingDb(double db) {
    _duckingDb = db.clamp(-24.0, -3.0);
    notifyListeners();
  }

  void setVoiceActive(bool active) {
    _voiceActive = active;
    notifyListeners();
  }

  void setProvider(StockBrollProvider provider) {
    _selectedProvider = provider;
    notifyListeners();
  }

  void setSearchQuery(String query) {
    _searchQuery = query;
    notifyListeners();
  }

  MagneticBrollPlacement? insertMagneticBroll(StockBrollCandidate clip, {int playheadMs = 1000}) {
    const int minGapMs = 100;
    final int duration = clip.durationMs;
    if (duration <= 0 || duration > timelineDurationMs) {
      _lastPlacementFeedback = 'Clip exceeds timeline length.';
      notifyListeners();
      return null;
    }
    int start = ((playheadMs / beatIntervalMs).round() * beatIntervalMs).clamp(0, timelineDurationMs - duration);
    String snapped = 'Beat';
    final List<MagneticBrollPlacement> sorted = List<MagneticBrollPlacement>.of(_placements)..sort((MagneticBrollPlacement a, MagneticBrollPlacement b) => a.startMs.compareTo(b.startMs));
    for (final MagneticBrollPlacement existing in sorted) {
      if (start < existing.endMs + minGapMs && existing.startMs < start + duration + minGapMs) {
        start = ((existing.endMs + minGapMs + beatIntervalMs - 1) ~/ beatIntervalMs) * beatIntervalMs;
        snapped = 'Beat (shifted)';
      }
    }
    if (start + duration > timelineDurationMs) {
      _lastPlacementFeedback = 'No overlap-free slot left on timeline.';
      notifyListeners();
      return null;
    }
    final MagneticBrollPlacement placement = MagneticBrollPlacement(clipId: clip.id, title: clip.title, startMs: start, endMs: start + duration, snappedBoundary: snapped);
    _placements.add(placement);
    _lastPlacementFeedback = 'Placed "${clip.title}" at ${placement.startMs}–${placement.endMs} ms ($snapped, 0 overlaps)';
    notifyListeners();
    return placement;
  }
}

class _RenameSpeakerDialog extends StatefulWidget {
  const _RenameSpeakerDialog({required this.speaker});
  final DiarizedSpeaker speaker;
  @override
  State<_RenameSpeakerDialog> createState() => _RenameSpeakerDialogState();
}

class _RenameSpeakerDialogState extends State<_RenameSpeakerDialog> {
  late final TextEditingController _ctrl = TextEditingController(text: widget.speaker.name);
  @override
  void dispose() {
    _ctrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => AlertDialog(
        title: const Text('Rename Speaker'),
        content: TextField(key: Key('rename_speaker_input_${widget.speaker.id}'), controller: _ctrl, decoration: const InputDecoration(labelText: 'Speaker Name', isDense: true)),
        actions: <Widget>[
          TextButton(onPressed: () => Navigator.of(context).pop(), child: const Text('Cancel')),
          FilledButton(key: Key('rename_speaker_save_${widget.speaker.id}'), onPressed: () => Navigator.of(context).pop(_ctrl.text), child: const Text('Save')),
        ],
      );
}

/// Speaker diarization dialog / section with WCAG-AA badges, rename, and caption-color toggle.
class SpeakerDiarizationDialog extends StatelessWidget {
  const SpeakerDiarizationDialog({super.key, required this.controller, required this.isMicro});
  final DiarizationBgmBrollController controller;
  final bool isMicro;

  Future<void> _promptRename(BuildContext context, DiarizedSpeaker speaker) async {
    final String? updated = await showDialog<String>(context: context, builder: (_) => _RenameSpeakerDialog(speaker: speaker));
    if (updated != null) controller.renameSpeaker(speaker.id, updated);
  }

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    final ColorScheme colors = Theme.of(context).colorScheme;
    return _sectionCard(
      key: const Key('speaker_diarization_section'),
      title: 'Speaker Diarization',
      isMicro: isMicro,
      text: text,
      children: <Widget>[
        for (final DiarizedSpeaker speaker in controller.speakers)
          Container(
            key: Key('speaker_row_${speaker.id}'),
            margin: const EdgeInsets.only(bottom: 6),
            padding: EdgeInsets.all(isMicro ? 4 : 8),
            decoration: BoxDecoration(color: colors.surfaceContainerHighest, borderRadius: BorderRadius.circular(8)),
            child: Wrap(
              spacing: 6,
              runSpacing: 4,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                Container(
                  key: Key('speaker_badge_${speaker.id}'),
                  padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                  decoration: BoxDecoration(color: speaker.badgeColor, borderRadius: BorderRadius.circular(12)),
                  child: Text(speaker.name, maxLines: 1, overflow: TextOverflow.ellipsis, style: text.labelSmall?.copyWith(color: Colors.white)),
                ),
                TextButton(key: Key('speaker_rename_btn_${speaker.id}'), style: _compactBtn(isMicro), onPressed: () => _promptRename(context, speaker), child: const Text('Rename')),
                _filterChip(key: Key('speaker_color_toggle_${speaker.id}'), label: isMicro ? 'Color' : 'Caption Color', selected: speaker.usePerSpeakerCaptionColor, onSelected: (_) => controller.toggleSpeakerCaptionColor(speaker.id)),
              ],
            ),
          ),
      ],
    );
  }
}

/// BGM track selector, volume, sidechain auto-ducking (-24 to -3 dB), and live meter card.
class BgmAutoDuckingMixerCard extends StatelessWidget {
  const BgmAutoDuckingMixerCard({super.key, required this.controller, required this.isMicro});
  final DiarizationBgmBrollController controller;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    final ColorScheme colors = Theme.of(context).colorScheme;
    final SliderThemeData sliderTheme = SliderTheme.of(context).copyWith(overlayShape: SliderComponentShape.noOverlay, trackHeight: 4);
    return _sectionCard(
      key: const Key('bgm_auto_ducking_card'),
      title: 'BGM Auto-Ducking Mixer',
      isMicro: isMicro,
      text: text,
      children: <Widget>[
        Wrap(spacing: 4, runSpacing: 4, children: <Widget>[
          for (final BgmTrack track in controller.bgmTracks)
            _choiceChip(key: Key('bgm_track_${track.id}'), label: track.title, selected: controller.selectedBgmTrackId == track.id, onSelected: (_) => controller.selectBgmTrack(track.id)),
        ]),
        const SizedBox(height: 6),
        Text('Volume: ${(controller.bgmVolume * 100).round()}%', maxLines: 1, overflow: TextOverflow.ellipsis, style: text.labelSmall),
        SliderTheme(data: sliderTheme, child: Slider(key: const Key('bgm_volume_slider'), value: controller.bgmVolume, onChanged: controller.setBgmVolume)),
        Text('Ducking: ${controller.duckingDb.toStringAsFixed(0)} dB', maxLines: 1, overflow: TextOverflow.ellipsis, style: text.labelSmall),
        SliderTheme(data: sliderTheme, child: Slider(key: const Key('bgm_ducking_slider'), min: -24.0, max: -3.0, divisions: 21, value: controller.duckingDb, onChanged: controller.setDuckingDb)),
        Wrap(spacing: 6, runSpacing: 4, crossAxisAlignment: WrapCrossAlignment.center, children: <Widget>[
          Text('Ducking Meter', maxLines: 1, overflow: TextOverflow.ellipsis, style: text.labelSmall),
          _filterChip(key: const Key('bgm_voice_active_toggle'), label: controller.voiceActive ? 'Voice On' : 'Idle', selected: controller.voiceActive, onSelected: controller.setVoiceActive),
        ]),
        const SizedBox(height: 6),
        ClipRRect(
          borderRadius: BorderRadius.circular(4),
          child: Container(
            key: const Key('bgm_ducking_meter_bar'),
            height: 10,
            color: colors.surfaceContainerHighest,
            alignment: Alignment.centerLeft,
            child: TweenAnimationBuilder<double>(
              tween: Tween<double>(end: controller.liveDuckingMeterLevel),
              duration: const Duration(milliseconds: 220),
              builder: (_, double value, _) => FractionallySizedBox(widthFactor: value.clamp(0.0, 1.0), child: Container(color: colors.primary)),
            ),
          ),
        ),
      ],
    );
  }
}

/// Stock B-Roll provider filter, search box, and 1-tap magnetic insert card.
class MagneticBrollCard extends StatelessWidget {
  const MagneticBrollCard({super.key, required this.controller, required this.isMicro});
  final DiarizationBgmBrollController controller;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    final ColorScheme colors = Theme.of(context).colorScheme;
    final List<StockBrollCandidate> matches = controller.filteredCandidates;
    return _sectionCard(
      key: const Key('magnetic_broll_card'),
      title: '1-Tap Magnetic B-Roll',
      isMicro: isMicro,
      text: text,
      children: <Widget>[
        Wrap(spacing: 4, runSpacing: 4, children: <Widget>[
          for (final StockBrollProvider provider in StockBrollProvider.values)
            _choiceChip(key: Key('broll_provider_${provider.name}'), label: provider.label, selected: controller.selectedProvider == provider, onSelected: (_) => controller.setProvider(provider)),
        ]),
        const SizedBox(height: 6),
        TextField(
          key: const Key('magnetic_broll_search_field'),
          decoration: const InputDecoration(isDense: true, hintText: 'Search B-Roll...', border: OutlineInputBorder(), contentPadding: EdgeInsets.symmetric(horizontal: 8, vertical: 6)),
          onChanged: controller.setSearchQuery,
        ),
        const SizedBox(height: 6),
        if (matches.isEmpty)
          Text('No clips match query.', maxLines: 1, overflow: TextOverflow.ellipsis, style: text.bodySmall)
        else
          for (final StockBrollCandidate clip in matches)
            Container(
              key: Key('broll_candidate_${clip.id}'),
              margin: const EdgeInsets.only(bottom: 6),
              padding: EdgeInsets.all(isMicro ? 4 : 8),
              decoration: BoxDecoration(color: colors.surfaceContainerHighest, borderRadius: BorderRadius.circular(8)),
              child: Wrap(spacing: 6, runSpacing: 4, alignment: WrapAlignment.spaceBetween, crossAxisAlignment: WrapCrossAlignment.center, children: <Widget>[
                Text('${clip.title} (${(clip.durationMs / 1000).toStringAsFixed(1)}s)', maxLines: 1, overflow: TextOverflow.ellipsis, style: text.labelMedium),
                FilledButton(
                  key: Key('magnetic_insert_btn_${clip.id}'),
                  style: _compactBtn(isMicro),
                  onPressed: () => controller.insertMagneticBroll(clip),
                  child: Text(isMicro ? '+ Insert' : '1-Tap Magnetic Insert', maxLines: 1, overflow: TextOverflow.ellipsis),
                ),
              ]),
            ),
        if (controller.lastPlacementFeedback != null)
          Container(
            key: const Key('magnetic_broll_feedback'),
            padding: const EdgeInsets.all(6),
            decoration: BoxDecoration(color: colors.secondaryContainer, borderRadius: BorderRadius.circular(6)),
            child: Text(controller.lastPlacementFeedback!, style: text.bodySmall?.copyWith(color: colors.onSecondaryContainer)),
          ),
      ],
    );
  }
}

/// Combined responsive M11.3 panel hosting Speaker Diarization, BGM Mixer, and Magnetic B-Roll.
class DiarizationBgmBrollPanel extends StatelessWidget {
  const DiarizationBgmBrollPanel({super.key, required this.controller});
  final DiarizationBgmBrollController controller;

  @override
  Widget build(BuildContext context) => AnimatedBuilder(
        animation: controller,
        builder: (_, _) => LayoutBuilder(
          builder: (_, BoxConstraints constraints) {
            final bool isMicro = constraints.maxWidth < 220;
            return SingleChildScrollView(
              padding: EdgeInsets.all(isMicro ? 4 : 12),
              child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: <Widget>[
                SpeakerDiarizationDialog(controller: controller, isMicro: isMicro),
                SizedBox(height: isMicro ? 6 : 12),
                BgmAutoDuckingMixerCard(controller: controller, isMicro: isMicro),
                SizedBox(height: isMicro ? 6 : 12),
                MagneticBrollCard(controller: controller, isMicro: isMicro),
              ]),
            );
          },
        ),
      );
}

Widget _sectionCard({required Key key, required String title, required bool isMicro, required TextTheme text, required List<Widget> children}) => Card(
      key: key,
      margin: EdgeInsets.zero,
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 12),
        child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: <Widget>[
          Text(title, maxLines: 1, overflow: TextOverflow.ellipsis, style: isMicro ? text.labelLarge : text.titleMedium),
          const SizedBox(height: 6),
          ...children,
        ]),
      ),
    );

Widget _choiceChip({required Key key, required String label, required bool selected, required ValueChanged<bool> onSelected}) => ChoiceChip(
      key: key,
      visualDensity: VisualDensity.compact,
      materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
      label: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis),
      selected: selected,
      onSelected: onSelected,
    );

Widget _filterChip({required Key key, required String label, required bool selected, required ValueChanged<bool> onSelected}) => FilterChip(
      key: key,
      visualDensity: VisualDensity.compact,
      materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
      label: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis),
      selected: selected,
      onSelected: onSelected,
    );

ButtonStyle _compactBtn(bool isMicro) => ButtonStyle(
      visualDensity: VisualDensity.compact,
      tapTargetSize: MaterialTapTargetSize.shrinkWrap,
      padding: WidgetStatePropertyAll<EdgeInsets>(EdgeInsets.symmetric(horizontal: isMicro ? 6 : 10, vertical: 4)),
      minimumSize: const WidgetStatePropertyAll<Size>(Size(0, 26)),
    );
