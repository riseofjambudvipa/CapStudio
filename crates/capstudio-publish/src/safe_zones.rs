// SPDX-License-Identifier: Apache-2.0

//! Platform safe-zone overlay masks for YouTube, Instagram Reels, and TikTok.

use serde::{Deserialize, Serialize};

use crate::error::{PublishError, PublishResult};

/// Target social/video publishing surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PublishPlatform {
    YouTubeLongForm,
    YouTubeShorts,
    InstagramReels,
    TikTok,
}

impl PublishPlatform {
    /// Returns a stable identifier for diagnostics and validation errors.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::YouTubeLongForm => "youtube_long_form",
            Self::YouTubeShorts => "youtube_shorts",
            Self::InstagramReels => "instagram_reels",
            Self::TikTok => "tiktok",
        }
    }
}

/// Normalized rectangle in `[0.0, 1.0]` canvas coordinates (origin top-left).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NormalizedRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Concrete pixel-space rectangle on a target video canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PixelRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl NormalizedRect {
    /// Creates a validated normalized rectangle inside `[0.0, 1.0]`.
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> PublishResult<Self> {
        if !x.is_finite() || !y.is_finite() || !width.is_finite() || !height.is_finite() {
            return Err(PublishError::InvalidOverlayRect {
                reason: "coordinates must be finite",
            });
        }
        if x < 0.0 || y < 0.0 || width <= 0.0 || height <= 0.0 || x + width > 1.0001 || y + height > 1.0001 {
            return Err(PublishError::InvalidOverlayRect {
                reason: "rectangle must lie within [0.0, 1.0] with positive width/height",
            });
        }
        Ok(Self {
            x,
            y,
            width,
            height,
        })
    }

    /// Converts the normalized rectangle into pixel coordinates for `(canvas_w, canvas_h)`.
    pub fn to_pixel_rect(&self, canvas_width: u32, canvas_height: u32) -> PublishResult<PixelRect> {
        if canvas_width == 0 || canvas_height == 0 {
            return Err(PublishError::InvalidCanvasDimensions {
                width: canvas_width,
                height: canvas_height,
            });
        }
        let x = (self.x * canvas_width as f32).round() as u32;
        let y = (self.y * canvas_height as f32).round() as u32;
        let width = (self.width * canvas_width as f32).round() as u32;
        let height = (self.height * canvas_height as f32).round() as u32;
        Ok(PixelRect {
            x,
            y,
            width,
            height,
        })
    }
}

/// Safe-zone bounding box free of platform chrome (like/comment rails, captions, search bars).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SafeZoneMask {
    pub platform: PublishPlatform,
    pub safe_area: NormalizedRect,
}

impl SafeZoneMask {
    /// Returns the empirically calibrated UI safe-zone mask for `platform`.
    #[must_use]
    pub const fn for_platform(platform: PublishPlatform) -> Self {
        let safe_area = match platform {
            // 16:9 desktop/TV/mobile player: avoid top title fade & bottom scrubber bar.
            PublishPlatform::YouTubeLongForm => NormalizedRect {
                x: 0.05,
                y: 0.08,
                width: 0.90,
                height: 0.78,
            },
            // 9:16 YouTube Shorts: avoid top search/camera icons, right action rail, bottom channel/title.
            PublishPlatform::YouTubeShorts => NormalizedRect {
                x: 0.06,
                y: 0.14,
                width: 0.76,
                height: 0.62,
            },
            // 9:16 Instagram Reels: avoid top camera bar, right buttons, bottom caption & audio ticker.
            PublishPlatform::InstagramReels => NormalizedRect {
                x: 0.06,
                y: 0.13,
                width: 0.78,
                height: 0.64,
            },
            // 9:16 TikTok: avoid top For You tabs, right engagement stack, bottom description + sound.
            PublishPlatform::TikTok => NormalizedRect {
                x: 0.06,
                y: 0.12,
                width: 0.75,
                height: 0.60,
            },
        };
        Self {
            platform,
            safe_area,
        }
    }

    /// Returns `true` if `overlay` fits completely inside the platform's unobstructed safe area.
    #[must_use]
    pub fn contains_overlay(&self, overlay: NormalizedRect) -> bool {
        let s = self.safe_area;
        overlay.x >= s.x - 1e-5
            && overlay.y >= s.y - 1e-5
            && overlay.x + overlay.width <= s.x + s.width + 1e-5
            && overlay.y + overlay.height <= s.y + s.height + 1e-5
    }
}
