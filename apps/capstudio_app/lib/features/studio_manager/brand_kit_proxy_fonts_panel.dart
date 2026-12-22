// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;
import 'dart:typed_data';

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import 'smart_proxy_relink_card.dart';

/// Strict `#RRGGBB` hex color validator.
bool isValidHexColor(String value) => RegExp(r'^#[0-9A-Fa-f]{6}$').hasMatch(value.trim());

/// Rejects empty paths, NUL bytes, and parent-directory (`..`) traversal.
bool isSafeMediaPath(String rawPath) {
  final String t = rawPath.trim();
  if (t.isEmpty || t.contains('\u0000')) return false;
  return !t.split(RegExp(r'[/\\]')).contains('..');
}

double _lum(int c) {
  final double s = c / 255.0;
  return s <= 0.03928 ? s / 12.92 : math.pow((s + 0.055) / 1.055, 2.4).toDouble();
}

/// Computes W3C WCAG 2.1 contrast ratio between two `#RRGGBB` colors.
double computeWcagContrastRatio(String hexA, String hexB) {
  if (!isValidHexColor(hexA) || !isValidHexColor(hexB)) return 1.0;
  final Color a = Color(0xFF000000 | int.parse(hexA.trim().substring(1), radix: 16));
  final Color b = Color(0xFF000000 | int.parse(hexB.trim().substring(1), radix: 16));
  final double lA = 0.2126 * _lum((a.r * 255).round()) + 0.7152 * _lum((a.g * 255).round()) + 0.0722 * _lum((a.b * 255).round());
  final double lB = 0.2126 * _lum((b.r * 255).round()) + 0.7152 * _lum((b.g * 255).round()) + 0.0722 * _lum((b.b * 255).round());
  return (math.max(lA, lB) + 0.05) / (math.min(lA, lB) + 0.05);
}

/// Brand kit UI record matching SQLite `brand_kits`.
class BrandKitItem {
  const BrandKitItem({required this.id, required this.name, required this.primaryHex, required this.accentHex, required this.fontFamily, this.logoPath});
  final String id, name, primaryHex, accentHex, fontFamily;
  final String? logoPath;
}

/// Lifecycle state for a 540p media proxy item.
enum MediaProxyState { ready, missing, relinked }

/// Media proxy UI record matching SQLite `media_proxies`.
class MediaProxyItem {
  const MediaProxyItem({required this.mediaId, required this.originalPath, required this.proxy540pPath, required this.status});
  final String mediaId, originalPath, proxy540pPath;
  final MediaProxyState status;

  MediaProxyItem copyWith({String? originalPath, MediaProxyState? status}) =>
      MediaProxyItem(mediaId: mediaId, originalPath: originalPath ?? this.originalPath, proxy540pPath: proxy540pPath, status: status ?? this.status);
}

/// Result of fail-closed `.ttf`/`.otf` magic-byte font validation.
class FontValidationResult {
  const FontValidationResult({required this.isValid, this.format, this.error});
  final bool isValid;
  final String? format, error;
}

/// Registered custom font metadata.
class ImportedFontRecord {
  const ImportedFontRecord({required this.familyName, required this.format, required this.byteLength});
  final String familyName, format;
  final int byteLength;
}

/// Fail-closed magic-byte validator and registry for custom `.ttf`/`.otf` fonts.
class CustomFontImporter extends ChangeNotifier {
  final List<ImportedFontRecord> _fonts = <ImportedFontRecord>[];
  String? _lastError;

  List<ImportedFontRecord> get registeredFonts => List<ImportedFontRecord>.unmodifiable(_fonts);
  String? get lastError => _lastError;

  /// Validates `.ttf` (`00 01 00 00` or `true`) and `.otf` (`OTTO`) magic bytes.
  static FontValidationResult validateMagicBytes(Uint8List bytes) {
    if (bytes.length < 4) {
      return const FontValidationResult(isValid: false, error: 'Font payload too short (expected >= 4 bytes).');
    }
    final int b0 = bytes[0], b1 = bytes[1], b2 = bytes[2], b3 = bytes[3];
    if ((b0 == 0x00 && b1 == 0x01 && b2 == 0x00 && b3 == 0x00) ||
        (b0 == 0x74 && b1 == 0x72 && b2 == 0x75 && b3 == 0x65)) {
      return const FontValidationResult(isValid: true, format: 'TTF');
    }
    if (b0 == 0x4F && b1 == 0x54 && b2 == 0x54 && b3 == 0x4F) {
      return const FontValidationResult(isValid: true, format: 'OTF');
    }
    return const FontValidationResult(isValid: false, error: 'Unsupported font header: expected TTF or OTF magic bytes.');
  }

