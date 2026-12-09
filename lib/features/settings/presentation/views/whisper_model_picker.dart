import 'dart:async';
import 'dart:io';
import 'package:collection/collection.dart';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../core/logger/logger_service.dart';
import '../../../../core/whisper/whisper_model.dart';
import '../../../../core/settings/settings_service.dart';
import '../../../../core/downloader/binary_downloader_service.dart';
import '../../../../core/assets/asset_path_service.dart';
import '../../../../app/theme.dart';
import '../../../../app/theme_provider.dart';
import '../../../../core/utils/premium_blur_dialog.dart';
import '../../../../l10n/app_localizations.dart';

class WhisperModelPicker extends ConsumerStatefulWidget {
  const WhisperModelPicker({super.key});

  @override
  ConsumerState<WhisperModelPicker> createState() => _WhisperModelPickerState();
}

class _WhisperModelPickerState extends ConsumerState<WhisperModelPicker> {
  String? _activeModelName;
  final Map<String, bool> _modelExists = {};
  final Map<String, BinaryDownloadProgress?> _progressMap = {};
  final List<StreamSubscription<BinaryDownloadProgress>> _subscriptions = [];
  bool _isExpanded = false;

  @override
  void initState() {
    super.initState();
    _loadActiveModel();
    _checkDownloadedModels();
    _listenToStreams();
  }

  @override
  void dispose() {
    for (final sub in _subscriptions) {
      sub.cancel();
    }
    super.dispose();
  }

  void _loadActiveModel() {
    // Guard against executing setState after disposal during asynchronous model transitions.
    if (!mounted) return;
    setState(() {
      _activeModelName = SettingsService.instance.whisperModelName;
    });
  }

  Future<void> _checkDownloadedModels() async {
    final Map<String, bool> tempExists = {};
    for (final model in kWhisperModels) {
      final path = AssetPathService.instance.resolveModelPath(model.name);
      tempExists[model.name] = await File(path).exists();
    }
    if (mounted) {
      setState(() {
        _modelExists.clear();
        _modelExists.addAll(tempExists);
      });
    }
  }

  void _listenToStreams() {
    for (final model in kWhisperModels) {
      final toolId = 'model_${model.name}';
      final sub = BinaryDownloaderService.instance.stream(toolId).listen((progress) {
        if (mounted) {
          setState(() {
            _progressMap[model.name] = progress;
            if (progress.status == BinaryDownloadStatus.complete) {
              _modelExists[model.name] = true;
              _loadActiveModel();
            }
          });
        }
      });
      _subscriptions.add(sub);
    }
  }

