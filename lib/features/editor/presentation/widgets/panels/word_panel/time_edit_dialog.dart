// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import '../../../../../../app/theme.dart';
import '../../../../../../core/utils/premium_blur_dialog.dart';
import '../../../../../../l10n/app_localizations.dart';

/// Modal dialog for frame-accurate start and end timing adjustment of a subtitle chunk or scene.
class TimeEditDialog extends StatefulWidget {
  final double initialStart;
  final double initialEnd;
  final double videoDuration;
  final double minStart;
  final double maxEnd;
  final void Function(double start, double end) onSave;

  const TimeEditDialog({
    super.key,
    required this.initialStart,
    required this.initialEnd,
    required this.videoDuration,
    this.minStart = 0.0,
    double? maxEnd,
    required this.onSave,
  }) : maxEnd = maxEnd ?? videoDuration;

  @override
  State<TimeEditDialog> createState() => _TimeEditDialogState();
}

class _TimeEditDialogState extends State<TimeEditDialog> {
  late double startTime;
  late double endTime;
  late TextEditingController startController;
  late TextEditingController endController;

  @override
  void initState() {
    super.initState();
    startTime = widget.initialStart;
    endTime = widget.initialEnd;
    startController = TextEditingController(text: startTime.toStringAsFixed(2));
    endController = TextEditingController(text: endTime.toStringAsFixed(2));
  }

  @override
  void dispose() {
    startController.dispose();
    endController.dispose();
    super.dispose();
  }

  void _stepStart(double delta) {
    final upper = endTime - 0.05 > widget.minStart ? endTime - 0.05 : widget.minStart;
    final next = (startTime + delta).clamp(widget.minStart, upper);
    setState(() {
      startTime = double.tryParse(next.toStringAsFixed(2)) ?? next;
      startController.text = startTime.toStringAsFixed(2);
    });
  }

  void _stepEnd(double delta) {
    final lower = startTime + 0.05 < widget.maxEnd ? startTime + 0.05 : widget.maxEnd;
    final next = (endTime + delta).clamp(lower, widget.maxEnd);
    setState(() {
      endTime = double.tryParse(next.toStringAsFixed(2)) ?? next;
      endController.text = endTime.toStringAsFixed(2);
    });
  }

