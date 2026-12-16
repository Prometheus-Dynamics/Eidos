//! HLS, XYZ, Luv and YUV conversions against `cv2.cvtColor` outputs and
//! against references written straight from the definitions.

use super::helpers::fill_pixels;
use super::*;
use crate::rows::{
    encoded_hls_to_rgb, encoded_luv_to_rgb, rgb_to_encoded_hls, rgb_to_encoded_luv, rgb_to_xyz8,
    xyz8_to_rgb,
};
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, FrameLeaseCompat as _, MediaFormat, Resolution,
};
use eidos_frame::{FrameFormatClass, PackedChannels};
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

mod golden;
use golden::*;

fn rgb(p: [u8; 3]) -> Rgb8 {
    Rgb8 {
        r: p[0],
        g: p[1],
        b: p[2],
    }
}

fn triple(p: Rgb8) -> [u8; 3] {
    [p.r, p.g, p.b]
}

fn assert_within(actual: [u8; 3], expected: [u8; 3], tolerance: u8, what: &str) {
    for (a, e) in actual.iter().zip(expected) {
        assert!(
            a.abs_diff(e) <= tolerance,
            "{what}: {actual:?} vs {expected:?}"
        );
    }
}

#[test]
fn hls_and_xyz_match_opencv_exactly_and_luv_within_a_level() {
    crate::accel::conform_scalar(
        &[
            "eidos.color.rgb_to_hls",
            "eidos.color.hls_to_rgb",
            "eidos.color.rgb_to_luv",
            "eidos.color.luv_to_rgb",
            "eidos.color.rgb_to_xyz",
            "eidos.color.xyz_to_rgb",
        ],
        || {
            for (index, input) in INPUTS.iter().enumerate() {
                let p = rgb(*input);
                let what = format!("input {input:?}");
                assert_eq!(triple(rgb_to_encoded_hls(p)), RGB2HLS[index], "HLS {what}");
                assert_eq!(
                    triple(encoded_hls_to_rgb(p.r, p.g, p.b)),
                    HLS2RGB[index],
                    "HLS->RGB {what}"
                );
                assert_eq!(triple(rgb_to_xyz8(p)), RGB2XYZ[index], "XYZ {what}");
                assert_eq!(triple(xyz8_to_rgb(p)), XYZ2RGB[index], "XYZ->RGB {what}");
                assert_within(triple(rgb_to_encoded_luv(p)), RGB2LUV[index], 1, &what);
                assert_within(
                    triple(encoded_luv_to_rgb(p.r, p.g, p.b)),
                    LUV2RGB[index],
                    1,
                    &format!("Luv->RGB {what}"),
                );
            }
        },
    );
}

/// Every 15th level per channel (and the top one).
fn grid() -> impl Iterator<Item = Rgb8> {
    let levels = (0..=255u8)
        .step_by(15)
        .chain([254, 255])
        .collect::<Vec<_>>();
    let levels2 = levels.clone();
    let levels3 = levels.clone();
    levels.into_iter().flat_map(move |r| {
        let levels3 = levels3.clone();
        levels2
            .clone()
            .into_iter()
            .flat_map(move |g| levels3.clone().into_iter().map(move |b| Rgb8 { r, g, b }))
    })
}

/// `saturate_cast<uchar>`: round half to even, then clamp.
fn saturate(value: f64) -> u8 {
    value.round_ties_even().clamp(0.0, 255.0) as u8
}

/// HLS from the textbook definition, in `f64`.
fn hls_reference(p: Rgb8) -> [u8; 3] {
    let [r, g, b] = [p.r, p.g, p.b].map(|v| f64::from(v) / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if max == min {
        return [0, saturate(l * 255.0), 0];
    }
    let d = max - min;
    let s = if l < 0.5 {
        d / (max + min)
    } else {
        d / (2.0 - max - min)
    };
    let mut h = if max == r {
        60.0 * (g - b) / d
    } else if max == g {
        60.0 * (b - r) / d + 120.0
    } else {
        60.0 * (r - g) / d + 240.0
    };
    if h < 0.0 {
        h += 360.0;
    }
    [saturate(h / 2.0), saturate(l * 255.0), saturate(s * 255.0)]
}

/// RGB from HLS by the textbook hue-to-channel construction.
fn hls_to_rgb_reference(h: u8, l: u8, s: u8) -> [u8; 3] {
    let h = (f64::from(h) * 2.0).rem_euclid(360.0) / 360.0;
    let l = f64::from(l) / 255.0;
    let s = f64::from(s) / 255.0;
    if s == 0.0 {
        return [saturate(l * 255.0); 3];
    }
    let q = if l <= 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let channel = |t: f64| {
        let t = t.rem_euclid(1.0);
        let v = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };
        saturate(v * 255.0)
    };
    [channel(h + 1.0 / 3.0), channel(h), channel(h - 1.0 / 3.0)]
}

