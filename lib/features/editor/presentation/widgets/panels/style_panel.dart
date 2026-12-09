import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:file_picker/file_picker.dart';
import 'package:shared_preferences/shared_preferences.dart';
import '../../../../../core/utils/web_download_helper.dart';
import '../../../../../app/theme.dart';
import '../../../../../app/theme_provider.dart';
import '../../../../../core/logger/logger_service.dart';
import '../../../domain/style_templates.dart';
import '../../../caption_styles/caption_style_models.dart';
import '../../../caption_styles/caption_style_registry.dart';
import '../../../caption_styles/caption_style_renderer.dart';
import '../../controllers/editor_controller.dart';
import 'style_panel/save_preset_dialog.dart';
import 'style_panel/custom_theme_studio_view.dart';
import 'style_panel/style_customizer_view.dart';
import 'style_panel/community_presets_dialog.dart';
import 'style_panel/brand_kit_dialog.dart';
import 'style_panel/plugins_dialog.dart';
import 'style_panel/style_card_preview.dart';
import '../../../../../core/utils/premium_blur_dialog.dart';
import '../../../../../l10n/app_localizations.dart';

class StylePanel extends ConsumerStatefulWidget {
  const StylePanel({super.key});

  @override
  ConsumerState<StylePanel> createState() => _StylePanelState();
}

class _StylePanelState extends ConsumerState<StylePanel> {
  StyleCategory _selectedTemplateCategory = StyleCategory.all;
  List<StyleTemplate> _customPresets = [];
  bool _loadingPresets = true;
  bool _isCustomThemeStudioOpen = false;
  bool _isCustomizing = false;
  String? _activeTemplateName;
  final TextEditingController _searchController = TextEditingController();
  String _searchQuery = '';

  @override
  void initState() {
    super.initState();
    _loadCustomPresets();
  }

  @override
  void dispose() {
    _searchController.dispose();
    super.dispose();
  }

