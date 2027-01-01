// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors
//
// Module:     apps/capstudio_app/test/m15_shortcuts_pickers_export_test.dart
// Purpose:    Widget tests for NLE shortcuts, media picker tabs, and export progress sheets.
// Platforms:  Windows, macOS, Linux, Android, iOS, Web
// Invariants: Ensures EditableText shortcut guards and zero RenderFlex overflow across viewports.
// License:    Apache-2.0 (Zero-GPL; see LICENSE and NOTICE)

// =============================================================================
// CapStudio — Milestone 15.5 Shortcuts, Pickers & Export Progress Test Suite
// Module:      apps/capstudio_app/test/m15_shortcuts_pickers_export_test.dart
// Purpose:     Verifies creator NLE shortcuts, modal/text focus guards, hint
//              bar, 3-tab CLDR Emoji/SFX/Sticker picker, live ExportProgressSheet
//              states, and zero-overflow rendering across 120x240 to 4K.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <300 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:io';

import 'package:capstudio_app/core/assets/cldr_emoji_repository.dart';
import 'package:capstudio_app/features/editor/word_panel/emoji_sfx_sticker_pickers.dart';
import 'package:capstudio_app/features/exporter/export_progress_sheet.dart';
import 'package:capstudio_app/features/studio/studio_shortcuts.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

CldrEmojiRepository _syncDiskEmojiRepo() => CldrEmojiRepository(
      byteLoader: (String assetPath) async {
        final File file = File('${Directory.current.path}/$assetPath');
        return file.existsSync() ? file.readAsBytesSync() : null;
      },
    );

