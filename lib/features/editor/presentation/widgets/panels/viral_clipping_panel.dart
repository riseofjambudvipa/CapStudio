import 'dart:io';
import 'dart:math' as math;

import 'package:ffmpeg_kit_flutter_new/ffmpeg_kit.dart';
import 'package:ffmpeg_kit_flutter_new/return_code.dart';
import 'package:file_picker/file_picker.dart';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import '../../../../../core/assets/asset_path_service.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:isar_community/isar.dart';
import 'package:path/path.dart' as p;
import 'package:uuid/uuid.dart';

import '../../../../../app/theme.dart';
import '../../../../../app/theme_provider.dart';
import '../../../../exporter/data/ffmpeg_exporter.dart';
import '../../../../../core/database/isar_service.dart';
import '../../../../../core/database/schemas/project.dart';
import '../../../../../core/ffmpeg/ffmpeg_locator.dart';
import '../../../../../core/logger/logger_service.dart';
import '../../../../../core/utils/schema_clones.dart';
import '../../../../../core/video/silence_detector.dart';
import '../../../../../core/video/viral_clip_models.dart';
import '../../../../../core/video/viral_hook_detector.dart';
import '../../../../exporter/data/ass_script_builder.dart';
import '../../../domain/caption_engine.dart';
import '../../controllers/editor_controller.dart';
import '../../controllers/editor_state.dart';
import '../../../../../core/utils/time_format_utils.dart';
import '../../../../../core/audio/waveform_service.dart';
import '../../../../../core/widgets/app_snackbar.dart';
import '../../../../../l10n/app_localizations.dart';
import 'ai_tools_dashboard_view.dart';

part 'batch_export_sheet.dart';
part 'viral_clipping_candidate_cards.dart';
part 'viral_clipping_reframe.dart';

// ─────────────────────────────────────────────────────────────────────────────
// Per-clip export state
// ─────────────────────────────────────────────────────────────────────────────
enum _ClipExportStatus { idle, exporting, done, failed }

class _ClipExportState {
  _ClipExportStatus status = _ClipExportStatus.idle;
  String? outputPath;
  String? errorMessage;
}

enum _AiStudioTab { aiTools, autoShorts, silenceRemover, aspectReframe }

enum _DurationPreset {
  auto('Auto (Adaptive)'),
  short('< 30s'),
  medium('30s – 60s'),
  long('60s – 90s');

  final String label;
  const _DurationPreset(this.label);
}

// ─────────────────────────────────────────────────────────────────────────────
// ViralClippingPanel
// ─────────────────────────────────────────────────────────────────────────────
class ViralClippingPanel extends ConsumerStatefulWidget {
  const ViralClippingPanel({super.key});

  @override
  ConsumerState<ViralClippingPanel> createState() => _ViralClippingPanelState();
}

class _ViralClippingPanelState extends ConsumerState<ViralClippingPanel> with AutomaticKeepAliveClientMixin {
  @override
  bool get wantKeepAlive => true;
  _AiStudioTab _selectedTab = _AiStudioTab.aiTools;
  _DurationPreset _durationPreset = _DurationPreset.auto;
  AspectConversionMode _conversionMode = AspectConversionMode.blurPillarbox;
  SilenceAggressiveness _aggressiveness = SilenceAggressiveness.balanced;
  double _noiseThreshold = -35.0;
  double _minSilenceDuration = 0.4;
  bool _isDetectingSilence = false;
  List<SilenceSegment>? _detectedSilences;
  String? _silenceStatusMessage;

  // Viral hook candidates
  bool _isAnalyzingHooks = false;
  List<ViralClipCandidate>? _hookCandidates;

  // Batch export selection — keyed by candidate id
  final Map<String, bool> _selectedForExport = {};