  /// Registers a font only after non-empty name and magic-byte verification.
  FontValidationResult registerFont({required String familyName, required Uint8List bytes}) {
    final String clean = familyName.trim();
    if (clean.isEmpty) {
      _lastError = 'Font family name must not be empty.';
      notifyListeners();
      return FontValidationResult(isValid: false, error: _lastError);
    }
    final FontValidationResult res = validateMagicBytes(bytes);
    if (!res.isValid) {
      _lastError = res.error;
      notifyListeners();
      return res;
    }
    _lastError = null;
    _fonts.removeWhere((ImportedFontRecord f) => f.familyName == clean);
    _fonts.add(ImportedFontRecord(familyName: clean, format: res.format!, byteLength: bytes.length));
    notifyListeners();
    return res;
  }
}

/// Deterministic procedural 5-second CC0 demo clip descriptor.
class Cc0DemoClip {
  const Cc0DemoClip({required this.id, required this.title, required this.aspectLabel, required this.width, required this.height, required this.durationSeconds, required this.seed});
  final String id, title, aspectLabel;
  final int width, height, durationSeconds, seed;
}

/// Three deterministic procedural 5s CC0 demo clips for zero-asset onboarding.
const List<Cc0DemoClip> kCc0DemoClips = <Cc0DemoClip>[
  Cc0DemoClip(id: 'cc0_talking_head_9_16', title: 'Talking Head 9:16', aspectLabel: '9:16', width: 1080, height: 1920, durationSeconds: 5, seed: 101),
  Cc0DemoClip(id: 'cc0_explainer_16_9', title: 'Explainer 16:9', aspectLabel: '16:9', width: 1920, height: 1080, durationSeconds: 5, seed: 202),
  Cc0DemoClip(id: 'cc0_product_hook_1_1', title: 'Product Hook 1:1', aspectLabel: '1:1', width: 1080, height: 1080, durationSeconds: 5, seed: 303),
];

Widget _sectionCard(Key key, bool isMicro, List<Widget> children) => Card(
      key: key,
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 4 : 10),
        child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: children),
      ),
    );

/// Section 1: CRUD Brand Kits with WCAG-AA contrast badge and font family.
class BrandKitManagerSection extends StatefulWidget {
  const BrandKitManagerSection({super.key, required this.kits, required this.onSaveKit, required this.onDeleteKit, required this.isMicro});
  final List<BrandKitItem> kits;
  final ValueChanged<BrandKitItem> onSaveKit;
  final ValueChanged<String> onDeleteKit;
  final bool isMicro;

  @override
  State<BrandKitManagerSection> createState() => _BrandKitManagerSectionState();
}

class _BrandKitManagerSectionState extends State<BrandKitManagerSection> {
  final TextEditingController _nameCtrl = TextEditingController(text: 'Creator Kit');
  final TextEditingController _primaryCtrl = TextEditingController(text: '#0F172A');
  final TextEditingController _accentCtrl = TextEditingController(text: '#FACC15');
  final TextEditingController _fontCtrl = TextEditingController(text: 'Montserrat');
  String? _error;

  @override
  void dispose() {
    _nameCtrl.dispose();
    _primaryCtrl.dispose();
    _accentCtrl.dispose();
    _fontCtrl.dispose();
    super.dispose();
  }

  void _handleAdd() {
    final String name = _nameCtrl.text.trim(), font = _fontCtrl.text.trim();
    final String primary = _primaryCtrl.text.trim().toUpperCase();
    final String accent = _accentCtrl.text.trim().toUpperCase();
    if (name.isEmpty || font.isEmpty) {
      setState(() => _error = 'Name and font family required.');
      return;
    }
    if (!isValidHexColor(primary) || !isValidHexColor(accent)) {
      setState(() => _error = 'Use #RRGGBB hex values.');
      return;
    }
    setState(() => _error = null);
    widget.onSaveKit(BrandKitItem(id: 'kit_${widget.kits.length + 1}', name: name, primaryHex: primary, accentHex: accent, fontFamily: font));
  }

