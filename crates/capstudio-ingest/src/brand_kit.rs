// SPDX-License-Identifier: Apache-2.0

//! Oklab Brand-Kit palette generator with mandatory WCAG 2.x contrast verification.

use serde::{Deserialize, Serialize};

use crate::error::{IngestError, IngestResult};

/// 8-bit sRGB color triplet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SrgbColor {
    /// Red channel (`0..=255`).
    pub r: u8,
    /// Green channel (`0..=255`).
    pub g: u8,
    /// Blue channel (`0..=255`).
    pub b: u8,
}

impl SrgbColor {
    /// Parses a `#RRGGBB` or `RRGGBB` hex string into an [`SrgbColor`].
    pub fn from_hex(hex: &str) -> IngestResult<Self> {
        let trimmed = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
        if trimmed.len() != 6 || !trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(IngestError::InvalidArgument(format!(
                "invalid hex color `{hex}` (expected #RRGGBB)"
            )));
        }
        let r = u8::from_str_radix(&trimmed[0..2], 16)
            .map_err(|err| IngestError::InvalidArgument(err.to_string()))?;
        let g = u8::from_str_radix(&trimmed[2..4], 16)
            .map_err(|err| IngestError::InvalidArgument(err.to_string()))?;
        let b = u8::from_str_radix(&trimmed[4..6], 16)
            .map_err(|err| IngestError::InvalidArgument(err.to_string()))?;
        Ok(Self { r, g, b })
    }

    /// Formats the color as an uppercase `#RRGGBB` string.
    #[must_use]
    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}

/// WCAG 2.x conformance thresholds for caption & Brand-Kit readability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WcagLevel {
    /// WCAG AA large text / graphical UI (`>= 3.0:1`).
    AaLarge,
    /// WCAG AA normal body & caption text (`>= 4.5:1`).
    AaNormal,
    /// WCAG AAA enhanced caption readability (`>= 7.0:1`).
    AaaNormal,
}

impl WcagLevel {
    /// Minimum contrast ratio mandated by this WCAG level.
    #[must_use]
    pub const fn min_ratio(self) -> f64 {
        match self {
            Self::AaLarge => 3.0,
            Self::AaNormal => 4.5,
            Self::AaaNormal => 7.0,
        }
    }
}

/// Accessible Oklab-derived Brand-Kit palette with verified contrast ratios.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrandKitPalette {
    /// Primary brand anchor color.
    pub primary: SrgbColor,
    /// Harmonious background surface derived in Oklab space.
    pub surface: SrgbColor,
    /// High-contrast foreground text color paired with `surface`.
    pub on_surface: SrgbColor,
    /// Accent highlight derived from `primary` in Oklab space.
    pub accent: SrgbColor,
    /// High-contrast foreground text color paired with `accent`.
    pub on_accent: SrgbColor,
    /// Verified WCAG 2.x contrast ratio of `on_surface` over `surface`.
    pub surface_contrast: f64,
    /// Verified WCAG 2.x contrast ratio of `on_accent` over `accent`.
    pub accent_contrast: f64,
}

/// Computes WCAG 2.1 relative luminance in `[0.0, 1.0]` for an sRGB color.
#[must_use]
pub fn relative_luminance(color: SrgbColor) -> f64 {
    let r = srgb_channel_to_linear(color.r);
    let g = srgb_channel_to_linear(color.g);
    let b = srgb_channel_to_linear(color.b);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Computes the WCAG 2.x contrast ratio (`1.0..=21.0`) between `fg` and `bg`.
#[must_use]
pub fn wcag_contrast_ratio(fg: SrgbColor, bg: SrgbColor) -> f64 {
    let l1 = relative_luminance(fg);
    let l2 = relative_luminance(bg);
    let (lighter, darker) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (lighter + 0.05) / (darker + 0.05)
}

/// Verifies that `(fg, bg)` satisfies `level`, returning the exact contrast ratio or an error.
pub fn verify_wcag_contrast(fg: SrgbColor, bg: SrgbColor, level: WcagLevel) -> IngestResult<f64> {
    let actual = wcag_contrast_ratio(fg, bg);
    let required = level.min_ratio();
    if actual + 1e-6 < required {
        return Err(IngestError::InsufficientContrast { actual, required });
    }
    Ok(actual)
}

/// Generates an Oklab-harmonized Brand-Kit palette guaranteed to pass WCAG AA (`>= 4.5:1`).
pub fn generate_accessible_brand_kit(
    primary_hex: &str,
    dark_mode: bool,
) -> IngestResult<BrandKitPalette> {
    let primary = SrgbColor::from_hex(primary_hex)?;
    let [l, a, b] = srgb_to_oklab(primary);

    let surface_lab = if dark_mode {
        [0.19, a * 0.18, b * 0.18]
    } else {
        [0.97, a * 0.12, b * 0.12]
    };
    let accent_lab = if dark_mode {
        [l.clamp(0.68, 0.84), a * 1.1, b * 1.1]
    } else {
        [l.clamp(0.38, 0.54), a * 1.05, b * 1.05]
    };

    let surface = oklab_to_srgb(surface_lab);
    let accent = oklab_to_srgb(accent_lab);

    let on_surface = pick_highest_contrast_ink(surface);
    let on_accent = pick_highest_contrast_ink(accent);

    let surface_contrast = verify_wcag_contrast(on_surface, surface, WcagLevel::AaNormal)?;
    let accent_contrast = verify_wcag_contrast(on_accent, accent, WcagLevel::AaNormal)?;

    Ok(BrandKitPalette {
        primary,
        surface,
        on_surface,
        accent,
        on_accent,
        surface_contrast,
        accent_contrast,
    })
}

fn pick_highest_contrast_ink(bg: SrgbColor) -> SrgbColor {
    let dark_ink = SrgbColor {
        r: 15,
        g: 17,
        b: 23,
    };
    let light_ink = SrgbColor {
        r: 248,
        g: 250,
        b: 252,
    };
    if wcag_contrast_ratio(light_ink, bg) >= wcag_contrast_ratio(dark_ink, bg) {
        light_ink
    } else {
        dark_ink
    }
}

fn srgb_channel_to_linear(channel: u8) -> f64 {
    let c = f64::from(channel) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_channel_to_srgb(c: f64) -> u8 {
    let clamped = c.clamp(0.0, 1.0);
    let encoded = if clamped <= 0.003_130_8 {
        12.92 * clamped
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    };
    (encoded.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn srgb_to_oklab(color: SrgbColor) -> [f64; 3] {
    let r = srgb_channel_to_linear(color.r);
    let g = srgb_channel_to_linear(color.g);
    let b = srgb_channel_to_linear(color.b);

    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).max(0.0).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).max(0.0).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).max(0.0).cbrt();

    [
        0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s,
    ]
}

fn oklab_to_srgb(lab: [f64; 3]) -> SrgbColor {
    let l_ = lab[0] + 0.396_337_777_4 * lab[1] + 0.215_803_757_3 * lab[2];
    let m_ = lab[0] - 0.105_561_345_8 * lab[1] - 0.063_854_172_8 * lab[2];
    let s_ = lab[0] - 0.089_484_177_5 * lab[1] - 1.291_485_548_0 * lab[2];

    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;

    let r = 4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s;
    let g = -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s;
    let b = -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701_0 * s;

    SrgbColor {
        r: linear_channel_to_srgb(r),
        g: linear_channel_to_srgb(g),
        b: linear_channel_to_srgb(b),
    }
}
