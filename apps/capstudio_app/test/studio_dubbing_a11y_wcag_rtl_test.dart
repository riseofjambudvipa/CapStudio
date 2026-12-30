// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/nextgen_3d_lipsync_studio_card.dart';
import 'package:capstudio_app/features/exporter/export_studio_cards.dart';
import 'package:capstudio_app/features/exporter/export_studio_controller.dart';
import 'package:capstudio_app/features/studio/color_match_card.dart';
import 'package:capstudio_app/features/studio/multicam_director_card.dart';
import 'package:capstudio_app/features/studio/parametric_eq_deesser_card.dart';
import 'package:capstudio_app/features/studio/pro_studio_timeline_painters.dart';
import 'package:capstudio_app/features/studio/retention_voice_panel.dart';
import 'package:capstudio_app/features/studio/studio_home_filter_bar.dart';
import 'package:capstudio_app/features/studio/studio_shortcuts.dart';
import 'package:capstudio_app/features/studio/studio_split_pane.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

ThemeData _paperLightTheme() {
  final StudioPalette p = StudioPalettes.paperLight;
  return ThemeData.light(useMaterial3: true).copyWith(
    scaffoldBackgroundColor: p.background,
    extensions: <ThemeExtension<dynamic>>[StudioGlassTheme.fromPalette(p)],
  );
}

