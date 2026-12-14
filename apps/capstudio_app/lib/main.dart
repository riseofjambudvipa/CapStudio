// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — 6-Platform Flutter Application Shell
// Module:      apps/capstudio_app/lib/main.dart
// Purpose:     Thin UI entry point enforcing budget Android ImageCache caps
//              (50 MiB / 200 entries), clamped text scaling, PopScope back
//              navigation, and zero-overflow responsive layout (120px to 4K).
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  Zero timeline business math in Dart; zero RenderFlex overflow.
// Inputs:      Viewport constraints and user interaction intents.
// Outputs:     Adaptive CapStudio studio workspace shell.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

import 'package:material_ui/material_ui.dart';

/// Maximum decoded image cache size (50 MiB) for 2-3 GB RAM budget Android.
const int kMaxImageCacheBytes = 50 << 20;

/// Maximum decoded image count for filmstrip thumbnail survival.
const int kMaxImageCacheEntries = 200;

/// Locks Flutter's [ImageCache] to budget-RAM limits (50 MiB / 200 entries).
void configureBudgetImageCache([ImageCache? cache]) {
  final ImageCache target = cache ?? PaintingBinding.instance.imageCache;
  target
    ..maximumSizeBytes = kMaxImageCacheBytes
    ..maximumSize = kMaxImageCacheEntries;
}

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  configureBudgetImageCache();
  runApp(const CapStudioApp());
}

/// Root CapStudio Material 3 application shell.
class CapStudioApp extends StatelessWidget {
  /// Creates the root CapStudio application widget.
  const CapStudioApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'CapStudio',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(
        useMaterial3: true,
        colorScheme: ColorScheme.fromSeed(
          seedColor: const Color(0xFF4F46E5),
          brightness: Brightness.dark,
        ),
      ),
      builder: (BuildContext context, Widget? child) {
        // Clamp nonlinear OS text scaling so 120x240dp screens never overflow.
        return MediaQuery.withClampedTextScaling(
          minScaleFactor: 0.85,
          maxScaleFactor: 1.35,
          child: child ?? const SizedBox.shrink(),
        );
      },
      home: const CapStudioHomeShell(),
    );
  }
}

/// Adaptive zero-overflow workspace shell from 120x240dp to 3840x2160dp.
class CapStudioHomeShell extends StatelessWidget {
  /// Creates the adaptive CapStudio workspace shell.
  const CapStudioHomeShell({super.key});

  @override
  Widget build(BuildContext context) {
    return PopScope(
      canPop: true,
      child: Scaffold(
        body: SafeArea(
          child: LayoutBuilder(
            builder: (BuildContext context, BoxConstraints constraints) {
              final bool isMicro = constraints.maxWidth < 260;
              return SingleChildScrollView(
                padding: EdgeInsets.all(isMicro ? 6 : 16),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: <Widget>[
                    Text(
                      'CapStudio',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: isMicro
                          ? Theme.of(context).textTheme.titleSmall
                          : Theme.of(context).textTheme.headlineSmall,
                    ),
                    const SizedBox(height: 8),
                    Wrap(
                      spacing: 6,
                      runSpacing: 6,
                      children: const <Widget>[
                        Chip(label: Text('Apache-2.0')),
                        Chip(label: Text('Rational64')),
                        Chip(label: Text('OpenRouter Free')),
                      ],
                    ),
                  ],
                ),
              );
            },
          ),
        ),
      ),
    );
  }
}
