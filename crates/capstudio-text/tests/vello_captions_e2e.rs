// SPDX-License-Identifier: Apache-2.0

//! End-to-end positive and negative tests for the Vello Sparse-Strip caption & emoji rasterizer.

use capstudio_text::{
    CaptionPillStyle, CaptionWordSpan, ColorFontSupport, EmojiBitmapStrip, MAX_CAPTION_CANVAS_DIM,
    ScriptProfile, SparseStripRasterizer, TextDirection, TextError, VelloParityTarget,
};

fn sample_words() -> Vec<CaptionWordSpan> {
    vec![
        CaptionWordSpan {
            text: "Hello".into(),
            is_active: false,
            x: 24.0,
            y: 32.0,
            width: 44.0,
            height: 18.0,
        },
        CaptionWordSpan {
            text: "World".into(),
            is_active: true,
            x: 74.0,
            y: 32.0,
            width: 48.0,
            height: 18.0,
        },
    ]
}

fn solid_emoji(cp: &str, ox: u32, oy: u32, rgba: [u8; 4], is_colr_v1: bool) -> EmojiBitmapStrip {
    EmojiBitmapStrip {
        codepoint: cp.into(),
        width: 8,
        height: 8,
        offset_x: ox,
        offset_y: oy,
        is_colr_v1,
        rgba_pixels: rgba.repeat(64),
    }
}

#[test]
fn u8_f32_and_webgl2_pipelines_stay_within_one_lsb_parity() {
    let rast = SparseStripRasterizer::new(256, 128).expect("rasterizer");
    let words = sample_words();
    let style = CaptionPillStyle::default();
    let emoji = solid_emoji("1f525", 130, 34, [255, 102, 0, 220], false);

    let s_u8 = rast
        .rasterize_caption(&words, &style, std::slice::from_ref(&emoji), Some("Poppins"), VelloParityTarget::CpuU8)
        .expect("u8");
    let s_f32 = rast
        .rasterize_caption(&words, &style, std::slice::from_ref(&emoji), Some("Poppins"), VelloParityTarget::CpuF32)
        .expect("f32");
    let s_gl = rast
        .rasterize_caption(&words, &style, &[emoji], Some("Poppins"), VelloParityTarget::GpuWebGl2)
        .expect("webgl2");

    assert_eq!((s_u8.width, s_u8.height), (s_f32.width, s_f32.height));
    assert!(s_u8.active_strip_rows > 0 && s_u8.has_active_word);
    let delta = s_u8.max_channel_delta(&s_f32).expect("delta");
    assert!(delta <= 1, "u8 vs f32 exceeded 1 LSB: {delta}");
    assert_eq!(s_f32.max_channel_delta(&s_gl).expect("gl delta"), 0);
}

#[test]
fn pill_backdrop_stroke_and_active_word_render_distinct_alpha_and_color() {
    let rast = SparseStripRasterizer::new(256, 128).expect("rasterizer");
    let style = CaptionPillStyle {
        padding_x: 10.0,
        padding_y: 8.0,
        corner_radius: 10.0,
        fill_rgba: [20, 30, 50, 220],
        stroke_width: 3.0,
        stroke_rgba: [255, 0, 128, 255],
        active_word_rgba: [255, 220, 0, 240],
        text_rgba: [255, 255, 255, 255],
    };
    let strip = rast
        .rasterize_caption(&sample_words(), &style, &[], None, VelloParityTarget::CpuU8)
        .expect("styled pill");

    assert_eq!(strip.pixel_at(0, 0).expect("corner")[3], 0);
    let stroke_px = strip.pixel_at(strip.width / 2, 1).expect("stroke");
    assert!(stroke_px[3] > 200 && stroke_px[0] > 200 && stroke_px[2] > 90);
    let has_yellow = strip
        .rgba_pixels
        .as_chunks::<4>().0.iter()
        .any(|px| px[0] > 200 && px[1] > 180 && px[2] < 80 && px[3] > 200);
    assert!(has_yellow, "expected active-word yellow highlight pixels");
}