void main() {
  group('Dubbing Localization FFI & Responsive RTL Card', () {
    testWidgets('executes dubbing localize pass with shot type and 0-LSB bypass',
        (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      await tester.pumpWidget(
        MaterialApp(
          theme: _paperLightTheme(),
          home: Scaffold(
            body: SingleChildScrollView(
              child: NextGen3dLipSyncStudioCard(
                engine: engine,
                l10n: CapStudioL10n('en'),
                palette: StudioPalettes.paperLight,
              ),
            ),
          ),
        ),
      );

      expect(find.byKey(const ValueKey<String>('nextgen_dubbing_localize_section')), findsOneWidget);
      final Finder shotChip = find.byKey(const ValueKey<String>('dubbing_shot_medium_wide'));
      await tester.ensureVisible(shotChip);
      await tester.tap(shotChip);
      await tester.pump();

      final Finder bypassChip = find.byKey(const ValueKey<String>('dubbing_bypass_chip'));
      await tester.ensureVisible(bypassChip);
      await tester.tap(bypassChip);
      await tester.pump();

      final Finder runBtn = find.byKey(const ValueKey<String>('run_dubbing_localize_btn'));
      await tester.ensureVisible(runBtn);
      await tester.tap(runBtn);
      await tester.pump();

      final Text statusText = tester.widget<Text>(
        find.descendant(
          of: find.byKey(const ValueKey<String>('nextgen_3d_lipsync_status')),
          matching: find.byType(Text),
        ),
      );
      expect(statusText.data, contains('Dubbing Localize [medium_wide'));
      expect(statusText.data, contains('0-LSB'));
      expect(find.bySemanticsLabel(RegExp('Dubbing Source Duration')), findsOneWidget);
      expect(find.bySemanticsLabel(RegExp('Dubbing Target Duration')), findsOneWidget);
    });

    testWidgets('zero RenderFlex overflow across 120x240 to 3840x2160 and Arabic RTL',
        (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      const List<Size> sizes = <Size>[
        Size(120, 240),
        Size(360, 640),
        Size(1920, 1080),
        Size(3840, 2160),
      ];
      for (final Size sz in sizes) {
        await tester.binding.setSurfaceSize(sz);
        await tester.pumpWidget(
          MaterialApp(
            theme: _paperLightTheme(),
            home: Directionality(
              textDirection: TextDirection.rtl,
              child: Scaffold(
                body: SingleChildScrollView(
                  child: NextGen3dLipSyncStudioCard(
                    engine: engine,
                    l10n: CapStudioL10n('ar'),
                    palette: StudioPalettes.paperLight,
                  ),
                ),
              ),
            ),
          ),
        );
        await tester.pump();
        expect(tester.takeException(), isNull, reason: 'Overflow at $sz RTL');
      }
      await tester.binding.setSurfaceSize(null);
    });
  });

  group('Pro NLE Shortcut Overlay Guard (Positive & Negative)', () {
    testWidgets('blocks Space/X/S when shortcuts overlay is open, allows Escape & Shift+/',
        (WidgetTester tester) async {
      int plays = 0;
      int splits = 0;
      int deletes = 0;
      int dismissed = 0;
      int toggled = 0;
      final FocusNode focusNode = FocusNode();

      Widget buildHost(bool overlayOpen) => MaterialApp(
            home: Scaffold(
              body: StudioShortcutHost(
                focusNode: focusNode,
                isShortcutsOverlayOpen: overlayOpen,
                onTogglePlayPause: () => plays++,
                onShuttleReverse: () {},
                onShuttlePause: () {},
                onShuttleForward: () {},
                onStepBackward: () {},
                onStepForward: () {},
                onUndo: () {},
                onRedo: () {},
                onZoomTimelineToFit: () {},
                onSplitAtPlayhead: () => splits++,
                onRippleDelete: () => deletes++,
                onToggleShortcutsOverlay: () => toggled++,
                onDismissShortcutsOverlay: () => dismissed++,
                child: const SizedBox(width: 200, height: 100),
              ),
            ),
          );

      // Negative: overlay open blocks destructive & transport shortcuts
      await tester.pumpWidget(buildHost(true));
      focusNode.requestFocus();
      await tester.pump();

      await tester.sendKeyEvent(LogicalKeyboardKey.space);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyS);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyX);
      await tester.pump();
      expect(plays, 0);
      expect(splits, 0);
      expect(deletes, 0);

      await tester.sendKeyEvent(LogicalKeyboardKey.escape);
      await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.slash);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
      await tester.pump();
      expect(dismissed, 1);
      expect(toggled, 1);

      // Positive: overlay closed allows Space, S, X
      await tester.pumpWidget(buildHost(false));
      focusNode.requestFocus();
      await tester.pump();
      await tester.sendKeyEvent(LogicalKeyboardKey.space);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyS);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyX);
      await tester.pump();
      expect(plays, 1);
      expect(splits, 1);
      expect(deletes, 1);
      focusNode.dispose();
    });
  });

  group('Studio Accessibility Semantics', () {
    testWidgets('StudioIconRail, TransportBar sliders, and TimelineStaticTrackRow expose semantics',
        (WidgetTester tester) async {
      final SemanticsHandle handle = tester.ensureSemantics();
      await tester.binding.setSurfaceSize(const Size(1280, 720));
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Column(
              children: <Widget>[
                StudioIconRail<String>(
                  selected: 'media',
                  onSelect: (_) {},
                  items: const <StudioRailItem<String>>[
                    StudioRailItem<String>(value: 'media', icon: Icons.video_library, label: 'Media', tooltip: 'Media Library'),
                    StudioRailItem<String>(value: 'audio', icon: Icons.audiotrack, label: 'Audio', tooltip: 'Audio Mixer'),
                  ],
                ),
                StudioStageTransportBar(
                  isPlaying: false,
                  shuttleRate: 1.0,
                  curMs: 2500,
                  maxMs: 10000,
                  timecodeText: '00:02.50',
                  canUndo: true,
                  canRedo: false,
                  onTogglePlay: () {},
                  onScrubMs: (_) {},
                  onUndo: () {},
                  onRedo: () {},
                  volume: 0.75,
                  onVolumeChanged: (_) {},
                ),
                TimelineStaticTrackRow(
                  trackId: 'V1',
                  color: Colors.orange,
                  segments: const <String>['Intro Clip', 'B-Roll'],
                  selectedTrackClip: 'V1_0',
                  onSelectClip: (_) {},
                ),
              ],
            ),
          ),
        ),
      );
      await tester.pump();

      expect(find.bySemanticsLabel(RegExp('Media Library')), findsOneWidget);
      expect(find.bySemanticsLabel(RegExp('Audio Mixer')), findsOneWidget);
      expect(find.bySemanticsLabel(RegExp('Playback Timeline Scrubber')), findsOneWidget);
      expect(find.bySemanticsLabel(RegExp('Preview Volume')), findsOneWidget);
      expect(find.bySemanticsLabel(RegExp('Track V1 clip Intro Clip')), findsOneWidget);
      handle.dispose();
      await tester.binding.setSurfaceSize(null);
    });
  });

  group('WCAG-AA PaperLight Contrast on StudioGlassPanel Cards', () {
    testWidgets('RetentionVoicePanel, ParametricEqDeesserCard, MulticamDirectorCard, ColorMatchCard >= 4.5:1',
        (WidgetTester tester) async {
      final Color lightSurface = StudioPalettes.paperLight.surface;
      await tester.binding.setSurfaceSize(const Size(600, 1400));
      await tester.pumpWidget(
        MaterialApp(
          theme: _paperLightTheme(),
          home: const Scaffold(
            body: SingleChildScrollView(
              child: Column(
                children: <Widget>[
                  SizedBox(
                    height: 520,
                    child: RetentionVoicePanel(initialTab: RetentionVoiceTab.voiceEnhance),
                  ),
                  ParametricEqDeesserCard(),
                  MulticamDirectorCard(),
                  ColorMatchCard(),
                ],
              ),
            ),
          ),
        ),
      );
      await tester.pump();

      for (final String label in const <String>[
        'Estimated SNR Gain',
        '5-Band EQ & Dynamic De-Esser',
        'Multicam Auto-Director',
        'Oklab Color Match',
        'Wide on Overlap',
      ]) {
        final Text widget = tester.widget<Text>(find.text(label));
        final Color fg = widget.style?.color ?? Colors.black;
        final double ratio = contrastRatio(fg, lightSurface);
        expect(ratio, greaterThanOrEqualTo(4.5), reason: '$label contrast $ratio < 4.5:1 on PaperLight');
      }
      await tester.binding.setSurfaceSize(null);
    });
  });

  group('Micro-Viewport 120x240 & RTL Zero-Overflow', () {
    testWidgets('StudioHomeFilterBar and BatchExportQueueSheet render cleanly at 120x240 RTL',
        (WidgetTester tester) async {
      await tester.binding.setSurfaceSize(const Size(120, 240));
      final ExportStudioController ctrl = ExportStudioController();
      ctrl.addBatchJob(label: '4K Master Clip');
      ctrl.addBatchJob(label: 'Shorts Cut');

      await tester.pumpWidget(
        MaterialApp(
          theme: _paperLightTheme(),
          home: Directionality(
            textDirection: TextDirection.rtl,
            child: Scaffold(
              body: Builder(
                builder: (BuildContext ctx) => SingleChildScrollView(
                  child: Column(
                    children: <Widget>[
                      StudioHomeFilterBar(
                        isMicro: false,
                        totalCount: 2,
                        store: null,
                        isArchive: false,
                        sortOption: HomeProjectSort.newest,
                        searchQuery: '',
                        folders: const <String>['All'],
                        selectedFolder: 'All',
                        onCreateProject: () {},
                        onImportProject: () {},
                        onArchiveChanged: (_) {},
                        onSortChanged: (_) {},
                        onSearchChanged: (_) {},
                        onSelectFolder: (_) {},
                        onAddFolder: () {},
                      ),
                      TextButton(
                        key: const ValueKey<String>('open_queue_btn'),
                        onPressed: () => showBatchExportQueueSheet(ctx, ctrl),
                        child: const Text('Queue'),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          ),
        ),
      );
      await tester.pump();
      expect(tester.takeException(), isNull);

      final Finder openBtn = find.byKey(const ValueKey<String>('open_queue_btn'));
      await tester.ensureVisible(openBtn);
      await tester.tap(openBtn);
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('export_batch_queue_sheet')), findsOneWidget);
      expect(tester.takeException(), isNull);

      ctrl.dispose();
      await tester.binding.setSurfaceSize(null);
    });
  });
}
