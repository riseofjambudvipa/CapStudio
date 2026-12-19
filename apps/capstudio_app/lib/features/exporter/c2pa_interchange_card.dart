// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import 'c2pa_interchange_ffi_bridge.dart';
import 'c2pa_interchange_model.dart';

/// State controller for C2PA 2.5 Content Credentials and Pro NLE Interchange export.
class C2paInterchangeController extends ChangeNotifier {
  C2paInterchangeController({C2paInterchangeConfig? initialConfig, this.engineService})
      : _config = initialConfig ?? const C2paInterchangeConfig();

  C2paInterchangeConfig _config;
  final CapStudioEngineService? engineService;
  C2paInterchangeArtifact? _lastPreview;
  C2paInterchangeFfiSnapshot? _lastFfiSnapshot;

  C2paInterchangeConfig get config => _config;
  C2paInterchangeArtifact? get lastPreview => _lastPreview;
  C2paInterchangeFfiSnapshot? get lastFfiSnapshot => _lastFfiSnapshot;
  bool get isNativeFfiLive => engineService?.isNativeLoaded == true;
  C2paValidationResult get validation => C2paInterchangeGenerator.validate(_config);

  void setC2paEnabled(bool value) {
    if (_config.c2paEnabled == value) return;
    _config = _config.copyWith(c2paEnabled: value);
    _refreshPreviewIfActive();
    notifyListeners();
  }

  void setContainsSyntheticMedia(bool value) {
    if (_config.containsSyntheticMedia == value) return;
    _config = _config.copyWith(containsSyntheticMedia: value);
    _refreshPreviewIfActive();
    notifyListeners();
  }

  void setCreatorName(String value) {
    if (_config.creatorName == value) return;
    _config = _config.copyWith(creatorName: value);
    _refreshPreviewIfActive();
    notifyListeners();
  }

  void setProjectTitle(String value) {
    if (_config.projectTitle == value) return;
    _config = _config.copyWith(projectTitle: value);
    _refreshPreviewIfActive();
    notifyListeners();
  }

  void setInterchangeFormat(NleInterchangeFormat format) {
    if (_config.interchangeFormat == format) return;
    final String stem = _config.outputFilename.replaceAll(RegExp(r'\.(otio|fcpxml)$'), '');
    final String safeStem = stem.isEmpty ? 'capstudio_timeline' : stem;
    _config = _config.copyWith(
      interchangeFormat: format,
      outputFilename: '$safeStem${format.extension}',
    );
    _refreshPreviewIfActive();
    notifyListeners();
  }

  void setTimebase(SmpteTimebase timebase) {
    if (_config.timebase == timebase) return;
    _config = _config.copyWith(timebase: timebase);
    _refreshPreviewIfActive();
    notifyListeners();
  }

  /// Syncs external Export Studio project metadata without clobbering user C2PA choices.
  void syncProjectContext({
    required String projectTitle,
    required double durationSeconds,
    required int width,
    required int height,
  }) {
    if (_config.projectTitle == projectTitle &&
        _config.durationSeconds == durationSeconds &&
        _config.width == width &&
        _config.height == height) {
      return;
    }
    _config = _config.copyWith(
      projectTitle: projectTitle,
      durationSeconds: durationSeconds,
      width: width,
      height: height,
    );
    _refreshPreviewIfActive();
    notifyListeners();
  }

  /// Generates and caches a validated OTIO/FCPXML + C2PA 2.5 preview artifact
  /// backed by live Rust C-ABI FFI when available.
  C2paInterchangeArtifact previewAndValidate({String? timebaseIdOverride}) {
    final C2paInterchangeArtifact artifact = C2paInterchangeGenerator.generateArtifact(_config, timebaseIdOverride: timebaseIdOverride);
    _lastPreview = artifact;
    _lastFfiSnapshot = artifact.isValid ? probeC2paAndInterchangeFfi(engineService: engineService, config: _config) : null;
    notifyListeners();
    return artifact;
  }

  void _refreshPreviewIfActive() {
    if (_lastPreview != null) {
      _lastPreview = C2paInterchangeGenerator.generateArtifact(_config);
      _lastFfiSnapshot = _lastPreview!.isValid ? probeC2paAndInterchangeFfi(engineService: engineService, config: _config) : null;
    }
  }
}

