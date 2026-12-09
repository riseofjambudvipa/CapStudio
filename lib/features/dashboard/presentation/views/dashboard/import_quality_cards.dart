import 'package:collection/collection.dart';
import 'package:flutter/material.dart';
import '../../../../../app/theme.dart';
import '../../../../../core/downloader/binary_downloader_service.dart';
import '../../../../../core/utils/native_helper.dart';
import '../../../../../core/whisper/whisper_model.dart';

/// Renders the wrap of quality selection cards (Turbo, Balanced, Maximum, etc.)
/// within the video import dialog.
class ImportQualityCards extends StatelessWidget {
  final QualityMode selectedQuality;
  final SystemHardwareInfo? hardwareInfo;
  final Map<String, bool> modelExists;
  final Map<String, BinaryDownloadProgress?> downloadProgressMap;
  final ValueChanged<QualityMode> onSelectQuality;
  final void Function(WhisperModel model) onDownloadModel;

  const ImportQualityCards({
    super.key,
    required this.selectedQuality,
    required this.hardwareInfo,
    required this.modelExists,
    required this.downloadProgressMap,
    required this.onSelectQuality,
    required this.onDownloadModel,
  });

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        final availableWidth = constraints.maxWidth;
        final isCompactWidth = availableWidth < 360;

        const double spacing = 8.0;
        final int columns;
        if (isCompactWidth) {
          columns = 1;
        } else if (availableWidth >= 700) {
          columns = 4;
        } else if (availableWidth >= 480) {
          columns = 3;
        } else {
          columns = 2;
        }

        final cardWidth = isCompactWidth
            ? double.infinity
            : ((availableWidth - (columns - 1) * spacing) / columns).floorToDouble();

