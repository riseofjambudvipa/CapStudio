import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:file_picker/file_picker.dart';
import 'package:path/path.dart' as p;
import 'package:path_provider/path_provider.dart';
import '../../../../../app/theme.dart';
import '../../../../../app/theme_provider.dart';
import '../../../../../l10n/app_localizations.dart';
import '../../../../../core/logger/logger_service.dart';
import '../../../../../core/settings/settings_service.dart';
import '../../../../../core/video/editor_extended_prefs_service.dart';
import '../../../../../core/whisper/whisper_service.dart';
import '../../../../exporter/data/subtitle_exporter.dart';
import '../../../../exporter/presentation/widgets/export_progress_sheet.dart';
import '../../../../exporter/data/ffmpeg_exporter.dart';
import '../../../caption_styles/caption_style_renderer.dart';
import '../../controllers/editor_controller.dart';
import '../../../../../core/database/schemas/project.dart';
import '../../../../../core/utils/web_download_helper.dart';
import '../../../../../core/utils/premium_blur_dialog.dart';
import '../../../../../core/assets/asset_path_service.dart';
import '../../../../../core/ffmpeg/ffmpeg_locator.dart';
import 'export_panel/subtitle_export_section.dart';
import 'export_panel/project_bundle_card.dart';
import 'export_panel/audio_enhancement_card.dart';
import 'export_panel/auto_reframe_export_card.dart';
import 'export_panel/web_export_dialogs.dart';

class ExportPanel extends ConsumerStatefulWidget {
  const ExportPanel({super.key});

  @override
  ConsumerState<ExportPanel> createState() => _ExportPanelState();
}

class _ExportPanelState extends ConsumerState<ExportPanel> {
  final _outputNameController = TextEditingController();
  String? _selectedDirectory;
  String _exportMode = 'fast';
  bool _userPickedExportMode = false;
  int _exportFps = 30;
  bool _enableStudioSound = false;
  AudioMasteringConfig _audioMastering = const AudioMasteringConfig();
  bool _enableAudioCrossfade = true;
  AspectConversionMode? _conversionMode;
  bool _hasInitializedReframe = false;
  BackgroundMusicConfig _backgroundMusic = const BackgroundMusicConfig();

  @override
  void initState() {
    super.initState();
    final editorState = ref.read(editorProvider);
    _backgroundMusic = editorState.backgroundMusicConfig;
    if (editorState.project != null &&
        templateRequiresPixelPerfectExport(
          editorState.project!.config,
          textLabelType: editorState.textLabelType,
          videoShadowId: editorState.videoShadowId,
        )) {
      _exportMode = 'slow';
    }
    final pid = editorState.project?.projectId ?? '';
    if (pid.isNotEmpty) {
      final cleanAudio = EditorExtendedPrefsService.instance.getPrefs(pid).cleanAudioEnabled;
      if (cleanAudio) {
        _enableStudioSound = true;
        _audioMastering = _audioMastering.copyWith(enableStudioSound: true);
      }
    }
    if (!kIsWeb) {
      final defaultFolder = SettingsService.instance.outputFolder;
      if (defaultFolder != null && defaultFolder.isNotEmpty && Directory(defaultFolder).existsSync()) {
        _selectedDirectory = defaultFolder;
      } else {
        _initDefaultDirectory();
      }
    }
  }

  Future<void> _initDefaultDirectory() async {
    final project = ref.read(editorProvider).project;
    if (project != null) {
      final dir = await _resolveDefaultExportDirectory(project);
      if (mounted && _selectedDirectory == null && dir.isNotEmpty) {
        setState(() {
          _selectedDirectory = dir;
        });
      }
    }
  }

