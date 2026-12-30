// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';

/// Genre definition for the Faceless Story & Horror AI Skill Studio.
class _StoryGenre {
  const _StoryGenre(this.slug, this.label, this.shortLabel, this.icon, this.accent);
  final String slug;
  final String label;
  final String shortLabel;
  final IconData icon;
  final Color accent;
}

const List<_StoryGenre> _kStoryGenres = <_StoryGenre>[
  _StoryGenre('horror', 'Horror', 'Horror', Icons.nights_stay_outlined, StudioTokens.accentRose),
  _StoryGenre('documentary', 'Documentary', 'Doc', Icons.public_outlined, StudioTokens.accentCyan),
  _StoryGenre('explainer', 'Explainer', 'Explain', Icons.lightbulb_outline_rounded, StudioTokens.accentAmber),
  _StoryGenre('motivation', 'Motivation', 'Motiv', Icons.trending_up_rounded, StudioTokens.accentMint),
  _StoryGenre('kids_story', 'Kids Story', 'Kids', Icons.auto_awesome_outlined, StudioTokens.accentViolet),
];

/// Responsive, zero-overflow Faceless Story & Genre AI Skill Studio UI.
class StoryStudioScreen extends StatefulWidget {
  const StoryStudioScreen({
    super.key,
    this.engineService,
    this.initialLocale = 'en',
  });

  final CapStudioEngineService? engineService;
  final String initialLocale;

  @override
  State<StoryStudioScreen> createState() => _StoryStudioScreenState();
}

class _StoryStudioScreenState extends State<StoryStudioScreen> {
  late final CapStudioEngineService _engine;
  late final bool _ownsEngine;
  late final TextEditingController _titleController;
  String _genre = 'horror';
  int _sceneCount = 6;
  late String _localeCode;

  @override
  void initState() {
    super.initState();
    _ownsEngine = widget.engineService == null;
    _engine = widget.engineService ?? CapStudioEngineService();
    _localeCode = CapStudioL10n.normalizeLocale(widget.initialLocale);
    _titleController = TextEditingController(text: 'The Midnight Attic');
  }

  @override
  void dispose() {
    _titleController.dispose();
    if (_ownsEngine) {
      _engine.dispose();
    }
    super.dispose();
  }

  _StoryGenre get _activeGenre => _kStoryGenres.firstWhere(
        (_StoryGenre g) => g.slug == _genre,
        orElse: () => _kStoryGenres.first,
      );

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(_localeCode);
    final Map<String, Object?> req = <String, Object?>{
      'title': _titleController.text.trim(),
      'genre': _genre,
      'scene_count': _sceneCount,
      'language': _localeCode,
    };
    final StoryBlueprintResult blueprint = _engine.buildStoryBlueprint(req);
    final ViralAutoEditResult autoEdit = _engine.planViralAutoEdit(req);
    final SeoPackResult seoPack = _engine.generateSeoPack(req);