  Widget _field(Key key, TextEditingController ctrl, String label) => SizedBox(
        width: widget.isMicro ? 92 : 128,
        child: TextField(
          key: key,
          controller: ctrl,
          style: TextStyle(fontSize: widget.isMicro ? 10 : 12),
          decoration: InputDecoration(isDense: true, labelText: label, border: const OutlineInputBorder(), contentPadding: const EdgeInsets.symmetric(horizontal: 6, vertical: 6)),
        ),
      );

  @override
  Widget build(BuildContext context) {
    final double fs = widget.isMicro ? 10 : 12;
    return _sectionCard(const Key('brand_kit_section'), widget.isMicro, <Widget>[
      Text('Brand Kits', style: TextStyle(fontSize: fs + 2, fontWeight: FontWeight.w700)),
      const SizedBox(height: 6),
      Wrap(spacing: 6, runSpacing: 6, crossAxisAlignment: WrapCrossAlignment.center, children: <Widget>[
        _field(const Key('bk_name_field'), _nameCtrl, 'Name'),
        _field(const Key('bk_primary_field'), _primaryCtrl, 'Primary'),
        _field(const Key('bk_accent_field'), _accentCtrl, 'Accent'),
        _field(const Key('bk_font_field'), _fontCtrl, 'Font'),
        FilledButton(key: const Key('bk_save_btn'), onPressed: _handleAdd, child: Text('Save', style: TextStyle(fontSize: fs))),
      ]),
      if (_error != null) Text(_error!, key: const Key('bk_error_text'), style: TextStyle(color: const Color(0xFFD93025), fontSize: fs)),
      const SizedBox(height: 6),
      for (final BrandKitItem kit in widget.kits) _kitTile(kit, fs),
    ]);
  }

  Widget _kitTile(BrandKitItem kit, double fs) {
    final double ratio = computeWcagContrastRatio(kit.primaryHex, kit.accentHex);
    final bool pass = ratio >= 4.5;
    return Padding(
      padding: const EdgeInsets.only(bottom: 4),
      child: Wrap(key: Key('bk_item_${kit.id}'), spacing: 6, runSpacing: 4, crossAxisAlignment: WrapCrossAlignment.center, children: <Widget>[
        Text('${kit.name} (${kit.fontFamily})', style: TextStyle(fontSize: fs, fontWeight: FontWeight.w600)),
        Container(
          key: Key('bk_wcag_${kit.id}'),
          padding: const EdgeInsets.symmetric(horizontal: 5, vertical: 2),
          decoration: BoxDecoration(color: pass ? const Color(0xFF1B8A5A) : const Color(0xFFD93025), borderRadius: BorderRadius.circular(4)),
          child: Text('${pass ? "AA" : "Fail"} ${ratio.toStringAsFixed(1)}:1', style: TextStyle(color: const Color(0xFFFFFFFF), fontSize: fs)),
        ),
        OutlinedButton(key: Key('bk_delete_${kit.id}'), onPressed: () => widget.onDeleteKit(kit.id), child: Text('Del', style: TextStyle(fontSize: fs))),
      ]),
    );
  }
}

/// Section 2: 540p Proxy Toggle, Missing-Media Warnings & 1-Click Relink.
class ProxyRelinkSection extends StatelessWidget {
  const ProxyRelinkSection({
    super.key,
    required this.proxy540pEnabled,
    required this.onToggleProxy,
    required this.proxies,
    required this.relinkPathController,
    required this.relinkError,
    required this.onRelink,
    required this.isMicro,
  });
  final bool proxy540pEnabled, isMicro;
  final ValueChanged<bool> onToggleProxy;
  final List<MediaProxyItem> proxies;
  final TextEditingController relinkPathController;
  final String? relinkError;
  final void Function(String mediaId, String newPath) onRelink;

