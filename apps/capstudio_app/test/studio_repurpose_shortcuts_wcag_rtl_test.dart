// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/exporter/broadcast_repurpose_section.dart';
import 'package:capstudio_app/features/exporter/export_progress_sheet.dart';
import 'package:capstudio_app/features/studio/beat_sync_montage_card.dart';
import 'package:capstudio_app/features/studio/studio_shortcuts.dart';
import 'package:capstudio_app/features/studio/studio_split_pane.dart';
import 'package:capstudio_app/features/studio/vfx_stabilizer_card.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

class _StubBroadcastEngine extends CapStudioEngineService {
  _StubBroadcastEngine({this.throwUnsupported = false});

  final bool throwUnsupported;
  int? lastW;
  int? lastH;
  int? lastMaxClips;
  String? lastLang;

  @override
  bool get isNativeLoaded => true;

  @override
  Map<String, Object?> planBatchRepurpose({
    int sourceWidth = 1920,
    int sourceHeight = 1080,
    int maxClips = 2,
  }) {
    if (throwUnsupported) throw UnsupportedError('Web stub');
    lastW = sourceWidth;
    lastH = sourceHeight;
    lastMaxClips = maxClips;
    return <String, Object?>{'ok': true, 'mode': 'native_ffi', 'clips': maxClips};
  }

  @override
  Map<String, Object?> encodeTtmlChapters({
    String language = 'en',
    String captionText = 'CapStudio Broadcast',
  }) {
    if (throwUnsupported) throw UnsupportedError('Web stub');
    lastLang = language;
    return <String, Object?>{'ok': true, 'mode': 'native_ffi', 'language': language};
  }
}

Widget _wrapPaperLight(Widget child, {TextDirection direction = TextDirection.ltr}) {
  final StudioPalette paper = StudioPalettes.paperLight;
  return MaterialApp(
    theme: paper.toThemeData().copyWith(
      extensions: <ThemeExtension<dynamic>>[StudioGlassTheme.fromPalette(paper)],
    ),
    home: Directionality(
      textDirection: direction,
      child: Scaffold(body: SingleChildScrollView(child: child)),
    ),
  );
}

