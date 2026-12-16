use super::*;
use crate::tests::helpers::fill_pixels;
use eidos_core::{
    CvBackendKind, CvInstrumentedOp, CvMetricsLevel, CvParallelismKind, CvPathKind, FourCc,
    FrameLease, FrameLeaseCompat as _, Rgba8, cv_path_declaration,
};
use eidos_frame::{FrameFormatClass, PackedChannels};
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};
mod channel;
mod histogram;
mod hsv;
mod ycbcr;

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

fn color_histogram_oracle(pixels: &[Rgba8], channel_count: usize) -> [[u32; 256]; 4] {
    let mut channels = [[0u32; 256]; 4];
    for pixel in pixels {
        for (channel, value) in [pixel.r, pixel.g, pixel.b, pixel.a]
            .into_iter()
            .enumerate()
            .take(channel_count)
        {
            channels[channel][value as usize] += 1;
        }
    }
    channels
}

fn joint_histogram_rg_oracle(pixels: &[Rgba8]) -> Vec<u32> {
    let mut bins = vec![0u32; 256 * 256];
    for pixel in pixels {
        bins[pixel.r as usize * 256 + pixel.g as usize] += 1;
    }
    bins
}

fn color_stats_oracle(pixels: &[Rgba8], channel_count: usize) -> ColorStatsResult {
    let mut sum = [0u64; 4];
    let mut sum_sq = [0u64; 4];
    let mut min = [u8::MAX; 4];
    let mut max = [u8::MIN; 4];
    for pixel in pixels {
        for (channel, value) in [pixel.r, pixel.g, pixel.b, pixel.a]
            .into_iter()
            .enumerate()
            .take(channel_count)
        {
            let value_u64 = u64::from(value);
            sum[channel] += value_u64;
            sum_sq[channel] += value_u64 * value_u64;
            min[channel] = min[channel].min(value);
            max[channel] = max[channel].max(value);
        }
    }
    let count = pixels.len() as u64;
    let mut mean = [0.0; 4];
    let mut stddev = [0.0; 4];
    for channel in 0..channel_count {
        mean[channel] = sum[channel] as f64 / count as f64;
        let mean_sq = sum_sq[channel] as f64 / count as f64;
        stddev[channel] = (mean_sq - mean[channel] * mean[channel]).max(0.0).sqrt();
    }
    ColorStatsResult {
        channel_count,
        count,
        mean,
        stddev,
        min,
        max,
    }
}

fn color_percentiles_oracle(pixels: &[Rgba8], channel_count: usize) -> ColorPercentiles {
    let mut histograms = color_histogram_oracle(pixels, channel_count);
    let mut p50 = [0u8; 4];
    let mut p90 = [0u8; 4];
    for channel in 0..channel_count {
        p50[channel] = percentile_oracle(&mut histograms[channel], pixels.len() as u64, 50);
        p90[channel] = percentile_oracle(&mut histograms[channel], pixels.len() as u64, 90);
    }
    ColorPercentiles {
        channel_count,
        p50,
        p90,
    }
}

fn percentile_oracle(histogram: &mut [u32; 256], count: u64, percentile: u64) -> u8 {
    let target = ((count.saturating_sub(1) * percentile) + 50) / 100;
    let mut seen = 0u64;
    for (value, frequency) in histogram.iter().enumerate() {
        seen += u64::from(*frequency);
        if seen > target {
            return value as u8;
        }
    }
    255
}

fn assert_color_stats_eq(actual: &ColorStatsResult, expected: &ColorStatsResult) {
    assert_eq!(actual.channel_count, expected.channel_count);
    assert_eq!(actual.count, expected.count);
    assert_eq!(actual.min, expected.min);
    assert_eq!(actual.max, expected.max);
    for channel in 0..actual.channel_count {
        assert!(
            (actual.mean[channel] - expected.mean[channel]).abs() < 1e-12,
            "mean channel {channel}"
        );
        assert!(
            (actual.stddev[channel] - expected.stddev[channel]).abs() < 1e-12,
            "stddev channel {channel}"
        );
    }
}

fn packed_frame(
    format: FixtureFormat,
    width: u32,
    height: u32,
    stride_padding: usize,
    pixels: &[Rgba8],
) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .format(format)
        .stride_padding(stride_padding)
        .build()
        .expect("frame");
    let mut next = pixels.iter().copied();
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            for chunk in row
                .data()
                .chunks_exact_mut(packed_bpp(format))
                .take(width as usize)
            {
                encode_packed_pixel(format, next.next().expect("pixel"), chunk);
            }
        });
    assert!(next.next().is_none(), "too many source pixels");
    frame
}

fn visible_packed_pixels(
    frame: &FrameLease,
    format: FixtureFormat,
    width: usize,
    height: usize,
) -> Vec<Rgba8> {
    let rows = frame.visible_rows(0).expect("rows");
    let bpp = packed_bpp(format);
    let mut out = Vec::with_capacity(width * height);
    for y in 0..height {
        let row = rows.row(y).expect("row");
        for chunk in row.data().chunks_exact(bpp).take(width) {
            out.push(decode_packed_pixel(format, chunk));
        }
    }
    out
}