  @override
  Widget build(BuildContext context) {
    final int missing = proxies.where((MediaProxyItem p) => p.status == MediaProxyState.missing).length;
    final double fs = isMicro ? 10 : 12;
    return _sectionCard(const Key('proxy_relink_section'), isMicro, <Widget>[
      Wrap(spacing: 6, runSpacing: 4, crossAxisAlignment: WrapCrossAlignment.center, children: <Widget>[
        Text('540p Proxy', style: TextStyle(fontSize: fs + 2, fontWeight: FontWeight.w700)),
        SizedBox(
          height: 26,
          child: FittedBox(
            fit: BoxFit.scaleDown,
            child: Switch(key: const Key('proxy_540p_switch'), value: proxy540pEnabled, onChanged: onToggleProxy),
          ),
        ),
        if (missing > 0)
          Text('$missing Missing', key: const Key('proxy_missing_warning'), style: TextStyle(color: const Color(0xFFD93025), fontSize: fs, fontWeight: FontWeight.w700)),
      ]),
      const SizedBox(height: 6),
      TextField(
        key: const Key('proxy_relink_path_field'),
        controller: relinkPathController,
        style: TextStyle(fontSize: fs),
        decoration: const InputDecoration(isDense: true, labelText: 'Relink Path', border: OutlineInputBorder(), contentPadding: EdgeInsets.symmetric(horizontal: 6, vertical: 6)),
      ),
      if (relinkError != null) Text(relinkError!, key: const Key('proxy_relink_error'), style: TextStyle(color: const Color(0xFFD93025), fontSize: fs)),
      const SizedBox(height: 6),
      for (final MediaProxyItem item in proxies)
        Wrap(spacing: 6, runSpacing: 4, crossAxisAlignment: WrapCrossAlignment.center, children: <Widget>[
          Text('${item.mediaId}: ${item.status.name}', key: Key('proxy_status_${item.mediaId}'), style: TextStyle(fontSize: fs)),
          if (item.status == MediaProxyState.missing)
            FilledButton(key: Key('proxy_relink_btn_${item.mediaId}'), onPressed: () => onRelink(item.mediaId, relinkPathController.text), child: Text('Relink', style: TextStyle(fontSize: fs))),
        ]),
    ]);
  }
}

/// Section 4: 3 Deterministic Procedural 5s CC0 Demo Clips Launcher.
class Cc0DemoClipsLauncher extends StatelessWidget {
  const Cc0DemoClipsLauncher({super.key, required this.activeClipId, required this.onLaunchClip, required this.isMicro});
  final String? activeClipId;
  final ValueChanged<Cc0DemoClip> onLaunchClip;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    final double fs = isMicro ? 10 : 12;
    return _sectionCard(const Key('cc0_demo_clips_section'), isMicro, <Widget>[
      Text('CC0 Demo Clips (5s)', style: TextStyle(fontSize: fs + 2, fontWeight: FontWeight.w700)),
      const SizedBox(height: 6),
      Wrap(
        spacing: 6,
        runSpacing: 6,
        children: kCc0DemoClips.map((Cc0DemoClip clip) {
          final bool active = clip.id == activeClipId;
          return OutlinedButton(
            key: Key('cc0_launch_${clip.id}'),
            onPressed: () => onLaunchClip(clip),
            child: Text(active ? '${clip.title} ✓' : clip.title, style: TextStyle(fontSize: fs), overflow: TextOverflow.ellipsis),
          );
        }).toList(),
      ),
    ]);
  }
}

/// Unified responsive panel combining Brand Kit CRUD, 540p Proxy/Relink,
/// Custom Font Importer, and CC0 Demo Clips Launcher (zero overflow 120x240..4K).
class BrandKitProxyFontsPanel extends StatefulWidget {
  const BrandKitProxyFontsPanel({
    super.key,
    this.fontImporter,
    this.onDemoClipLaunched,
    this.engineService,
  });
  final CustomFontImporter? fontImporter;
  final ValueChanged<Cc0DemoClip>? onDemoClipLaunched;
  final CapStudioEngineService? engineService;

  @override
  State<BrandKitProxyFontsPanel> createState() => _BrandKitProxyFontsPanelState();
}