    return Directionality(
      key: const Key('story_studio_directionality'),
      textDirection: l10n.textDirection,
      child: LayoutBuilder(
        builder: (BuildContext _, BoxConstraints constraints) {
          final bool isMicro = constraints.maxWidth < 220;
          final bool isCompact = constraints.maxWidth < 520;
          return SingleChildScrollView(
            padding: EdgeInsets.all(isMicro ? 4 : 12),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                _buildHeader(l10n, blueprint.skillBadge, isMicro),
                SizedBox(height: isMicro ? 6 : 10),
                _buildGenreChips(isMicro),
                SizedBox(height: isMicro ? 6 : 10),
                _buildInputs(l10n, isMicro, isCompact),
                SizedBox(height: isMicro ? 8 : 12),
                _buildQuickPreviewCards(l10n, autoEdit, seoPack, isMicro, isCompact),
                SizedBox(height: isMicro ? 8 : 12),
                Text(
                  '${l10n.t('m28_story_beats_heading')} (${blueprint.beats.length})',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: StudioGlassTheme.of(context).textPrimary,
                    fontSize: isMicro ? 10 : 13,
                    fontWeight: FontWeight.w600,
                  ),
                ),
                SizedBox(height: isMicro ? 4 : 8),
                ...blueprint.beats.map(
                  (StoryBeatSpec beat) => Padding(
                    padding: EdgeInsets.only(bottom: isMicro ? 4 : 8),
                    child: _buildBeatCard(beat, isMicro),
                  ),
                ),
              ],
            ),
          );
        },
      ),
    );
  }

  Widget _buildHeader(CapStudioL10n l10n, String skillBadge, bool isMicro) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    return StudioGlassPanel(
      radius: isMicro ? 10 : 14,
      padding: EdgeInsets.all(isMicro ? 6 : 12),
      blurSigma: isMicro ? 0 : 12,
      child: Wrap(
        spacing: 8,
        runSpacing: 6,
        alignment: WrapAlignment.spaceBetween,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: <Widget>[
          Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              Text(
                l10n.t('m28_story_title'),
                key: const Key('story_studio_title'),
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: glass.textPrimary,
                  fontSize: isMicro ? 11 : 15,
                  fontWeight: FontWeight.w700,
                ),
              ),
              if (!isMicro)
                Text(
                  l10n.t('m28_story_subtitle'),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: glass.textSecondary, fontSize: 11.5),
                ),
            ],
          ),
          StudioBadgePill(
            key: const Key('story_skill_badge'),
            label: isMicro ? 'SKILL.md' : skillBadge,
            accent: _activeGenre.accent,
            icon: Icons.verified_outlined,
          ),
        ],
      ),
    );
  }

  Widget _buildGenreChips(bool isMicro) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    return Wrap(
      spacing: isMicro ? 4 : 6,
      runSpacing: isMicro ? 4 : 6,
      children: _kStoryGenres.map((_StoryGenre g) {
        final bool selected = g.slug == _genre;
        final Color inkAccent = adaptiveAccentInk(context, g.accent);
        return Material(
          color: Colors.transparent,
          child: InkWell(
            key: Key('story_genre_${g.slug}'),
            borderRadius: BorderRadius.circular(999),
            onTap: () => setState(() => _genre = g.slug),
            child: Container(
              padding: EdgeInsets.symmetric(
                horizontal: isMicro ? 6 : 10,
                vertical: isMicro ? 3 : 6,
              ),
              decoration: BoxDecoration(
                color: selected
                    ? g.accent.withValues(alpha: 0.18)
                    : glass.elevatedSurface.withValues(alpha: 0.45),
                borderRadius: BorderRadius.circular(999),
                border: Border.all(
                  color: selected ? inkAccent : glass.borderSpecular,
                  width: selected ? 1.2 : 0.8,
                ),
              ),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                children: <Widget>[
                  if (!isMicro) ...<Widget>[
                    Icon(g.icon, size: 13, color: selected ? inkAccent : glass.textSecondary),
                    const SizedBox(width: 5),
                  ],
                  Flexible(
                    child: Text(
                      isMicro ? g.shortLabel : g.label,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: selected ? glass.textPrimary : glass.textSecondary,
                        fontSize: isMicro ? 9.5 : 11.5,
                        fontWeight: selected ? FontWeight.w600 : FontWeight.w500,
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        );
      }).toList(growable: false),
    );
  }

  Widget _buildInputs(CapStudioL10n l10n, bool isMicro, bool isCompact) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    return StudioGlassPanel(
      radius: isMicro ? 10 : 14,
      padding: EdgeInsets.all(isMicro ? 6 : 10),
      blurSigma: isMicro ? 0 : 10,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          TextField(
            key: const Key('story_title_input'),
            controller: _titleController,
            onChanged: (_) => setState(() {}),
            style: TextStyle(color: glass.textPrimary, fontSize: isMicro ? 10 : 12.5),
            decoration: InputDecoration(
              isDense: true,
              hintText: l10n.t('m28_story_premise_hint'),
              hintStyle: TextStyle(color: glass.textSecondary),
              border: const OutlineInputBorder(),
              contentPadding: EdgeInsets.symmetric(
                horizontal: isMicro ? 6 : 10,
                vertical: isMicro ? 6 : 8,
              ),
            ),
          ),
          SizedBox(height: isMicro ? 4 : 8),
          Wrap(
            spacing: 8,
            runSpacing: 6,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: <Widget>[
              DropdownButton<int>(
                key: const Key('story_scene_count_dropdown'),
                value: _sceneCount,
                isDense: true,
                underline: const SizedBox.shrink(),
                dropdownColor: glass.windowSurface,
                style: TextStyle(color: glass.textPrimary, fontSize: isMicro ? 10 : 11.5),
                items: List<int>.generate(10, (int i) => i + 3)
                    .map(
                      (int n) => DropdownMenuItem<int>(
                        value: n,
                        child: Text(isMicro ? '$n' : '$n ${l10n.t('m28_story_scenes_label')}'),
                      ),
                    )
                    .toList(growable: false),
                onChanged: (int? next) {
                  if (next != null) setState(() => _sceneCount = next);
                },
              ),
              DropdownButton<String>(
                key: const Key('story_language_dropdown'),
                value: _localeCode,
                isDense: true,
                underline: const SizedBox.shrink(),
                dropdownColor: glass.windowSurface,
                style: TextStyle(color: glass.textPrimary, fontSize: isMicro ? 10 : 11.5),
                items: CapStudioL10n.supportedLocales
                    .map(
                      (String code) => DropdownMenuItem<String>(
                        value: code,
                        child: Text(code.toUpperCase()),
                      ),
                    )
                    .toList(growable: false),
                onChanged: (String? next) {
                  if (next != null) setState(() => _localeCode = next);
                },
              ),
              if (l10n.isRtl)
                const StudioBadgePill(
                  key: Key('story_rtl_badge'),
                  label: 'RTL',
                  accent: StudioTokens.accentCyan,
                ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildQuickPreviewCards(
    CapStudioL10n l10n,
    ViralAutoEditResult autoEdit,
    SeoPackResult seoPack,
    bool isMicro,
    bool isCompact,
  ) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Widget autoCard = StudioGlassPanel(
      key: const Key('story_auto_edit_card'),
      radius: isMicro ? 10 : 14,
      padding: EdgeInsets.all(isMicro ? 6 : 10),
      blurSigma: isMicro ? 0 : 10,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: <Widget>[
          Text(
            l10n.t('m28_auto_edit_title'),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: glass.textPrimary, fontSize: isMicro ? 9.5 : 12, fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: 3),
          Text(
            '${autoEdit.cutsPlanned} cuts · ${autoEdit.zoomPunches} zooms · Score ${autoEdit.hookScore}/99',
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: glass.textSecondary, fontSize: isMicro ? 8.5 : 11),
          ),
        ],
      ),
    );
    final Widget seoCard = StudioGlassPanel(
      key: const Key('story_seo_pack_card'),
      radius: isMicro ? 10 : 14,
      padding: EdgeInsets.all(isMicro ? 6 : 10),
      blurSigma: isMicro ? 0 : 10,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: <Widget>[
          Text(
            l10n.t('m28_seo_pack_title'),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: glass.textPrimary, fontSize: isMicro ? 9.5 : 12, fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: 3),
          Text(
            seoPack.titles.isEmpty ? seoPack.hashtags.join(' ') : '${seoPack.titles.first} · ${seoPack.hashtags.take(2).join(' ')}',
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: glass.textSecondary, fontSize: isMicro ? 8.5 : 11),
          ),
        ],
      ),
    );
    if (isCompact) {
      return Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[autoCard, SizedBox(height: isMicro ? 4 : 8), seoCard],
      );
    }
    return Row(
      children: <Widget>[
        Expanded(child: autoCard),
        const SizedBox(width: 8),
        Expanded(child: seoCard),
      ],
    );
  }

  Widget _buildBeatCard(StoryBeatSpec beat, bool isMicro) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Color accent = adaptiveAccentInk(context, _activeGenre.accent);
    return StudioGlassPanel(
      key: Key('story_beat_card_${beat.index}'),
      radius: isMicro ? 8 : 12,
      padding: EdgeInsets.all(isMicro ? 6 : 10),
      blurSigma: isMicro ? 0 : 8,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: <Widget>[
          Text(
            '#${beat.index} ${beat.label}',
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: glass.textPrimary, fontSize: isMicro ? 9.5 : 12, fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: 3),
          Text(
            '${beat.roomSet} · ${beat.puppetRig} · ${beat.cameraMotion}',
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: glass.textSecondary, fontSize: isMicro ? 8.5 : 11),
          ),
          const SizedBox(height: 4),
          ClipRRect(
            borderRadius: BorderRadius.circular(4),
            child: LinearProgressIndicator(
              value: beat.tension,
              minHeight: isMicro ? 3 : 5,
              backgroundColor: glass.divider,
              valueColor: AlwaysStoppedAnimation<Color>(accent),
            ),
          ),
          if (!isMicro) ...<Widget>[
            const SizedBox(height: 4),
            Text(
              'Ambience: ${beat.ambienceCue} · SFX: ${beat.sfxCue}',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(color: glass.textSecondary, fontSize: 10.5),
            ),
          ],
        ],
      ),
    );
  }
}