  @override
  Widget build(BuildContext context) {
    super.build(context);
    ref.watch(themeProvider);
    final state = ref.watch(editorProvider);
    final project = state.project;

    if (project == null) {
      return Center(child: Text(AppLocalizations.of(context)?.noProjectLoaded ?? 'No project loaded'));
    }

    final isVertical = project.height > project.width;
    final l10n = AppLocalizations.of(context);

    // Empty-state: no transcription words means AI features cannot produce results
    if (project.words.isEmpty) {
      return SingleChildScrollView(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            _buildHeader(l10n),
            const SizedBox(height: 14),
            _buildTabSwitcher(),
            const SizedBox(height: 16),
            if (_selectedTab == _AiStudioTab.aiTools)
              AiToolsDashboardView(
                onOpenSilenceRemover: () => setState(() => _selectedTab = _AiStudioTab.silenceRemover),
              )
            else if (_selectedTab == _AiStudioTab.aspectReframe)
              _buildReframingSection(l10n, project, isVertical)
            else
              Container(
                width: double.infinity,
                padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 28),
                decoration: AppTheme.glassDecoration(
                  color: AppTheme.cardBg.withValues(alpha: 0.5),
                  borderRadius: 14,
                  borderOpacity: 0.1,
                ),
                child: Column(
                  children: [
                    Container(
                      padding: const EdgeInsets.all(14),
                      decoration: BoxDecoration(
                        color: AppTheme.accentOrange.withValues(alpha: 0.1),
                        shape: BoxShape.circle,
                      ),
                      child: Icon(Icons.subtitles_off_outlined,
                          size: 32, color: AppTheme.accentOrange),
                    ),
                    const SizedBox(height: 14),
                    Text(
                      'Transcription Required',
                      style: TextStyle(
                        fontSize: 15,
                        fontWeight: FontWeight.w800,
                        color: AppTheme.primaryText,
                      ),
                    ),
                    const SizedBox(height: 6),
                    Text(
                      'Transcribe your video first to unlock AI viral clip '
                      'detection, silence removal, and hook analysis.',
                      textAlign: TextAlign.center,
                      style: TextStyle(
                        fontSize: 12,
                        color: AppTheme.secondaryText,
                        height: 1.4,
                      ),
                    ),
                    const SizedBox(height: 18),
                    SizedBox(
                      width: double.infinity,
                      child: ElevatedButton.icon(
                        icon: const Icon(Icons.mic, size: 16),
                        label: const Text(
                          'GO TO TRANSCRIPTION',
                          style: TextStyle(
                              fontSize: 12, fontWeight: FontWeight.bold),
                        ),
                        style: ElevatedButton.styleFrom(
                          backgroundColor: AppTheme.accentOrange,
                          foregroundColor: AppTheme.onAccentText,
                          padding: const EdgeInsets.symmetric(vertical: 11),
                          shape: RoundedRectangleBorder(
                              borderRadius: BorderRadius.circular(8)),
                        ),
                        onPressed: () => ref
                            .read(editorProvider.notifier)
                            .setActiveTab(EditorTab.transcription),
                      ),
                    ),
                  ],
                ),
              ),
          ],
        ),
      );
    }

    return SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _buildHeader(l10n),
          const SizedBox(height: 12),
          _buildTabSwitcher(),
          const SizedBox(height: 16),
          if (_selectedTab == _AiStudioTab.aiTools)
            AiToolsDashboardView(
              onOpenSilenceRemover: () => setState(() => _selectedTab = _AiStudioTab.silenceRemover),
            )
          else if (_selectedTab == _AiStudioTab.autoShorts)
            _buildViralHooksSection(l10n, project)
          else if (_selectedTab == _AiStudioTab.silenceRemover)
            _buildSilenceRemovalSection(l10n, project)
          else if (_selectedTab == _AiStudioTab.aspectReframe)
            _buildReframingSection(l10n, project, isVertical),
        ],
      ),
    );
  }

  Widget _buildTabSwitcher() {
    return Container(
      padding: const EdgeInsets.all(3),
      decoration: BoxDecoration(
        color: AppTheme.cardBgElevated,
        borderRadius: BorderRadius.circular(8),
        border: Border.all(color: AppTheme.borderGlass),
      ),
      child: Row(
        children: [
          _buildTabItem(
            tab: _AiStudioTab.aiTools,
            icon: Icons.auto_awesome,
            label: 'AI Tools',
          ),
          const SizedBox(width: 3),
          _buildTabItem(
            tab: _AiStudioTab.autoShorts,
            icon: Icons.movie_filter_rounded,
            label: 'Auto Shorts',
          ),
          const SizedBox(width: 3),
          _buildTabItem(
            tab: _AiStudioTab.silenceRemover,
            icon: Icons.volume_off,
            label: 'Silence Removal',
          ),
          const SizedBox(width: 3),
          _buildTabItem(
            tab: _AiStudioTab.aspectReframe,
            icon: Icons.aspect_ratio,
            label: '9:16 Reframe',
          ),
        ],
      ),
    );
  }

  Widget _buildTabItem({
    required _AiStudioTab tab,
    required IconData icon,
    required String label,
  }) {
    final isSelected = _selectedTab == tab;
    return Expanded(
      child: InkWell(
        onTap: () => setState(() => _selectedTab = tab),
        borderRadius: BorderRadius.circular(6),
        child: Container(
          padding: const EdgeInsets.symmetric(vertical: 7),
          decoration: BoxDecoration(
            color: isSelected ? AppTheme.accentOrange : Colors.transparent,
            borderRadius: BorderRadius.circular(6),
          ),
          child: Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Icon(
                icon,
                size: 13,
                color: isSelected ? AppTheme.onAccentText : AppTheme.secondaryText,
              ),
              const SizedBox(width: 4),
              Flexible(
                child: Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    fontSize: 10,
                    fontWeight: isSelected ? FontWeight.w800 : FontWeight.w600,
                    color: isSelected ? AppTheme.onAccentText : AppTheme.secondaryText,
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  // ── Header ──────────────────────────────────────────────────────────────────

  Widget _buildHeader(AppLocalizations? l10n) {
    return Container(
      padding: const EdgeInsets.all(14),
      decoration: AppTheme.glassDecoration(
        color: AppTheme.cardBg.withValues(alpha: 0.6),
        borderRadius: 12,
        borderOpacity: 0.12,
      ),
      child: Row(
        children: [
          Container(
            padding: const EdgeInsets.all(8),
            decoration: BoxDecoration(
              color: AppTheme.accentOrange.withValues(alpha: 0.15),
              borderRadius: BorderRadius.circular(8),
            ),
            child: Icon(Icons.auto_awesome, color: AppTheme.accentOrange, size: 22),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  l10n?.viralShortsTitle ?? 'VIRAL SHORTS STUDIO',
                  style: TextStyle(
                    fontSize: 14,
                    fontWeight: FontWeight.w900,
                    letterSpacing: 0.5,
                    color: AppTheme.primaryText,
                  ),
                ),
                const SizedBox(height: 2),
                Text(
                  l10n?.viralShortsSubtitle ??
                      '9:16 Vertical Reframe, Silence Jump-Cuts & AI Hook Detector',
                  style: TextStyle(fontSize: 11, color: AppTheme.secondaryText),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  // ── Silence Removal ─────────────────────────────────────────────────────────

  Widget _buildSilenceRemovalSection(AppLocalizations? l10n, Project project) {
    return Container(
      padding: const EdgeInsets.all(14),
      decoration: AppTheme.glassDecoration(
        color: AppTheme.cardBg.withValues(alpha: 0.4),
        borderRadius: 12,
        borderOpacity: 0.08,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            l10n?.viralSilenceTitle ?? '2. SILENCE REMOVAL (JUMP-CUTS)',
            style: TextStyle(
              fontSize: 12,
              fontWeight: FontWeight.w900,
              letterSpacing: 0.5,
              color: AppTheme.accentOrange,
            ),
          ),
          const SizedBox(height: 6),
          Text(
            l10n?.silenceRemovalDesc ??
                'Automatically cuts out dead pauses and breathing gaps to maximize video retention.',
            style: TextStyle(fontSize: 11, color: AppTheme.secondaryText),
          ),
          const SizedBox(height: 12),
          Text(
            l10n?.silenceAggressivenessLabel ?? 'Cut Aggressiveness:',
            style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
          ),
          const SizedBox(height: 6),
          SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            child: Row(
              children: SilenceAggressiveness.values.map((agg) {
                final isSel = _aggressiveness == agg;
                return Padding(
                  padding: const EdgeInsets.only(right: 6),
                  child: ChoiceChip(
                    label: Text(agg.label, style: TextStyle(fontSize: 10, fontWeight: isSel ? FontWeight.bold : FontWeight.normal)),
                    selected: isSel,
                    selectedColor: AppTheme.accentOrange.withValues(alpha: 0.25),
                    backgroundColor: AppTheme.cardBgElevated,
                    side: BorderSide(
                      color: isSel ? AppTheme.accentOrange : AppTheme.borderGlass,
                    ),
                    onSelected: (selected) {
                      if (selected) {
                        setState(() {
                          _aggressiveness = agg;
                          _noiseThreshold = agg.noiseThreshold;
                          _minSilenceDuration = agg.minSilenceDuration;
                        });
                      }
                    },
                  ),
                );
              }).toList(),
            ),
          ),
          const SizedBox(height: 10),
          Text(
            l10n?.silenceNoiseGateLabel(_noiseThreshold.toInt()) ??
                'Silence Noise Gate: ${_noiseThreshold.toInt()} dB',
            style: TextStyle(fontSize: 11, color: AppTheme.primaryText),
          ),
          Slider(
            value: _noiseThreshold,
            min: -50.0,
            max: -20.0,
            divisions: 30,
            activeColor: AppTheme.accentOrange,
            onChanged: (val) => setState(() => _noiseThreshold = val),
          ),
          const SizedBox(height: 4),
          Text(
            l10n?.silenceMinPauseLabel(_minSilenceDuration.toStringAsFixed(2)) ??
                'Min Pause Duration: ${_minSilenceDuration.toStringAsFixed(2)}s',
            style: TextStyle(fontSize: 11, color: AppTheme.primaryText),
          ),
          Slider(
            value: _minSilenceDuration,
            min: 0.1,
            max: 2.0,
            divisions: 19,
            activeColor: AppTheme.accentOrange,
            onChanged: (val) => setState(() => _minSilenceDuration = val),
          ),
          const SizedBox(height: 8),
          if (_silenceStatusMessage != null) ...[
            Container(
              padding: const EdgeInsets.all(8),
              decoration: BoxDecoration(
                color: AppTheme.cardBgElevated,
                borderRadius: BorderRadius.circular(6),
              ),
              child: Text(
                _silenceStatusMessage!,
                style: TextStyle(fontSize: 11, color: AppTheme.accentGreen),
              ),
            ),
            const SizedBox(height: 8),
          ],
          Row(
            children: [
              Expanded(
                child: OutlinedButton.icon(
                  icon: _isDetectingSilence
                      ? const SizedBox(
                          width: 14,
                          height: 14,
                          child: CircularProgressIndicator(strokeWidth: 2))
                      : const Icon(Icons.search, size: 16),
                  label: Text(
                    _isDetectingSilence
                        ? (l10n?.btnScanning ?? 'SCANNING...')
                        : (l10n?.btnScanSilences ?? 'SCAN FOR SILENCES'),
                    style: const TextStyle(fontSize: 11, fontWeight: FontWeight.bold),
                  ),
                  style: OutlinedButton.styleFrom(
                    foregroundColor: AppTheme.accentOrange,
                    side: BorderSide(color: AppTheme.accentOrange.withValues(alpha: 0.5)),
                  ),
                  onPressed: _isDetectingSilence ? null : () => _runSilenceDetection(project),
                ),
              ),
              if (_detectedSilences != null && _detectedSilences!.isNotEmpty) ...[
                const SizedBox(width: 8),
                Expanded(
                  child: ElevatedButton.icon(
                    icon: const Icon(Icons.content_cut, size: 16),
                    label: Text(l10n?.btnApplyJumpCuts ?? 'APPLY JUMP-CUTS',
                        style: const TextStyle(fontSize: 11, fontWeight: FontWeight.bold)),
                    style: ElevatedButton.styleFrom(
                      backgroundColor: AppTheme.accentRed,
                      foregroundColor: AppTheme.onAccentText,
                    ),
                    onPressed: () => _applyJumpCuts(project),
                  ),
                ),
              ],
            ],
          ),
          const SizedBox(height: 12),
          Container(
            padding: const EdgeInsets.all(10),
            decoration: BoxDecoration(
              color: AppTheme.cardBgElevated,
              borderRadius: BorderRadius.circular(8),
              border: Border.all(color: AppTheme.borderGlass),
            ),
            child: Row(
              children: [
                Icon(Icons.mic_off_outlined, size: 16, color: AppTheme.accentOrange),
                const SizedBox(width: 8),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        'Filler Words (um, uh, like)',
                        style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
                      ),
                      Text(
                        'Auto-clean hesitations from audio and captions',
                        style: TextStyle(fontSize: 9, color: AppTheme.secondaryText),
                      ),
                    ],
                  ),
                ),
                TextButton(
                  onPressed: () {
                    final count = ref.read(editorProvider.notifier).removeFillerWords();
                    AppSnackBar.show(
                      context,
                      count > 0 ? 'Removed $count filler words!' : 'No active filler words found in transcript.',
                      type: count > 0 ? SnackBarType.success : SnackBarType.info,
                    );
                  },
                  child: const Text('Remove', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold)),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Future<void> _runSilenceDetection(Project project) async {
    final l10n = AppLocalizations.of(context);
    setState(() {
      _isDetectingSilence = true;
      _silenceStatusMessage = null;
    });

    try {
      final detector = SilenceDetector();
      final silences = await detector.detectSilence(
        videoPath: project.videoPath,
        noiseThreshold: _noiseThreshold,
        durationThreshold: _minSilenceDuration,
        words: project.words,
        totalDuration: project.duration,
      );

      final totalSilence = silences.fold<double>(0.0, (acc, s) => acc + s.duration);

      if (!mounted) return;
      setState(() {
        _isDetectingSilence = false;
        _detectedSilences = silences;
        _silenceStatusMessage = silences.isEmpty
            ? (l10n?.silenceNoneFound(_minSilenceDuration.toString()) ??
                'No silence gaps found exceeding ${_minSilenceDuration}s.')
            : (l10n?.silenceFoundCount(
                    silences.length, totalSilence.toStringAsFixed(1)) ??
                'Found ${silences.length} silences (${totalSilence.toStringAsFixed(1)}s dead air saved)!');
      });
    } catch (e) {
      LoggerService.instance
          .log(LogLevel.error, 'ViralClippingPanel', 'Silence detection failed: $e');
      if (!mounted) return;
      setState(() {
        _isDetectingSilence = false;
        _silenceStatusMessage = l10n?.errorScanningAudio(e.toString()) ?? 'Error scanning audio: $e';
      });
    }
  }

  void _applyJumpCuts(Project project) {
    if (_detectedSilences == null || _detectedSilences!.isEmpty) return;

    final controller = ref.read(editorProvider.notifier);
    final totalDuration = project.duration;
    final activeSegments = SilenceDetector().generateActiveSegments(
      silenceSegments: _detectedSilences!,
      totalDuration: totalDuration,
    );

    final newSegments = activeSegments
        .map((s) => VideoSegmentSchema()
          ..start = s.start
          ..end = s.end
          ..isDeleted = false)
        .toList();

    controller.applySegments(newSegments);

    final l10n = AppLocalizations.of(context);
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(
          l10n?.jumpCutsApplied(activeSegments.length) ??
              'Applied ${activeSegments.length} jump-cuts to project timeline!',
        ),
        backgroundColor: AppTheme.accentGreen,
      ),
    );
  }

  // ── Viral Hooks Section ─────────────────────────────────────────────────────

  Widget _buildViralHooksSection(AppLocalizations? l10n, Project project) {
    final hasResults = _hookCandidates != null && _hookCandidates!.isNotEmpty;
    final selectedCount = _selectedForExport.values.where((v) => v).length;

    return Container(
      padding: const EdgeInsets.all(14),
      decoration: AppTheme.glassDecoration(
        color: AppTheme.cardBg.withValues(alpha: 0.4),
        borderRadius: 12,
        borderOpacity: 0.08,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Expanded(
                child: Text(
                  l10n?.viralHooksTitle ?? '3. AI VIRAL HOOK DETECTOR',
                  style: TextStyle(
                    fontSize: 12,
                    fontWeight: FontWeight.w900,
                    letterSpacing: 0.5,
                    color: AppTheme.accentOrange,
                  ),
                  overflow: TextOverflow.ellipsis,
                ),
              ),
              if (_hookCandidates != null) ...[
                const SizedBox(width: 8),
                Text(
                  '${_hookCandidates!.length} MOMENTS',
                  style: TextStyle(
                      fontSize: 10, fontWeight: FontWeight.bold, color: AppTheme.secondaryText),
                ),
              ],
            ],
          ),
          const SizedBox(height: 6),
          Text(
            l10n?.viralHooksDesc ??
                'Scans transcription words for 80+ viral hooks, pacing (120–170 WPM), questions, energy density & clip boundaries.',
            style: TextStyle(fontSize: 11, color: AppTheme.secondaryText),
          ),
          const SizedBox(height: 10),
          Text(
            'Target Clip Duration:',
            style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
          ),
          const SizedBox(height: 6),
          SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            child: Row(
              children: _DurationPreset.values.map((preset) {
                final isSel = _durationPreset == preset;
                return Padding(
                  padding: const EdgeInsets.only(right: 6),
                  child: ChoiceChip(
                    label: Text(preset.label,
                        style: TextStyle(fontSize: 10, fontWeight: isSel ? FontWeight.bold : FontWeight.normal)),
                    selected: isSel,
                    selectedColor: AppTheme.accentOrange.withValues(alpha: 0.25),
                    backgroundColor: AppTheme.cardBgElevated,
                    side: BorderSide(
                      color: isSel ? AppTheme.accentOrange : AppTheme.borderGlass,
                    ),
                    onSelected: (selected) {
                      if (selected) {
                        setState(() => _durationPreset = preset);
                      }
                    },
                  ),
                );
              }).toList(),
            ),
          ),
          const SizedBox(height: 12),
          SizedBox(
            width: double.infinity,
            child: ElevatedButton.icon(
              icon: _isAnalyzingHooks
                  ? SizedBox(
                      width: 14,
                      height: 14,
                      child: CircularProgressIndicator(strokeWidth: 2, color: AppTheme.onAccentText))
                  : const Icon(Icons.auto_awesome, size: 16),
              label: Text(
                _isAnalyzingHooks
                    ? (l10n?.btnAnalyzingTranscript ?? 'ANALYZING TRANSCRIPT...')
                    : (l10n?.btnFindViralMoments ?? 'FIND VIRAL MOMENTS'),
                style: const TextStyle(fontSize: 12, fontWeight: FontWeight.bold),
              ),
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.accentOrange,
                foregroundColor: AppTheme.onAccentText,
                padding: const EdgeInsets.symmetric(vertical: 10),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
              ),
              onPressed: _isAnalyzingHooks ? null : () => _analyzeHooks(project),
            ),
          ),

          // ── Candidate cards ────────────────────────────────────────────────
          if (hasResults) ...[
            const SizedBox(height: 14),
            // Select-all row
            Row(
              children: [
                Checkbox(
                  value: selectedCount == _hookCandidates!.length,
                  tristate: selectedCount > 0 && selectedCount < _hookCandidates!.length,
                  activeColor: AppTheme.accentOrange,
                  onChanged: (val) => setState(() {
                    for (final c in _hookCandidates!) {
                      _selectedForExport[c.id] = val ?? false;
                    }
                  }),
                ),
                Text(
                  l10n?.selectAllLabel ?? 'Select All',
                  style: TextStyle(fontSize: 11, color: AppTheme.primaryText),
                ),
                const Spacer(),
                Flexible(
                  child: Text(
                    l10n?.selectedCountOf(selectedCount, _hookCandidates!.length) ??
                        '$selectedCount of ${_hookCandidates!.length} selected',
                    style: TextStyle(fontSize: 10, color: AppTheme.secondaryText),
                    overflow: TextOverflow.ellipsis,
                    textAlign: TextAlign.end,
                  ),
                ),
              ],
            ),
            ..._hookCandidates!.asMap().entries.map((entry) {
              final idx = entry.key;
              final candidate = entry.value;
              return _buildCandidateCard(idx + 1, candidate, project);
            }),

            // ── Batch Export Button ──────────────────────────────────────────
            const SizedBox(height: 12),
            SizedBox(
              width: double.infinity,
              child: ElevatedButton.icon(
                icon: const Icon(Icons.file_download, size: 16),
                label: Text(
                  selectedCount == 0
                      ? (l10n?.btnSelectClipsToBatchExport ?? 'SELECT CLIPS TO BATCH EXPORT')
                      : (l10n?.btnBatchExportCount(selectedCount) ??
                          'BATCH EXPORT $selectedCount CLIP(S)'),
                  style: const TextStyle(fontSize: 12, fontWeight: FontWeight.bold),
                ),
                style: ElevatedButton.styleFrom(
                  backgroundColor: selectedCount == 0
                      ? AppTheme.cardBg
                      : AppTheme.accentOrange,
                  foregroundColor: selectedCount == 0
                      ? AppTheme.mutedText
                      : AppTheme.onAccentText,
                  padding: const EdgeInsets.symmetric(vertical: 12),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                ),
                onPressed: selectedCount == 0
                    ? null
                    : () => _showBatchExportSheet(project),
              ),
            ),
          ] else if (_hookCandidates != null && _hookCandidates!.isEmpty) ...[
            const SizedBox(height: 12),
            Center(
              child: Text(
                l10n?.viralNoClipsDetected ??
                    'No high-scoring viral clips detected in this video duration range.',
                style: TextStyle(fontSize: 11, color: AppTheme.mutedText),
                textAlign: TextAlign.center,
              ),
            ),
          ],
        ],
      ),
    );
  }

  Future<void> _analyzeHooks(Project project) async {
    setState(() => _isAnalyzingHooks = true);

    try {
      // 1. Extract audio waveform amplitudes for hardware-accurate acoustic energy scoring
      List<double>? amplitudes;
      try {
        final ffmpegPath = FfmpegLocator.instance.resolve();
        amplitudes = await WaveformService.instance.extractWaveform(
          videoPath: project.videoPath,
          ffmpegPath: ffmpegPath,
          sampleCount: 1000,
        );
      } catch (e) {
        LoggerService.instance.log(
            LogLevel.warning, 'ViralClippingPanel', 'Waveform extraction for hook detection fallback: $e');
      }

      double minDur;
      double maxDur;
      switch (_durationPreset) {
        case _DurationPreset.auto:
          if (project.duration <= 30.0) {
            minDur = math.min(4.0, math.max(2.5, project.duration * 0.25));
            maxDur = project.duration;
          } else if (project.duration <= 60.0) {
            minDur = 15.0;
            maxDur = project.duration;
          } else {
            minDur = 20.0;
            maxDur = 60.0;
          }
          break;
        case _DurationPreset.short:
          minDur = math.min(4.0, math.max(2.5, project.duration * 0.25));
          maxDur = 30.0;
          break;
        case _DurationPreset.medium:
          minDur = 30.0;
          maxDur = 60.0;
          break;
        case _DurationPreset.long:
          minDur = 60.0;
          maxDur = 90.0;
          break;
      }

      final detector = ViralHookDetector();
      final candidates = detector.detectHooks(
        words: project.words.toList(),
        amplitudes: amplitudes,
        totalDuration: project.duration,
        minDuration: minDur,
        maxDuration: maxDur,
      );

      // Initialise export-selection map (all deselected by default)
      final newSelection = <String, bool>{};
      for (final c in candidates) {
        newSelection[c.id] = false;
      }

      if (!mounted) return;
      setState(() {
        _isAnalyzingHooks = false;
        _hookCandidates = candidates;
        _selectedForExport
          ..clear()
          ..addAll(newSelection);
      });
    } catch (e) {
      LoggerService.instance
          .log(LogLevel.error, 'ViralClippingPanel', 'Hook detection failed: $e');
      if (!mounted) return;
      setState(() => _isAnalyzingHooks = false);
    }
  }

  void _toggleExportCandidate(String candidateId, bool? val) {
    setState(() => _selectedForExport[candidateId] = val ?? false);
  }

  void _setConversionMode(AspectConversionMode mode) {
    setState(() => _conversionMode = mode);
  }

  // ── Batch Export Sheet ──────────────────────────────────────────────────────

  void _showBatchExportSheet(Project project, {List<ViralClipCandidate>? singleCandidates}) {
    final selected = singleCandidates ??
        (_hookCandidates ?? [])
            .where((c) => _selectedForExport[c.id] == true)
            .toList();

    if (selected.isEmpty) return;

    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      backgroundColor: AppTheme.cardBg,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(16)),
      ),
      builder: (ctx) => BatchExportSheet(
        candidates: selected,
        project: project,
        conversionMode: _conversionMode,
      ),
    );
  }

  // ── Helpers ─────────────────────────────────────────────────────────────────

  String _formatTimestamp(double seconds) {
    return TimeFormatUtils.formatSecondsToMmSs(seconds, padMinutes: false);
  }
}