  Future<void> _downloadModel(WhisperModel model) async {
    if (kIsWeb) {
      final theme = ref.read(themeProvider);
      unawaited(showDialog(
        context: context,
        builder: (ctx) => PremiumBlurDialog(
          maxWidth: 360,
          glassColor: theme.cardBg.withValues(alpha: theme.isDark ? 0.90 : 0.96),
          glowColor: theme.accentOrange,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                'Web Platform',
                style: TextStyle(
                  fontSize: 16,
                  fontWeight: FontWeight.bold,
                  color: theme.primaryText,
                ),
              ),
              const SizedBox(height: 12),
              Text(
                'On web, local model downloads are not supported.',
                style: TextStyle(color: theme.secondaryText, fontSize: 13),
              ),
              const SizedBox(height: 20),
              Row(
                mainAxisAlignment: MainAxisAlignment.end,
                children: [
                  OutlinedButton(
                    style: OutlinedButton.styleFrom(
                      foregroundColor: theme.primaryText,
                      side: BorderSide(color: theme.borderGlass, width: 1.2),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
                    ),
                    onPressed: () => Navigator.pop(ctx),
                    child: Text('OK', style: TextStyle(color: theme.primaryText, fontWeight: FontWeight.bold)),
                  ),
                ],
              ),
            ],
          ),
        ),
      ));
      return;
    }
    setState(() {
      _progressMap[model.name] = BinaryDownloadProgress(
        toolId: 'model_${model.name}',
        status: BinaryDownloadStatus.downloading,
        downloadProgress: 0.0,
      );
    });
    try {
      await BinaryDownloaderService.instance.downloadWhisperModel(model.name);
    } catch (e) {
      LoggerService.instance.debug('[WhisperModelPicker.downloadModel] failed: $e');
      if (mounted) {
        final l10n = AppLocalizations.of(context);
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              l10n?.errorModelDownloadFailed(model.displayName, e.toString()) ??
                  'Failed to download model ${model.displayName}: $e',
            ),
            backgroundColor: AppTheme.accentRed,
          ),
        );
      }
      // Set status to failed so download progress cards accurately show error state.
      if (mounted) {
        setState(() {
          _progressMap[model.name] = BinaryDownloadProgress(
            toolId: 'model_${model.name}',
            status: BinaryDownloadStatus.failed,
            error: e.toString(),
          );
        });
      }
    } finally {
      await _checkDownloadedModels();
    }
  }

  Future<void> _deleteModel(WhisperModel model) async {
    final theme = ref.read(themeProvider);
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (ctx) => PremiumBlurDialog(
        maxWidth: 380,
        glassColor: theme.cardBg.withValues(alpha: theme.isDark ? 0.90 : 0.96),
        borderOpacity: theme.isDark ? 0.2 : 0.1,
        glowColor: theme.accentRed,
        glowOpacity: theme.isDark ? 0.15 : 0.05,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'Delete Model?',
              style: TextStyle(
                fontSize: 16,
                fontWeight: FontWeight.bold,
                color: theme.primaryText,
              ),
            ),
            const SizedBox(height: 12),
            Text(
              'Are you sure you want to delete the ${model.displayName} model file to free up space? You will need to download it again to use it.',
              style: TextStyle(color: theme.secondaryText, fontSize: 13),
            ),
            const SizedBox(height: 20),
            Row(
              mainAxisAlignment: MainAxisAlignment.end,
              children: [
                OutlinedButton(
                  style: OutlinedButton.styleFrom(
                    foregroundColor: theme.primaryText,
                    side: BorderSide(color: theme.borderGlass, width: 1.2),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                    padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
                  ),
                  onPressed: () => Navigator.pop(ctx, false),
                  child: Text(
                    AppLocalizations.of(context)?.btnCancel ?? 'Cancel',
                    style: TextStyle(color: theme.primaryText, fontWeight: FontWeight.bold),
                  ),
                ),
                const SizedBox(width: 8),
                ElevatedButton(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: theme.accentRed,
                    foregroundColor: theme.onAccentText,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                    padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
                    elevation: 0,
                  ),
                  onPressed: () => Navigator.pop(ctx, true),
                  child: Builder(
                    builder: (context) {
                      final l10n = AppLocalizations.of(context);
                      return Text(
                        l10n?.btnDelete ?? 'Delete',
                        style: const TextStyle(fontWeight: FontWeight.bold),
                      );
                    },
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );

    if (confirmed != true) return;

    final path = AssetPathService.instance.resolveModelPath(model.name);
    final file = File(path);
    if (await file.exists()) {
      try {
        try {
          await file.delete();
        } catch (e) {
          LoggerService.instance.debug('[WhisperModelPicker.deleteModel] initial delete failed, retrying after chmod: $e');
          // If first delete fails (e.g. read-only file/write protection issues on Linux/Android),
          // attempt to make the file writeable/accessible and delete again.
          if (!kIsWeb && !Platform.isWindows) {
            await Process.run('chmod', ['644', path]).timeout(const Duration(seconds: 10));
          }
          await file.delete();
        }
        if (!mounted) return;
        final l10n = AppLocalizations.of(context);
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              l10n?.modelDeleted(model.displayName) ??
                  'Deleted model: ${model.displayName}',
            ),
            backgroundColor: AppTheme.accentRed,
          ),
        );
        if (_activeModelName == model.name) {
          await SettingsService.instance.setWhisperModelPath('');
          await SettingsService.instance.setWhisperModelName('');
          if (!mounted) return;
          _loadActiveModel();
        }
        await _checkDownloadedModels();
      } catch (e) {
        LoggerService.instance.debug('[WhisperModelPicker.deleteModel] delete failed: $e');
        if (mounted) {
          final l10n = AppLocalizations.of(context);
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text(
                l10n?.errorModelDeleteFailed(e.toString()) ??
                    'Failed to delete model: $e',
              ),
              backgroundColor: AppTheme.accentRed,
            ),
          );
        }
      }
    }
  }


  @override
  Widget build(BuildContext context) {
    final theme = ref.watch(themeProvider);
    final activeModel = kWhisperModels.firstWhereOrNull((m) => m.name == _activeModelName) ??
        kWhisperModels.firstOrNull;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        InkWell(
          onTap: () {
            setState(() {
              _isExpanded = !_isExpanded;
            });
          },
          borderRadius: BorderRadius.circular(8),
          child: Padding(
            padding: const EdgeInsets.symmetric(vertical: 8.0, horizontal: 4.0),
            child: FittedBox(
              fit: BoxFit.scaleDown,
              alignment: Alignment.centerLeft,
              child: Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Wrap(
                        crossAxisAlignment: WrapCrossAlignment.center,
                        spacing: 8,
                        runSpacing: 4,
                        children: [
                          Text(
                            'AI Speech Models',
                            style: TextStyle(
                              fontSize: 18,
                              fontWeight: FontWeight.bold,
                              color: theme.primaryText,
                            ),
                          ),
                          Container(
                            padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                            decoration: theme.glassDecoration(
                              color: theme.accentOrange.withValues(alpha: theme.isDark ? 0.16 : 0.1),
                              borderRadius: 4,
                              borderOpacity: 0.2,
                            ),
                            child: Text(
                              'Local',
                              style: TextStyle(
                                color: theme.accentOrange,
                                fontSize: 9,
                                fontWeight: FontWeight.bold,
                              ),
                            ),
                          ),
                        ],
                      ),
                      const SizedBox(height: 4),
                      Text(
                        _activeModelName != null && _activeModelName!.isNotEmpty
                            ? 'Active: ${activeModel?.displayName ?? _activeModelName} (${activeModel?.sizeMb.toInt() ?? 0}MB)'
                            : 'No active model selected (downloads required)',
                        style: TextStyle(
                          color: theme.accentOrange,
                          fontSize: 12,
                          fontWeight: FontWeight.bold,
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(width: 8),
                  Icon(
                    _isExpanded ? Icons.keyboard_arrow_up : Icons.keyboard_arrow_down,
                    color: theme.accentOrange,
                    size: 24,
                  ),
                ],
              ),
            ),
          ),
        ),
        AnimatedSize(
          duration: const Duration(milliseconds: 250),
          curve: Curves.easeInOut,
          alignment: Alignment.topCenter,
          child: !_isExpanded
              ? const SizedBox.shrink()
              : Column(
                  key: const ValueKey('expanded_whisper_models'),
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    const SizedBox(height: 8),
                    Text(
                      'Select the speech recognition model. Higher accuracy models transcribe better but require more CPU/RAM and take longer to run.',
                      style: TextStyle(color: theme.secondaryText, fontSize: 13, height: 1.4),
                    ),
                    if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) ...[
                      const SizedBox(height: 12),
                      Container(
                        padding: const EdgeInsets.all(12),
                        decoration: theme.glassDecoration(
                          color: theme.accentCyan.withValues(alpha: theme.isDark ? 0.12 : 0.08),
                          borderRadius: 8,
                          borderOpacity: 0.2,
                        ),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Row(
                              children: [
                                Icon(Icons.phone_android, size: 16, color: theme.accentCyan),
                                const SizedBox(width: 8),
                                Text(
                                  '📱 Mobile Recommendations',
                                  style: TextStyle(fontWeight: FontWeight.bold, color: theme.primaryText),
                                ),
                              ],
                            ),
                            const SizedBox(height: 6),
                            Text('• Tiny (75MB): Safe for all devices (1GB+ RAM).', style: TextStyle(fontSize: 11, color: theme.secondaryText)),
                            Text('• Base (142MB): Best balance of speed and accuracy (2GB+ RAM).', style: TextStyle(fontSize: 11, color: theme.secondaryText)),
                            Text('• Small (466MB): High accuracy, requires newer devices (2.5GB+ RAM, recommended 3GB+).', style: TextStyle(fontSize: 11, color: theme.secondaryText)),
                            const SizedBox(height: 4),
                            Text(
                              'Warning: Medium or Large models may crash or fail to load on lower-end devices.',
                              style: TextStyle(fontSize: 10, color: theme.accentOrange, fontWeight: FontWeight.bold),
                            ),
                          ],
                        ),
                      ),
                    ],
                    const SizedBox(height: 16),
                    ListView.separated(
                      shrinkWrap: true,
                      physics: const NeverScrollableScrollPhysics(),
                      itemCount: kWhisperModels.length,
                      separatorBuilder: (context, index) => const SizedBox(height: 12),
                      itemBuilder: (context, index) {
                        final model = kWhisperModels[index];
                        final isActive = _activeModelName == model.name;
                        final isDownloaded = _modelExists[model.name] ?? false;
                        final progress = _progressMap[model.name];

                        final isDownloading = progress != null &&
                            progress.status == BinaryDownloadStatus.downloading;

                        return InkWell(
                          onTap: !isDownloaded
                              ? null
                              : () async {
                                  final path = AssetPathService.instance.resolveModelPath(model.name);
                                  await SettingsService.instance.setWhisperModelPath(path);
                                  await SettingsService.instance.setWhisperModelName(model.name);
                                  _loadActiveModel();
                                },
                          borderRadius: BorderRadius.circular(12),
                          child: AnimatedContainer(
                            duration: const Duration(milliseconds: 200),
                            padding: const EdgeInsets.all(16),
                            decoration: theme.glassDecoration(
                              color: isActive
                                  ? theme.accentOrange.withValues(alpha: theme.isDark ? 0.16 : 0.08)
                                  : (theme.isDark ? theme.cardBgElevated : theme.cardBg),
                              borderRadius: 12,
                              borderOpacity: isActive
                                  ? 0.45
                                  : (isDownloaded
                                      ? (theme.isDark ? 0.22 : 0.12)
                                      : (theme.isDark ? 0.12 : 0.06)),
                              glowColor: isActive ? theme.accentOrange : null,
                              glowOpacity: isActive ? (theme.isDark ? 0.25 : 0.1) : 0.0,
                            ),
                            child: LayoutBuilder(
                              builder: (context, cardConstraints) {
                                final isCompact = cardConstraints.maxWidth < 580;
                                final titleWrap = Wrap(
                                  spacing: 6,
                                  runSpacing: 4,
                                  crossAxisAlignment: WrapCrossAlignment.center,
                                  children: [
                                    ConstrainedBox(
                                      constraints: BoxConstraints(
                                        maxWidth: cardConstraints.maxWidth > 40 ? cardConstraints.maxWidth - 20 : cardConstraints.maxWidth,
                                      ),
                                      child: Text(
                                        model.displayName,
                                        style: TextStyle(
                                          fontWeight: FontWeight.bold,
                                          fontSize: cardConstraints.maxWidth < 360 ? 13.5 : 15,
                                          color: theme.primaryText,
                                        ),
                                        maxLines: 1,
                                        overflow: TextOverflow.ellipsis,
                                      ),
                                    ),
                                    if (model.englishOnly)
                                      Container(
                                        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                                        decoration: theme.glassDecoration(
                                          color: theme.accentCyan.withValues(alpha: 0.15),
                                          borderRadius: 4,
                                          borderOpacity: 0.2,
                                        ),
                                        child: Text(
                                          'EN ONLY',
                                          style: TextStyle(
                                            color: theme.accentCyan,
                                            fontSize: 9,
                                            fontWeight: FontWeight.bold,
                                          ),
                                        ),
                                      ),
                                    Container(
                                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                                      decoration: theme.glassDecoration(
                                        color: theme.isDark
                                            ? theme.cardBg
                                            : theme.surfaceDim,
                                        borderRadius: 4,
                                        borderOpacity: 0.1,
                                      ),
                                      child: Text(
                                        '${model.sizeMb.round()} MB',
                                        style: TextStyle(
                                          color: theme.secondaryText,
                                          fontSize: 9,
                                          fontWeight: FontWeight.bold,
                                        ),
                                      ),
                                    ),
                                  ],
                                );

                                final descriptionText = Text(
                                  model.description,
                                  style: TextStyle(
                                    color: theme.secondaryText,
                                    fontSize: 12,
                                    height: 1.4,
                                  ),
                                );

                                final actionsWidget = _buildActions(model, isActive, isDownloaded, isDownloading, progress, theme);

                                return Column(
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: [
                                    if (isCompact) ...[
                                      titleWrap,
                                      const SizedBox(height: 6),
                                      descriptionText,
                                      const SizedBox(height: 10),
                                      Align(
                                        alignment: Alignment.centerLeft,
                                        child: actionsWidget,
                                      ),
                                    ] else ...[
                                      Row(
                                        crossAxisAlignment: CrossAxisAlignment.start,
                                        children: [
                                          Expanded(
                                            child: Column(
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: [
                                                titleWrap,
                                                const SizedBox(height: 6),
                                                descriptionText,
                                              ],
                                            ),
                                          ),
                                          const SizedBox(width: 16),
                                          actionsWidget,
                                        ],
                                      ),
                                    ],
                                const SizedBox(height: 12),
                                if (isDownloading) ...[
                                  const SizedBox(height: 4),
                                  ClipRRect(
                                    borderRadius: BorderRadius.circular(4),
                                    child: LinearProgressIndicator(
                                      value: progress.downloadProgress,
                                      backgroundColor: theme.dividerColor,
                                      valueColor: AlwaysStoppedAnimation<Color>(theme.accentOrange),
                                      minHeight: 6,
                                    ),
                                  ),
                                  const SizedBox(height: 6),
                                  Row(
                                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                                    children: [
                                      Text(
                                        progress.label,
                                        style: TextStyle(color: theme.mutedText, fontSize: 11),
                                      ),
                                      if (progress.eta != null)
                                        Text(
                                          'ETA: ${progress.eta?.inSeconds ?? 0}s',
                                          style: TextStyle(color: theme.mutedText, fontSize: 11),
                                        ),
                                    ],
                                  ),
                                ] else ...[
                                  if (cardConstraints.maxWidth < 280)
                                    Column(
                                      children: [
                                        _buildStatBar('Speed', model.relativeSpeed, theme.accentCyan, theme),
                                        const SizedBox(height: 6),
                                        _buildStatBar('Accuracy', model.relativeAccuracy, theme.accentGreen, theme),
                                      ],
                                    )
                                  else
                                    Row(
                                      children: [
                                        Expanded(
                                          child: _buildStatBar('Speed', model.relativeSpeed, theme.accentCyan, theme),
                                        ),
                                        const SizedBox(width: 20),
                                        Expanded(
                                          child: _buildStatBar('Accuracy', model.relativeAccuracy, theme.accentGreen, theme),
                                        ),
                                      ],
                                    ),
                                ],
                                ],
                              );
                            },
                          ),
                        ),
                      );
                    },
                    ),
                  ],
                ),
        ),
      ],
    );
  }

  Widget _buildActions(
    WhisperModel model,
    bool isActive,
    bool isDownloaded,
    bool isDownloading,
    BinaryDownloadProgress? progress,
    AppThemeData theme,
  ) {
    if (isDownloading) {
      return Container(
        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
        child: SizedBox(
          width: 20,
          height: 20,
          child: CircularProgressIndicator(
            strokeWidth: 2,
            color: theme.accentOrange,
          ),
        ),
      );
    }

    if (isDownloaded) {
      return Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
            decoration: theme.glassDecoration(
              color: theme.accentGreen.withValues(alpha: 0.12),
              borderRadius: 6,
              borderOpacity: 0.2,
            ),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(Icons.check, color: theme.accentGreen, size: 12),
                const SizedBox(width: 4),
                Text(
                  'Downloaded',
                  style: TextStyle(color: theme.accentGreen, fontSize: 11, fontWeight: FontWeight.bold),
                ),
              ],
            ),
          ),
          const SizedBox(width: 8),
          TextButton(
            onPressed: () => _deleteModel(model),
            child: Text(
              'REMOVE',
              style: TextStyle(
                color: theme.accentRed,
                fontWeight: FontWeight.bold,
                fontSize: 11,
                letterSpacing: 0.5,
              ),
            ),
          ),
        ],
      );
    }

    return ElevatedButton.icon(
      style: ElevatedButton.styleFrom(
        backgroundColor: theme.accentPrimary,
        foregroundColor: theme.onAccentText,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
        elevation: 0,
      ),
      onPressed: () => _downloadModel(model),
      icon: const Icon(Icons.download_rounded, size: 16),
      label: Text(
        AppLocalizations.of(context)?.btnDownload ?? 'Download',
        style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 13),
      ),
    );
  }

  Widget _buildStatBar(String label, int value, Color color, AppThemeData theme) {
    return Row(
      children: [
        SizedBox(
          width: 60,
          child: Text(
            label,
            style: TextStyle(color: theme.secondaryText, fontSize: 11, fontWeight: FontWeight.bold),
          ),
        ),
        Expanded(
          child: ClipRRect(
            borderRadius: BorderRadius.circular(2),
            child: LinearProgressIndicator(
              value: value / 10.0,
              backgroundColor: theme.dividerColor,
              valueColor: AlwaysStoppedAnimation<Color>(color.withValues(alpha: 0.85)),
              minHeight: 4,
            ),
          ),
        ),
        const SizedBox(width: 8),
        Text(
          '$value/10',
          style: TextStyle(color: theme.mutedText, fontSize: 10, fontWeight: FontWeight.bold),
        ),
      ],
    );
  }
}
