// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

part of 'media_import_service.dart';

/// In-app Liquid Glass media import dialog (path entry + 1-click Sample MP4).
Future<Mp4ProbeResult?> showStudioMediaImportDialog({
  required BuildContext context,
  required MediaImportService service,
}) {
  return showDialog<Mp4ProbeResult>(
    context: context,
    builder: (BuildContext _) => _StudioMediaImportDialog(service: service),
  );
}

class _StudioMediaImportDialog extends StatefulWidget {
  const _StudioMediaImportDialog({required this.service});
  final MediaImportService service;

  @override
  State<_StudioMediaImportDialog> createState() => _StudioMediaImportDialogState();
}

class _StudioMediaImportDialogState extends State<_StudioMediaImportDialog> {
  final TextEditingController _pathController = TextEditingController();
  bool _busy = false;
  String? _errorText;

  @override
  void dispose() {
    _pathController.dispose();
    super.dispose();
  }

  Future<void> _runImport(Future<Mp4ProbeResult> Function() action) async {
    setState(() {
      _busy = true;
      _errorText = null;
    });
    final Mp4ProbeResult result = await action();
    if (!mounted) return;
    if (result.ok) {
      Navigator.of(context).pop(result);
    } else {
      setState(() {
        _busy = false;
        _errorText = result.error ?? 'Unable to import media file.';
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    return Dialog(
      backgroundColor: Colors.transparent,
      insetPadding: const EdgeInsets.all(20),
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 460),
        child: StudioGlassPanel(
          radius: 20,
          padding: const EdgeInsets.all(18),
          color: StudioTokens.bgWindow,
          borderColor: StudioTokens.borderSpecular,
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                Row(
                  children: <Widget>[
                    const Icon(Icons.video_file_outlined, size: 18, color: StudioTokens.accentCyan),
                    const SizedBox(width: 8),
                    const Expanded(
                      child: Text(
                        'Import Media',
                        style: TextStyle(color: StudioTokens.textPrimary, fontSize: 15, fontWeight: FontWeight.w600),
                      ),
                    ),
                    IconButton(
                      tooltip: 'Close',
                      onPressed: _busy ? null : () => Navigator.of(context).pop(),
                      icon: const Icon(Icons.close_rounded, size: 18, color: StudioTokens.textSecondary),
                    ),
                  ],
                ),
                const SizedBox(height: 10),
                TextField(
                  key: const ValueKey<String>('media_import_path_field'),
                  controller: _pathController,
                  enabled: !_busy,
                  style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 12.5),
                  decoration: InputDecoration(
                    hintText: '/path/to/clip.mp4 or audio.wav',
                    hintStyle: const TextStyle(color: StudioTokens.textMuted),
                    filled: true,
                    fillColor: StudioTokens.bgStage,
                    border: OutlineInputBorder(
                      borderRadius: BorderRadius.circular(12),
                      borderSide: const BorderSide(color: StudioTokens.borderGlass),
                    ),
                  ),
                  onSubmitted: (_) => _busy ? null : _runImport(() => widget.service.importAndProbe(_pathController.text)),
                ),
                if (_errorText != null) ...<Widget>[
                  const SizedBox(height: 8),
                  Text(
                    _errorText!,
                    key: const ValueKey<String>('media_import_error_text'),
                    style: const TextStyle(color: StudioTokens.accentRose, fontSize: 11.5),
                  ),
                ],
                const SizedBox(height: 14),
                Wrap(
                  spacing: 8,
                  runSpacing: 8,
                  alignment: WrapAlignment.end,
                  children: <Widget>[
                    StudioGlassActionChip(
                      key: const ValueKey<String>('media_import_sample_btn'),
                      icon: Icons.movie_creation_outlined,
                      label: _busy ? 'Working...' : 'Import Sample MP4',
                      accent: StudioTokens.accentCyan,
                      onTap: _busy ? null : () => _runImport(widget.service.generateAndImportSampleMp4),
                    ),
                    StudioGradientButton(
                      key: const ValueKey<String>('media_import_submit_btn'),
                      label: 'Probe & Import',
                      compact: true,
                      onPressed: _busy
                          ? () {}
                          : () => _runImport(() => widget.service.importAndProbe(_pathController.text)),
                    ),
                  ],
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