void main() {
  group('BroadcastRepurposeSection live FFI, fallback & responsive RTL', () {
    testWidgets('wires planBatchRepurpose and encodeTtmlChapters live with chips', (WidgetTester tester) async {
      final _StubBroadcastEngine engine = _StubBroadcastEngine();
      await tester.pumpWidget(
        _wrapPaperLight(BroadcastRepurposeSection(engineService: engine, projectTitle: 'Launch Cut')),
      );

      await tester.tap(find.byKey(const ValueKey<String>('repurpose_res_4k')));
      await tester.tap(find.byKey(const ValueKey<String>('repurpose_clips_6')));
      await tester.tap(find.byKey(const ValueKey<String>('run_batch_repurpose_btn')));
      await tester.pumpAndSettle();

      expect(engine.lastW, 3840);
      expect(engine.lastH, 2160);
      expect(engine.lastMaxClips, 6);
      expect(find.textContaining('3840x2160'), findsOneWidget);
      expect(find.text('● Rust FFI'), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey<String>('ttml_lang_ar')));
      await tester.tap(find.byKey(const ValueKey<String>('run_ttml_chapters_btn')));
      await tester.pumpAndSettle();

      expect(engine.lastLang, 'ar');
      expect(find.textContaining('TTML/IMSC 1.1 (ar)'), findsOneWidget);
    });

    testWidgets('falls back gracefully on UnsupportedError and renders 120x240 PaperLight Arabic RTL without overflow',
        (WidgetTester tester) async {
      final _StubBroadcastEngine webStub = _StubBroadcastEngine(throwUnsupported: true);
      tester.view.physicalSize = const Size(120, 240);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);

      await tester.pumpWidget(
        _wrapPaperLight(
          BroadcastRepurposeSection(engineService: webStub, projectTitle: 'RTL Cut'),
          direction: TextDirection.rtl,
        ),
      );
      await tester.ensureVisible(find.byKey(const ValueKey<String>('run_batch_repurpose_btn')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey<String>('run_batch_repurpose_btn')));
      await tester.pumpAndSettle();

      await tester.ensureVisible(find.byKey(const ValueKey<String>('run_ttml_chapters_btn')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey<String>('run_ttml_chapters_btn')));
      await tester.pumpAndSettle();

      expect(find.textContaining('Offline plan'), findsOneWidget);
      expect(find.textContaining('Offline TTML'), findsOneWidget);
      expect(tester.takeException(), isNull);
    });

    testWidgets('renders cleanly at 3840x2160 4K viewport', (WidgetTester tester) async {
      tester.view.physicalSize = const Size(3840, 2160);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);

      await tester.pumpWidget(_wrapPaperLight(const BroadcastRepurposeSection()));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('broadcast_repurpose_section')), findsOneWidget);
      expect(tester.takeException(), isNull);
    });
  });

  group('Pro NLE shortcuts key-repeat guards, overlay clarity & PaperLight WCAG-AA', () {
    testWidgets('ignores KeyRepeatEvent on J/L shuttle and X delete while accepting initial key down',
        (WidgetTester tester) async {
      int shuttleForwardCalls = 0;
      int rippleDeleteCalls = 0;
      final FocusNode focusNode = FocusNode();
      addTearDown(focusNode.dispose);

      await tester.pumpWidget(
        _wrapPaperLight(
          StudioShortcutHost(
            focusNode: focusNode,
            isShortcutsOverlayOpen: false,
            onTogglePlayPause: () {},
            onShuttleReverse: () {},
            onShuttlePause: () {},
            onShuttleForward: () => shuttleForwardCalls += 1,
            onStepBackward: () {},
            onStepForward: () {},
            onUndo: () {},
            onRedo: () {},
            onZoomTimelineToFit: () {},
            onToggleShortcutsOverlay: () {},
            onDismissShortcutsOverlay: () {},
            onRippleDelete: () => rippleDeleteCalls += 1,
            child: const SizedBox(width: 200, height: 100),
          ),
        ),
      );
      focusNode.requestFocus();
      await tester.pumpAndSettle();

      await tester.sendKeyDownEvent(LogicalKeyboardKey.keyL);
      await tester.sendKeyRepeatEvent(LogicalKeyboardKey.keyL);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.keyL);
      expect(shuttleForwardCalls, 1);

      await tester.sendKeyDownEvent(LogicalKeyboardKey.keyX);
      await tester.sendKeyRepeatEvent(LogicalKeyboardKey.keyX);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.keyX);
      expect(rippleDeleteCalls, 1);
    });

    testWidgets('StudioShortcutsOverlay splits Snap and Safe Zone rows & StudioShortcutHintBar uses PaperLight ink',
        (WidgetTester tester) async {
      await tester.pumpWidget(
        _wrapPaperLight(
          Column(
            children: <Widget>[
              SizedBox(
                width: 800,
                height: 600,
                child: Stack(
                  children: <Widget>[StudioShortcutsOverlay(onClose: () {})],
                ),
              ),
              const StudioShortcutHintBar(isUnsaved: false),
            ],
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('Toggle Timeline Snap'), findsOneWidget);
      expect(find.text('Toggle Safe Zone Grid'), findsOneWidget);

      final Text savedText = tester.widget<Text>(find.text('Saved'));
      expect(savedText.style?.color?.computeLuminance(), lessThan(0.35));
      expect(tester.takeException(), isNull);
    });
  });

  group('PaperLight WCAG-AA cards, transport bar & 120x240 ExportProgressSheet', () {
    testWidgets('BeatSyncMontageCard, VfxStabilizerCard & StudioStageTransportBar use dark ink in PaperLight',
        (WidgetTester tester) async {
      await tester.pumpWidget(
        _wrapPaperLight(
          Column(
            children: <Widget>[
              const BeatSyncMontageCard(),
              const VfxStabilizerCard(),
              StudioStageTransportBar(
                isPlaying: false,
                shuttleRate: 1.0,
                curMs: 1000,
                maxMs: 5000,
                timecodeText: '00:01 / 00:05',
                canUndo: true,
                canRedo: false,
                playbackRate: 1.0,
                onTogglePlay: () {},
                onScrubMs: (_) {},
                onUndo: () {},
                onRedo: () {},
                onPlaybackRateChanged: (_) {},
                onToggleCaptionsVisible: () {},
              ),
            ],
          ),
        ),
      );
      await tester.pumpAndSettle();

      final Text beatTitle = tester.widget<Text>(find.text('Beat-Sync Auto-Cut'));
      final Text stabTitle = tester.widget<Text>(find.text('L1 Video Stabilizer'));
      final Text speedLabel = tester.widget<Text>(find.text('1.0x'));
      expect(beatTitle.style?.color?.computeLuminance(), lessThan(0.2));
      expect(stabTitle.style?.color?.computeLuminance(), lessThan(0.2));
      expect(speedLabel.style?.color?.computeLuminance(), lessThan(0.2));

      final Slider beatSlider = tester.widget<Slider>(
        find.descendant(of: find.byType(BeatSyncMontageCard), matching: find.byType(Slider)).first,
      );
      expect(beatSlider.semanticFormatterCallback, isNotNull);

      final Slider lambdaSlider = tester.widget<Slider>(
        find.descendant(of: find.byType(VfxStabilizerCard), matching: find.byType(Slider)).first,
      );
      expect(lambdaSlider.semanticFormatterCallback, isNotNull);
    });

    testWidgets('ExportProgressSheet renders at 120x240 with 100% progress without overflow',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(120, 240);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);

      const ExportProgressSnapshot snap = ExportProgressSnapshot(
        progress01: 1.0,
        framesDone: 60,
        totalFrames: 60,
        fpsSpeed: 60.0,
        etaSeconds: 0,
        outputPath: '/tmp/out.mp4',
        isDone: true,
      );

      await tester.pumpWidget(
        _wrapPaperLight(const ExportProgressSheet(snapshot: snap)),
      );
      await tester.pumpAndSettle();

      expect(find.text('100%'), findsOneWidget);
      expect(tester.takeException(), isNull);
    });
  });
}