  @override
  Widget build(BuildContext context) {
    final mediaData = MediaQuery.of(context).copyWith(
      textScaler: MediaQuery.of(context).textScaler.clamp(
        minScaleFactor: 1.0,
        maxScaleFactor: 1.15,
      ),
    );
    final l10n = AppLocalizations.of(context);

    return MediaQuery(
      data: mediaData,
      child: PremiumBlurDialog(
        maxWidth: 380,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            // Header Row
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Text(
                  'Scene Duration',
                  style: TextStyle(
                    fontSize: 14,
                    fontWeight: FontWeight.bold,
                    color: AppTheme.primaryText,
                  ),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
                IconButton(
                  icon: Icon(Icons.close, size: 18, color: AppTheme.secondaryText),
                  padding: EdgeInsets.zero,
                  constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                  onPressed: () => Navigator.pop(context),
                ),
              ],
            ),
            const SizedBox(height: 16),

            // Start Time Row
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Expanded(
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Flexible(
                        child: Text(
                          'Start (min ${widget.minStart.toStringAsFixed(2)})',
                          style: TextStyle(
                            fontSize: 12,
                            fontWeight: FontWeight.w500,
                            color: AppTheme.secondaryText,
                          ),
                          overflow: TextOverflow.ellipsis,
                        ),
                      ),
                      const SizedBox(width: 6),
                      _buildMicroStepper(onMinus: () => _stepStart(-0.1), onPlus: () => _stepStart(0.1)),
                    ],
                  ),
                ),
                const SizedBox(width: 8),
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                  decoration: BoxDecoration(
                    color: AppTheme.accentOrange.withValues(alpha: 0.08),
                    borderRadius: BorderRadius.circular(6),
                    border: Border.all(color: AppTheme.accentOrange, width: 1.2),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      SizedBox(
                        width: 48,
                        height: 22,
                        child: TextField(
                          controller: startController,
                          keyboardType: const TextInputType.numberWithOptions(decimal: true),
                          textAlign: TextAlign.center,
                          style: TextStyle(
                            fontSize: 12,
                            fontWeight: FontWeight.bold,
                            fontFamily: 'monospace',
                            color: AppTheme.primaryText,
                          ),
                          decoration: const InputDecoration(
                            isDense: true,
                            contentPadding: EdgeInsets.zero,
                            border: InputBorder.none,
                          ),
                          onChanged: (val) {
                            final parsed = double.tryParse(val);
                            if (parsed != null && parsed >= widget.minStart && parsed < endTime) {
                              setState(() {
                                startTime = parsed;
                              });
                            }
                          },
                          onSubmitted: (val) {
                            final parsed = double.tryParse(val);
                            if (parsed != null && parsed >= widget.minStart && parsed < endTime) {
                              setState(() {
                                startTime = parsed;
                              });
                            } else {
                              startController.text = startTime.toStringAsFixed(2);
                            }
                          },
                        ),
                      ),
                      Text(
                        's',
                        style: TextStyle(
                          fontSize: 12,
                          fontWeight: FontWeight.w600,
                          color: AppTheme.accentOrange,
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
            const SizedBox(height: 12),

            // End Time Row
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Expanded(
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Flexible(
                        child: Text(
                          'End (max ${widget.maxEnd.toStringAsFixed(2)})',
                          style: TextStyle(
                            fontSize: 12,
                            fontWeight: FontWeight.w500,
                            color: AppTheme.secondaryText,
                          ),
                          overflow: TextOverflow.ellipsis,
                        ),
                      ),
                      const SizedBox(width: 6),
                      _buildMicroStepper(onMinus: () => _stepEnd(-0.1), onPlus: () => _stepEnd(0.1)),
                    ],
                  ),
                ),
                const SizedBox(width: 8),
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                  decoration: BoxDecoration(
                    color: AppTheme.accentOrange.withValues(alpha: 0.08),
                    borderRadius: BorderRadius.circular(6),
                    border: Border.all(color: AppTheme.accentOrange, width: 1.2),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      SizedBox(
                        width: 48,
                        height: 22,
                        child: TextField(
                          controller: endController,
                          keyboardType: const TextInputType.numberWithOptions(decimal: true),
                          textAlign: TextAlign.center,
                          style: TextStyle(
                            fontSize: 12,
                            fontWeight: FontWeight.bold,
                            fontFamily: 'monospace',
                            color: AppTheme.primaryText,
                          ),
                          decoration: const InputDecoration(
                            isDense: true,
                            contentPadding: EdgeInsets.zero,
                            border: InputBorder.none,
                          ),
                          onChanged: (val) {
                            final parsed = double.tryParse(val);
                            if (parsed != null && parsed > startTime && parsed <= widget.maxEnd) {
                              setState(() {
                                endTime = parsed;
                              });
                            }
                          },
                          onSubmitted: (val) {
                            final parsed = double.tryParse(val);
                            if (parsed != null && parsed > startTime && parsed <= widget.maxEnd) {
                              setState(() {
                                endTime = parsed;
                              });
                            } else {
                              endController.text = endTime.toStringAsFixed(2);
                            }
                          },
                        ),
                      ),
                      Text(
                        's',
                        style: TextStyle(
                          fontSize: 12,
                          fontWeight: FontWeight.w600,
                          color: AppTheme.accentOrange,
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
            const SizedBox(height: 16),

            // Duration Indicator
            Center(
              child: Text(
                'Total Scene Duration: ${(endTime - startTime).clamp(0.0, 9999.0).toStringAsFixed(2)}s',
                style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.accentCyan),
              ),
            ),
            const SizedBox(height: 16),

            // Bottom Buttons
            Row(
              mainAxisAlignment: MainAxisAlignment.end,
              children: [
                TextButton(
                  onPressed: () => Navigator.pop(context),
                  child: Text(
                    l10n?.btnCancel ?? 'Cancel',
                    style: TextStyle(color: AppTheme.secondaryText, fontSize: 13),
                  ),
                ),
                const SizedBox(width: 8),
                ElevatedButton(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: AppTheme.accentOrange,
                    foregroundColor: AppTheme.onAccentText,
                    padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                    elevation: 0,
                  ),
                  onPressed: () {
                    final parsedStart = double.tryParse(startController.text) ?? startTime;
                    final parsedEnd = double.tryParse(endController.text) ?? endTime;
                    if (parsedStart >= 0 && parsedEnd > parsedStart && parsedEnd <= widget.videoDuration + 1.0) {
                      widget.onSave(parsedStart, parsedEnd);
                      Navigator.pop(context);
                    } else {
                      ScaffoldMessenger.of(context).showSnackBar(
                        SnackBar(
                          content: Text(
                            l10n?.invalidTimingError ??
                                'Invalid start/end timings. Start must be >= 0, and end must be > start.',
                          ),
                          backgroundColor: AppTheme.accentRed,
                        ),
                      );
                    }
                  },
                  child: Text(
                    l10n?.btnSave ?? 'Save',
                    style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 13),
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildMicroStepper({required VoidCallback onMinus, required VoidCallback onPlus}) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        InkWell(
          onTap: onMinus,
          borderRadius: BorderRadius.circular(4),
          child: Container(
            padding: const EdgeInsets.all(2),
            decoration: BoxDecoration(
              color: AppTheme.cardBgElevated,
              borderRadius: BorderRadius.circular(4),
              border: Border.all(color: AppTheme.borderGlass),
            ),
            child: Icon(Icons.remove, size: 12, color: AppTheme.secondaryText),
          ),
        ),
        const SizedBox(width: 3),
        InkWell(
          onTap: onPlus,
          borderRadius: BorderRadius.circular(4),
          child: Container(
            padding: const EdgeInsets.all(2),
            decoration: BoxDecoration(
              color: AppTheme.cardBgElevated,
              borderRadius: BorderRadius.circular(4),
              border: Border.all(color: AppTheme.borderGlass),
            ),
            child: Icon(Icons.add, size: 12, color: AppTheme.secondaryText),
          ),
        ),
      ],
    );
  }
}