/// The D65 matrices rounded to 1/4096, `(sum + 2048) >> 12`.
fn fixed_reference(m: [[f64; 3]; 3], p: [u8; 3]) -> [u8; 3] {
    m.map(|row| {
        let sum: i64 = row
            .iter()
            .zip(p)
            .map(|(c, v)| (c * 4096.0).round() as i64 * i64::from(v))
            .sum();
        ((sum + 2048) >> 12).clamp(0, 255) as u8
    })
}

const RGB_TO_XYZ: [[f64; 3]; 3] = [
    [0.412453, 0.357580, 0.180423],
    [0.212671, 0.715160, 0.072169],
    [0.019334, 0.119193, 0.950227],
];
const XYZ_TO_RGB: [[f64; 3]; 3] = [
    [3.240479, -1.53715, -0.498535],
    [-0.969256, 1.875991, 0.041556],
    [0.055648, -0.204043, 1.057311],
];
const WHITE: [f64; 3] = [0.950456, 1.0, 1.088754];

fn white_uv() -> (f64, f64) {
    let d = WHITE[0] + 15.0 * WHITE[1] + 3.0 * WHITE[2];
    (4.0 * WHITE[0] / d, 9.0 * WHITE[1] / d)
}

/// CIE L*u*v* of sRGB, encoded to bytes the way OpenCV does.
fn luv_reference(p: Rgb8) -> [u8; 3] {
    let lin = [p.r, p.g, p.b].map(|v| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    let [x, y, z] = RGB_TO_XYZ.map(|row| row[0] * lin[0] + row[1] * lin[1] + row[2] * lin[2]);
    let l = if y > 0.008856 {
        116.0 * y.cbrt() - 16.0
    } else {
        903.3 * y
    };
    let (un, vn) = white_uv();
    let denom = x + 15.0 * y + 3.0 * z;
    let (u, v) = if denom > 0.0 {
        (
            13.0 * l * (4.0 * x / denom - un),
            13.0 * l * (9.0 * y / denom - vn),
        )
    } else {
        (13.0 * l * -un, 13.0 * l * -vn)
    };
    [
        saturate(l * 255.0 / 100.0),
        saturate((u + 134.0) * 255.0 / 354.0),
        saturate((v + 140.0) * 255.0 / 262.0),
    ]
}

#[test]
fn conversions_match_straightforward_references() {
    // `f64` references and OpenCV's `f32` arithmetic may round a hair-close
    // half the other way.
    for p in grid() {
        let hls = triple(rgb_to_encoded_hls(p));
        assert_within(hls, hls_reference(p), 1, &format!("HLS {p:?}"));
        assert_within(
            triple(encoded_hls_to_rgb(p.r, p.g, p.b)),
            hls_to_rgb_reference(p.r, p.g, p.b),
            1,
            &format!("HLS->RGB {p:?}"),
        );
        assert_eq!(
            triple(rgb_to_xyz8(p)),
            fixed_reference(RGB_TO_XYZ, triple(p))
        );
        assert_eq!(
            triple(xyz8_to_rgb(p)),
            fixed_reference(XYZ_TO_RGB, triple(p))
        );
        assert_within(
            triple(rgb_to_encoded_luv(p)),
            luv_reference(p),
            1,
            &format!("Luv {p:?}"),
        );
    }
}

#[test]
fn luv_round_trips_in_gamut_colors() {
    let (mut total, mut close) = (0usize, 0usize);
    for p in grid() {
        let luv = rgb_to_encoded_luv(p);
        let back = encoded_luv_to_rgb(luv.r, luv.g, luv.b);
        // Byte quantization of L*u*v* costs saturated dark colours many
        // levels: OpenCV's own round trip of this grid is off by up to 20,
        // and within two levels for 80% of it.
        assert_within(triple(back), triple(p), 20, &format!("{p:?} via {luv:?}"));
        total += 1;
        close += usize::from(
            triple(back)
                .iter()
                .zip(triple(p))
                .all(|(a, b)| a.abs_diff(b) <= 2),
        );
    }
    assert!(
        close * 100 >= total * 80,
        "{close}/{total} within two levels"
    );
}

fn packed_frame(format: FixtureFormat, width: u32, pixels: &[Rgb8]) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height: 1 })
        .format(format)
        .stride_padding(5)
        .build()
        .expect("frame");
    fill_pixels(&mut frame, pixels);
    frame
}