  Future<String> _resolveDefaultExportDirectory(Project project) async {
    if (kIsWeb) return '';

    // 1. Explicit user setting in SettingsService
    final savedFolder = SettingsService.instance.outputFolder;
    if (savedFolder != null && savedFolder.trim().isNotEmpty && Directory(savedFolder).existsSync()) {
      return savedFolder;
    }

    // 2. Original video directory IF it's a real user video outside app demo/assets/temp
    final videoPath = project.videoPath;
    if (videoPath.isNotEmpty) {
      final normalized = videoPath.replaceAll('\\', '/').toLowerCase();
      final isInternal = normalized.contains('/assets/') ||
          normalized.contains('/demo/') ||
          normalized.contains('appdata') ||
          normalized.contains('/temp/') ||
          normalized.contains('/app_flutter/');
      if (!isInternal) {
        final dir = p.dirname(videoPath);
        if (Directory(dir).existsSync()) return dir;
      }
    }

    // 3. User's OS standard Videos, Downloads, or Documents directory
    try {
      if (!kIsWeb && Platform.isWindows) {
        final userProfile = Platform.environment['USERPROFILE'];
        if (userProfile != null) {
          final videos = p.join(userProfile, 'Videos');
          if (Directory(videos).existsSync()) return videos;
          final downloads = p.join(userProfile, 'Downloads');
          if (Directory(downloads).existsSync()) return downloads;
          final docs = p.join(userProfile, 'Documents');
          if (Directory(docs).existsSync()) return docs;
        }
      }
      final downloads = await getDownloadsDirectory();
      if (downloads != null && downloads.existsSync()) return downloads.path;
      final docs = await getApplicationDocumentsDirectory();
      return docs.path;
    } catch (e) {
      LoggerService.instance.debug('ExportPanel: Failed to resolve default output directory: $e');
      return '';
    }
  }

  String _getEffectiveOutputDir(Project project) {
    if (_selectedDirectory != null && _selectedDirectory!.isNotEmpty) {
      return _selectedDirectory!;
    }
    final videoPath = project.videoPath;
    if (!kIsWeb && videoPath.isNotEmpty) {
      final normalized = videoPath.replaceAll('\\', '/').toLowerCase();
      final isInternal = normalized.contains('/assets/') ||
          normalized.contains('/demo/') ||
          normalized.contains('appdata') ||
          normalized.contains('/temp/') ||
          normalized.contains('/app_flutter/');
      if (!isInternal) {
        return p.dirname(videoPath);
      }
    }
    if (!kIsWeb && Platform.isWindows) {
      final userProfile = Platform.environment['USERPROFILE'];
      if (userProfile != null) {
        final videos = p.join(userProfile, 'Videos');
        if (Directory(videos).existsSync()) return videos;
        final downloads = p.join(userProfile, 'Downloads');
        if (Directory(downloads).existsSync()) return downloads;
      }
    }
    return '';
  }

  @override
  void dispose() {
    _outputNameController.dispose();
    super.dispose();
  }

  Future<void> _exportSubtitles(String type) async {
    final state = ref.read(editorProvider);
    final project = state.project;
    if (project == null) return;
    // Capture the localization object up front — it is safe to use after
    // await gaps because the object is locale-scoped, not element-scoped.
    final l10n = AppLocalizations.of(context)!;

    final safeProjectName = p.basenameWithoutExtension(project.name).replaceAll(RegExp(r'[^\w\s-]'), '').trim();
    final defaultFileName = '${safeProjectName.isNotEmpty ? safeProjectName : 'subtitles'}.$type';

    try {
      String content;
      final punc = state.punctuationEnabled;
      if (type == 'srt') {
        content = SubtitleExporter.toSrt(project, punctuationEnabled: punc);
      } else if (type == 'vtt') {
        content = SubtitleExporter.toVtt(project, punctuationEnabled: punc);
      } else if (type == 'ass') {
        content = SubtitleExporter.toAss(
          project,
          punctuationEnabled: punc,
          strokeColorHex: state.strokeColorHex,
          hookTitleConfig: state.hookTitleConfig,
        );
      } else {
        content = SubtitleExporter.toTxt(project, punctuationEnabled: punc);
      }

      if (kIsWeb) {
        downloadFileWeb(content, defaultFileName);
        if (mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text(l10n.exportSuccess(type.toUpperCase())),
              backgroundColor: AppTheme.accentGreen,
            ),
          );
          LoggerService.instance.log(LogLevel.action, 'ExportPanel',
              'Exported $type via web download');
        }
        return;
      }