        final cards = QualityMode.values.map((mode) {
      final isSelected = selectedQuality == mode;
      final modelName = mode.modelName;
      final isDownloaded = modelExists[modelName] ?? false;
      final downloadProgress = downloadProgressMap[modelName];
      final isDownloading = downloadProgress != null && downloadProgress.status == BinaryDownloadStatus.downloading;

      final isRecommended = hardwareInfo != null && QualityMode.getRecommended(hardwareInfo!) == mode;
      final isSupported = mode.isSupported(hardwareInfo);

      final cardChild = InkWell(
        onTap: !isSupported ? null : () => onSelectQuality(mode),
        borderRadius: BorderRadius.circular(12),
        child: AnimatedContainer(
          duration: const Duration(milliseconds: 200),
          padding: const EdgeInsets.all(12),
          margin: isCompactWidth ? const EdgeInsets.only(bottom: 10) : EdgeInsets.zero,
          decoration: AppTheme.glassDecoration(
            color: isSelected
                ? AppTheme.accentOrange.withValues(alpha: 0.05)
                : AppTheme.cardBg,
            borderRadius: 12,
            borderOpacity: isSelected ? 0.35 : (isSupported ? 0.08 : 0.02),
            glowColor: isSelected ? AppTheme.accentOrange : null,
            glowOpacity: isSelected ? 0.15 : 0.0,
          ).copyWith(
            border: Border.all(
              color: isSelected
                  ? AppTheme.accentOrange.withValues(alpha: 0.4)
                  : (isRecommended
                      ? AppTheme.accentCyan.withValues(alpha: 0.25)
                      : (isSupported ? AppTheme.borderGlass : AppTheme.borderGlass.withValues(alpha: 0.04))),
              width: isSelected ? 1.5 : 1.0,
            ),
          ),
          child: Opacity(
            opacity: isSupported ? 1.0 : 0.45,
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              mainAxisSize: MainAxisSize.min,
              children: [
                SizedBox(
                  height: isCompactWidth ? null : 32,
                  child: Row(
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: [
                      Expanded(
                        child: Text(
                          mode.displayName,
                          style: TextStyle(
                            fontSize: 12,
                            fontWeight: FontWeight.bold,
                            color: isSelected ? AppTheme.accentOrange : AppTheme.primaryText,
                          ),
                          maxLines: 2,
                        ),
                      ),
                      const SizedBox(width: 4),
                      if (!isSupported)
                        Icon(Icons.lock_outline, color: AppTheme.mutedText, size: 12)
                      else if (isRecommended)
                        Container(
                          padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 1),
                          decoration: AppTheme.glassDecoration(
                            color: AppTheme.accentCyan.withValues(alpha: 0.15),
                            borderRadius: 4,
                            borderOpacity: 0.3,
                          ),
                          child: Text(
                            'REC',
                            style: TextStyle(
                              fontSize: 7,
                              fontWeight: FontWeight.bold,
                              color: AppTheme.accentCyan,
                            ),
                          ),
                        ),
                    ],
                  ),
                ),
                SizedBox(height: isCompactWidth ? 4 : 6),
                SizedBox(
                  height: isCompactWidth ? null : 24,
                  child: Text(
                    mode.speedAccuracyText,
                    style: TextStyle(fontSize: 9, color: AppTheme.secondaryText, fontWeight: FontWeight.w500),
                    maxLines: 2,
                  ),
                ),
                SizedBox(height: isCompactWidth ? 2 : 4),
                SizedBox(
                  height: isCompactWidth ? null : 32,
                  child: Text(
                    mode.getDetailsWithSystemInfo(hardwareInfo),
                    style: TextStyle(fontSize: 8, color: AppTheme.mutedText),
                    maxLines: 3,
                  ),
                ),
                if (!isCompactWidth) const Spacer(),
                if (isCompactWidth) const SizedBox(height: 8),
                SizedBox(
                  height: isCompactWidth ? null : 60,
                  child: Column(
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      Row(
                        mainAxisAlignment: MainAxisAlignment.spaceBetween,
                        children: [
                          Expanded(
                            child: Text(
                              'Model: $modelName',
                              style: TextStyle(fontSize: 8, color: AppTheme.mutedText, fontFamily: 'monospace'),
                            ),
                          ),
                          const SizedBox(width: 4),
                          if (isDownloaded)
                            Icon(Icons.check_circle, color: AppTheme.accentGreen, size: 12)
                          else if (isDownloading)
                            SizedBox(
                              width: 10,
                              height: 10,
                              child: CircularProgressIndicator(strokeWidth: 1.2, color: AppTheme.accentOrange),
                            )
                          else
                            Icon(Icons.download_for_offline_outlined, color: AppTheme.mutedText.withValues(alpha: 0.25), size: 12),
                        ],
                      ),
                      if (isDownloading) ...[
                        const SizedBox(height: 6),
                        LinearProgressIndicator(
                          value: downloadProgress.downloadProgress,
                          color: AppTheme.accentOrange,
                          backgroundColor: AppTheme.dividerColor,
                        ),
                        const SizedBox(height: 2),
                        Row(
                          mainAxisAlignment: MainAxisAlignment.spaceBetween,
                          children: [
                            Expanded(
                              child: Text(
                                '${(downloadProgress.downloadProgress * 100).toInt()}%',
                                style: TextStyle(fontSize: 8, color: AppTheme.mutedText),
                                overflow: TextOverflow.ellipsis,
                              ),
                            ),
                            if (downloadProgress.eta != null)
                              Text(
                                '${downloadProgress.eta!.inSeconds}s',
                                style: TextStyle(fontSize: 8, color: AppTheme.mutedText),
                              ),
                          ],
                        ),
                      ] else if (!isDownloaded) ...[
                        const SizedBox(height: 6),
                        SizedBox(
                          width: double.infinity,
                          height: 26,
                          child: ElevatedButton(
                            style: ElevatedButton.styleFrom(
                              backgroundColor: !isSupported
                                  ? AppTheme.cardBgElevated
                                  : AppTheme.accentOrange.withValues(alpha: 0.15),
                              foregroundColor: !isSupported ? AppTheme.mutedText : AppTheme.accentOrange,
                              padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                              minimumSize: const Size(0, 26),
                              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6)),
                              elevation: 0,
                            ),
                            onPressed: !isSupported
                                ? null
                                : () => onDownloadModel(
                                      kWhisperModels.firstWhereOrNull(
                                        (m) => m.name == modelName,
                                      ) ?? kWhisperModels.first,
                                    ),
                            child: Text(
                              !isSupported ? 'Hardware Locked' : 'Download',
                              style: const TextStyle(fontSize: 9, fontWeight: FontWeight.bold),
                            ),
                          ),
                        ),
                        if (!isCompactWidth) const SizedBox(height: 4),
                      ] else ...[
                        if (!isCompactWidth) const SizedBox(height: 44),
                      ],
                    ],
                  ),
                ),
              ],
            ),
          ),
        ),
      );

      return SizedBox(
        width: isCompactWidth ? double.infinity : cardWidth,
        height: isCompactWidth ? null : 215,
        child: cardChild,
      );
    }).toList();

        if (isCompactWidth) {
          return Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: cards,
          );
        }

        return Wrap(
          spacing: 8,
          runSpacing: 8,
          children: cards,
        );
      },
    );
  }
}