fn read_rgb(frame: &FrameLease) -> Vec<[u8; 4]> {
    let channels = match FrameFormatClass::from_fourcc(frame.descriptor().fourcc) {
        FrameFormatClass::PackedColor(channels) => channels,
        other => panic!("expected packed colour, got {other:?}"),
    };
    let bpp = channels.bytes_per_pixel();
    let width = frame.descriptor().width as usize;
    let rows = frame.visible_rows(0).expect("rows");
    (0..rows.len())
        .flat_map(|y| {
            let row = rows.row(y).expect("row").data().to_vec();
            (0..width)
                .map(|x| {
                    let p = &row[x * bpp..x * bpp + bpp];
                    let alpha = if bpp == 4 { p[3] } else { 255 };
                    match channels {
                        PackedChannels::Rgb | PackedChannels::Rgba => [p[0], p[1], p[2], alpha],
                        PackedChannels::Bgr | PackedChannels::Bgra => [p[2], p[1], p[0], alpha],
                    }
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

macro_rules! frame_cases {
    ($($type:ident, $algorithm:ident, $pixel:expr;)*) => {
        #[test]
        fn frame_ops_convert_every_layout_pair_like_the_pixel_maps() {
            let pixels = INPUTS.iter().copied().map(rgb).collect::<Vec<_>>();
            let formats = [
                FixtureFormat::Rgb3,
                FixtureFormat::Bgr3,
                FixtureFormat::Rgba,
                FixtureFormat::Bgra,
            ];
            $(
                let pixel: fn(Rgb8) -> Rgb8 = $pixel;
                for src_format in formats {
                    for dst_format in formats {
                        let src = packed_frame(src_format, 32, &pixels);
                        let mut dst = packed_frame(dst_format, 32, &[]);
                        let mut op = $type::new();
                        op.apply(ColorConvertArgs { src: (&src).into(), dst: &mut dst })
                            .expect("convert");
                        let src_alpha = matches!(src_format, FixtureFormat::Rgba | FixtureFormat::Bgra);
                        for (index, out) in read_rgb(&dst).iter().enumerate() {
                            let expected = pixel(pixels[index]);
                            assert_eq!(
                                out[..3],
                                triple(expected),
                                "{} {src_format:?}->{dst_format:?} #{index}",
                                stringify!($type)
                            );
                            let alpha = if src_alpha { 77 } else { 255 };
                            if matches!(dst_format, FixtureFormat::Rgba | FixtureFormat::Bgra) {
                                assert_eq!(out[3], alpha, "{} alpha", stringify!($type));
                            }
                        }

                        let mut prepared = packed_frame(dst_format, 32, &[]);
                        let plan = op.prepare(&src, &prepared).expect("plan");
                        assert_eq!(plan.algorithm, ColorConversionAlgorithm::$algorithm);
                        op.apply_prepared(plan, ColorConvertArgs { src: (&src).into(), dst: &mut prepared })
                            .expect("prepared");
                        assert_eq!(read_rgb(&prepared), read_rgb(&dst), "{} prepared", stringify!($type));
                    }
                }
                // An ROI converts only its pixels.
                let src = packed_frame(FixtureFormat::Rgb3, 32, &pixels);
                let mut dst = packed_frame(FixtureFormat::Rgb3, 32, &pixels);
                $type::new()
                    .apply_roi(ColorConvertRoiArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        roi: eidos_frame::FrameRoi { x: 4, y: 0, width: 9, height: 1 },
                    })
                    .expect("roi");
                for (index, out) in read_rgb(&dst).iter().enumerate() {
                    let expected = if (4..13).contains(&index) {
                        pixel(pixels[index])
                    } else {
                        pixels[index]
                    };
                    assert_eq!(out[..3], triple(expected), "{} ROI #{index}", stringify!($type));
                }
            )*
        }
    };
}

frame_cases! {
    RgbToHlsFrame, RgbToHls, rgb_to_encoded_hls;
    HlsToRgbFrame, HlsToRgb, |p| encoded_hls_to_rgb(p.r, p.g, p.b);
    RgbToXyzFrame, RgbToXyz, rgb_to_xyz8;
    XyzToRgbFrame, XyzToRgb, xyz8_to_rgb;
    RgbToLuvFrame, RgbToLuv, rgb_to_encoded_luv;
    LuvToRgbFrame, LuvToRgb, |p| encoded_luv_to_rgb(p.r, p.g, p.b);
}

/// A host frame of `fourcc` whose planes hold `planes` row by row.
fn yuv_frame(fourcc: FourCc, width: u32, height: u32, planes: &[&[u8]]) -> FrameLease {
    let format = MediaFormat::new(
        fourcc,
        Resolution::new(width, height).expect("resolution"),
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let mut frame = eidos_core::allocate_host_frame(format, 0, None, None).expect("frame");
    for (index, bytes) in planes.iter().enumerate() {
        let mut rows = frame.visible_rows_mut(index).expect("plane");
        let row_bytes = bytes.len() / rows.len();
        rows.for_each_row_mut(|y, mut row| {
            row.data()[..row_bytes].copy_from_slice(&bytes[y * row_bytes..(y + 1) * row_bytes]);
        });
    }
    frame
}

fn yuv_to_rgb(src: &FrameLease, dst_format: FixtureFormat, config: YuvToRgbConfig) -> Vec<[u8; 4]> {
    let descriptor = src.descriptor();
    let mut dst = FrameFixture::new(FixtureSize {
        width: descriptor.width,
        height: descriptor.height,
    })
    .format(dst_format)
    .stride_padding(3)
    .build()
    .expect("dst");
    YuvToRgbFrame::new()
        .apply(YuvToRgbArgs {
            src: src.into(),
            dst: &mut dst,
            config,
        })
        .expect("yuv to rgb");
    read_rgb(&dst)
}

fn rgb_bytes(pixels: &[[u8; 4]]) -> Vec<u8> {
    pixels.iter().flat_map(|p| p[..3].to_vec()).collect()
}

fn bgra_bytes(pixels: &[[u8; 4]]) -> Vec<u8> {
    pixels
        .iter()
        .flat_map(|p| [p[2], p[1], p[0], p[3]])
        .collect()
}

#[test]
fn bt601_limited_yuv_matches_opencv_exactly() {
    let opencv = YuvToRgbConfig::default();
    let nv12 = yuv_frame(FourCc::NV12, 6, 4, &[&Y_PLANE, &UV_PLANE]);
    assert_eq!(
        rgb_bytes(&yuv_to_rgb(&nv12, FixtureFormat::Rgb3, opencv)),
        NV12_RGB
    );
    let nv21 = yuv_frame(FourCc::NV21, 6, 4, &[&Y_PLANE, &UV_PLANE]);
    let bgr = yuv_to_rgb(&nv21, FixtureFormat::Bgr3, opencv)
        .iter()
        .flat_map(|p| [p[2], p[1], p[0]])
        .collect::<Vec<_>>();
    assert_eq!(bgr, NV21_BGR);
    let yuyv = yuv_frame(FourCc::YUYV, 6, 2, &[&PACKED]);
    assert_eq!(
        rgb_bytes(&yuv_to_rgb(&yuyv, FixtureFormat::Rgba, opencv)),
        YUYV_RGB
    );
    let uyvy = yuv_frame(FourCc::UYVY, 6, 2, &[&PACKED]);
    assert_eq!(
        bgra_bytes(&yuv_to_rgb(&uyvy, FixtureFormat::Bgra, opencv)),
        UYVY_BGRA
    );
}

/// R, G, B from the matrix's Kr/Kb in `f64`.
fn yuv_reference(y: u8, u: u8, v: u8, config: YuvToRgbConfig) -> [u8; 3] {
    let (kr, kb) = match config.matrix {
        YuvMatrix::Bt601 => (0.299, 0.114),
        YuvMatrix::Bt709 => (0.2126, 0.0722),
    };
    let kg = 1.0 - kr - kb;
    let (luma, chroma_scale) = match config.range {
        YuvRange::Limited => (
            (f64::from(y) - 16.0).max(0.0) * 255.0 / 219.0,
            255.0 / 224.0,
        ),
        YuvRange::Full => (f64::from(y), 1.0),
    };
    let u = (f64::from(u) - 128.0) * chroma_scale;
    let v = (f64::from(v) - 128.0) * chroma_scale;
    [
        saturate(luma + 2.0 * (1.0 - kr) * v),
        saturate(luma - 2.0 * (1.0 - kb) * kb / kg * u - 2.0 * (1.0 - kr) * kr / kg * v),
        saturate(luma + 2.0 * (1.0 - kb) * u),
    ]
}

/// `count` bytes of a fixed pseudo-random sequence.
fn bytes(count: usize, step: usize, offset: usize) -> Vec<u8> {
    (0..count).map(|i| (i * step + offset) as u8).collect()
}

/// A plane's visible row length and row count.
fn plane_shape(fourcc: FourCc, width: u32, height: u32, plane: usize) -> (usize, usize) {
    let frame = yuv_frame(fourcc, width, height, &[]);
    let rows = frame.visible_rows(plane).expect("plane");
    (rows.row(0).expect("row").data().len(), rows.len())
}

#[test]
fn every_matrix_range_and_layout_matches_the_reference() {
    crate::accel::conform_scalar(&["eidos.color.yuv_to_rgb"], || {
        let configs = [YuvMatrix::Bt601, YuvMatrix::Bt709]
            .into_iter()
            .flat_map(|matrix| {
                [YuvRange::Limited, YuvRange::Full]
                    .into_iter()
                    .map(move |range| YuvToRgbConfig { matrix, range })
            });
        for config in configs {
            for fourcc in [FourCc::NV12, FourCc::NV21, FourCc::YUYV, FourCc::UYVY] {
                let semi_planar = matches!(fourcc, FourCc::NV12 | FourCc::NV21);
                // 4:2:0 frames have even sizes; an odd 4:2:2 width leaves a lone
                // last column.
                let (width, height) = if semi_planar { (8u32, 6u32) } else { (7, 5) };
                let (w, h) = (width as usize, height as usize);
                let (row_bytes, rows) = plane_shape(fourcc, width, height, 0);
                let first = bytes(row_bytes * rows, 37, 11);
                let (chroma_bytes, chroma) = if semi_planar {
                    let (row, rows) = plane_shape(fourcc, width, height, 1);
                    (row, bytes(row * rows, 53, 70))
                } else {
                    (0, Vec::new())
                };
                let src = if semi_planar {
                    yuv_frame(fourcc, width, height, &[&first, &chroma])
                } else {
                    yuv_frame(fourcc, width, height, &[&first])
                };
                // A sample past the row's end reads as neutral.
                let at = |data: &[u8], row: usize, len: usize, offset: usize, fallback: u8| {
                    if offset < len {
                        data[row * len + offset]
                    } else {
                        fallback
                    }
                };
                for dst_format in [FixtureFormat::Rgb3, FixtureFormat::Bgra] {
                    let out = yuv_to_rgb(&src, dst_format, config);
                    for y in 0..h {
                        for x in 0..w {
                            let (luma, u, v) = if semi_planar {
                                let pair = (x / 2) * 2;
                                let (a, b) = (
                                    at(&chroma, y / 2, chroma_bytes, pair, 128),
                                    at(&chroma, y / 2, chroma_bytes, pair + 1, 128),
                                );
                                let (u, v) = if fourcc == FourCc::NV12 {
                                    (a, b)
                                } else {
                                    (b, a)
                                };
                                (first[y * row_bytes + x], u, v)
                            } else {
                                let base = (x / 2) * 4;
                                let [y0, u, y1, v] = if fourcc == FourCc::YUYV {
                                    [0, 1, 2, 3]
                                } else {
                                    [1, 0, 3, 2]
                                };
                                let luma = if x % 2 == 0 { y0 } else { y1 };
                                (
                                    at(&first, y, row_bytes, base + luma, 0),
                                    at(&first, y, row_bytes, base + u, 128),
                                    at(&first, y, row_bytes, base + v, 128),
                                )
                            };
                            let actual = out[y * w + x];
                            assert_within(
                                [actual[0], actual[1], actual[2]],
                                yuv_reference(luma, u, v, config),
                                1,
                                &format!("{config:?} {fourcc:?}->{dst_format:?} ({x},{y})"),
                            );
                            assert_eq!(actual[3], 255);
                        }
                    }
                }
            }
        }
    });
}

#[test]
fn yuv_rejects_other_sources_and_mismatched_sizes() {
    let rgb = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("rgb");
    let mut dst = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("dst");
    let err = YuvToRgbFrame::new()
        .apply(YuvToRgbArgs {
            src: (&rgb).into(),
            dst: &mut dst,
            config: YuvToRgbConfig::default(),
        })
        .expect_err("packed RGB is not YUV");
    assert!(matches!(err, EidosError::UnsupportedFormat { .. }));
    let nv12 = yuv_frame(FourCc::NV12, 6, 4, &[&Y_PLANE, &UV_PLANE]);
    let err = YuvToRgbFrame::new()
        .apply(YuvToRgbArgs {
            src: (&nv12).into(),
            dst: &mut dst,
            config: YuvToRgbConfig::default(),
        })
        .expect_err("sizes differ");
    assert!(matches!(err, EidosError::IncompatibleFrames { .. }));
}
