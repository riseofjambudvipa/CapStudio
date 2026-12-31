// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';

/// Shared compact action chip that scales down gracefully on micro viewports.
Widget buildProM7FitChip({
  required Key key,
  required IconData icon,
  required String label,
  required bool active,
  Color accent = StudioTokens.accentCyan,
  required VoidCallback onTap,
}) =>
    FittedBox(
      fit: BoxFit.scaleDown,
      alignment: AlignmentDirectional.centerStart,
      child: StudioGlassActionChip(
        key: key,
        icon: icon,
        label: label,
        active: active,
        accent: accent,
        onTap: onTap,
      ),
    );

/// Shared inspector section header with overflow-safe badge pill and PaperLight WCAG-AA ink.
Widget buildProM7Header(String title, String badge) => Builder(
      builder: (BuildContext context) {
        final StudioGlassTheme glass = StudioGlassTheme.of(context);
        return Wrap(
          alignment: WrapAlignment.spaceBetween,
          crossAxisAlignment: WrapCrossAlignment.center,
          spacing: 6,
          runSpacing: 4,
          children: <Widget>[
            Text(
              title,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: glass.textPrimary,
                fontSize: 12,
                fontWeight: FontWeight.w700,
              ),
            ),
            StudioBadgePill(
              label: badge,
              accent: adaptiveAccentInk(context, StudioTokens.accentCyan),
            ),
          ],
        );
      },
    );

/// Shared compact Liquid Glass slider row with PaperLight WCAG-AA contrast & slider semantics.
Widget buildProM7Slider(
  BuildContext context, {
  required String label,
  required String valueText,
  required Key key,
  required double value,
  required double min,
  required double max,
  required ValueChanged<double> onChanged,
}) {
  final StudioGlassTheme glass = StudioGlassTheme.of(context);
  final Color accentInk = adaptiveAccentInk(context, StudioTokens.accentCyan);
  return Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: <Widget>[
      Row(
        children: <Widget>[
          Expanded(
            child: Text(
              label,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: glass.textSecondary,
                fontSize: 10.5,
                fontWeight: FontWeight.w600,
              ),
            ),
          ),
          const SizedBox(width: 6),
          Text(
            valueText,
            style: TextStyle(
              color: accentInk,
              fontSize: 10.5,
              fontWeight: FontWeight.w700,
            ),
          ),
        ],
      ),
      SliderTheme(
        data: SliderTheme.of(context).copyWith(
          trackHeight: 3,
          thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 6),
          overlayShape: const RoundSliderOverlayShape(overlayRadius: 12),
          activeTrackColor: accentInk,
          inactiveTrackColor: glass.borderGlass,
          thumbColor: glass.textPrimary,
        ),
        child: Semantics(
          slider: true,
          label: label,
          value: valueText,
          child: Slider(
            key: key,
            value: value,
            min: min,
            max: max,
            semanticFormatterCallback: (_) => valueText,
            onChanged: onChanged,
          ),
        ),
      ),
    ],
  );
}

/// Shared compact switch toggle row with PaperLight WCAG-AA contrast.
Widget buildProM7Toggle({
  required String label,
  required bool value,
  required Key key,
  required ValueChanged<bool> onChanged,
}) =>
    Builder(
      builder: (BuildContext context) {
        final StudioGlassTheme glass = StudioGlassTheme.of(context);
        return Row(
          children: <Widget>[
            Expanded(
              child: Text(
                label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: glass.textSecondary,
                  fontSize: 11,
                  fontWeight: FontWeight.w600,
                ),
              ),
            ),
            Switch(
              key: key,
              value: value,
              activeThumbColor: adaptiveAccentInk(context, StudioTokens.accentCyan),
              onChanged: onChanged,
            ),
          ],
        );
      },
    );

/// Shared FFI telemetry status line with PaperLight WCAG-AA contrast.
Widget buildProM7FfiLine(Key key, String text, bool live) => Builder(
      builder: (BuildContext context) {
        final StudioGlassTheme glass = StudioGlassTheme.of(context);
        return Text(
          text,
          key: key,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(
            color: live
                ? adaptiveAccentInk(context, StudioTokens.accentMint)
                : glass.textMuted,
            fontSize: 10,
            fontWeight: FontWeight.w600,
          ),
        );
      },
    );
