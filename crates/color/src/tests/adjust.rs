use super::*;
use crate::tests::helpers::fill_pixels;
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

#[test]
fn color_adjust_mutates_rgb_in_place_without_touching_padding() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .stride_padding(2)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 {
                r: 100,
                g: 120,
                b: 140,
            },
            Rgb8 {
                r: 200,
                g: 210,
                b: 220,
            },
        ],
    );

    ColorAdjust::new(ColorAdjustConfig {
        brightness: 10.0,
        contrast: 1.0,
        saturation: 1.0,
        hue_degrees: 0.0,
    })
    .apply(ColorAdjustArgs { frame: &mut frame })
    .expect("adjust");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..6], &[110, 130, 150, 210, 220, 230]);
    assert_eq!(&plane.data()[6..8], &[0xA5, 0xA5]);
}

#[test]
fn color_adjust_handles_bgr_order_and_preserves_alpha() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Bgra)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[Rgb8 {
            r: 100,
            g: 128,
            b: 156,
        }],
    );

    ColorAdjust::new(ColorAdjustConfig {
        brightness: 0.0,
        contrast: 2.0,
        saturation: 1.0,
        hue_degrees: 0.0,
    })
    .apply(ColorAdjustArgs { frame: &mut frame })
    .expect("adjust");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..4], &[184, 128, 72, 77]);
}

#[test]
fn color_adjust_applies_hue_and_saturation_in_place() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 { r: 255, g: 0, b: 0 },
            Rgb8 {
                r: 160,
                g: 80,
                b: 80,
            },
        ],
    );

    ColorAdjust::new(ColorAdjustConfig {
        brightness: 0.0,
        contrast: 1.0,
        saturation: 0.5,
        hue_degrees: 120.0,
    })
    .apply(ColorAdjustArgs { frame: &mut frame })
    .expect("adjust");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[128, 255, 128]);
    assert_eq!(&plane.data()[3..6], &[120, 160, 120]);
}

#[test]
fn color_adjust_rejects_luma_frame() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build()
    .expect("frame");

    let err = ColorAdjust::new(ColorAdjustConfig::default())
        .apply(ColorAdjustArgs { frame: &mut frame })
        .expect_err("luma source should fail");

    assert!(matches!(err, EidosError::UnsupportedFormat { .. }));
}

#[test]
fn color_adjust_rejects_read_only_frame() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .read_only()
    .build()
    .expect("frame");

    let err = ColorAdjust::new(ColorAdjustConfig::default())
        .apply(ColorAdjustArgs { frame: &mut frame })
        .expect_err("read-only source should fail");

    assert!(matches!(err, EidosError::FrameNotWritable { .. }));
}

#[test]
fn channel_swap_copies_rgb_to_bgr_order_without_touching_padding() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("src");
    fill_pixels(
        &mut src,
        &[Rgb8 { r: 1, g: 2, b: 3 }, Rgb8 { r: 4, g: 5, b: 6 }],
    );
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .stride_padding(2)
    .build()
    .expect("dst");

    ChannelSwap::new()
        .apply(ColorConvertArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("channel swap");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..6], &[3, 2, 1, 6, 5, 4]);
    assert_eq!(&plane.data()[6..8], &[0xA5, 0xA5]);
}

#[test]
fn in_place_channel_swap_and_alpha_helpers_mutate_supported_layouts() {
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
            r: 100,
            g: 150,
            b: 200,
        }],
    );

    InPlaceChannelSwap::new()
        .apply(ColorAdjustArgs { frame: &mut frame })
        .expect("swap");
    assert_eq!(
        &frame.planes().pop().expect("swapped plane").data()[0..4],
        &[200, 150, 100, 77]
    );

    AlphaPremultiply::new()
        .apply(ColorAdjustArgs { frame: &mut frame })
        .expect("premultiply");
    assert_eq!(
        &frame.planes().pop().expect("premul plane").data()[0..4],
        &[60, 45, 30, 77]
    );

    AlphaUnpremultiply::new()
        .apply(ColorAdjustArgs { frame: &mut frame })
        .expect("unpremultiply");
    assert_eq!(
        &frame.planes().pop().expect("unpremul plane").data()[0..4],
        &[199, 149, 99, 77]
    );
}