/// Responsive Liquid Glass card for C2PA 2.5 Content Credentials and Pro NLE Interchange
/// (`.otio` & `.fcpxml 1.11`), safe from `120x240` micro viewports up to `3840x2160`.
class C2paInterchangeCard extends StatefulWidget {
  const C2paInterchangeCard({super.key, this.controller, this.engineService, this.projectTitle, this.durationSeconds, this.width, this.height});

  final C2paInterchangeController? controller;
  final CapStudioEngineService? engineService;
  final String? projectTitle;
  final double? durationSeconds;
  final int? width;
  final int? height;

  @override
  State<C2paInterchangeCard> createState() => _C2paInterchangeCardState();
}

class _C2paInterchangeCardState extends State<C2paInterchangeCard> {
  late final C2paInterchangeController _controller;
  late final bool _ownsController;
  late final TextEditingController _creatorCtrl;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? C2paInterchangeController(engineService: widget.engineService);
    _syncFromWidgetProps();
    _creatorCtrl = TextEditingController(text: _controller.config.creatorName);
  }

  @override
  void didUpdateWidget(covariant C2paInterchangeCard oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.projectTitle != widget.projectTitle ||
        oldWidget.durationSeconds != widget.durationSeconds ||
        oldWidget.width != widget.width ||
        oldWidget.height != widget.height) {
      _syncFromWidgetProps();
    }
  }

  void _syncFromWidgetProps() {
    if (widget.projectTitle != null &&
        widget.durationSeconds != null &&
        widget.width != null &&
        widget.height != null) {
      _controller.syncProjectContext(
        projectTitle: widget.projectTitle!,
        durationSeconds: widget.durationSeconds!,
        width: widget.width!,
        height: widget.height!,
      );
    }
  }

  @override
  void dispose() {
    _creatorCtrl.dispose();
    if (_ownsController) _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: _controller,
      builder: (BuildContext context, Widget? _) {
        final C2paInterchangeConfig cfg = _controller.config;
        if (_creatorCtrl.text != cfg.creatorName) {
          _creatorCtrl.value = TextEditingValue(
            text: cfg.creatorName,
            selection: TextSelection.collapsed(offset: cfg.creatorName.length),
          );
        }
        return LayoutBuilder(
          builder: (BuildContext context, BoxConstraints constraints) {
            final bool isMicro = constraints.maxWidth < 260;
            final StudioGlassTheme glass = StudioGlassTheme.of(context);
            final C2paValidationResult validation = _controller.validation;
            final Color badgeAccent = !validation.isValid
                ? Theme.of(context).colorScheme.error
                : !cfg.c2paEnabled
                    ? glass.textMuted
                    : (cfg.containsSyntheticMedia
                        ? StudioTokens.accentAmber
                        : StudioTokens.accentMint);
            final String badgeLabel = !validation.isValid
                ? (isMicro ? 'Blocked' : 'Claim Blocked')
                : !cfg.c2paEnabled
                    ? (isMicro ? 'Off' : 'C2PA Off')
                    : (cfg.containsSyntheticMedia
                        ? (isMicro ? 'AI 2.5' : 'C2PA 2.5 · AI')
                        : (isMicro ? '2.5 OK' : 'C2PA 2.5 · Ready'));

            return StudioGlassPanel(
              key: const Key('c2pa_interchange_card'),
              padding: EdgeInsets.all(isMicro ? 6 : 14),
              radius: isMicro ? 10 : 16,
              color: glass.cardSurface,
              borderColor: glass.borderSpecular,
              blurSigma: glass.blurSigma,
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  _buildHeader(glass, isMicro, badgeLabel, badgeAccent),
                  SizedBox(height: isMicro ? 6 : 10),
                  _buildToggleRow(
                    key: const Key('c2pa_enabled_switch'),
                    label: isMicro ? 'C2PA 2.5' : 'C2PA 2.5 Content Credentials',
                    value: cfg.c2paEnabled,
                    onChanged: _controller.setC2paEnabled,
                    glass: glass,
                    isMicro: isMicro,
                  ),
                  SizedBox(height: isMicro ? 4 : 6),
                  _buildToggleRow(
                    key: const Key('c2pa_synthetic_media_switch'),
                    label: isMicro ? 'AI Media' : 'AI / Synthetic Media Disclosure',
                    value: cfg.containsSyntheticMedia,
                    onChanged: _controller.setContainsSyntheticMedia,
                    glass: glass,
                    isMicro: isMicro,
                  ),
                  SizedBox(height: isMicro ? 6 : 8),
                  TextField(
                    key: const Key('c2pa_creator_field'),
                    controller: _creatorCtrl,
                    onChanged: _controller.setCreatorName,
                    style: TextStyle(color: glass.textPrimary, fontSize: isMicro ? 10.5 : 12.5),
                    decoration: InputDecoration(
                      labelText: isMicro ? 'Creator' : 'Creator Assertion',
                      labelStyle: TextStyle(color: glass.textSecondary, fontSize: isMicro ? 10 : 12),
                      isDense: true,
                      contentPadding: EdgeInsets.symmetric(
                        horizontal: isMicro ? 6 : 10,
                        vertical: isMicro ? 6 : 8,
                      ),
                      border: const OutlineInputBorder(),
                    ),
                  ),
                  SizedBox(height: isMicro ? 4 : 6),
                  Text(
                    validation.isValid
                        ? (cfg.c2paEnabled
                            ? '${C2paInterchangeGenerator.c2paHashAssertionLabel} · ${validation.summary}'
                            : 'Unsigned export · ${validation.summary}')
                        : validation.summary,
                    key: const Key('c2pa_claim_preview_text'),
                    style: TextStyle(
                      color: validation.isValid ? glass.textSecondary : Theme.of(context).colorScheme.error,
                      fontSize: isMicro ? 9.5 : 11,
                    ),
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                  ),
                  SizedBox(height: isMicro ? 6 : 10),
                  Divider(height: 1, color: glass.divider),
                  SizedBox(height: isMicro ? 6 : 10),
                  Text(
                    isMicro ? 'NLE Format' : 'Pro NLE Interchange Export',
                    style: TextStyle(
                      color: glass.textPrimary,
                      fontSize: isMicro ? 10.5 : 12.5,
                      fontWeight: FontWeight.w600,
                    ),
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                  SizedBox(height: isMicro ? 4 : 6),
                  Wrap(
                    spacing: isMicro ? 4 : 6,
                    runSpacing: isMicro ? 4 : 6,
                    children: NleInterchangeFormat.values
                        .map((NleInterchangeFormat fmt) => ChoiceChip(
                              key: Key('nle_format_${fmt.name}'),
                              label: Text(
                                isMicro ? fmt.microLabel : fmt.label,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                              ),
                              visualDensity: isMicro ? VisualDensity.compact : VisualDensity.standard,
                              selected: cfg.interchangeFormat == fmt,
                              onSelected: (_) => _controller.setInterchangeFormat(fmt),
                            ))
                        .toList(growable: false),
                  ),
                  SizedBox(height: isMicro ? 4 : 8),
                  Text(
                    isMicro ? 'SMPTE' : 'SMPTE Timebase',
                    style: TextStyle(color: glass.textSecondary, fontSize: isMicro ? 10 : 11.5),
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                  SizedBox(height: isMicro ? 4 : 6),
                  Wrap(
                    spacing: isMicro ? 4 : 6,
                    runSpacing: isMicro ? 4 : 6,
                    children: SmpteTimebase.values
                        .map((SmpteTimebase tb) => ChoiceChip(
                              key: Key('nle_timebase_${tb.id}'),
                              label: Text(
                                isMicro ? tb.microLabel : tb.label,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                              ),
                              visualDensity: isMicro ? VisualDensity.compact : VisualDensity.standard,
                              selected: cfg.timebase == tb,
                              onSelected: (_) => _controller.setTimebase(tb),
                            ))
                        .toList(growable: false),
                  ),
                  SizedBox(height: isMicro ? 6 : 10),
                  Wrap(
                    spacing: 8,
                    runSpacing: 6,
                    children: <Widget>[
                      FilledButton(
                        key: const Key('nle_preview_validate_button'),
                        style: FilledButton.styleFrom(
                          padding: EdgeInsets.symmetric(
                            horizontal: isMicro ? 8 : 14,
                            vertical: isMicro ? 4 : 8,
                          ),
                          visualDensity: isMicro ? VisualDensity.compact : VisualDensity.standard,
                        ),
                        onPressed: _controller.previewAndValidate,
                        child: Text(
                          isMicro ? 'Preview' : 'Preview & Validate',
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                        ),
                      ),
                    ],
                  ),
                  if (_controller.lastPreview != null) ...<Widget>[
                    SizedBox(height: isMicro ? 6 : 8),
                    _buildPreviewBox(context, glass, _controller.lastPreview!, isMicro),
                  ],
                ],
              ),
            );
          },
        );
      },
    );
  }

  Widget _buildHeader(
    StudioGlassTheme glass,
    bool isMicro,
    String badgeLabel,
    Color badgeAccent,
  ) {
    final Widget badge = StudioBadgePill(
      key: const Key('c2pa_claim_status_badge'),
      label: badgeLabel,
      accent: badgeAccent,
      icon: Icons.verified_user_rounded,
    );
    final Widget title = Text(
      isMicro ? 'C2PA & NLE' : 'C2PA 2.5 & Pro NLE Interchange',
      style: TextStyle(
        color: glass.textPrimary,
        fontSize: isMicro ? 11 : 13.5,
        fontWeight: FontWeight.w700,
      ),
      maxLines: isMicro ? 2 : 1,
      overflow: TextOverflow.ellipsis,
    );
    if (isMicro) {
      return Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: <Widget>[
          title,
          const SizedBox(height: 4),
          badge,
        ],
      );
    }
    return Row(
      children: <Widget>[
        Icon(Icons.verified_user_rounded, size: 18, color: glass.accent),
        const SizedBox(width: 8),
        Expanded(child: title),
        const SizedBox(width: 8),
        Flexible(flex: 0, child: badge),
      ],
    );
  }

  Widget _buildToggleRow({
    required Key key,
    required String label,
    required bool value,
    required ValueChanged<bool> onChanged,
    required StudioGlassTheme glass,
    required bool isMicro,
  }) {
    return Row(
      children: <Widget>[
        Expanded(
          child: Text(
            label,
            style: TextStyle(color: glass.textPrimary, fontSize: isMicro ? 10 : 12.5),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
          ),
        ),
        const SizedBox(width: 4),
        SizedBox(
          width: isMicro ? 34 : 48,
          height: isMicro ? 20 : 28,
          child: FittedBox(
            fit: BoxFit.contain,
            child: Switch(
              key: key,
              value: value,
              onChanged: onChanged,
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildPreviewBox(
    BuildContext context,
    StudioGlassTheme glass,
    C2paInterchangeArtifact artifact,
    bool isMicro,
  ) {
    final Color borderCol = artifact.isValid ? glass.borderGlass : Theme.of(context).colorScheme.error;
    final String snippet = artifact.isValid
        ? (artifact.payload ?? '').split('\n').take(isMicro ? 2 : 4).join('\n')
        : artifact.errors.join(' • ');
    return Container(
      key: const Key('nle_preview_summary'),
      padding: EdgeInsets.all(isMicro ? 6 : 10),
      decoration: BoxDecoration(
        color: glass.elevatedSurface,
        borderRadius: BorderRadius.circular(isMicro ? 6 : 10),
        border: Border.all(color: borderCol, width: 0.9),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Text(
            artifact.summary,
            key: const Key('nle_preview_summary_header'),
            style: TextStyle(
              color: artifact.isValid ? glass.textPrimary : Theme.of(context).colorScheme.error,
              fontSize: isMicro ? 9.5 : 11.5,
              fontWeight: FontWeight.w600,
            ),
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
          ),
          if (_controller.lastFfiSnapshot != null) ...<Widget>[
            const SizedBox(height: 3),
            Text(_controller.lastFfiSnapshot!.statusLine, key: const Key('c2pa_ffi_status_text'), maxLines: 2, overflow: TextOverflow.ellipsis, style: TextStyle(color: _controller.lastFfiSnapshot!.usedNativeFfi ? StudioTokens.accentMint : glass.textMuted, fontSize: isMicro ? 8.5 : 10, fontWeight: FontWeight.w600)),
          ],
          if (snippet.isNotEmpty) ...<Widget>[
            const SizedBox(height: 4),
            Text(snippet, key: const Key('nle_preview_snippet'), style: TextStyle(color: glass.textSecondary, fontFamily: 'monospace', fontSize: isMicro ? 8.5 : 10.5), maxLines: isMicro ? 2 : 4, overflow: TextOverflow.ellipsis),
          ],
        ],
      ),
    );
  }
}
