// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import '../../core/platform/platform_fs.dart';

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import 'c2pa_interchange_card.dart';
import 'edl_hdr10plus_card.dart';
import 'broadcast_repurpose_section.dart';
import 'export_studio_cards.dart';
import 'export_studio_controller.dart';
import 'export_studio_sections.dart';
import 'web_opfs_export_controller.dart';

/// Full-window responsive Export Project Studio (`120x240` to `3840x2160`)
/// composing preset/codec selection, Audio Mastering & Ducking, Auto-Reframe,
/// Subtitle & `.capstudio` Bundle cards, Batch Export Queue, WebGPU/OPFS
/// export status, dry-run summary, and real Rust FFI disk export controls.
class ExportStudioScreen extends StatefulWidget {
  const ExportStudioScreen({
    super.key,
    this.controller,
    this.webOpfsController,
    this.c2paController, this.engineService, this.onBack, this.exportDirectoryPath,
  });

  final ExportStudioController? controller;
  final WebOpfsExportController? webOpfsController;
  final C2paInterchangeController? c2paController;
  final CapStudioEngineService? engineService;
  final VoidCallback? onBack;
  final String? exportDirectoryPath;

  @override
  State<ExportStudioScreen> createState() => _ExportStudioScreenState();
}

class _ExportStudioScreenState extends State<ExportStudioScreen> {
  late final ExportStudioController _controller;
  late final bool _ownsController;
  late final WebOpfsExportController _webOpfsController;
  late final bool _ownsWebOpfsController;
  late final C2paInterchangeController _c2paController;
  late final bool _ownsC2paController;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? ExportStudioController();
    _ownsWebOpfsController = widget.webOpfsController == null;
    _webOpfsController = widget.webOpfsController ?? WebOpfsExportController();
    _ownsC2paController = widget.c2paController == null;
    _c2paController = widget.c2paController ?? C2paInterchangeController(engineService: widget.engineService);
  }

  @override
  void dispose() {
    if (_ownsC2paController) _c2paController.dispose();
    if (_ownsWebOpfsController) _webOpfsController.dispose();
    if (_ownsController) _controller.dispose();
    super.dispose();
  }

  String _resolveOutputPath(String fileName) {
    final String dir = (widget.exportDirectoryPath?.trim().isNotEmpty ?? false)
        ? widget.exportDirectoryPath!.trim()
        : platformSystemTempPath;
    final String sep = platformPathSeparator;
    return dir.endsWith(sep) ? '$dir$fileName' : '$dir$sep$fileName';
  }

  String _safeFileStem() {
    final String cleaned = _controller.projectName
        .toLowerCase()
        .replaceAll(RegExp(r'[^a-z0-9]+'), '_')
        .replaceAll(RegExp(r'^_+|_+$'), '');
    return cleaned.isEmpty ? 'capstudio_export' : cleaned;
  }

  Future<void> _handleRealMp4Export() async {
    await _controller.runRealMp4Export(
      outputPath: _resolveOutputPath('${_safeFileStem()}.mp4'),
    );
  }

  void _handleSaveSubtitles() {
    final String fmt = _controller.subtitleFormat.name;
    _controller.exportSubtitlesToDisk(
      outputPath: _resolveOutputPath('${_safeFileStem()}.$fmt'),
      format: fmt,
    );
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: SafeArea(
        child: ListenableBuilder(
          listenable: _controller,
          builder: (BuildContext context, Widget? _) {
            return LayoutBuilder(
              builder: (BuildContext context, BoxConstraints constraints) {
                final bool isMicro = constraints.maxWidth < 260;
                final bool isWide = constraints.maxWidth >= 960;
                final double pad = isMicro ? 4 : 16;
                final double gap = isMicro ? 6 : 12;

                return SingleChildScrollView(
                  padding: EdgeInsets.all(pad),
                  child: Align(
                    alignment: Alignment.topCenter,
                    child: ConstrainedBox(
                      constraints: const BoxConstraints(maxWidth: 1280),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: <Widget>[
                          ExportStudioHeaderCard(
                            controller: _controller,
                            isMicro: isMicro,
                            onBack: widget.onBack,
                          ),
                          SizedBox(height: gap),
                          ExportPresetCodecCard(controller: _controller, isMicro: isMicro),
                          SizedBox(height: gap),
                          if (isWide)
                            Row(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: <Widget>[
                                Expanded(
                                  child: Column(
                                    crossAxisAlignment: CrossAxisAlignment.stretch,
                                    children: <Widget>[
                                      AudioMasteringCard(controller: _controller, isMicro: false),
                                      SizedBox(height: gap),
                                      AutoReframeCard(controller: _controller, isMicro: false),
                                    ],
                                  ),
                                ),
                                SizedBox(width: gap),
                                Expanded(
                                  child: Column(
                                    crossAxisAlignment: CrossAxisAlignment.stretch,
                                    children: <Widget>[
                                      SubtitleAndBundleCard(
                                        controller: _controller,
                                        isMicro: false,
                                        onInspectBundle: () => showExportBundleDialog(context, _controller),
                                      ),
                                      SizedBox(height: gap),
                                      BatchExportQueueCard(
                                        controller: _controller,
                                        isMicro: false,
                                        onOpenQueueSheet: () => showBatchExportQueueSheet(context, _controller),
                                      ),
                                    ],
                                  ),
                                ),
                              ],
                            )
                          else ...<Widget>[
                            AudioMasteringCard(controller: _controller, isMicro: isMicro),
                            SizedBox(height: gap),
                            AutoReframeCard(controller: _controller, isMicro: isMicro),
                            SizedBox(height: gap),
                            SubtitleAndBundleCard(
                              controller: _controller,
                              isMicro: isMicro,
                              onInspectBundle: () => showExportBundleDialog(context, _controller),
                            ),
                            SizedBox(height: gap),
                            BatchExportQueueCard(
                              controller: _controller,
                              isMicro: isMicro,
                              onOpenQueueSheet: () => showBatchExportQueueSheet(context, _controller),
                            ),
                          ],
                          SizedBox(height: gap),
                          ExportRealDiskCard(
                            controller: _controller,
                            isMicro: isMicro,
                            onExportMp4: _handleRealMp4Export,
                            onSaveSubtitles: _handleSaveSubtitles,
                          ),
                          SizedBox(height: gap),
                          WebOpfsExportStatusCard(controller: _webOpfsController),
                          SizedBox(height: gap),
                          C2paInterchangeCard(
                            controller: _c2paController,
                            projectTitle: _controller.projectName,
                            durationSeconds: _controller.durationSeconds,
                            width: _controller.resolvedDimensions.$1,
                            height: _controller.resolvedDimensions.$2,
                          ),
                          SizedBox(height: gap),
                          EdlHdr10PlusCard(
                            engineService: widget.engineService,
                            projectTitle: _controller.projectName,
                          ),
                          SizedBox(height: gap),
                          BroadcastRepurposeSection(
                            engineService: widget.engineService,
                            projectTitle: _controller.projectName,
                          ),
                          SizedBox(height: gap),
                          ExportDryRunSummaryCard(controller: _controller, isMicro: isMicro),
                        ],
                      ),
                    ),
                  ),
                );
              },
            );
          },
        ),
      ),
    );
  }
}