#[test]
fn rgb_to_hsv_converts_packed_frame_and_preserves_alpha() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("src");
    fill_pixels(
        &mut src,
        &[Rgb8 { r: 255, g: 0, b: 0 }, Rgb8 { r: 0, g: 0, b: 255 }],
    );
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("dst");

    RgbToHsvFrame::new()
        .apply(ColorConvertArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("rgb to hsv");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..4], &[0, 255, 255, 77]);
    assert_eq!(&plane.data()[4..8], &[170, 255, 255, 77]);
}

#[test]
fn rgb_to_hsv_adds_opaque_alpha_for_rgb_to_rgba_output() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("src");
    fill_pixels(
        &mut src,
        &[Rgb8 { r: 255, g: 0, b: 0 }, Rgb8 { r: 0, g: 255, b: 0 }],
    );
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("dst");

    RgbToHsvFrame::new()
        .apply(ColorConvertArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("rgb to hsv");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..4], &[0, 255, 255, 255]);
    assert_eq!(&plane.data()[4..8], &[85, 255, 255, 255]);
}

#[test]
fn rgb_to_hsv_drops_alpha_for_rgba_to_rgb_output() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("src");
    fill_pixels(
        &mut src,
        &[Rgb8 { r: 255, g: 0, b: 0 }, Rgb8 { r: 0, g: 0, b: 255 }],
    );
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("dst");

    RgbToHsvFrame::new()
        .apply(ColorConvertArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("rgb to hsv");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[0, 255, 255]);
    assert_eq!(&plane.data()[3..6], &[170, 255, 255]);
}

#[test]
fn hsv_to_rgb_converts_encoded_hsv_frame() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()[0..3].copy_from_slice(&[0, 255, 255]);
            row.data()[3..6].copy_from_slice(&[85, 255, 255]);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("dst");

    HsvToRgbFrame::new()
        .apply(ColorConvertArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("hsv to rgb");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[255, 0, 0]);
    assert_eq!(&plane.data()[3..6], &[0, 255, 0]);
}

#[test]
fn rgb_to_ycbcr_converts_packed_frame_and_preserves_alpha() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("src");
    fill_pixels(
        &mut src,
        &[
            Rgb8 { r: 255, g: 0, b: 0 },
            Rgb8 {
                r: 128,
                g: 128,
                b: 128,
            },
        ],
    );
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("dst");

    RgbToYcbcrFrame::new()
        .apply(ColorConvertArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("rgb to ycbcr");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..4], &[76, 85, 255, 77]);
    assert_eq!(&plane.data()[4..8], &[128, 128, 128, 77]);
}

#[test]
fn ycbcr_to_rgb_converts_packed_frame() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()[0..3].copy_from_slice(&[76, 85, 255]);
            row.data()[3..6].copy_from_slice(&[128, 128, 128]);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("dst");

    YcbcrToRgbFrame::new()
        .apply(ColorConvertArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("ycbcr to rgb");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[254, 0, 0]);
    assert_eq!(&plane.data()[3..6], &[128, 128, 128]);
}

#[test]
fn color_histogram_counts_logical_channels() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 {
                r: 10,
                g: 20,
                b: 30,
            },
            Rgb8 {
                r: 10,
                g: 25,
                b: 30,
            },
            Rgb8 {
                r: 40,
                g: 25,
                b: 30,
            },
        ],
    );

    let histogram = ColorHistogram::new()
        .calculate(ColorHistogramArgs { src: &frame })
        .expect("histogram");

    assert_eq!(histogram.channel_count, 3);
    assert_eq!(histogram.channels[0][10], 2);
    assert_eq!(histogram.channels[0][40], 1);
    assert_eq!(histogram.channels[1][20], 1);
    assert_eq!(histogram.channels[1][25], 2);
    assert_eq!(histogram.channels[2][30], 3);
}

#[test]
fn color_stats_reports_mean_stddev_min_max() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 {
                r: 10,
                g: 20,
                b: 30,
            },
            Rgb8 {
                r: 30,
                g: 60,
                b: 90,
            },
        ],
    );

    let stats = ColorStats::new()
        .calculate(ColorStatsArgs { src: &frame })
        .expect("stats");

    assert_eq!(stats.channel_count, 4);
    assert_eq!(stats.count, 2);
    assert_eq!(stats.min, [10, 20, 30, 77]);
    assert_eq!(stats.max, [30, 60, 90, 77]);
    assert_eq!(stats.mean[0], 20.0);
    assert_eq!(stats.mean[1], 40.0);
    assert_eq!(stats.mean[2], 60.0);
    assert_eq!(stats.mean[3], 77.0);
    assert_eq!(stats.stddev[0], 10.0);
    assert_eq!(stats.stddev[1], 20.0);
    assert_eq!(stats.stddev[2], 30.0);
    assert_eq!(stats.stddev[3], 0.0);
}

