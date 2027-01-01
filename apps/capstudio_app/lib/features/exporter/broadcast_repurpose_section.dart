// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';

/// Interactive Multi-Aspect Repurpose (`planBatchRepurpose`) and W3C TTML/IMSC 1.1
/// Chapter Encoder (`encodeTtmlChapters`) card for Export Project Studio.
class BroadcastRepurposeSection extends StatefulWidget {
  const BroadcastRepurposeSection({
    super.key,
    this.engineService,
    this.projectTitle = 'CapStudio Broadcast',
  });

  final CapStudioEngineService? engineService;
  final String projectTitle;

  @override
  State<BroadcastRepurposeSection> createState() => _BroadcastRepurposeSectionState();
}

class _BroadcastRepurposeSectionState extends State<BroadcastRepurposeSection> {
  static const List<({String id, String label, int w, int h})> _resPresets =
      <({String id, String label, int w, int h})>[
    (id: '1080p', label: '1080p', w: 1920, h: 1080),
    (id: '4k', label: '4K UHD', w: 3840, h: 2160),
  ];
  static const List<int> _clipCounts = <int>[2, 4, 6];
  static const List<({String code, String label})> _ttmlLocales = <({String code, String label})>[
    (code: 'en', label: 'EN'),
    (code: 'hi', label: 'HI'),
    (code: 'es', label: 'ES'),
    (code: 'ar', label: 'AR'),
  ];

  int _resIndex = 0;
  int _maxClips = 2;
  String _ttmlLang = 'en';
  bool _usedNativeFfi = false;
  String _repurposeTelemetry = 'Ready to plan 9:16 / 1:1 / 4:5 multi-aspect cuts.';
  String _ttmlTelemetry = 'Ready to encode W3C TTML/IMSC 1.1 & MP4 chapters.';

  void _runRepurposePlan() {
    final ({String id, String label, int w, int h}) preset = _resPresets[_resIndex];
    final CapStudioEngineService? engine = widget.engineService;
    if (engine != null && engine.isNativeLoaded) {
      try {
        final Map<String, Object?> res = engine.planBatchRepurpose(
          sourceWidth: preset.w,
          sourceHeight: preset.h,
          maxClips: _maxClips,
        );
        final bool ok = res['ok'] == true;
        final String mode = (res['mode'] ?? (ok ? 'native_ffi' : 'dry_run')).toString();
        setState(() {
          _usedNativeFfi = ok;
          _repurposeTelemetry = ok
              ? 'Planned $_maxClips clips (${preset.w}x${preset.h} -> 9:16/1:1/4:5) via Rust FFI'
              : 'Dry-run plan ($mode): $_maxClips clips from ${preset.w}x${preset.h}';
        });
        return;
      } on UnsupportedError {
        // Web/stub fallback handled below.
      } catch (err) {
        setState(() {
          _usedNativeFfi = false;
          _repurposeTelemetry = 'Repurpose fallback: ${err.toString()}';
        });
        return;
      }
    }
    setState(() {
      _usedNativeFfi = false;
      _repurposeTelemetry =
          'Offline plan: $_maxClips multi-aspect clips (${preset.w}x${preset.h} -> 9:16, 1:1, 4:5)';
    });
  }

  void _runTtmlEncode() {
    final CapStudioEngineService? engine = widget.engineService;
    final String title = widget.projectTitle.trim().isEmpty
        ? 'CapStudio Broadcast'
        : widget.projectTitle.trim();
    if (engine != null && engine.isNativeLoaded) {
      try {
        final Map<String, Object?> res = engine.encodeTtmlChapters(
          language: _ttmlLang,
          captionText: title,
        );
        final bool ok = res['ok'] == true;
        final String mode = (res['mode'] ?? (ok ? 'native_ffi' : 'dry_run')).toString();
        setState(() {
          _usedNativeFfi = ok;
          _ttmlTelemetry = ok
              ? 'Encoded TTML/IMSC 1.1 ($_ttmlLang) + MP4 chpl/tx3g via Rust FFI'
              : 'Dry-run TTML ($mode): lang=$_ttmlLang · "$title"';
        });
        return;
      } on UnsupportedError {
        // Web/stub fallback handled below.
      } catch (err) {
        setState(() {
          _usedNativeFfi = false;
          _ttmlTelemetry = 'TTML fallback: ${err.toString()}';
        });
        return;
      }
    }
    setState(() {
      _usedNativeFfi = false;
      _ttmlTelemetry = 'Offline TTML/IMSC 1.1 preview: lang=$_ttmlLang · chpl/tx3g ready';
    });
  }

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Color accentInk = adaptiveAccentInk(context);
    final Color mintInk = adaptiveAccentInk(context, StudioTokens.accentMint);