      final bytes = Uint8List.fromList(utf8.encode(content));

      // Save file path selector
      final result = await FilePicker.saveFile(
        dialogTitle: l10n.exportSubtitlesDialogTitle(type.toUpperCase()),
        fileName: defaultFileName,
        type: FileType.custom,
        allowedExtensions: [type],
        bytes: bytes,
      );

      if (result == null) {
        if (mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text(l10n.exportNoLocation),
            ),
          );
        }
        return;
      }

      // Only manually write files on desktop. On mobile, FilePicker writes the bytes parameter automatically.
      if (!kIsWeb && !(Platform.isAndroid || Platform.isIOS)) {
        await SubtitleExporter.saveToFile(content, result);
      }

      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(l10n.exportSuccess(type.toUpperCase())),
            backgroundColor: AppTheme.accentGreen,
          ),
        );
        LoggerService.instance
            .log(LogLevel.action, 'ExportPanel', 'Exported $type to $result');
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(l10n.exportFailed('$e')),
            backgroundColor: AppTheme.accentRed,
          ),
        );
        LoggerService.instance
            .log(LogLevel.error, 'ExportPanel', 'Failed to export $type: $e');
      }
    }
  }

  Future<String?> _getMobileOutputPath(Project project, String format) async {
    if (kIsWeb) return null;
    if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
      final tempDir =
          Directory(p.join(AssetPathService.instance.tempDir, 'subtitles'));
      if (!tempDir.existsSync()) {
        tempDir.createSync(recursive: true);
      }
      final safeName = p.basenameWithoutExtension(project.name).replaceAll(RegExp(r'[^\w\s-]'), '').trim();
      final validName = safeName.isNotEmpty ? safeName : 'subtitles';
      return p.join(tempDir.path, '$validName.$format');
    }
    return null;
  }

  Future<void> _startVideoExport() async {
    final state = ref.read(editorProvider);
    final project = state.project;
    if (project == null) return;

    final visibleWords = project.words.where((w) => w.hidden != true).toList();
    if (visibleWords.isEmpty) {
      final proceed = await showDialog<bool>(
        context: context,
        builder: (ctx) => PremiumBlurDialog(
          maxWidth: 380,
          glowColor: AppTheme.accentOrange,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  Icon(Icons.subtitles_off_rounded, color: AppTheme.accentOrange, size: 20),
                  const SizedBox(width: 8),
                  Flexible(
                    child: Text(
                      'No Captions in Project',
                      style: TextStyle(
                        fontSize: 16,
                        fontWeight: FontWeight.bold,
                        color: AppTheme.primaryText,
                      ),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 12),
              Text(
                'This project currently has 0 captions. If you export now, the exported video will contain NO burned-in subtitles.\n\nDo you want to export the raw video anyway, or cancel and add captions first?',
                style: TextStyle(color: AppTheme.secondaryText, fontSize: 13, height: 1.4),
              ),
              const SizedBox(height: 20),
              Wrap(
                alignment: WrapAlignment.end,
                spacing: 8,
                runSpacing: 8,
                children: [
                  TextButton(
                    onPressed: () => Navigator.pop(ctx, false),
                    child: Text('Add Captions First', style: TextStyle(color: AppTheme.accentOrange, fontWeight: FontWeight.bold)),
                  ),
                  ElevatedButton(
                    style: ElevatedButton.styleFrom(
                      backgroundColor: AppTheme.cardBgElevated,
                      foregroundColor: AppTheme.secondaryText,
                    ),
                    onPressed: () => Navigator.pop(ctx, true),
                    child: const Text('Export Without Captions'),
                  ),
                ],
              ),
            ],
          ),
        ),
      );
      if (proceed != true) return;
      if (!mounted) return;
    }

    if (kIsWeb) {
      await _startVideoExportWeb(project);
      return;
    }

    final isMobile = !kIsWeb && (Platform.isAndroid || Platform.isIOS);
    String ffmpegPath = '';
    String outputFilePath = '';

    if (isMobile) {
      final mobilePath = await _getMobileOutputPath(project, 'mp4');
      if (mobilePath == null) return;

      final String rawBaseName = _outputNameController.text.trim().isNotEmpty
          ? _outputNameController.text.trim()
          : '${p.basenameWithoutExtension(project.name)}_capped';
      final String sanitized = rawBaseName.replaceAll(RegExp(r'[^\w\s-]'), '').trim();
      final String baseName = sanitized.isNotEmpty ? sanitized : 'export_video';

      final String cleanBaseName = baseName.endsWith('.mp4')
          ? baseName.substring(0, baseName.length - 4)
          : baseName;

      outputFilePath = p.join(p.dirname(mobilePath), '$cleanBaseName.mp4');
    } else {
      ffmpegPath = FfmpegLocator.instance.resolve(
        configured: SettingsService.instance.ffmpegCliPath ??
            WhisperService.instance.ffmpegCliPath,
      );
      // Accept bare command names (e.g. 'ffmpeg', 'ffmpeg.exe') that are
      // resolved via the system PATH at runtime. Only validate the filesystem
      // when the path contains a directory separator, indicating an absolute path.
      final looksLikeAbsolutePath =
          ffmpegPath.contains('/') || ffmpegPath.contains('\\');
      if (kIsWeb ||
          ffmpegPath.isEmpty ||
          (looksLikeAbsolutePath && !File(ffmpegPath).existsSync())) {
        _showFfmpegWarning();
        return;
      }

      final String outputDir = _getEffectiveOutputDir(project);
      final String rawBaseName = _outputNameController.text.trim().isNotEmpty
          ? _outputNameController.text.trim()
          : '${p.basenameWithoutExtension(project.name)}_capped';
      final String sanitized = rawBaseName.replaceAll(RegExp(r'[^\w\s-]'), '').trim();
      final String baseName = sanitized.isNotEmpty ? sanitized : 'export_video';

      final String cleanBaseName = baseName.endsWith('.mp4')
          ? baseName.substring(0, baseName.length - 4)
          : baseName;

      if (SettingsService.instance.alwaysAskExportPath) {
        final l10n = AppLocalizations.of(context)!;
        final result = await FilePicker.saveFile(
          dialogTitle: l10n.exportVideoDialogTitle,
          fileName: '$cleanBaseName.mp4',
          type: FileType.custom,
          allowedExtensions: ['mp4'],
          bytes: Uint8List(0),
        );
        if (result == null) {
          if (mounted) {
            ScaffoldMessenger.of(context).showSnackBar(
              SnackBar(
                content: Text(l10n.exportNoLocationCancelled),
              ),
            );
          }
          return;
        }
        outputFilePath = result;
      } else {
        outputFilePath = p.join(outputDir, '$cleanBaseName.mp4');
      }
    }

    if (!mounted) return;
    unawaited(showModalBottomSheet(
      context: context,
      isDismissible: false,
      enableDrag: false,
      backgroundColor: AppTheme.transparent,
      builder: (context) {
        final currentEditorState = ref.read(editorProvider);
        return ExportProgressSheet(
          project: project,
          outputFilePath: outputFilePath,
          ffmpegPath: ffmpegPath,
          exportMode: _exportMode,
          exportFps: _exportFps,
          enableStudioSound: _enableStudioSound,
          audioMastering: _audioMastering,
          enableAudioCrossfade: _enableAudioCrossfade,
          progressBarConfig: currentEditorState.retentionBarConfig,
          conversionMode: _conversionMode,
          backgroundMusic: _backgroundMusic,
          bRollClips: currentEditorState.bRollClips,
          zoomCues: currentEditorState.zoomCues,
          hookTitleConfig: currentEditorState.hookTitleConfig,
          strokeColorHex: currentEditorState.strokeColorHex,
          captionAnimation: currentEditorState.captionAnimation,
          punctuationEnabled: currentEditorState.punctuationEnabled,
          emojiPosition: currentEditorState.emojiPosition,
          videoBrightness: currentEditorState.videoBrightness,
          videoContrast: currentEditorState.videoContrast,
          videoSaturation: currentEditorState.videoSaturation,
          videoTemperature: currentEditorState.videoTemperature,
          textLabelType: currentEditorState.textLabelType,
          textLabelText: currentEditorState.textLabelText,
          videoShadowId: currentEditorState.videoShadowId,
        );
      },
    ));
  }

  void _showFfmpegWarning() {
    WebExportDialogs.showFfmpegWarning(context);
  }

  Future<void> _startVideoExportWeb(Project project) async {
    final currentEditorState = ref.read(editorProvider);
    await WebExportDialogs.startVideoExportWeb(
      context: context,
      project: project,
      outputName: _outputNameController.text,
      enableStudioSound: _enableStudioSound,
      strokeColorHex: currentEditorState.strokeColorHex,
      punctuationEnabled: currentEditorState.punctuationEnabled,
      hookTitleConfig: currentEditorState.hookTitleConfig,
    );
  }

  @override
  Widget build(BuildContext context) {
    ref.watch(themeProvider);
    final editorState = ref.watch(editorProvider);
    final project = editorState.project;
    if (project == null) return const SizedBox.shrink();
    final requiresPixelPerfect = templateRequiresPixelPerfectExport(
      project.config,
      textLabelType: editorState.textLabelType,
      videoShadowId: editorState.videoShadowId,
    );
    if (!_userPickedExportMode) {
      _exportMode = requiresPixelPerfect ? 'slow' : 'fast';
    }
    if (!_hasInitializedReframe) {
      _hasInitializedReframe = true;
      // Reframe conversion is only applicable when adapting a landscape video to vertical 9:16
      if (project.width > project.height) {
        _conversionMode = AspectConversionMode.blurPillarbox;
      } else {
        _conversionMode = null;
      }
    }
    final l10n = AppLocalizations.of(context)!;

    final defaultOutputDir = _getEffectiveOutputDir(project);

    final videoExportColumn = Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
          if (kIsWeb) ...[
            Container(
              padding: const EdgeInsets.all(16),
              decoration: AppTheme.glassDecoration(
                color: AppTheme.accentGreen.withValues(alpha: 0.1),
                borderRadius: 12,
                borderOpacity: 0.15,
              ),
              child: Row(
                children: [
                  Icon(
                    Icons.check_circle_outline_rounded,
                    color: AppTheme.accentGreen,
                    size: 24,
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Text(
                      l10n.exportWebEnabled,
                      style: TextStyle(
                        color: AppTheme.primaryText,
                        fontSize: 13,
                        fontWeight: FontWeight.w500,
                        height: 1.4,
                      ),
                    ),
                  ),
                ],
              ),
            ),
            const SizedBox(height: 12),
            // Note: The WebAssembly FFmpeg pipeline focuses on frame-accurate subtitle burning;
            // custom emoji overlays and external SFX tracks are processed in native desktop/mobile engines.
            Container(
              padding: const EdgeInsets.all(16),
              decoration: AppTheme.glassDecoration(
                color: AppTheme.accentOrange.withValues(alpha: 0.1),
                borderRadius: 12,
                borderOpacity: 0.15,
              ),
              child: Row(
                children: [
                  Icon(
                    Icons.warning_amber_rounded,
                    color: AppTheme.accentOrange,
                    size: 24,
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Text(
                      l10n.exportWebCaptionOnly,
                      style: TextStyle(
                        color: AppTheme.primaryText,
                        fontSize: 13,
                        fontWeight: FontWeight.w500,
                        height: 1.4,
                      ),
                    ),
                  ),
                ],
              ),
            ),
            const SizedBox(height: 20),
          ],
            _buildSectionHeader(l10n.exportBurnIn),
            const SizedBox(height: 8),
            GlassContainer(
              padding: const EdgeInsets.all(16),
              borderRadius: 12,
              borderOpacity: 0.08,
              color: AppTheme.cardBg,
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  TextField(
                    controller: _outputNameController,
                    style: const TextStyle(fontSize: 13),
                    decoration: InputDecoration(
                      labelText: l10n.exportOutputName,
                      hintText:
                          '${p.basenameWithoutExtension(project.name)}_capped',
                      isDense: true,
                      contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
                      border: const OutlineInputBorder(),
                      suffixText: '.mp4',
                    ),
                  ),
                  if (!kIsWeb) ...[
                    const SizedBox(height: 16),
                    DropdownButtonFormField<int>(
                      initialValue: _exportFps,
                      isExpanded: true,
                      decoration: InputDecoration(
                        labelText: l10n.exportTargetFps,
                        isDense: true,
                        border: const OutlineInputBorder(),
                      ),
                      dropdownColor: AppTheme.cardBg,
                      items: [
                        DropdownMenuItem(
                            value: 24, child: Text(l10n.exportFps24)),
                        DropdownMenuItem(
                            value: 25, child: Text(l10n.exportFps25)),
                        DropdownMenuItem(
                            value: 30, child: Text(l10n.exportFps30)),
                        DropdownMenuItem(
                            value: 50, child: Text(l10n.exportFps50)),
                        DropdownMenuItem(
                            value: 60, child: Text(l10n.exportFps60)),
                      ],
                      onChanged: (val) {
                        if (val != null) {
                          setState(() {
                            _exportFps = val;
                          });
                        }
                      },
                    ),
                    const SizedBox(height: 12),
                    Text(
                      'EXPORT RENDERING ENGINE',
                      style: TextStyle(
                        fontSize: 10,
                        fontWeight: FontWeight.bold,
                        color: AppTheme.secondaryText,
                        letterSpacing: 0.5,
                      ),
                    ),
                    const SizedBox(height: 6),
                    Row(
                      children: [
                        Expanded(
                          child: InkWell(
                            borderRadius: BorderRadius.circular(8),
                            onTap: () => setState(() {
                              _userPickedExportMode = true;
                              _exportMode = 'fast';
                            }),
                            child: AnimatedContainer(
                              duration: const Duration(milliseconds: 150),
                              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
                              decoration: BoxDecoration(
                                color: _exportMode == 'fast'
                                    ? AppTheme.accentOrange.withValues(alpha: 0.12)
                                    : AppTheme.cardBgElevated,
                                borderRadius: BorderRadius.circular(8),
                                border: Border.all(
                                  color: _exportMode == 'fast'
                                      ? AppTheme.accentOrange
                                      : AppTheme.borderGlass,
                                  width: _exportMode == 'fast' ? 1.5 : 1.0,
                                ),
                              ),
                              child: Column(
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: [
                                  Row(
                                    children: [
                                      Icon(
                                        Icons.bolt_rounded,
                                        size: 15,
                                        color: _exportMode == 'fast'
                                            ? AppTheme.accentOrange
                                            : AppTheme.secondaryText,
                                      ),
                                      const SizedBox(width: 4),
                                      Expanded(
                                        child: Text(
                                          'Ultra Fast (~3s)',
                                          style: TextStyle(
                                            fontSize: 11,
                                            fontWeight: FontWeight.bold,
                                            color: _exportMode == 'fast'
                                                ? AppTheme.primaryText
                                                : AppTheme.secondaryText,
                                          ),
                                          maxLines: 1,
                                          overflow: TextOverflow.ellipsis,
                                        ),
                                      ),
                                    ],
                                  ),
                                  const SizedBox(height: 2),
                                  Text(
                                    requiresPixelPerfect
                                        ? 'Basic ASS Text (No FX/Boxes)'
                                        : 'Native FFmpeg Subtitle Burn',
                                    style: TextStyle(
                                      fontSize: 9.5,
                                      color: requiresPixelPerfect
                                          ? AppTheme.accentOrange
                                          : AppTheme.secondaryText,
                                    ),
                                    maxLines: 1,
                                    overflow: TextOverflow.ellipsis,
                                  ),
                                ],
                              ),
                            ),
                          ),
                        ),
                        const SizedBox(width: 8),
                        Expanded(
                          child: InkWell(
                            borderRadius: BorderRadius.circular(8),
                            onTap: () => setState(() {
                              _userPickedExportMode = true;
                              _exportMode = 'slow';
                            }),
                            child: AnimatedContainer(
                              duration: const Duration(milliseconds: 150),
                              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
                              decoration: BoxDecoration(
                                color: _exportMode == 'slow'
                                    ? AppTheme.accentGreen.withValues(alpha: 0.12)
                                    : AppTheme.cardBgElevated,
                                borderRadius: BorderRadius.circular(8),
                                border: Border.all(
                                  color: _exportMode == 'slow'
                                      ? AppTheme.accentGreen
                                      : AppTheme.borderGlass,
                                  width: _exportMode == 'slow' ? 1.5 : 1.0,
                                ),
                              ),
                              child: Column(
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: [
                                  Row(
                                    children: [
                                      Icon(
                                        Icons.verified_rounded,
                                        size: 15,
                                        color: _exportMode == 'slow'
                                            ? AppTheme.accentGreen
                                            : AppTheme.secondaryText,
                                      ),
                                      const SizedBox(width: 4),
                                      Expanded(
                                        child: Text(
                                          '1:1 Pixel-Perfect',
                                          style: TextStyle(
                                            fontSize: 11,
                                            fontWeight: FontWeight.bold,
                                            color: _exportMode == 'slow'
                                                ? AppTheme.primaryText
                                                : AppTheme.secondaryText,
                                          ),
                                          maxLines: 1,
                                          overflow: TextOverflow.ellipsis,
                                        ),
                                      ),
                                    ],
                                  ),
                                  const SizedBox(height: 2),
                                  Text(
                                    'Full Canvas Direct Stream',
                                    style: TextStyle(
                                      fontSize: 9.5,
                                      color: AppTheme.secondaryText,
                                    ),
                                    maxLines: 1,
                                    overflow: TextOverflow.ellipsis,
                                  ),
                                ],
                              ),
                            ),
                          ),
                        ),
                      ],
                    ),
                  ],
                  const SizedBox(height: 16),
                  AudioEnhancementCard(
                    enableStudioSound: _enableStudioSound,
                    onStudioSoundChanged: (val) {
                      setState(() {
                        _enableStudioSound = val;
                        _audioMastering = _audioMastering.copyWith(enableStudioSound: val);
                      });
                    },
                    audioMastering: _audioMastering,
                    onAudioMasteringChanged: (config) {
                      setState(() {
                        _audioMastering = config;
                        _enableStudioSound = config.enableStudioSound;
                      });
                    },
                    enableAudioCrossfade: _enableAudioCrossfade,
                    onAudioCrossfadeChanged: (val) {
                      setState(() {
                        _enableAudioCrossfade = val;
                      });
                    },
                    backgroundMusic: _backgroundMusic,
                    onBackgroundMusicChanged: (config) {
                      setState(() {
                        _backgroundMusic = config;
                      });
                      ref.read(editorProvider.notifier).setBackgroundMusicConfig(config);
                    },
                  ),
                  if (!kIsWeb) ...[
                    const SizedBox(height: 16),
                    AutoReframeExportCard(
                      selectedMode: _conversionMode,
                      onModeChanged: (mode) {
                        setState(() {
                          _conversionMode = mode;
                        });
                      },
                      isLandscapeProject: project.width > project.height,
                    ),
                  ],
                  const SizedBox(height: 16),
                  Row(
                    children: [
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              l10n.exportDestDirectory,
                              style: TextStyle(
                                fontSize: 9,
                                fontWeight: FontWeight.bold,
                                color: AppTheme.secondaryText,
                              ),
                            ),
                            const SizedBox(height: 4),
                            Text(
                              kIsWeb
                                  ? l10n.exportDestBrowser
                                  : (!kIsWeb && Platform.isAndroid)
                                      ? l10n.exportDestAndroid
                                      : (!kIsWeb && Platform.isIOS)
                                          ? l10n.exportDestIos
                                          : defaultOutputDir,
                              style: TextStyle(
                                fontSize: 11,
                                fontFamily: 'monospace',
                                color: AppTheme.secondaryText,
                              ),
                            ),
                          ],
                        ),
                      ),
                      if (!kIsWeb &&
                          !(Platform.isAndroid || Platform.isIOS)) ...[
                        const SizedBox(width: 8),
                        IconButton(
                          icon:
                              const Icon(Icons.folder_open_outlined, size: 20),
                          tooltip: l10n.exportChooseFolder,
                          onPressed: () async {
                            final folder = await FilePicker.getDirectoryPath();
                            if (folder != null && mounted) {
                              setState(() {
                                _selectedDirectory = folder;
                              });
                            }
                          },
                        ),
                      ],
                    ],
                  ),
                  const SizedBox(height: 20),
                  SizedBox(
                    width: double.infinity,
                    child: ElevatedButton.icon(
                      icon: const Icon(Icons.rocket_launch, size: 16),
                      label: Text(
                        l10n.exportStartMp4,
                        style: const TextStyle(
                            fontWeight: FontWeight.bold, letterSpacing: 0.8),
                      ),
                      style: ElevatedButton.styleFrom(
                        backgroundColor: AppTheme.accentOrange,
                        foregroundColor: AppTheme.onAccentText,
                        padding: const EdgeInsets.symmetric(vertical: 14),
                        shape: RoundedRectangleBorder(
                            borderRadius: BorderRadius.circular(8)),
                      ),
                      onPressed: _startVideoExport,
                    ),
                  ),
                ],
              ),
            ),
      ],
    );

    final sidecarAndBundleColumn = Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        _buildSectionHeader(l10n.exportTimecodeFormats),
        const SizedBox(height: 8),
        SubtitleExportSection(
          project: project,
          onExportSubtitles: _exportSubtitles,
        ),
        const SizedBox(height: 16),
        ProjectBundleCard(project: project),
      ],
    );

    return LayoutBuilder(
      builder: (context, constraints) {
        final isWideStudio = constraints.maxWidth >= 900;
        return SingleChildScrollView(
          padding: EdgeInsets.symmetric(
            horizontal: isWideStudio ? 12.0 : 4.0,
            vertical: isWideStudio ? 24.0 : 16.0,
          ),
          child: isWideStudio
              ? Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Expanded(
                      flex: 6,
                      child: videoExportColumn,
                    ),
                    const SizedBox(width: 24),
                    Expanded(
                      flex: 5,
                      child: sidecarAndBundleColumn,
                    ),
                  ],
                )
              : Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    videoExportColumn,
                    const SizedBox(height: 28),
                    sidecarAndBundleColumn,
                  ],
                ),
        );
      },
    );
  }

  Widget _buildSectionHeader(String label) {
    return Text(
      label,
      style: TextStyle(
        fontSize: 9,
        fontWeight: FontWeight.bold,
        color: AppTheme.secondaryText,
        letterSpacing: 1.5,
      ),
    );
  }
}