#[test]
fn color_boundary_policies_are_queryable() {
    assert_eq!(
        BayerColorPolicy::current(),
        [
            BayerColorPolicy::DemosaicBelongsInColor,
            BayerColorPolicy::BayerToLumaBelongsInColor
        ]
    );
    assert_eq!(
        HighBitDepthColorPolicy::current(),
        [
            HighBitDepthColorPolicy::PreservePrecisionAtBoundaries,
            HighBitDepthColorPolicy::ExplicitDownconvertRequired
        ]
    );
    assert_eq!(
        LabConversionPolicy::rgb_to_lab(),
        LabConversionPolicy::AcceptedInColor
    );
    assert_eq!(
        LabConversionPolicy::lab_to_rgb(),
        LabConversionPolicy::AcceptedInColor
    );
    assert_eq!(
        LumaCoefficientPolicy::current(),
        LumaCoefficientPolicy::Rec601Integer
    );
    assert!(ColorAdjustmentBoundaries::current().white_balance_in_color);
    assert!(ColorAdjustmentBoundaries::current().gain_offset_in_color);
    assert!(ColorAdjustmentBoundaries::current().gamma_in_color);
}

#[test]
fn joint_histogram_roi_mask_weighted_and_percentile_stats_are_available() {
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
            Rgb8 { r: 10, g: 20, b: 1 },
            Rgb8 { r: 30, g: 40, b: 2 },
            Rgb8 { r: 50, g: 60, b: 3 },
        ],
    );

    let joint = JointHistogram::new()
        .calculate(JointHistogramArgs { src: &frame })
        .expect("joint");
    assert_eq!(joint.bins[10 * 256 + 20], 1);
    assert_eq!(joint.bins[30 * 256 + 40], 1);

    let roi_stats = ColorStats::new()
        .calculate_roi(ColorStatsRoiArgs {
            src: &frame,
            roi: eidos_frame::FrameRoi {
                x: 1,
                y: 0,
                width: 2,
                height: 1,
            },
        })
        .expect("roi stats");
    assert_eq!(roi_stats.count, 2);
    assert_eq!(roi_stats.min[0], 30);
    assert_eq!(roi_stats.max[0], 50);

    let mut gate = crate::tests::helpers::mask(3, 1, 0);
    gate.as_frame_mut()
        .visible_rows_mut(0)
        .expect("gate rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[0, 255, 255]));
    let masked = ColorStats::new()
        .calculate_masked(ColorStatsMaskedArgs {
            src: &frame,
            mask: &gate,
        })
        .expect("masked stats");
    assert_eq!(masked.count, 2);
    assert_eq!(masked.mean[0], 40.0);

    let weighted = ColorStats::new()
        .calculate_weighted(&[
            WeightedColorSample {
                rgb: Rgb8 { r: 0, g: 0, b: 0 },
                weight: 1,
            },
            WeightedColorSample {
                rgb: Rgb8 {
                    r: 100,
                    g: 50,
                    b: 25,
                },
                weight: 3,
            },
        ])
        .expect("weighted");
    assert_eq!(weighted.count, 4);
    assert_eq!(weighted.mean[0], 75.0);

    let percentiles = ColorPercentileStats::new()
        .calculate(ColorStatsArgs { src: &frame })
        .expect("percentiles");
    assert_eq!(percentiles.p50[0], 30);
    assert_eq!(percentiles.p90[0], 50);

    let roi_histogram = ColorHistogram::new()
        .calculate_roi(ColorHistogramRoiArgs {
            src: &frame,
            roi: eidos_frame::FrameRoi {
                x: 1,
                y: 0,
                width: 1,
                height: 1,
            },
        })
        .expect("roi histogram");
    assert_eq!(roi_histogram.channels[0][30], 1);
    assert_eq!(roi_histogram.channels[0][10], 0);
}