    return LayoutBuilder(
      builder: (BuildContext _, BoxConstraints constraints) {
        final bool micro = constraints.maxWidth < 210;
        return StudioGlassPanel(
          key: const ValueKey<String>('broadcast_repurpose_section'),
          radius: 14,
          padding: EdgeInsets.all(micro ? 6 : 12),
          blurSigma: 0,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Semantics(
                header: true,
                child: Wrap(
                  alignment: WrapAlignment.spaceBetween,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  spacing: 6,
                  runSpacing: 4,
                  children: <Widget>[
                    Row(
                      mainAxisSize: MainAxisSize.min,
                      children: <Widget>[
                        Icon(Icons.aspect_ratio_rounded, size: 15, color: accentInk),
                        const SizedBox(width: 6),
                        Flexible(
                          child: Text(
                            micro ? 'Repurpose & TTML' : 'Multi-Aspect Repurpose & TTML Chapters',
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: TextStyle(
                              color: glass.textPrimary,
                              fontSize: micro ? 11 : 12.5,
                              fontWeight: FontWeight.w700,
                            ),
                          ),
                        ),
                      ],
                    ),
                    StudioBadgePill(
                      key: const ValueKey<String>('broadcast_repurpose_mode_badge'),
                      label: _usedNativeFfi ? '● Rust FFI' : 'Offline Plan',
                      accent: _usedNativeFfi ? mintInk : accentInk,
                    ),
                  ],
                ),
              ),
              const SizedBox(height: 8),
              Wrap(
                spacing: 6,
                runSpacing: 6,
                children: <Widget>[
                  for (int i = 0; i < _resPresets.length; i++)
                    FittedBox(
                      fit: BoxFit.scaleDown,
                      child: StudioGlassActionChip(
                        key: ValueKey<String>('repurpose_res_${_resPresets[i].id}'),
                        icon: Icons.hd_rounded,
                        label: _resPresets[i].label,
                        active: _resIndex == i,
                        accent: accentInk,
                        onTap: () => setState(() => _resIndex = i),
                      ),
                    ),
                  for (final int count in _clipCounts)
                    FittedBox(
                      fit: BoxFit.scaleDown,
                      child: StudioGlassActionChip(
                        key: ValueKey<String>('repurpose_clips_$count'),
                        icon: Icons.content_cut_rounded,
                        label: '$count Clips',
                        active: _maxClips == count,
                        accent: accentInk,
                        onTap: () => setState(() => _maxClips = count),
                      ),
                    ),
                ],
              ),
              const SizedBox(height: 6),
              Wrap(
                spacing: 6,
                runSpacing: 6,
                children: <Widget>[
                  for (final ({String code, String label}) loc in _ttmlLocales)
                    FittedBox(
                      fit: BoxFit.scaleDown,
                      child: StudioGlassActionChip(
                        key: ValueKey<String>('ttml_lang_${loc.code}'),
                        icon: Icons.closed_caption_rounded,
                        label: loc.label,
                        active: _ttmlLang == loc.code,
                        accent: mintInk,
                        onTap: () => setState(() => _ttmlLang = loc.code),
                      ),
                    ),
                ],
              ),
              const SizedBox(height: 8),
              Wrap(
                spacing: 8,
                runSpacing: 6,
                children: <Widget>[
                  FilledButton.tonal(
                    key: const ValueKey<String>('run_batch_repurpose_btn'),
                    onPressed: _runRepurposePlan,
                    child: Text(
                      micro ? 'Repurpose' : 'Plan Multi-Aspect',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                  OutlinedButton(
                    key: const ValueKey<String>('run_ttml_chapters_btn'),
                    onPressed: _runTtmlEncode,
                    child: Text(
                      micro ? 'TTML' : 'Encode TTML Chapters',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 8),
              Semantics(
                liveRegion: true,
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: <Widget>[
                    Text(
                      _repurposeTelemetry,
                      key: const ValueKey<String>('repurpose_telemetry_text'),
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: glass.textSecondary,
                        fontSize: 10.5,
                        fontWeight: FontWeight.w600,
                      ),
                    ),
                    const SizedBox(height: 2),
                    Text(
                      _ttmlTelemetry,
                      key: const ValueKey<String>('ttml_telemetry_text'),
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: _usedNativeFfi ? mintInk : glass.textMuted,
                        fontSize: 10.5,
                        fontWeight: FontWeight.w600,
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
        );
      },
    );
  }
}