fn assert_row_padding(
    frame: &FrameLease,
    width: usize,
    height: usize,
    bytes_per_pixel: usize,
    padding: usize,
) {
    let shape = frame.plane_shape(0).expect("shape");
    let plane = frame.planes().pop().expect("plane");
    let visible = width * bytes_per_pixel;
    for y in 0..height {
        let start = y * shape.stride + visible;
        assert_eq!(
            &plane.data()[start..start + padding],
            vec![0xA5; padding].as_slice(),
            "padding row {y}"
        );
    }
}

fn encode_packed_pixel(format: FixtureFormat, pixel: Rgba8, dst: &mut [u8]) {
    match packed_channels(format) {
        PackedChannels::Rgb => dst.copy_from_slice(&[pixel.r, pixel.g, pixel.b]),
        PackedChannels::Bgr => dst.copy_from_slice(&[pixel.b, pixel.g, pixel.r]),
        PackedChannels::Rgba => dst.copy_from_slice(&[pixel.r, pixel.g, pixel.b, pixel.a]),
        PackedChannels::Bgra => dst.copy_from_slice(&[pixel.b, pixel.g, pixel.r, pixel.a]),
    }
}

fn decode_packed_pixel(format: FixtureFormat, src: &[u8]) -> Rgba8 {
    match packed_channels(format) {
        PackedChannels::Rgb => Rgba8 {
            r: src[0],
            g: src[1],
            b: src[2],
            a: 255,
        },
        PackedChannels::Bgr => Rgba8 {
            r: src[2],
            g: src[1],
            b: src[0],
            a: 255,
        },
        PackedChannels::Rgba => Rgba8 {
            r: src[0],
            g: src[1],
            b: src[2],
            a: src[3],
        },
        PackedChannels::Bgra => Rgba8 {
            r: src[2],
            g: src[1],
            b: src[0],
            a: src[3],
        },
    }
}

fn packed_bpp(format: FixtureFormat) -> usize {
    packed_channels(format).bytes_per_pixel()
}

fn packed_channels(format: FixtureFormat) -> PackedChannels {
    let frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(format)
    .build()
    .expect("frame");
    match FrameFormatClass::from_fourcc(frame.descriptor().fourcc) {
        FrameFormatClass::PackedColor(channels) => channels,
        other => panic!("expected packed color, got {other:?}"),
    }
}

fn rgb_to_ycbcr_oracle(pixel: Rgba8, format: FixtureFormat) -> Rgba8 {
    Rgba8 {
        r: bt601_fixed_to_u8(
            19_595 * i32::from(pixel.r) + 38_470 * i32::from(pixel.g) + 7_471 * i32::from(pixel.b),
        ),
        g: bt601_fixed_to_u8(
            8_388_608 - 11_059 * i32::from(pixel.r) - 21_709 * i32::from(pixel.g)
                + 32_768 * i32::from(pixel.b),
        ),
        b: bt601_fixed_to_u8(
            8_388_608 + 32_768 * i32::from(pixel.r)
                - 27_439 * i32::from(pixel.g)
                - 5_329 * i32::from(pixel.b),
        ),
        a: if packed_bpp(format) == 4 {
            pixel.a
        } else {
            255
        },
    }
}

fn ycbcr_to_rgb_oracle(pixel: Rgba8) -> Rgba8 {
    let y = i32::from(pixel.r) << 16;
    let cb = i32::from(pixel.g) - 128;
    let cr = i32::from(pixel.b) - 128;
    Rgba8 {
        r: bt601_fixed_to_u8(y + 91_881 * cr),
        g: bt601_fixed_to_u8(y - 22_553 * cb - 46_802 * cr),
        b: bt601_fixed_to_u8(y + 116_130 * cb),
        a: pixel.a,
    }
}

fn bt601_fixed_to_u8(value: i32) -> u8 {
    ((value + 32_768) >> 16).clamp(0, 255) as u8
}

fn alpha_premultiply_oracle(pixel: Rgba8) -> Rgba8 {
    Rgba8 {
        r: alpha_premultiply_channel(pixel.r, pixel.a),
        g: alpha_premultiply_channel(pixel.g, pixel.a),
        b: alpha_premultiply_channel(pixel.b, pixel.a),
        a: pixel.a,
    }
}

fn alpha_unpremultiply_oracle(pixel: Rgba8) -> Rgba8 {
    Rgba8 {
        r: alpha_unpremultiply_channel(pixel.r, pixel.a),
        g: alpha_unpremultiply_channel(pixel.g, pixel.a),
        b: alpha_unpremultiply_channel(pixel.b, pixel.a),
        a: pixel.a,
    }
}

fn alpha_premultiply_channel(value: u8, alpha: u8) -> u8 {
    ((u16::from(value) * u16::from(alpha) + 127) / 255) as u8
}

fn alpha_unpremultiply_channel(value: u8, alpha: u8) -> u8 {
    if alpha == 0 {
        value
    } else {
        ((u16::from(value) * 255 + u16::from(alpha) / 2) / u16::from(alpha)).min(255) as u8
    }
}