  Future<void> _loadCustomPresets() async {
    try {
      final prefs = await SharedPreferences.getInstance();
      final list = prefs.getStringList('custom_presets') ?? [];
      final loaded = list.map((item) {
        try {
          final decoded = jsonDecode(item);
          if (decoded is Map) {
            return StyleTemplate.fromJson(Map<String, dynamic>.from(decoded));
          }
          return null;
        } catch (e) {
          LoggerService.instance.debug('StylePanel: skipping malformed custom preset: $e');
          return null;
        }
      }).whereType<StyleTemplate>().toList();

      if (mounted) {
        setState(() {
          _customPresets = loaded;
          _loadingPresets = false;
        });
      }
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'StylePanel', 'Error loading custom presets: $e');
      if (mounted) {
        setState(() => _loadingPresets = false);
      }
    }
  }

  Future<void> _saveCustomPreset(String name) async {
    final stateVal = ref.read(editorProvider);
    final project = stateVal.project;
    if (project == null) return;

    final config = project.config;
    final style = config.style;
    final hs = config.highlightStyle;

    final newPreset = StyleTemplate(
      id: 'custom_${DateTime.now().millisecondsSinceEpoch}',
      name: name.toUpperCase(),
      category: StyleCategory.custom,
      fontFamily: style.fontFamily,
      fontWeight: style.fontWeight,
      textTransform: style.textTransform,
      color: style.color,
      fontSize: style.fontSize,
      top: style.top,
      mainColor: hs.mainColor,
      secondColor: hs.secondColor,
      thirdColor: hs.thirdColor,
      stroke: config.stroke,
      animation: config.animation,
      shadow: config.shadow,
      background: config.background,
      highlightBackground: style.highlightBackground,
      letterSpacing: style.letterSpacing,
      lineHeight: style.lineHeight,
    );

    try {
      final prefs = await SharedPreferences.getInstance();
      final updated = [..._customPresets, newPreset];
      final list = updated.map((p) => jsonEncode(p.toJson())).toList();
      await prefs.setStringList('custom_presets', list);

      if (mounted) {
        setState(() {
          _customPresets = updated;
        });
      }

      if (mounted) {
        final l10n = AppLocalizations.of(context);
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(l10n?.presetSaved(name) ?? 'Saved style preset "$name" successfully!'),
            backgroundColor: AppTheme.accentGreen,
          ),
        );
      }
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'StylePanel', 'Error saving custom preset: $e');
    }
  }

  Future<void> _deleteCustomPreset(String id) async {
    try {
      final prefs = await SharedPreferences.getInstance();
      final updated = _customPresets.where((p) => p.id != id).toList();
      final list = updated.map((p) => jsonEncode(p.toJson())).toList();
      await prefs.setStringList('custom_presets', list);

      if (mounted) {
        setState(() {
          _customPresets = updated;
        });
      }

      if (mounted) {
        final l10n = AppLocalizations.of(context);
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(l10n?.presetDeleted ?? 'Preset deleted successfully.'),
            backgroundColor: AppTheme.accentRed,
          ),
        );
      }
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'StylePanel', 'Error deleting custom preset: $e');
    }
  }

  Future<void> _exportPresets() async {
    // Capture l10n before any async gaps
    final l10n = AppLocalizations.of(context);
    try {
      final prefs = await SharedPreferences.getInstance();
      final list = prefs.getStringList('custom_presets') ?? [];
      if (list.isEmpty) return;

      final jsonString = jsonEncode(list);
      if (kIsWeb) {
        downloadFileWeb(jsonString, 'capstudio_presets.json');
        if (mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text(l10n?.presetExported ?? 'Style presets exported successfully!'),
              backgroundColor: AppTheme.accentGreen,
            ),
          );
        }
        return;
      }
      final bytes = Uint8List.fromList(utf8.encode(jsonString));
      final path = await FilePicker.saveFile(
        dialogTitle: 'Export Style Presets',
        fileName: 'capstudio_presets.json',
        bytes: bytes,
      );
      if (path != null) {
        if (!kIsWeb && !(Platform.isAndroid || Platform.isIOS)) {
          await File(path).writeAsString(jsonString);
        }
        if (mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text(l10n?.presetExported ?? 'Style presets exported successfully!'),
              backgroundColor: AppTheme.accentGreen,
            ),
          );
        }
      }
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'StylePanel', 'Error exporting presets: $e');
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
                l10n?.errorPresetExportFailed(e.toString()) ??
                    'Failed to export presets: $e'),
            backgroundColor: AppTheme.accentRed,
          ),
        );
      }
    }
  }

  Future<void> _importPresets() async {
    // Capture l10n before any async gaps
    final l10n = AppLocalizations.of(context);
    try {
      final result = await FilePicker.pickFiles(
        type: FileType.custom,
        allowedExtensions: ['cappreset', 'json'],
      );
      final pickedFile = result?.files.firstOrNull;
      if (pickedFile != null) {
        final bytes = await pickedFile.readAsBytes();
        final content = utf8.decode(bytes);
        final decoded = jsonDecode(content);
        final List<String> list = [];
        if (decoded is List) {
          for (final entry in decoded) {
            if (entry is String) {
              list.add(entry);
            } else if (entry is Map) {
              list.add(jsonEncode(entry));
            }
          }
        } else if (decoded is Map) {
          if (decoded['presets'] is List) {
            for (final entry in decoded['presets'] as List) {
              if (entry is String) {
                list.add(entry);
              } else if (entry is Map) {
                list.add(jsonEncode(entry));
              }
            }
          } else {
            list.add(jsonEncode(decoded));
          }
        }
        
        final prefs = await SharedPreferences.getInstance();
        final existing = prefs.getStringList('custom_presets') ?? [];
        
        final merged = <String>[...existing];
        for (final item in list) {
          try {
            final parsedItem = jsonDecode(item);
            if (parsedItem is! Map) continue;
            final itemId = parsedItem['id']?.toString();
            if (itemId == null || itemId.isEmpty) continue;
            final hasMatch = merged.any((m) {
              try {
                final parsedM = jsonDecode(m);
                return parsedM is Map && parsedM['id']?.toString() == itemId;
              } catch (e) {
                LoggerService.instance.debug('Error decoding preset while matching: $e');
                return false;
              }
            });
            if (!hasMatch) {
              merged.add(item);
            }
          } catch (e) {
            LoggerService.instance.debug('Error parsing imported preset item: $e');
          }
        }

        await prefs.setStringList('custom_presets', merged);
        await _loadCustomPresets();
        
        if (mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text(l10n?.presetImported ?? 'Imported style presets successfully!'),
              backgroundColor: AppTheme.accentGreen,
            ),
          );
        }
      }
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'StylePanel', 'Error importing presets: $e');
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
                l10n?.errorPresetImportFailed(e.toString()) ??
                    'Failed to import presets: $e'),
            backgroundColor: AppTheme.accentRed,
          ),
        );
      }
    }
  }

  void _showSavePresetDialog() {
    showDialog<void>(
      context: context,
      builder: (context) {
        return SavePresetDialog(
          onSave: (name) => _saveCustomPreset(name),
        );
      },
    );
  }

  void _applyTemplate(StyleTemplate template) {
    setState(() {
      _activeTemplateName = template.name;
    });
    final stateVal = ref.read(editorProvider);
    final project = stateVal.project;
    final newConfig = templateToConfig(template, currentEmojiPack: project?.config.emojiPack, existingSubs: project?.config.subs);
    LoggerService.instance.log(LogLevel.action, 'StylePanel', 'Applied template: ${template.name} (${template.fontFamily})');

    // CRITICAL: Always reset video shadow to 'none' when switching style presets so that no sticky/opaque shadow covers the preview or export
    ref.read(editorProvider.notifier).setVideoShadow('none');

    final capTemplate = resolveCapTemplateType(template.id);
    if (capTemplate != null && project != null) {
      final defaultSfx = kCapTemplateSfxDefaults[capTemplate];
      if (defaultSfx != null && defaultSfx.isNotEmpty && project.words.isNotEmpty) {
        for (int i = 0; i < project.words.length; i++) {
          if (i % 4 == 0 && (project.words[i].soundEffect == null || project.words[i].soundEffect == 'none')) {
            project.words[i].soundEffect = defaultSfx;
            project.words[i].soundVolume = 80;
          }
        }
      }
    }
    ref.read(editorProvider.notifier).setFullConfig(newConfig);

    if (project != null && project.words.isNotEmpty) {
      final firstStart = project.words.first.start ?? 0.0;
      final lastEnd = project.words.last.end ?? project.duration;
      if (stateVal.currentTime < firstStart || stateVal.currentTime > lastEnd) {
        ref.read(editorProvider.notifier).setCurrentTime(firstStart);
      }
    }
  }

  void _showCommunityPresetsDialog() {
    showDialog<void>(
      context: context,
      builder: (context) {
        return CommunityPresetsDialog(
          onApplyPreset: (template) => _applyTemplate(template),
          onPacksUpdated: () => _loadCustomPresets(),
        );
      },
    );
  }

  void _showBrandKitDialog() {
    BrandKitDialog.show(context);
  }

  @override
  Widget build(BuildContext context) {
    ref.watch(themeProvider);
    final project = ref.watch(editorProvider.select((s) => s.project));
    ref.watch(editorProvider.select((s) => s.revision));
    if (project == null) return const SizedBox.shrink();

    if (_isCustomThemeStudioOpen) {
      return CustomThemeStudioView(
        onBack: () => setState(() => _isCustomThemeStudioOpen = false),
        onThemeCreated: () {
          setState(() => _isCustomThemeStudioOpen = false);
          _loadCustomPresets();
        },
      );
    }

    final config = project.config;

    if (_isCustomizing) {
      return StyleCustomizerView(
        config: config,
        templateName: _activeTemplateName ?? config.name,
        onBack: () => setState(() => _isCustomizing = false),
        onSaveAsNew: _showSavePresetDialog,
      );
    }

    final l10n = AppLocalizations.of(context);

    final query = _searchQuery.trim().toLowerCase();

    // Filter templates by category & search query
    final filteredTemplates = allTemplates.where((t) {
      if (_selectedTemplateCategory == StyleCategory.custom) return false;
      final matchesCat = _selectedTemplateCategory == StyleCategory.all ||
          templateMatchesCategory(t, _selectedTemplateCategory);
      if (!matchesCat) return false;
      if (query.isEmpty) return true;
      return t.name.toLowerCase().contains(query) ||
          t.fontFamily.toLowerCase().contains(query) ||
          t.category.label.toLowerCase().contains(query) ||
          t.animation.toLowerCase().contains(query);
    }).toList();

    final filteredCustomPresets = query.isEmpty
        ? _customPresets
        : _customPresets.where((t) {
            return t.name.toLowerCase().contains(query) ||
                t.fontFamily.toLowerCase().contains(query);
          }).toList();

    // Sort templates to strictly follow CapStudio's curated group sequence
    final List<String>? officialOrder = switch (_selectedTemplateCategory) {
      StyleCategory.all => kCapAllTemplateOrder,
      StyleCategory.popular => kOfficialPopularOrder,
      StyleCategory.dynamicTemplate => kOfficialDynamicOrder,
      StyleCategory.music => kOfficialMusicOrder,
      StyleCategory.progress => kOfficialProgressOrder,
      StyleCategory.standard => kOfficialStandardOrder,
      StyleCategory.fantasy => kOfficialFantasyOrder,
      StyleCategory.cinema => kOfficialCinemaOrder,
      StyleCategory.textEffect => kOfficialTextEffectOrder,
      _ => null,
    };

    if (officialOrder != null) {
      filteredTemplates.sort((a, b) {
        final aId = a.id.startsWith('cap_') ? a.id : 'cap_${a.id}';
        final bId = b.id.startsWith('cap_') ? b.id : 'cap_${b.id}';
        var aIdx = officialOrder.indexOf(a.id);
        if (aIdx == -1) aIdx = officialOrder.indexOf(aId);
        var bIdx = officialOrder.indexOf(b.id);
        if (bIdx == -1) bIdx = officialOrder.indexOf(bId);
        if (aIdx != -1 && bIdx != -1) return aIdx.compareTo(bIdx);
        if (aIdx != -1) return -1;
        if (bIdx != -1) return 1;
        return a.name.compareTo(b.name);
      });
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        // 📌 Pinned Studio Header: Transparent Ghost Controls + Search + Clean Category Tabs
        Container(
          padding: const EdgeInsets.fromLTRB(10, 8, 10, 6),
          decoration: BoxDecoration(
            color: Colors.transparent,
            border: Border(
              bottom: BorderSide(color: AppTheme.borderGlass.withValues(alpha: 0.45)),
            ),
          ),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              // Action Shortcuts: Transparent Customize CTA + Save Current, Brand Kits, Community, Plugins, Import/Export
              Row(
                children: [
                  InkWell(
                    onTap: () => setState(() => _isCustomizing = true),
                    borderRadius: BorderRadius.circular(14),
                    child: Container(
                      padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 4),
                      decoration: BoxDecoration(
                        color: AppTheme.accentOrange.withValues(alpha: 0.08),
                        borderRadius: BorderRadius.circular(14),
                        border: Border.all(color: AppTheme.accentOrange.withValues(alpha: 0.45)),
                      ),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Icon(Icons.tune_rounded, size: 13, color: AppTheme.accentOrange),
                          const SizedBox(width: 4),
                          Text(
                            'Customize',
                            style: TextStyle(
                              fontSize: 10.5,
                              fontWeight: FontWeight.w600,
                              color: AppTheme.accentOrange,
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                  const SizedBox(width: 6),
                  Expanded(
                    child: SingleChildScrollView(
                      scrollDirection: Axis.horizontal,
                      physics: const BouncingScrollPhysics(),
                      child: Row(
                        children: [
                          ActionChip(
                            visualDensity: VisualDensity.compact,
                            materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
                            padding: const EdgeInsets.symmetric(horizontal: 4),
                            avatar: Icon(Icons.bookmark_add_outlined, size: 13, color: AppTheme.accentOrange),
                            label: const Text('Save Current', style: TextStyle(fontSize: 10.5, fontWeight: FontWeight.w500)),
                            backgroundColor: Colors.transparent,
                            surfaceTintColor: Colors.transparent,
                            side: BorderSide(color: AppTheme.borderGlass.withValues(alpha: 0.45)),
                            onPressed: _showSavePresetDialog,
                          ),
                          const SizedBox(width: 5),
                          ActionChip(
                            visualDensity: VisualDensity.compact,
                            materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
                            padding: const EdgeInsets.symmetric(horizontal: 4),
                            avatar: Icon(Icons.folder_shared_outlined, size: 13, color: AppTheme.accentPink),
                            label: const Text('Brand Kits', style: TextStyle(fontSize: 10.5, fontWeight: FontWeight.w500)),
                            backgroundColor: Colors.transparent,
                            surfaceTintColor: Colors.transparent,
                            side: BorderSide(color: AppTheme.borderGlass.withValues(alpha: 0.45)),
                            onPressed: _showBrandKitDialog,
                          ),
                          const SizedBox(width: 5),
                          ActionChip(
                            visualDensity: VisualDensity.compact,
                            materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
                            padding: const EdgeInsets.symmetric(horizontal: 4),
                            avatar: Icon(Icons.public, size: 13, color: AppTheme.accentCyan),
                            label: const Text('Community', style: TextStyle(fontSize: 10.5, fontWeight: FontWeight.w500)),
                            backgroundColor: Colors.transparent,
                            surfaceTintColor: Colors.transparent,
                            side: BorderSide(color: AppTheme.borderGlass.withValues(alpha: 0.45)),
                            onPressed: _showCommunityPresetsDialog,
                          ),
                          const SizedBox(width: 5),
                          ActionChip(
                            visualDensity: VisualDensity.compact,
                            materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
                            padding: const EdgeInsets.symmetric(horizontal: 4),
                            avatar: Icon(Icons.extension_outlined, size: 13, color: AppTheme.accentOrange),
                            label: const Text('Plugins', style: TextStyle(fontSize: 10.5, fontWeight: FontWeight.w500)),
                            backgroundColor: Colors.transparent,
                            surfaceTintColor: Colors.transparent,
                            side: BorderSide(color: AppTheme.borderGlass.withValues(alpha: 0.45)),
                            onPressed: () => PluginsDialog.show(context),
                          ),
                          const SizedBox(width: 5),
                          ActionChip(
                            visualDensity: VisualDensity.compact,
                            materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
                            padding: const EdgeInsets.symmetric(horizontal: 4),
                            avatar: Icon(Icons.upload_file_outlined, size: 13, color: AppTheme.accentGreen),
                            label: const Text('Import', style: TextStyle(fontSize: 10.5, fontWeight: FontWeight.w500)),
                            backgroundColor: Colors.transparent,
                            surfaceTintColor: Colors.transparent,
                            side: BorderSide(color: AppTheme.borderGlass.withValues(alpha: 0.45)),
                            onPressed: _importPresets,
                          ),
                          const SizedBox(width: 5),
                          ActionChip(
                            visualDensity: VisualDensity.compact,
                            materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
                            padding: const EdgeInsets.symmetric(horizontal: 4),
                            avatar: Icon(Icons.download_rounded, size: 13, color: AppTheme.accentCyan),
                            label: const Text('Export', style: TextStyle(fontSize: 10.5, fontWeight: FontWeight.w500)),
                            backgroundColor: Colors.transparent,
                            surfaceTintColor: Colors.transparent,
                            side: BorderSide(color: AppTheme.borderGlass.withValues(alpha: 0.45)),
                            onPressed: _customPresets.isEmpty ? null : _exportPresets,
                          ),
                        ],
                      ),
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 6),

              // Live Style Search Input + Matching Style Counter
              SizedBox(
                height: 30,
                child: TextField(
                  controller: _searchController,
                  onChanged: (val) => setState(() => _searchQuery = val),
                  style: TextStyle(fontSize: 11.5, color: AppTheme.primaryText),
                  decoration: InputDecoration(
                    isDense: true,
                    contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
                    hintText: 'Search ${allTemplates.length} styles or fonts...',
                    hintStyle: TextStyle(fontSize: 11, color: AppTheme.mutedText),
                    prefixIcon: Icon(Icons.search_rounded, size: 15, color: AppTheme.secondaryText),
                    prefixIconConstraints: const BoxConstraints(minWidth: 30, minHeight: 28),
                    suffixIcon: query.isNotEmpty
                        ? IconButton(
                            padding: EdgeInsets.zero,
                            constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                            icon: Icon(Icons.close_rounded, size: 14, color: AppTheme.secondaryText),
                            onPressed: () {
                              _searchController.clear();
                              setState(() => _searchQuery = '');
                            },
                          )
                        : Padding(
                            padding: const EdgeInsets.only(right: 10),
                            child: Center(
                              widthFactor: 1.0,
                              child: Text(
                                '${filteredTemplates.length + filteredCustomPresets.length}',
                                style: TextStyle(
                                  fontSize: 10,
                                  fontWeight: FontWeight.w600,
                                  color: AppTheme.mutedText,
                                ),
                              ),
                            ),
                          ),
                    filled: true,
                    fillColor: AppTheme.primaryText.withValues(alpha: 0.03),
                    border: OutlineInputBorder(
                      borderRadius: BorderRadius.circular(8),
                      borderSide: BorderSide(color: AppTheme.borderGlass.withValues(alpha: 0.45)),
                    ),
                    enabledBorder: OutlineInputBorder(
                      borderRadius: BorderRadius.circular(8),
                      borderSide: BorderSide(color: AppTheme.borderGlass.withValues(alpha: 0.45)),
                    ),
                    focusedBorder: OutlineInputBorder(
                      borderRadius: BorderRadius.circular(8),
                      borderSide: BorderSide(color: AppTheme.accentOrange, width: 1.1),
                    ),
                  ),
                ),
              ),
              const SizedBox(height: 6),

              // Category selector chips with clean transparent tabs
              SizedBox(
                height: 28,
                child: ListView.separated(
                  scrollDirection: Axis.horizontal,
                  itemCount: templateCategories.length,
                  separatorBuilder: (_, __) => const SizedBox(width: 4),
                  itemBuilder: (context, idx) {
                    final cat = templateCategories[idx];
                    final isSelected = _selectedTemplateCategory == cat;
                    final isDynamic = cat == StyleCategory.dynamicTemplate;
                    return ChoiceChip(
                      showCheckmark: false,
                      visualDensity: VisualDensity.compact,
                      materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
                      padding: const EdgeInsets.symmetric(horizontal: 6),
                      label: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Text(
                            cat.label,
                            style: TextStyle(
                              fontSize: 11,
                              fontWeight: isSelected ? FontWeight.w700 : FontWeight.w500,
                            ),
                          ),
                          if (isDynamic) ...[
                            const SizedBox(width: 4),
                            Container(
                              padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 1),
                              decoration: BoxDecoration(
                                color: const Color(0xFFFF3366),
                                borderRadius: BorderRadius.circular(4),
                              ),
                              child: const Text(
                                'NEW',
                                style: TextStyle(
                                  fontSize: 7.5,
                                  fontWeight: FontWeight.w900,
                                  color: Colors.white,
                                  letterSpacing: 0.2,
                                ),
                              ),
                            ),
                          ],
                        ],
                      ),
                      selected: isSelected,
                      selectedColor: AppTheme.accentOrange.withValues(alpha: 0.14),
                      backgroundColor: Colors.transparent,
                      surfaceTintColor: Colors.transparent,
                      labelStyle: TextStyle(
                        color: isSelected ? AppTheme.accentOrange : AppTheme.secondaryText,
                      ),
                      side: BorderSide(
                        color: isSelected ? AppTheme.accentOrange.withValues(alpha: 0.50) : Colors.transparent,
                        width: 1.0,
                      ),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
                      onSelected: (selected) {
                        if (selected) {
                          setState(() {
                            _selectedTemplateCategory = cat;
                          });
                        }
                      },
                    );
                  },
                ),
              ),
            ],
          ),
        ),

        // ⚡ Scrollable Readable Transparent Style Grid & Style Modifiers
        Expanded(
          child: LayoutBuilder(
            builder: (context, constraints) {
              final crossAxisCount = constraints.maxWidth >= 520 ? 3 : 2;
              return CustomScrollView(
                slivers: [
                  if (_selectedTemplateCategory != StyleCategory.custom && filteredTemplates.isEmpty)
                    SliverToBoxAdapter(
                      child: Padding(
                        padding: const EdgeInsets.all(12.0),
                        child: Container(
                          padding: const EdgeInsets.symmetric(vertical: 20, horizontal: 14),
                          decoration: BoxDecoration(
                            color: AppTheme.cardBgElevated.withValues(alpha: 0.5),
                            borderRadius: BorderRadius.circular(12),
                            border: Border.all(color: AppTheme.borderGlass),
                          ),
                          child: Column(
                            children: [
                              Icon(Icons.palette_outlined, size: 26, color: AppTheme.mutedText),
                              const SizedBox(height: 6),
                              Text(
                                query.isNotEmpty
                                    ? 'No styles match "$query"'
                                    : 'No templates in ${_selectedTemplateCategory.displayName}',
                                style: TextStyle(
                                  fontSize: 12,
                                  fontWeight: FontWeight.bold,
                                  color: AppTheme.primaryText,
                                ),
                              ),
                              const SizedBox(height: 4),
                              Text(
                                query.isNotEmpty
                                    ? 'Clear search or switch back to "All".'
                                    : 'Select "All" to browse all styles or design a custom one.',
                                style: TextStyle(fontSize: 10, color: AppTheme.secondaryText),
                                textAlign: TextAlign.center,
                              ),
                            ],
                          ),
                        ),
                      ),
                    ),

                  // Compact 3-Column Virtualized Templates Grid
                  if (_selectedTemplateCategory != StyleCategory.custom && filteredTemplates.isNotEmpty)
                    SliverPadding(
                      padding: const EdgeInsets.fromLTRB(10, 10, 10, 4),
                      sliver: SliverGrid(
                        gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(
                          crossAxisCount: crossAxisCount,
                          crossAxisSpacing: 10,
                          mainAxisSpacing: 12,
                          childAspectRatio: 1.52,
                        ),
                        delegate: SliverChildBuilderDelegate(
                          (context, index) {
                            final template = filteredTemplates[index];
                            final cfgName = config.name.toLowerCase();
                            final isActive = cfgName == template.id.toLowerCase() ||
                                cfgName == template.name.toLowerCase() ||
                                cfgName == 'cap_${template.id.toLowerCase()}';
                            return RepaintBoundary(
                              child: _buildTemplateCard(template, isActive),
                            );
                          },
                          childCount: filteredTemplates.length,
                        ),
                      ),
                    ),

        SliverToBoxAdapter(
          child: Padding(
            padding: const EdgeInsets.all(12.0),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                // 🎨 CapStudio Signature 39 TextLabels & 72 Video Shadows Selector
                const SizedBox(height: 10),
                _buildSectionHeader('TEXT LABELS & GLASS BADGES'),
                const SizedBox(height: 8),
                SizedBox(
                  height: 34,
                  child: ListView.separated(
                    scrollDirection: Axis.horizontal,
                    itemCount: TextLabelType.values.length,
                    separatorBuilder: (_, __) => const SizedBox(width: 6),
                    itemBuilder: (context, idx) {
                      final tl = TextLabelType.values[idx];
                      final currentTl = ref.watch(editorProvider.select((s) => s.textLabelType));
                      final isSel = currentTl == tl.name;
                      return ChoiceChip(
                        label: Text(tl.name, style: const TextStyle(fontSize: 10, fontWeight: FontWeight.w700)),
                        selected: isSel,
                        selectedColor: AppTheme.accentCyan.withValues(alpha: 0.25),
                        backgroundColor: AppTheme.cardBgElevated,
                        onSelected: (_) {
                          final curText = ref.read(editorProvider).textLabelText;
                          ref.read(editorProvider.notifier).setTextLabel(
                            tl.name,
                            tl == TextLabelType.none ? '' : (curText.isEmpty ? project.name : curText),
                          );
                        },
                      );
                    },
                  ),
                ),
                if (ref.watch(editorProvider.select((s) => s.textLabelType)) != 'none') ...[
                  const SizedBox(height: 8),
                  TextFormField(
                    initialValue: ref.read(editorProvider).textLabelText,
                    style: TextStyle(fontSize: 12, color: AppTheme.primaryText),
                    decoration: InputDecoration(
                      isDense: true,
                      labelText: 'Text Label Copy',
                      labelStyle: TextStyle(fontSize: 11, color: AppTheme.secondaryText),
                      filled: true,
                      fillColor: AppTheme.cardBgElevated,
                      border: OutlineInputBorder(borderRadius: BorderRadius.circular(8)),
                    ),
                    onChanged: (val) {
                      final curType = ref.read(editorProvider).textLabelType;
                      ref.read(editorProvider.notifier).setTextLabel(curType, val);
                    },
                  ),
                ],
                const SizedBox(height: 14),
                _buildSectionHeader('VIDEO SHADOWS & GRADIENTS'),
                const SizedBox(height: 8),
                SizedBox(
                  height: 34,
                  child: ListView.separated(
                    scrollDirection: Axis.horizontal,
                    itemCount: kCapVideoShadows.length + 1,
                    separatorBuilder: (_, __) => const SizedBox(width: 6),
                    itemBuilder: (context, idx) {
                      final curShadow = ref.watch(editorProvider.select((s) => s.videoShadowId));
                      if (idx == 0) {
                        final isSel = curShadow == 'none' || curShadow.isEmpty;
                        return ChoiceChip(
                          label: const Text('None', style: TextStyle(fontSize: 10, fontWeight: FontWeight.w700)),
                          selected: isSel,
                          selectedColor: AppTheme.accentOrange.withValues(alpha: 0.25),
                          backgroundColor: AppTheme.cardBgElevated,
                          onSelected: (_) => ref.read(editorProvider.notifier).setVideoShadow('none'),
                        );
                      }
                      final item = kCapVideoShadows[idx - 1];
                      final isSel = curShadow == item.id;
                      return ChoiceChip(
                        label: Text(item.name, style: const TextStyle(fontSize: 10, fontWeight: FontWeight.w700)),
                        selected: isSel,
                        selectedColor: AppTheme.accentOrange.withValues(alpha: 0.25),
                        backgroundColor: AppTheme.cardBgElevated,
                        onSelected: (_) => ref.read(editorProvider.notifier).setVideoShadow(item.id),
                      );
                    },
                  ),
                ),
                // 💾 Saved Presets Section (Rendered ONLY in "Custom" category, or in "All" when presets actually exist)
                if (_selectedTemplateCategory == StyleCategory.custom ||
                    (_selectedTemplateCategory == StyleCategory.all && filteredCustomPresets.isNotEmpty)) ...[
                  const SizedBox(height: 14),
                  Row(
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    children: [
                      Flexible(
                        child: _buildSectionHeader(l10n?.mySavedPresets ?? 'MY SAVED PRESETS'),
                      ),
                      const SizedBox(width: 8),
                      ElevatedButton.icon(
                        onPressed: () => setState(() => _isCustomThemeStudioOpen = true),
                        icon: const Icon(Icons.add, size: 12),
                        label: const Text('New Theme', style: TextStyle(fontSize: 10, fontWeight: FontWeight.bold)),
                        style: ElevatedButton.styleFrom(
                          backgroundColor: AppTheme.accentOrange,
                          foregroundColor: AppTheme.onAccentText,
                          padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6)),
                          elevation: 0,
                          visualDensity: VisualDensity.compact,
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 8),
                  if (_loadingPresets)
                    Center(
                      child: Padding(
                        padding: const EdgeInsets.symmetric(vertical: 12),
                        child: SizedBox(
                          width: 20,
                          height: 20,
                          child: CircularProgressIndicator(strokeWidth: 2, color: AppTheme.accentOrange),
                        ),
                      ),
                    )
                  else if (filteredCustomPresets.isEmpty)
                    Container(
                      width: double.infinity,
                      padding: const EdgeInsets.all(16),
                      decoration: AppTheme.glassDecoration(
                        color: AppTheme.cardBg.withValues(alpha: 0.15),
                        borderRadius: 12,
                        borderOpacity: 0.06,
                      ),
                      child: Column(
                        children: [
                          Icon(Icons.style_outlined, color: AppTheme.mutedText, size: 24),
                          const SizedBox(height: 8),
                          Text(
                            query.isNotEmpty ? 'No custom presets match "$query"' : 'No saved presets yet.',
                            style: TextStyle(fontSize: 11, color: AppTheme.secondaryText, fontWeight: FontWeight.w600),
                          ),
                          const SizedBox(height: 4),
                          Text(
                            'Customize style settings above and tap "Save Current" to create your own brand style.',
                            textAlign: TextAlign.center,
                            style: TextStyle(fontSize: 9, color: AppTheme.mutedText),
                          ),
                        ],
                      ),
                    )
                  else
                    GridView.builder(
                      shrinkWrap: true,
                      physics: const NeverScrollableScrollPhysics(),
                      gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(
                        crossAxisCount: crossAxisCount,
                        crossAxisSpacing: 10,
                        mainAxisSpacing: 12,
                        childAspectRatio: 1.52,
                      ),
                      itemCount: filteredCustomPresets.length,
                      itemBuilder: (context, index) {
                        final template = filteredCustomPresets[index];
                        final isActive = config.name.toLowerCase() == template.name.toLowerCase() ||
                            config.name.toLowerCase() == template.id.toLowerCase();
                        return RepaintBoundary(
                          child: _buildCustomTemplateCard(template, isActive),
                        );
                      },
                    ),
                ],
              ],
            ),
          ),
        ),
                ],
              );
            },
          ),
        ),
      ],
    );
  }

  Widget _buildSectionHeader(String label) {
    return Text(
      label,
      style: TextStyle(
        fontSize: 11,
        fontWeight: FontWeight.w900,
        color: AppTheme.secondaryText,
        letterSpacing: 1.5,
      ),
      maxLines: 1,
      overflow: TextOverflow.ellipsis,
    );
  }

  Color _parseHexColor(String hex, {Color fallback = Colors.white}) {
    final clean = hex.replaceAll('#', '');
    if (clean.length == 6) {
      final v = int.tryParse('0xFF$clean');
      if (v != null) return Color(v);
    } else if (clean.length == 8) {
      final v = int.tryParse('0x$clean');
      if (v != null) return Color(v);
    }
    return fallback;
  }

  Widget _buildTemplateCard(StyleTemplate template, bool isActive) {
    final capTemplate = resolveCapTemplateType(template.id);
    final hasSfx = capTemplate != null && kCapTemplateSfxDefaults.containsKey(capTemplate);

    return GestureDetector(
      behavior: HitTestBehavior.opaque,
      onTap: () {
        if (isActive) {
          setState(() {
            _isCustomizing = true;
            _activeTemplateName = template.name;
          });
        } else {
          _applyTemplate(template);
        }
      },
      child: MouseRegion(
        cursor: SystemMouseCursors.click,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Expanded(
              child: AnimatedContainer(
                duration: const Duration(milliseconds: 150),
                decoration: BoxDecoration(
                  borderRadius: BorderRadius.circular(10),
                  color: isActive
                      ? AppTheme.accentOrange.withValues(alpha: 0.08)
                      : Colors.transparent,
                  border: Border.all(
                    color: isActive
                        ? AppTheme.accentOrange.withValues(alpha: 0.85)
                        : AppTheme.borderGlass.withValues(alpha: 0.38),
                    width: isActive ? 1.5 : 0.8,
                  ),
                ),
                child: ClipRRect(
                  borderRadius: BorderRadius.circular(9),
                  child: Stack(
                    children: [
                      Positioned.fill(
                        child: Padding(
                          padding: const EdgeInsets.all(2.0),
                          child: capTemplate != null
                              ? StyleCardPreview(
                                  templateType: capTemplate,
                                  template: template,
                                  hasSfx: hasSfx,
                                )
                              : _buildFallbackPreview(template),
                        ),
                      ),
                      if (isActive)
                        Positioned(
                          top: 5,
                          right: 5,
                          child: Container(
                            padding: const EdgeInsets.all(3),
                            decoration: BoxDecoration(
                              shape: BoxShape.circle,
                              color: AppTheme.accentOrange,
                            ),
                            child: const Icon(
                              Icons.tune_rounded,
                              size: 9.5,
                              color: Colors.black,
                            ),
                          ),
                        ),
                    ],
                  ),
                ),
              ),
            ),
            const SizedBox(height: 4),
            Row(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                Flexible(
                  child: Text(
                    template.name,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    textAlign: TextAlign.center,
                    style: TextStyle(
                      fontSize: 10.5,
                      fontWeight: isActive ? FontWeight.w700 : FontWeight.w500,
                      color: isActive ? AppTheme.accentOrange : AppTheme.secondaryText,
                    ),
                  ),
                ),
                if (hasSfx) ...[
                  const SizedBox(width: 4),
                  Icon(
                    Icons.volume_up_rounded,
                    size: 10.5,
                    color: AppTheme.mutedText,
                  ),
                ],
              ],
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildFallbackPreview(StyleTemplate template) {
    final mainColor = _parseHexColor(template.mainColor, fallback: AppTheme.accentOrange);
    final textColor = _parseHexColor(template.color, fallback: Colors.white);
    final hasStroke = template.stroke.toLowerCase() != 'none';
    final hasShadow = template.shadow.toLowerCase() != 'none';
    final rawBg = (template.background ?? '').trim().toLowerCase();
    final hasBg = rawBg.isNotEmpty && rawBg != 'none' && rawBg != 'transparent';
    final isPill = rawBg == 'pill';

    final fontWeight = switch (template.fontWeight) {
      '900' => FontWeight.w900,
      '800' => FontWeight.w800,
      '700' || 'bold' => FontWeight.bold,
      '600' => FontWeight.w600,
      '500' => FontWeight.w500,
      '300' => FontWeight.w300,
      _ => FontWeight.w700,
    };

    String fmt(String s) => switch (template.textTransform) {
      'uppercase' => s.toUpperCase(),
      'lowercase' => s.toLowerCase(),
      'capitalize' => s.isEmpty ? s : s[0].toUpperCase() + s.substring(1),
      _ => s,
    };

    final shadows = <Shadow>[
      if (hasStroke) ...[
        const Shadow(color: Colors.black, offset: Offset(-1, -1)),
        const Shadow(color: Colors.black, offset: Offset(1, -1)),
        const Shadow(color: Colors.black, offset: Offset(-1, 1)),
        const Shadow(color: Colors.black, offset: Offset(1, 1)),
      ],
      if (hasShadow)
        Shadow(
          color: Colors.black.withValues(alpha: 0.75),
          blurRadius: 4,
          offset: const Offset(0, 2),
        ),
    ];

    final content = RichText(
      textAlign: TextAlign.center,
      text: TextSpan(
        style: TextStyle(
          fontFamily: template.fontFamily,
          fontWeight: fontWeight,
          fontSize: 13.5,
          letterSpacing: template.letterSpacing ?? 0.0,
          color: textColor,
          shadows: shadows,
        ),
        children: [
          TextSpan(text: '${fmt('The')} '),
          if (template.highlightBackground == true)
            WidgetSpan(
              alignment: PlaceholderAlignment.middle,
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 1),
                decoration: BoxDecoration(
                  color: mainColor,
                  borderRadius: BorderRadius.circular(4),
                ),
                child: Text(
                  fmt('boy'),
                  style: TextStyle(
                    fontFamily: template.fontFamily,
                    fontWeight: FontWeight.w900,
                    fontSize: 15,
                    color: Colors.black,
                  ),
                ),
              ),
            )
          else
            TextSpan(
              text: fmt('boy'),
              style: TextStyle(
                color: mainColor,
                fontWeight: FontWeight.w900,
              ),
            ),
          TextSpan(text: ' ${fmt('slips')}'),
        ],
      ),
    );

    final isLight = Theme.of(context).brightness == Brightness.light;
    final lum = textColor.computeLuminance();
    final Color? subtleWash = isLight
        ? (!hasBg && lum > 0.55 ? const Color(0xFF1A1E28).withValues(alpha: 0.34) : null)
        : (!hasBg && lum < 0.22 ? Colors.white.withValues(alpha: 0.14) : null);

    return Container(
      decoration: subtleWash != null
          ? BoxDecoration(
              color: subtleWash,
              borderRadius: BorderRadius.circular(8),
            )
          : null,
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
      child: Center(
        child: FittedBox(
          fit: BoxFit.scaleDown,
          child: hasBg
              ? Container(
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
                  decoration: BoxDecoration(
                    color: isPill || rawBg == 'box'
                        ? Colors.black.withValues(alpha: 0.82)
                        : _parseHexColor(rawBg, fallback: Colors.black87),
                    borderRadius: BorderRadius.circular(isPill ? 999 : 6),
                  ),
                  child: content,
                )
              : content,
        ),
      ),
    );
  }

  Widget _buildCustomTemplateCard(StyleTemplate template, bool isActive) {
    return GestureDetector(
      behavior: HitTestBehavior.opaque,
      onTap: () {
        if (isActive) {
          setState(() {
            _isCustomizing = true;
            _activeTemplateName = template.name;
          });
        } else {
          _applyTemplate(template);
        }
      },
      child: MouseRegion(
        cursor: SystemMouseCursors.click,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Expanded(
              child: AnimatedContainer(
                duration: const Duration(milliseconds: 150),
                decoration: BoxDecoration(
                  borderRadius: BorderRadius.circular(10),
                  color: isActive
                      ? AppTheme.accentOrange.withValues(alpha: 0.08)
                      : Colors.transparent,
                  border: Border.all(
                    color: isActive
                        ? AppTheme.accentOrange.withValues(alpha: 0.85)
                        : AppTheme.borderGlass.withValues(alpha: 0.38),
                    width: isActive ? 1.5 : 0.8,
                  ),
                ),
                child: ClipRRect(
                  borderRadius: BorderRadius.circular(9),
                  child: Stack(
                    children: [
                      Positioned.fill(
                        child: Padding(
                          padding: const EdgeInsets.all(2.0),
                          child: _buildFallbackPreview(template),
                        ),
                      ),
                      if (isActive)
                        Positioned(
                          top: 5,
                          right: 5,
                          child: Container(
                            padding: const EdgeInsets.all(3),
                            decoration: BoxDecoration(
                              shape: BoxShape.circle,
                              color: AppTheme.accentOrange,
                            ),
                            child: const Icon(
                              Icons.tune_rounded,
                              size: 9.5,
                              color: Colors.black,
                            ),
                          ),
                        ),
                      Positioned(
                        top: 3,
                        right: isActive ? 22 : 3,
                        child: InkWell(
                          borderRadius: BorderRadius.circular(6),
                          onTap: () => _confirmDeleteCustomPreset(template),
                          child: Padding(
                            padding: const EdgeInsets.all(3.0),
                            child: Icon(
                              Icons.close_rounded,
                              size: 13,
                              color: AppTheme.secondaryText,
                            ),
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
            const SizedBox(height: 4),
            Text(
              template.name,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              textAlign: TextAlign.center,
              style: TextStyle(
                fontSize: 10.5,
                fontWeight: isActive ? FontWeight.w700 : FontWeight.w500,
                color: isActive ? AppTheme.accentOrange : AppTheme.secondaryText,
              ),
            ),
          ],
        ),
      ),
    );
  }

  void _confirmDeleteCustomPreset(StyleTemplate template) {
    showDialog<void>(
      context: context,
      builder: (ctx) {
        final l10n = AppLocalizations.of(ctx);
        return PremiumBlurDialog(
          maxWidth: 380,
          glowColor: AppTheme.accentRed,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                l10n?.tooltipDelete ?? 'Delete Preset',
                style: TextStyle(
                  fontSize: 16,
                  fontWeight: FontWeight.bold,
                  color: AppTheme.primaryText,
                ),
              ),
              const SizedBox(height: 12),
              Text(
                'Are you sure you want to delete your custom preset "${template.name}"?',
                style: TextStyle(color: AppTheme.secondaryText, fontSize: 13),
              ),
              const SizedBox(height: 20),
              Row(
                mainAxisAlignment: MainAxisAlignment.end,
                children: [
                  TextButton(
                    onPressed: () => Navigator.of(ctx).pop(),
                    child: Text(l10n?.btnCancel ?? 'Cancel', style: TextStyle(color: AppTheme.secondaryText)),
                  ),
                  const SizedBox(width: 8),
                  ElevatedButton(
                    style: ElevatedButton.styleFrom(
                      backgroundColor: AppTheme.accentRed,
                      foregroundColor: AppTheme.onAccentText,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                    ),
                    onPressed: () {
                      Navigator.of(ctx).pop();
                      _deleteCustomPreset(template.id);
                    },
                    child: Builder(
                      builder: (context) {
                        final l10n = AppLocalizations.of(context);
                        return Text(l10n?.btnDelete ?? 'Delete');
                      },
                    ),
                  ),
                ],
              ),
            ],
          ),
        );
      },
    );
  }
}
