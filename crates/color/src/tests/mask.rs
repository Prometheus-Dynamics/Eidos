use super::*;
use crate::tests::helpers::{fill_pixels, mask};
use eidos_core::LumaFrame;
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

use eidos_contour::{ContourFinder, ContourFinderArgs};

#[test]
fn rgb_range_mask_reads_rgb_channel_order() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 { r: 10, g: 90, b: 5 },
            Rgb8 {
                r: 10,
                g: 150,
                b: 5,
            },
            Rgb8 {
                r: 100,
                g: 150,
                b: 5,
            },
        ],
    );
    let mut dst = mask(3, 1, 2);

    ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 0, g: 120, b: 0 },
        max: Rgb8 {
            r: 80,
            g: 255,
            b: 80,
        },
    })
    .apply(ColorMaskArgs {
        src: &frame,
        dst: &mut dst,
    })
    .expect("mask");

    let plane = dst.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..3], &[0, 255, 0]);
    assert_eq!(&plane.data()[3..5], &[0xA5, 0xA5]);
}

#[test]
fn rgb_range_mask_reads_bgr_channel_order_without_swap_buffer() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 {
                r: 20,
                g: 140,
                b: 20,
            },
            Rgb8 {
                r: 20,
                g: 80,
                b: 20,
            },
        ],
    );
    let mut dst = mask(2, 1, 0);

    ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 0, g: 120, b: 0 },
        max: Rgb8 {
            r: 80,
            g: 255,
            b: 80,
        },
    })
    .apply(ColorMaskArgs {
        src: &frame,
        dst: &mut dst,
    })
    .expect("mask");

    let plane = dst.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..2], &[255, 0]);
}

#[test]
fn rgb_range_mask_reads_yuyv_without_unpacking_frame() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .format(FixtureFormat::Yuyv)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()
                .copy_from_slice(&[81, 90, 81, 240, 145, 54, 145, 34]);
        });
    let mut dst = mask(4, 1, 0);

    ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 150, g: 0, b: 0 },
        max: Rgb8 {
            r: 255,
            g: 90,
            b: 90,
        },
    })
    .apply(ColorMaskArgs {
        src: &frame,
        dst: &mut dst,
    })
    .expect("mask");

    let plane = dst.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..4], &[255, 255, 0, 0]);
}

#[test]
fn rgb_range_mask_reads_nv12_chroma_directly() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .format(FixtureFormat::Nv12)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("y rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[81, 81, 145, 145]);
        });
    frame
        .visible_rows_mut(1)
        .expect("uv rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[90, 240, 54, 34]);
        });
    let mut dst = mask(4, 2, 0);

    ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 150, g: 0, b: 0 },
        max: Rgb8 {
            r: 255,
            g: 90,
            b: 90,
        },
    })
    .apply(ColorMaskArgs {
        src: &frame,
        dst: &mut dst,
    })
    .expect("mask");

    let plane = dst.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..4], &[255, 255, 0, 0]);
    assert_eq!(&plane.data()[4..8], &[255, 255, 0, 0]);
}

#[test]
fn hsv_range_mask_supports_wraparound_hue() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[Rgb8 { r: 255, g: 0, b: 0 }, Rgb8 { r: 0, g: 255, b: 0 }],
    );
    let mut dst = mask(2, 1, 0);

    ColorMask::new(ColorMaskConfig::HsvRange(HsvRange {
        min_h: 350.0,
        max_h: 10.0,
        min_s: 0.8,
        max_s: 1.0,
        min_v: 0.8,
        max_v: 1.0,
    }))
    .apply(ColorMaskArgs {
        src: &frame,
        dst: &mut dst,
    })
    .expect("mask");

    let plane = dst.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..2], &[255, 0]);
}