#[test]
fn devanagari_and_rtl_arabic_preserve_shaping_metadata_and_rtl_layout() {
    let rast = SparseStripRasterizer::new(320, 128).expect("rasterizer");
    let style = CaptionPillStyle::default();

    let hindi = rast
        .rasterize_caption(
            &[CaptionWordSpan {
                text: "नमस्ते".into(),
                is_active: true,
                x: 20.0,
                y: 24.0,
                width: 72.0,
                height: 22.0,
            }],
            &style,
            &[],
            Some("Poppins"),
            VelloParityTarget::CpuF32,
        )
        .expect("Devanagari");
    assert_eq!(hindi.run_contract.script, ScriptProfile::Devanagari);
    assert_eq!(hindi.run_contract.direction, TextDirection::Ltr);
    assert!(hindi.run_contract.requires_complex_shaping);
    assert_eq!(hindi.run_contract.color_font_preference, ColorFontSupport::ColrV1);
    assert!(hindi.run_contract.fallback_families.iter().any(|f| f == "Noto Sans Devanagari"));

    let arabic = rast
        .rasterize_caption(
            &[
                CaptionWordSpan {
                    text: "مرحبا".into(),
                    is_active: true,
                    x: 20.0,
                    y: 24.0,
                    width: 56.0,
                    height: 22.0,
                },
                CaptionWordSpan {
                    text: "بالعالم".into(),
                    is_active: false,
                    x: 84.0,
                    y: 24.0,
                    width: 64.0,
                    height: 22.0,
                },
            ],
            &style,
            &[],
            None,
            VelloParityTarget::CpuF32,
        )
        .expect("Arabic RTL");
    assert_eq!(arabic.run_contract.script, ScriptProfile::Arabic);
    assert_eq!(arabic.run_contract.direction, TextDirection::Rtl);
    assert!(arabic.run_contract.requires_complex_shaping);

    let (mut right_y, mut left_y) = (0_usize, 0_usize);
    for y in 0..arabic.height {
        for x in 0..arabic.width {
            let px = arabic.pixel_at(x, y).expect("px");
            if px[0] > 200 && px[1] > 170 && px[2] < 80 && px[3] > 200 {
                if x >= arabic.width / 2 { right_y += 1; } else { left_y += 1; }
            }
        }
    }
    assert!(right_y > left_y, "RTL active first word must mirror right: {right_y} <= {left_y}");
}

#[test]
fn png_and_colr_v1_emojis_composite_into_caption_strip() {
    let rast = SparseStripRasterizer::new(256, 128).expect("rasterizer");
    let png = solid_emoji("1f525", 136, 36, [0, 240, 120, 255], false);
    let colr = solid_emoji("1f680", 148, 36, [40, 140, 255, 255], true);
    let strip = rast
        .rasterize_caption(&sample_words(), &CaptionPillStyle::default(), &[png, colr], None, VelloParityTarget::CpuU8)
        .expect("emojis");

    assert_eq!(strip.pixel_at(138 - strip.strip_x, 38 - strip.strip_y), Some([0, 240, 120, 255]));
    assert_eq!(strip.pixel_at(150 - strip.strip_x, 38 - strip.strip_y), Some([40, 140, 255, 255]));
}

#[test]
fn invalid_dimensions_nan_zero_stroke_and_bad_emoji_buffers_fail_closed() {
    assert!(matches!(SparseStripRasterizer::new(0, 100), Err(TextError::InvalidArgument(_))));
    assert!(matches!(SparseStripRasterizer::new(100, 0), Err(TextError::InvalidArgument(_))));
    assert!(matches!(
        SparseStripRasterizer::new(MAX_CAPTION_CANVAS_DIM + 1, 100),
        Err(TextError::InvalidArgument(_))
    ));

    let rast = SparseStripRasterizer::new(256, 128).expect("valid");
    let words = sample_words();

    let zero_stroke = CaptionPillStyle { stroke_width: 0.0, ..CaptionPillStyle::default() };
    assert!(matches!(
        rast.rasterize_caption(&words, &zero_stroke, &[], None, VelloParityTarget::CpuU8),
        Err(TextError::InvalidArgument(_))
    ));

    let nan_radius = CaptionPillStyle { corner_radius: f64::NAN, ..CaptionPillStyle::default() };
    assert!(matches!(
        rast.rasterize_caption(&words, &nan_radius, &[], None, VelloParityTarget::CpuF32),
        Err(TextError::InvalidArgument(_))
    ));

    let bad_word = vec![CaptionWordSpan {
        text: "Bad".into(),
        is_active: false,
        x: 10.0,
        y: 10.0,
        width: f64::NAN,
        height: 16.0,
    }];
    assert!(matches!(
        rast.rasterize_caption(&bad_word, &CaptionPillStyle::default(), &[], None, VelloParityTarget::CpuU8),
        Err(TextError::InvalidArgument(_))
    ));

    let bad_emoji = EmojiBitmapStrip {
        codepoint: "1f525".into(),
        width: 8,
        height: 8,
        offset_x: 10,
        offset_y: 10,
        is_colr_v1: false,
        rgba_pixels: vec![255; 12],
    };
    assert!(matches!(
        rast.rasterize_caption(&words, &CaptionPillStyle::default(), &[bad_emoji], None, VelloParityTarget::CpuU8),
        Err(TextError::InvalidArgument(_))
    ));
}