void main() {
  const List<Size> viewports = <Size>[Size(120, 240), Size(360, 640), Size(1280, 720), Size(3840, 2160)];

  void setViewport(WidgetTester tester, Size size) {
    tester.view.physicalSize = size;
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);
  }

  group('Creator NLE Shortcuts & StudioShortcutHintBar', () {
    testWidgets('new NLE shortcuts fire and EditableText guard blocks hijacking', (WidgetTester tester) async {
      setViewport(tester, const Size(1280, 720));
      final FocusNode hostFocus = FocusNode();
      addTearDown(hostFocus.dispose);
      final List<String> log = <String>[];

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: StudioShortcutHost(
              focusNode: hostFocus,
              onTogglePlayPause: () => log.add('play'),
              onShuttleReverse: () {},
              onShuttlePause: () {},
              onShuttleForward: () {},
              onStepBackward: () {},
              onStepForward: () {},
              onUndo: () {},
              onRedo: () {},
              onZoomTimelineToFit: () {},
              onToggleShortcutsOverlay: () {},
              onDismissShortcutsOverlay: () {},
              isShortcutsOverlayOpen: false,
              onSave: () => log.add('save'),
              onFind: () => log.add('find'),
              onExport: () => log.add('export'),
              onSplitAtPlayhead: () => log.add('split'),
              onRippleDelete: () => log.add('ripple'),
              onSetInPoint: () => log.add('in'),
              onSetOutPoint: () => log.add('out'),
              onJumpStart: () => log.add('home'),
              onJumpEnd: () => log.add('end'),
              onStepLarge: (int dir) => log.add('step:$dir'),
              onToggleFullscreen: () => log.add('full'),
              child: const Column(
                children: <Widget>[Text('Workspace'), TextField(key: ValueKey<String>('guard_text_field'))],
              ),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      Future<void> sendCtrl(LogicalKeyboardKey key) async {
        await tester.sendKeyDownEvent(LogicalKeyboardKey.controlLeft);
        await tester.sendKeyEvent(key);
        await tester.sendKeyUpEvent(LogicalKeyboardKey.controlLeft);
        await tester.pump();
      }

      await sendCtrl(LogicalKeyboardKey.keyS);
      await sendCtrl(LogicalKeyboardKey.keyF);
      await sendCtrl(LogicalKeyboardKey.keyE);
      for (final LogicalKeyboardKey k in <LogicalKeyboardKey>[
        LogicalKeyboardKey.keyS, LogicalKeyboardKey.keyX, LogicalKeyboardKey.delete,
        LogicalKeyboardKey.keyI, LogicalKeyboardKey.keyO, LogicalKeyboardKey.home,
        LogicalKeyboardKey.end, LogicalKeyboardKey.keyF,
      ]) {
        await tester.sendKeyEvent(k);
      }
      await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.arrowLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.arrowRight);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
      await tester.pump();

      expect(log, equals(<String>[
        'save', 'find', 'export', 'split', 'ripple', 'ripple',
        'in', 'out', 'home', 'end', 'full', 'step:-1', 'step:1',
      ]));

      log.clear();
      await tester.tap(find.byKey(const ValueKey<String>('guard_text_field')));
      await tester.pump();
      await tester.sendKeyEvent(LogicalKeyboardKey.keyS);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyX);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyF);
      await tester.pump();
      expect(log, isEmpty);
    });

    testWidgets('StudioShortcutHintBar renders Saved/Unsaved state and help button', (WidgetTester tester) async {
      bool opened = false;
      await tester.pumpWidget(
        MaterialApp(home: Scaffold(body: StudioShortcutHintBar(isUnsaved: false, onOpenShortcuts: () => opened = true))),
      );
      expect(find.text('Saved'), findsOneWidget);
      final Finder helpBtn = find.byKey(const ValueKey<String>('studio_hint_bar_help_btn'));
      await tester.ensureVisible(helpBtn);
      await tester.tap(helpBtn);
      expect(opened, isTrue);

      await tester.pumpWidget(const MaterialApp(home: Scaffold(body: StudioShortcutHintBar(isUnsaved: true))));
      expect(find.text('Unsaved'), findsOneWidget);
    });
  });

  group('StudioMediaPickerSheet (3 Tabs)', () {
    testWidgets('CLDR Emojis (EN/HI/Hinglish), Studio SFX (54), and Custom Stickers (8) work',
        (WidgetTester tester) async {
      setViewport(tester, const Size(1280, 720));
      CldrEmojiMatch? selectedEmoji;
      StudioSfxItem? previewedSfx;
      StudioSfxItem? selectedSfx;
      StudioStickerItem? selectedSticker;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: StudioMediaPickerSheet(
              emojiRepository: _syncDiskEmojiRepo(),
              onSelectEmoji: (CldrEmojiMatch e) => selectedEmoji = e,
              onPreviewSfx: (StudioSfxItem s) => previewedSfx = s,
              onSelectSfx: (StudioSfxItem s) => selectedSfx = s,
              onSelectSticker: (StudioStickerItem st) => selectedSticker = st,
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      await tester.enterText(find.byKey(const ValueKey<String>('picker_emoji_search_field')), 'fire');
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey<String>('picker_emoji_1f525')));
      expect(selectedEmoji?.codepoint, equals('1f525'));

      await tester.tap(find.byKey(const ValueKey<String>('picker_locale_hi-Latn')));
      await tester.pumpAndSettle();
      expect(find.text('153 Languages'), findsOneWidget);

      expect(kStudioSfxCatalog.length, equals(54));
      await tester.tap(find.text('Studio SFX'));
      await tester.pumpAndSettle();
      await tester.enterText(find.byKey(const ValueKey<String>('picker_sfx_search_field')), 'whoosh_fast');
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey<String>('picker_sfx_preview_whoosh_fast')));
      await tester.tap(find.byKey(const ValueKey<String>('picker_sfx_select_whoosh_fast')));
      expect(previewedSfx?.id, equals('whoosh_fast'));
      expect(selectedSfx?.id, equals('whoosh_fast'));

      expect(kBundledStudioStickers.length, equals(8));
      await tester.tap(find.text('Stickers'));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey<String>('picker_sticker_fire_trending')));
      expect(selectedSticker?.assetPath, equals('assets/custom_stickers/fire_trending.png'));
    });
  });

  group('ExportProgressSheet States', () {
    testWidgets('running, cancelled, and done states invoke Cancel/Copy Path/Done callbacks',
        (WidgetTester tester) async {
      setViewport(tester, const Size(1280, 720));
      bool cancelled = false;
      String? copiedPath;
      bool doneClicked = false;

      await tester.pumpWidget(MaterialApp(
        home: Scaffold(
          body: ExportProgressSheet(
            snapshot: const ExportProgressSnapshot(
              progress01: 0.45, framesDone: 450, totalFrames: 1000,
              fpsSpeed: 42.5, etaSeconds: 13, outputPath: 'exports/demo_1080p.mp4',
            ),
            onCancel: () => cancelled = true,
          ),
        ),
      ));
      expect(find.text('Exporting Video'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey<String>('export_cancel_btn')));
      expect(cancelled, isTrue);

      await tester.pumpWidget(MaterialApp(
        home: Scaffold(
          body: ExportProgressSheet(
            snapshot: const ExportProgressSnapshot(
              progress01: 0.45, framesDone: 450, totalFrames: 1000,
              fpsSpeed: 0.0, etaSeconds: 0, outputPath: 'exports/demo_1080p.mp4', isCancelled: true,
            ),
            onDone: () => doneClicked = true,
          ),
        ),
      ));
      expect(find.text('Export Cancelled'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey<String>('export_done_btn')));
      expect(doneClicked, isTrue);

      doneClicked = false;
      await tester.pumpWidget(MaterialApp(
        home: Scaffold(
          body: ExportProgressSheet(
            snapshot: const ExportProgressSnapshot(
              progress01: 1.0, framesDone: 1000, totalFrames: 1000,
              fpsSpeed: 58.2, etaSeconds: 0, outputPath: 'exports/final_4k.mp4', isDone: true,
            ),
            onCopyPath: (String p) => copiedPath = p,
            onDone: () => doneClicked = true,
          ),
        ),
      ));
      expect(find.text('Export Complete'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey<String>('export_copy_path_btn')));
      await tester.pump();
      expect(copiedPath, equals('exports/final_4k.mp4'));
      expect(find.text('Copied'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey<String>('export_done_btn')));
      expect(doneClicked, isTrue);
    });
  });

  group('4-Viewport Zero-Overflow Matrix (120x240 to 3840x2160)', () {
    for (final Size vp in viewports) {
      testWidgets('zero RenderFlex overflow at ${vp.width.toInt()}x${vp.height.toInt()}', (WidgetTester tester) async {
        setViewport(tester, vp);
        await tester.pumpWidget(MaterialApp(
          home: Scaffold(
            body: Column(
              children: <Widget>[
                const StudioShortcutHintBar(isUnsaved: true),
                const SizedBox(height: 6),
                Expanded(child: StudioMediaPickerSheet(emojiRepository: _syncDiskEmojiRepo())),
              ],
            ),
          ),
        ));
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);

        await tester.pumpWidget(const MaterialApp(
          home: Scaffold(
            body: Center(
              child: ExportProgressSheet(
                snapshot: ExportProgressSnapshot(
                  progress01: 0.72, framesDone: 720, totalFrames: 1000,
                  fpsSpeed: 48.0, etaSeconds: 6, outputPath: 'exports/capstudio_master.mp4',
                ),
              ),
            ),
          ),
        ));
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);
      });
    }
  });
}
