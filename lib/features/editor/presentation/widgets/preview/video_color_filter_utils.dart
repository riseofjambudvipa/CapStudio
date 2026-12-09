// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';

/// Utility class for calculating real-time video color grading and adjustments.
class VideoColorFilterUtils {
  VideoColorFilterUtils._();

  /// Calculates a 4x5 ColorFilter matrix for brightness, contrast, saturation, and temperature.
  ///
  /// - [brightness]: 0.0 (dark) to 2.0 (bright), 1.0 is neutral
  /// - [contrast]: 0.0 (flat gray) to 2.0 (high contrast), 1.0 is neutral
  /// - [saturation]: 0.0 (grayscale) to 2.0 (vivid), 1.0 is neutral
  /// - [temperature]: 0.0 (cool blue) to 2.0 (warm amber), 1.0 is neutral
  static ColorFilter calculateColorFilter({
    double brightness = 1.0,
    double contrast = 1.0,
    double saturation = 1.0,
    double temperature = 1.0,
  }) {
    if (brightness == 1.0 && contrast == 1.0 && saturation == 1.0 && temperature == 1.0) {
      return const ColorFilter.mode(Colors.transparent, BlendMode.dst);
    }

    // Luminance constants (Rec. 709)
    const rw = 0.2126;
    const gw = 0.7152;
    const bw = 0.0722;

    final s = saturation.clamp(0.0, 2.0);
    final invS = 1.0 - s;

    // Saturation matrix coefficients
    final sr0 = invS * rw + s;
    final sr1 = invS * gw;
    final sr2 = invS * bw;

    final sg0 = invS * rw;
    final sg1 = invS * gw + s;
    final sg2 = invS * bw;

    final sb0 = invS * rw;
    final sb1 = invS * gw;
    final sb2 = invS * bw + s;

    // Contrast scale and offset
    final c = contrast.clamp(0.0, 2.0);
    final cOffset = 128.0 * (1.0 - c);

    // Brightness offset (-128 to +128 centered at 1.0)
    final b = brightness.clamp(0.0, 2.0);
    final bOffset = (b - 1.0) * 128.0;

    // Temperature shifts: > 1.0 adds red/yellow and reduces blue; < 1.0 adds blue and reduces red
    final t = temperature.clamp(0.0, 2.0);
    final tRedOffset = (t - 1.0) * 30.0;
    final tBlueOffset = (1.0 - t) * 30.0;

    final totalOffsetR = cOffset + bOffset + tRedOffset;
    final totalOffsetG = cOffset + bOffset;
    final totalOffsetB = cOffset + bOffset + tBlueOffset;

    return ColorFilter.matrix(<double>[
      c * sr0, c * sr1, c * sr2, 0, totalOffsetR,
      c * sg0, c * sg1, c * sg2, 0, totalOffsetG,
      c * sb0, c * sb1, c * sb2, 0, totalOffsetB,
      0,       0,       0,       1, 0,
    ]);
  }
}