#[test]
fn color_mask_supports_hsl_luma_alpha_roi_and_mask_gate() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 { r: 255, g: 0, b: 0 },
            Rgb8 { r: 0, g: 255, b: 0 },
            Rgb8 {
                r: 10,
                g: 10,
                b: 10,
            },
        ],
    );
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[11] = 10);

    let mut hsl = mask(3, 1, 0);
    ColorMask::new(ColorMaskConfig::HslRange(HslRange {
        min_h: 100.0,
        max_h: 140.0,
        min_s: 0.9,
        max_s: 1.0,
        min_l: 0.4,
        max_l: 0.6,
    }))
    .apply(ColorMaskArgs {
        src: &frame,
        dst: &mut hsl,
    })
    .expect("hsl");
    assert_eq!(
        hsl.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[0, 255, 0]
    );

    let mut luma = mask(3, 1, 0);
    ColorMask::new(ColorMaskConfig::LumaRange { min: 140, max: 160 })
        .apply_roi(ColorMaskRoiArgs {
            src: &frame,
            dst: &mut luma,
            roi: eidos_frame::FrameRoi {
                x: 0,
                y: 0,
                width: 2,
                height: 1,
            },
        })
        .expect("luma roi");
    assert_eq!(
        luma.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[0, 255, 0]
    );

    let mut alpha = mask(3, 1, 0);
    let mut gate = mask(3, 1, 0);
    gate.as_frame_mut()
        .visible_rows_mut(0)
        .expect("gate rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[255, 0, 255]));
    ColorMask::new(ColorMaskConfig::AlphaRange { min: 0, max: 20 })
        .apply_masked(ColorMaskMaskedArgs {
            src: &frame,
            gate: &gate,
            dst: &mut alpha,
        })
        .expect("alpha masked");
    assert_eq!(
        alpha
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[0, 0, 255]
    );
}

#[test]
fn rgb_range_mask_supports_rgba_and_preserves_source_alpha() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[Rgb8 {
            r: 10,
            g: 140,
            b: 10,
        }],
    );
    let mut dst = mask(1, 1, 0);

    ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 0, g: 120, b: 0 },
        max: Rgb8 {
            r: 80,
            g: 255,
            b: 80,
        },
    })
    .apply(ColorMaskArgs {
        src: &frame,
        dst: &mut dst,
    })
    .expect("mask");

    assert_eq!(
        frame.visible_rows(0).expect("rows").row(0).unwrap().data()[3],
        77
    );
    assert_eq!(
        dst.as_frame().planes().pop().expect("mask plane").data()[0],
        255
    );
}

#[test]
fn rgb_range_mask_rejects_luma_source() {
    let frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build()
    .expect("frame");
    let mut dst = mask(1, 1, 0);

    let err = ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 0, g: 0, b: 0 },
        max: Rgb8 {
            r: 255,
            g: 255,
            b: 255,
        },
    })
    .apply(ColorMaskArgs {
        src: &frame,
        dst: &mut dst,
    })
    .expect_err("luma source should fail");

    assert!(matches!(err, EidosError::UnsupportedFormat { .. }));
}

#[test]
fn color_to_luma_writes_luma_frame_without_touching_padding() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[Rgb8 { r: 255, g: 0, b: 0 }, Rgb8 { r: 0, g: 255, b: 0 }],
    );
    let mut dst = LumaFrame::try_from_frame(
        FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .stride_padding(2)
        .build()
        .expect("luma"),
    )
    .expect("luma wrapper");

    ColorToLuma::new()
        .apply(ColorToLumaArgs {
            src: &frame,
            dst: &mut dst,
        })
        .expect("luma conversion");

    let plane = dst.as_frame().planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..2], &[76, 149]);
    assert_eq!(&plane.data()[2..4], &[0xA5, 0xA5]);
}

#[test]
fn color_mask_output_is_accepted_by_contour_api() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 { r: 0, g: 0, b: 0 },
            Rgb8 { r: 255, g: 0, b: 0 },
            Rgb8 { r: 0, g: 0, b: 0 },
        ],
    );
    let mut dst = mask(3, 1, 0);

    ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 200, g: 0, b: 0 },
        max: Rgb8 {
            r: 255,
            g: 30,
            b: 30,
        },
    })
    .apply(ColorMaskArgs {
        src: &frame,
        dst: &mut dst,
    })
    .expect("mask");

    let contours = ContourFinder::default()
        .apply(ContourFinderArgs { mask: &dst })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 1);
    assert_eq!(contours.items[0].points.len(), 1);
}

#[test]
fn color_mask_rejects_compressed_source() {
    let frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Mjpg)
    .build()
    .expect("compressed");
    let mut dst = mask(2, 2, 0);

    let err = ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 0, g: 0, b: 0 },
        max: Rgb8 {
            r: 255,
            g: 255,
            b: 255,
        },
    })
    .apply(ColorMaskArgs {
        src: &frame,
        dst: &mut dst,
    })
    .expect_err("compressed source should fail");

    assert!(matches!(
        err,
        EidosError::UnsupportedFormat { .. } | EidosError::FrameNotReadable { .. }
    ));
}