class _BrandKitProxyFontsPanelState extends State<BrandKitProxyFontsPanel> {
  late final CustomFontImporter _importer;
  bool _ownsImporter = false, _proxy540pEnabled = true;
  String? _relinkError, _activeClipId;
  final TextEditingController _relinkCtrl = TextEditingController(text: 'recovered/interview_clip.mp4');
  final List<BrandKitItem> _kits = <BrandKitItem>[
    const BrandKitItem(id: 'kit_default', name: 'Studio Contrast', primaryHex: '#0F172A', accentHex: '#F8FAFC', fontFamily: 'Montserrat'),
  ];
  final List<MediaProxyItem> _proxies = <MediaProxyItem>[
    const MediaProxyItem(mediaId: 'clip_01', originalPath: 'media/clip_01.mp4', proxy540pPath: 'proxies/clip_01_540p.mp4', status: MediaProxyState.missing),
    const MediaProxyItem(mediaId: 'clip_02', originalPath: 'media/clip_02.mp4', proxy540pPath: 'proxies/clip_02_540p.mp4', status: MediaProxyState.ready),
  ];

  @override
  void initState() {
    super.initState();
    _importer = widget.fontImporter ?? CustomFontImporter();
    _ownsImporter = widget.fontImporter == null;
    _importer.addListener(_onImporterChanged);
  }

  void _onImporterChanged() {
    if (mounted) setState(() {});
  }

  @override
  void dispose() {
    _importer.removeListener(_onImporterChanged);
    if (_ownsImporter) _importer.dispose();
    _relinkCtrl.dispose();
    super.dispose();
  }

  void _relinkMedia(String mediaId, String newPath) {
    if (!isSafeMediaPath(newPath)) {
      setState(() => _relinkError = 'Unsafe relink path rejected.');
      return;
    }
    setState(() {
      _relinkError = null;
      final int idx = _proxies.indexWhere((MediaProxyItem p) => p.mediaId == mediaId);
      if (idx >= 0) _proxies[idx] = _proxies[idx].copyWith(originalPath: newPath.trim(), status: MediaProxyState.relinked);
    });
  }

  @override
  Widget build(BuildContext context) => LayoutBuilder(
        builder: (BuildContext context, BoxConstraints c) {
          final bool isMicro = c.maxWidth < 240;
          final double fs = isMicro ? 10 : 12;
          return SingleChildScrollView(
            padding: EdgeInsets.all(isMicro ? 4 : 12),
            child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: <Widget>[
              BrandKitManagerSection(
                kits: _kits,
                isMicro: isMicro,
                onSaveKit: (BrandKitItem k) => setState(() => _kits.add(k)),
                onDeleteKit: (String id) => setState(() => _kits.removeWhere((BrandKitItem k) => k.id == id)),
              ),
              const SizedBox(height: 6),
              ProxyRelinkSection(
                proxy540pEnabled: _proxy540pEnabled,
                onToggleProxy: (bool v) => setState(() => _proxy540pEnabled = v),
                proxies: _proxies,
                relinkPathController: _relinkCtrl,
                relinkError: _relinkError,
                onRelink: _relinkMedia,
                isMicro: isMicro,
              ),
              const SizedBox(height: 6),
              SmartProxyRelinkCard(engineService: widget.engineService),
              const SizedBox(height: 6),
              _sectionCard(const Key('custom_font_section'), isMicro, <Widget>[
                Text('Custom Fonts (${_importer.registeredFonts.length})', key: const Key('custom_font_count'), style: TextStyle(fontSize: fs + 2, fontWeight: FontWeight.w700)),
                if (_importer.lastError != null) Text(_importer.lastError!, key: const Key('custom_font_error'), style: TextStyle(color: const Color(0xFFD93025), fontSize: fs)),
                for (final ImportedFontRecord f in _importer.registeredFonts) Text('${f.familyName} [${f.format}]', style: TextStyle(fontSize: fs)),
              ]),
              const SizedBox(height: 6),
              Cc0DemoClipsLauncher(
                activeClipId: _activeClipId,
                isMicro: isMicro,
                onLaunchClip: (Cc0DemoClip clip) {
                  setState(() => _activeClipId = clip.id);
                  widget.onDemoClipLaunched?.call(clip);
                },
              ),
            ]),
          );
        },
      );
}
