// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/features/editor/presentation/widgets/panels/word_panel/time_edit_dialog.dart';

void main() {
  testWidgets('TimeEditDialog renders Scene Duration header, min/max bounds and steppers', (tester) async {
    double savedStart = 0.0;
    double savedEnd = 0.0;

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: TimeEditDialog(
            initialStart: 3.68,
            initialEnd: 4.76,
            minStart: 2.50,
            maxEnd: 6.00,
            videoDuration: 10.0,
            onSave: (s, e) {
              savedStart = s;
              savedEnd = e;
            },
          ),
        ),
      ),
    );

    // Verify Title
    expect(find.text('Scene Duration'), findsOneWidget);

    // Verify Start & End with boundary labels
    expect(find.text('Start (min 2.50)'), findsOneWidget);
    expect(find.text('End (max 6.00)'), findsOneWidget);

    // Verify formatted values in text fields
    expect(find.text('3.68'), findsOneWidget);
    expect(find.text('4.76'), findsOneWidget);

    // Verify unit suffix
    expect(find.text('s'), findsNWidgets(2));

    // Tap Save
    await tester.tap(find.text('Save'));
    await tester.pump();

    expect(savedStart, 3.68);
    expect(savedEnd, 4.76);
  });
}
