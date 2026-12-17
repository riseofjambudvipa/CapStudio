// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Live Rust AI Semantic Emoji & Permissive TTS Viseme FFI Tests
// Module:      apps/capstudio_app/test/ai_emoji_tts_live_ffi_test.dart
// Purpose:     Verifies live libcapstudio_bridge.so `capstudio_semantic_emoji_json`
//              and `capstudio_tts_viseme_json` wiring in AiEmojiTtsFfiBridge and
//              AiEmojiTtsPanel / WordPanelScreen (positive, negative Zero-GPL
//              rejection, uninitialized fallback, widget E2E, and 3-viewport
//              zero-overflow matrix).
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/editor/word_panel/ai_emoji_tts_ffi_bridge.dart';
import 'package:capstudio_app/features/editor/word_panel/ai_emoji_tts_panel.dart';
import 'package:capstudio_app/features/editor/word_panel/word_panel_screen.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

CapStudioEngineService _initLiveEngine() {
  final CapStudioEngineService engine = CapStudioEngineService();
  final bool loaded = engine.initialize();
  expect(loaded, isTrue, reason: 'libcapstudio_bridge.so must load cleanly');
  return engine;
}

void main() {
  test(
    'AiEmojiTtsFfiBridge runs live Rust semanticEmoji & ttsViseme (positive, negative GPL, fallback)',
    () {
      final CapStudioEngineService engine = _initLiveEngine();
      addTearDown(engine.dispose);

      // Positive: Hinglish idiom + semantic emoji live FFI
      final SemanticEmojiFfiResult emojiRes =
          AiEmojiTtsFfiBridge.matchCaptionEmoji(
        engine,
        caption: 'Bhai paisa vasool viral video',
        limit: 4,
      );
      expect(emojiRes.usedLiveFfi, isTrue);
      expect(emojiRes.hits, isNotEmpty);
      expect(emojiRes.statusLabel, contains('Rust FFI'));
      expect(emojiRes.hits.first.emoji, isNotEmpty);

      // Negative: blank caption rejected fail-closed
      final SemanticEmojiFfiResult emptyEmoji =
          AiEmojiTtsFfiBridge.matchCaptionEmoji(engine, caption: '   ');
      expect(emptyEmoji.usedLiveFfi, isFalse);
      expect(emptyEmoji.hits, isEmpty);

      // Positive: Permissive Hinglish G2P + 60fps viseme live FFI
      final TtsVisemeFfiResult ttsRes = AiEmojiTtsFfiBridge.generateTtsVisemes(
        engine,
        text: 'Bhai mast video hai',
        language: 'hinglish',
        totalDurationMs: 1500,
      );
      expect(ttsRes.usedLiveFfi, isTrue);
      expect(ttsRes.rejected, isFalse);
      expect(ttsRes.ttsRamCapMib, lessThanOrEqualTo(150));
      expect(ttsRes.phonemeCount, greaterThan(0));
      expect(ttsRes.visemeFrameCount, 90);
      expect(ttsRes.visemes, isNotEmpty);
      expect(ttsRes.statusLabel, contains('Rust FFI'));

      // Negative: Banned GPL backend (espeak-ng) rejected fail-closed by Rust
      final TtsVisemeFfiResult bannedGpl =
          AiEmojiTtsFfiBridge.generateTtsVisemes(
        engine,
        text: 'Hello CapStudio',
        language: 'en',
        totalDurationMs: 1000,
        backendId: 'espeak-ng',
      );
      expect(bannedGpl.rejected, isTrue);
      expect(bannedGpl.visemeFrameCount, 0);
      expect(bannedGpl.statusLabel, contains('Zero-GPL'));

      // Negative: Uninitialized engine falls back deterministically
      final CapStudioEngineService offlineEngine = CapStudioEngineService();
      addTearDown(offlineEngine.dispose);
      final SemanticEmojiFfiResult offlineEmoji =
          AiEmojiTtsFfiBridge.matchCaptionEmoji(
        offlineEngine,
        caption: 'fire rocket launch',
      );
      expect(offlineEmoji.usedLiveFfi, isFalse);
      expect(offlineEmoji.hits, isNotEmpty);

      final TtsVisemeFfiResult offlineTts =
          AiEmojiTtsFfiBridge.generateTtsVisemes(
        offlineEngine,
        text: 'Hello world',
        language: 'en',
        totalDurationMs: 1000,
      );
      expect(offlineTts.usedLiveFfi, isFalse);
      expect(offlineTts.visemeFrameCount, 60);
    },
  );

  testWidgets(
    'WordPanelScreen wires live AiEmojiTtsPanel (Auto-Attach Emojis & 60fps Visemes)',
    (WidgetTester tester) async {
      final CapStudioEngineService engine = _initLiveEngine();
      final EditorStudioController controller = EditorStudioController();
      addTearDown(() {
        controller.dispose();
        engine.dispose();
      });

      tester.view.physicalSize = const Size(480, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: WordPanelScreen(
              controller: controller,
              engineService: engine,
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      // Switch to Emoji & TTS section
      final Finder sectionChip = find.byKey(
        const ValueKey<String>('word_panel_section_ai_emoji_tts'),
      );
      expect(sectionChip, findsOneWidget);
      await tester.ensureVisible(sectionChip);
      await tester.tap(sectionChip);
      await tester.pumpAndSettle();

      expect(find.byType(AiEmojiTtsPanel), findsOneWidget);
      expect(find.text('Rust FFI'), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('ai_emoji_ffi_status')),
          findsOneWidget);
      expect(find.byKey(const ValueKey<String>('tts_viseme_status')),
          findsOneWidget);

      // Tap Auto-Attach Emojis and verify controller words updated
      await tester.tap(
        find.byKey(const ValueKey<String>('ai_emoji_auto_attach_btn')),
      );
      await tester.pumpAndSettle();
      expect(
        find.byKey(const ValueKey<String>('ai_emoji_attach_status')),
        findsOneWidget,
      );
      expect(
        controller.words.any((CaptionWord w) => w.emoji.isNotEmpty),
        isTrue,
      );

      // Switch TTS language to EN and 3.0s duration and re-run visemes
      await tester.tap(find.byKey(const ValueKey<String>('tts_lang_en')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey<String>('tts_dur_3000')));
      await tester.pumpAndSettle();
      expect(
        find.textContaining('180 frames @60fps'),
        findsOneWidget,
      );
      expect(tester.takeException(), isNull);
    },
  );

  for (final Size viewport in const <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1920, 1080),
  ]) {
    testWidgets(
      'AiEmojiTtsPanel with live Rust FFI has zero overflow at ${viewport.width.toInt()}x${viewport.height.toInt()}',
      (WidgetTester tester) async {
        final CapStudioEngineService engine = _initLiveEngine();
        final EditorStudioController controller = EditorStudioController();
        addTearDown(() {
          controller.dispose();
          engine.dispose();
        });

        tester.view.physicalSize = viewport;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: SingleChildScrollView(
                child: AiEmojiTtsPanel(
                  controller: controller,
                  engineService: engine,
                  isMicro: viewport.width < 260,
                ),
              ),
            ),
          ),
        );
        await tester.pumpAndSettle();

        expect(find.byKey(const ValueKey<String>('ai_emoji_ffi_badge')),
            findsOneWidget);
        expect(find.byKey(const ValueKey<String>('tts_viseme_status')),
            findsOneWidget);
        expect(tester.takeException(), isNull);
      },
    );
  }
}
