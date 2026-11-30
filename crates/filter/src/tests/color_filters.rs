use super::*;

// OpenCV 4.13 references for a 9x7 RGB frame of `reference_pixel`:
// `blur`, `GaussianBlur` (sigma 0), `bilateralFilter` and `medianBlur`, all
// with the replicated border (`BORDER_REPLICATE`, Eidos `Clamp`).
const WIDTH: u32 = 9;
const HEIGHT: u32 = 7;

fn reference_pixel(x: u32, y: u32, c: u32) -> u8 {
    let edge = if x >= 5 { 80 } else { 0 };
    (20 + x * 7 + y * 5 + c * 20 + ((x * 7 + y * 13 + c * 5) % 11) * 2 + edge) as u8
}

const OPENCV_BOX3: [u8; 189] = [
    30, 53, 78, 37, 59, 80, 48, 66, 86, 54, 72, 92, 87, 105, 125, 120, 138, 161, 153, 176, 194,
    160, 182, 200, 161, 189, 199, 34, 59, 79, 40, 63, 83, 49, 69, 89, 58, 76, 96, 91, 109, 129,
    124, 142, 164, 157, 177, 197, 163, 186, 204, 167, 192, 205, 40, 63, 81, 47, 67, 87, 53, 76, 94,
    62, 82, 100, 95, 115, 133, 128, 148, 168, 161, 181, 204, 167, 190, 210, 174, 194, 214, 47, 67,
    87, 51, 71, 94, 57, 80, 100, 66, 86, 106, 101, 119, 139, 134, 152, 172, 167, 185, 208, 174,
    194, 214, 180, 198, 221, 56, 69, 94, 57, 75, 98, 64, 84, 104, 70, 93, 111, 106, 126, 144, 139,
    159, 177, 172, 192, 212, 178, 198, 221, 182, 202, 227, 60, 75, 98, 62, 82, 102, 68, 88, 111,
    74, 97, 117, 110, 130, 150, 145, 163, 183, 178, 196, 216, 184, 202, 225, 186, 209, 229, 61, 79,
    99, 65, 85, 103, 71, 92, 114, 78, 100, 121, 111, 133, 154, 149, 166, 187, 182, 199, 220, 188,
    206, 228, 187, 212, 230,
];

const OPENCV_GAUSS3: [u8; 189] = [
    28, 52, 78, 38, 57, 80, 46, 67, 84, 55, 71, 93, 81, 96, 119, 125, 146, 165, 154, 174, 195, 160,
    183, 199, 161, 189, 199, 33, 59, 76, 42, 62, 84, 49, 71, 88, 56, 77, 94, 85, 101, 123, 129,
    150, 170, 155, 177, 199, 164, 184, 205, 167, 193, 205, 39, 64, 80, 45, 67, 89, 54, 74, 95, 61,
    83, 99, 90, 107, 128, 136, 153, 175, 160, 182, 202, 169, 189, 211, 175, 197, 214, 47, 64, 86,
    50, 72, 92, 59, 79, 101, 66, 88, 105, 93, 114, 131, 142, 158, 180, 166, 187, 207, 172, 194,
    216, 181, 197, 222, 56, 68, 94, 56, 77, 97, 62, 84, 106, 71, 91, 112, 98, 120, 136, 147, 164,
    185, 173, 190, 212, 177, 199, 219, 185, 202, 228, 61, 74, 99, 63, 80, 102, 67, 89, 109, 76, 96,
    118, 103, 125, 142, 150, 171, 188, 179, 195, 217, 183, 204, 224, 185, 210, 232, 59, 80, 97, 67,
    84, 105, 71, 94, 113, 77, 100, 123, 106, 126, 148, 154, 175, 192, 184, 199, 222, 189, 205, 228,
    188, 214, 230,
];

const OPENCV_GAUSS5: [u8; 189] = [
    30, 54, 78, 38, 59, 81, 47, 66, 86, 60, 77, 98, 86, 103, 125, 122, 141, 161, 149, 170, 189,
    159, 183, 199, 161, 189, 200, 34, 59, 78, 41, 63, 84, 49, 70, 89, 62, 81, 101, 89, 107, 128,
    125, 145, 165, 152, 172, 193, 163, 185, 204, 167, 192, 206, 41, 63, 82, 46, 68, 88, 54, 75, 94,
    66, 87, 105, 94, 113, 132, 130, 149, 170, 156, 177, 198, 168, 189, 209, 173, 195, 213, 48, 66,
    88, 52, 72, 93, 58, 79, 100, 71, 92, 111, 99, 118, 137, 136, 154, 175, 162, 181, 202, 173, 193,
    215, 179, 198, 220, 55, 70, 94, 58, 76, 98, 63, 84, 105, 76, 97, 116, 103, 124, 142, 141, 160,
    179, 167, 186, 207, 178, 198, 220, 183, 202, 226, 59, 75, 98, 63, 81, 102, 68, 89, 109, 80,
    101, 122, 108, 128, 148, 145, 165, 184, 173, 191, 212, 183, 202, 224, 186, 208, 230, 60, 80,
    98, 65, 85, 105, 71, 93, 113, 82, 104, 126, 110, 131, 152, 149, 168, 188, 177, 194, 216, 187,
    205, 227, 188, 212, 230,
];

const OPENCV_MEDIAN3: [u8; 189] = [
    29, 50, 80, 40, 58, 79, 48, 69, 86, 60, 70, 98, 61, 77, 99, 139, 168, 177, 159, 176, 197, 159,
    188, 198, 159, 188, 197, 37, 59, 79, 40, 66, 80, 49, 69, 88, 58, 77, 96, 69, 86, 107, 147, 168,
    186, 157, 177, 197, 160, 186, 205, 167, 189, 205, 38, 59, 84, 47, 67, 87, 50, 76, 95, 65, 79,
    103, 69, 95, 107, 148, 174, 194, 164, 178, 204, 167, 193, 207, 176, 194, 214, 47, 67, 85, 54,
    68, 94, 57, 83, 97, 66, 86, 105, 75, 96, 113, 157, 174, 195, 166, 185, 211, 174, 194, 214, 177,
    202, 223, 56, 72, 94, 56, 75, 101, 64, 84, 104, 67, 93, 112, 83, 104, 121, 165, 182, 203, 173,
    192, 212, 181, 195, 221, 182, 202, 224, 56, 73, 94, 63, 82, 102, 71, 85, 111, 74, 100, 114, 84,
    104, 130, 171, 183, 209, 175, 199, 213, 183, 202, 228, 190, 211, 229, 64, 81, 102, 65, 82, 103,
    72, 93, 111, 72, 101, 122, 92, 101, 131, 171, 192, 209, 183, 200, 221, 190, 200, 229, 190, 212,
    228,
];

const OPENCV_MEDIAN5: [u8; 189] = [
    37, 58, 80, 40, 66, 80, 48, 68, 87, 60, 70, 98, 61, 79, 99, 139, 168, 177, 158, 176, 196, 158,
    188, 197, 159, 188, 197, 38, 59, 80, 41, 67, 84, 49, 69, 88, 60, 76, 98, 67, 87, 105, 147, 168,
    186, 158, 177, 197, 160, 188, 198, 164, 189, 205, 46, 64, 85, 48, 68, 87, 55, 75, 95, 61, 83,
    103, 74, 95, 113, 148, 169, 194, 160, 182, 203, 167, 188, 206, 168, 193, 211, 50, 68, 93, 55,
    73, 94, 58, 78, 101, 66, 86, 105, 78, 96, 116, 156, 176, 195, 166, 185, 206, 174, 193, 213,
    176, 197, 215, 55, 73, 94, 57, 76, 97, 65, 84, 103, 72, 93, 112, 83, 102, 122, 162, 182, 200,
    173, 192, 212, 177, 199, 220, 182, 202, 223, 56, 81, 94, 64, 82, 103, 67, 85, 110, 73, 100,
    113, 84, 102, 130, 165, 183, 204, 174, 195, 213, 183, 200, 224, 190, 202, 228, 56, 82, 94, 65,
    82, 103, 72, 92, 111, 73, 101, 121, 92, 102, 131, 171, 191, 209, 181, 200, 220, 190, 201, 228,
    190, 211, 228,
];

const OPENCV_BILATERAL: [u8; 189] = [
    28, 53, 78, 36, 57, 81, 46, 65, 85, 56, 72, 94, 60, 71, 98, 147, 171, 187, 156, 177, 195, 160,
    184, 199, 161, 188, 199, 33, 59, 77, 42, 64, 83, 50, 71, 90, 55, 74, 93, 62, 78, 100, 152, 174,
    193, 158, 179, 199, 162, 186, 203, 166, 192, 206, 40, 63, 81, 46, 68, 87, 52, 75, 94, 60, 80,
    100, 67, 87, 105, 157, 177, 197, 161, 181, 203, 169, 192, 210, 174, 196, 214, 47, 65, 87, 51,
    69, 92, 59, 82, 100, 66, 87, 106, 69, 90, 107, 164, 182, 203, 168, 187, 210, 174, 193, 215,
    180, 198, 221, 55, 70, 94, 58, 76, 99, 64, 84, 104, 68, 91, 110, 75, 96, 114, 171, 188, 209,
    172, 191, 212, 178, 196, 219, 185, 203, 227, 60, 76, 98, 63, 80, 102, 68, 87, 109, 75, 97, 118,
    80, 100, 120, 172, 191, 210, 179, 197, 219, 183, 203, 226, 186, 208, 230, 58, 79, 96, 66, 86,
    105, 71, 93, 114, 77, 99, 122, 83, 101, 126, 176, 197, 214, 186, 201, 224, 187, 205, 227, 189,
    213, 230,
];

/// A `format` frame with `stride_padding` bytes after each row, filled by
/// `pixel(x, y, channel)`.
fn color_frame(
    format: FixtureFormat,
    width: u32,
    height: u32,
    stride_padding: usize,
    pixel: impl Fn(u32, u32, u32) -> u8,
) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .format(format)
        .stride_padding(stride_padding)
        .build()
        .expect("colour frame");
    let channels = color_channels(&frame);
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..width as usize {
                for c in 0..channels {
                    row.data()[x * channels + c] = pixel(x as u32, y as u32, c as u32);
                }
            }
        });
    frame
}

fn color_channels(frame: &FrameLease) -> usize {
    match eidos_frame::FrameFormatClass::from_fourcc(frame.descriptor().fourcc) {
        eidos_frame::FrameFormatClass::PackedColor(channels) => channels.bytes_per_pixel(),
        _ => panic!("not a packed colour frame"),
    }
}

fn color_pixels(frame: &FrameLease) -> Vec<u8> {
    let descriptor = frame.descriptor();
    let row_bytes = descriptor.width as usize * color_channels(frame);
    let rows = frame.visible_rows(0).expect("rows");
    (0..descriptor.height as usize)
        .flat_map(|y| rows.row(y).expect("row").data()[..row_bytes].to_vec())
        .collect()
}

fn luma_pixels(frame: &LumaFrame) -> Vec<u8> {
    let descriptor = frame.as_frame().descriptor();
    let rows = frame.as_frame().visible_rows(0).expect("rows");
    (0..descriptor.height as usize)
        .flat_map(|y| rows.row(y).expect("row").data()[..descriptor.width as usize].to_vec())
        .collect()
}

fn reference_frame() -> FrameLease {
    color_frame(FixtureFormat::Rgb3, WIDTH, HEIGHT, 5, reference_pixel)
}

fn color_dst_like(src: &FrameLease, format: FixtureFormat, stride_padding: usize) -> FrameLease {
    let descriptor = src.descriptor();
    color_frame(
        format,
        descriptor.width,
        descriptor.height,
        stride_padding,
        |_, _, _| 0xA5,
    )
}

fn assert_close(actual: &[u8], expected: &[u8], tolerance: u8, label: &str) {
    assert_eq!(actual.len(), expected.len(), "{label} length");
    let worst = actual
        .iter()
        .zip(expected)
        .map(|(a, e)| a.abs_diff(*e))
        .max()
        .unwrap_or(0);
    assert!(
        worst <= tolerance,
        "{label}: worst difference {worst} > {tolerance}\nactual   {actual:?}\nexpected {expected:?}"
    );
}

#[test]
fn color_box_gaussian_median_match_opencv() {
    let src = reference_frame();
    let cases: [(&str, &[u8], u32, BorderMode); 5] = [
        ("box3", &OPENCV_BOX3, 1, BorderMode::Clamp),
        ("gauss3", &OPENCV_GAUSS3, 1, BorderMode::Clamp),
        ("gauss5", &OPENCV_GAUSS5, 2, BorderMode::Clamp),
        ("median3", &OPENCV_MEDIAN3, 1, BorderMode::Clamp),
        ("median5", &OPENCV_MEDIAN5, 2, BorderMode::Clamp),
    ];
    for (label, expected, radius, border) in cases {
        let config = BlurConfig { radius, border };
        let mut dst = color_dst_like(&src, FixtureFormat::Rgb3, 3);
        let args = ColorFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        };
        match label {
            "box3" => BoxBlur::new(config).apply_color(args),
            "median3" | "median5" => MedianBlur::new(config).apply_color(args),
            _ => GaussianBlur::new(config).apply_color(args),
        }
        .expect("colour filter");
        assert_close(&color_pixels(&dst), expected, 0, label);
    }
}

#[test]
fn color_bilateral_matches_opencv() {
    let src = reference_frame();
    let mut dst = color_dst_like(&src, FixtureFormat::Rgb3, 0);
    BilateralFilter::new(BilateralConfig {
        radius: 2,
        spatial_sigma: 3.0,
        range_sigma: 40.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Disc,
    })
    .apply_color(ColorFrameArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("colour bilateral");
    assert_close(&color_pixels(&dst), &OPENCV_BILATERAL, 0, "bilateral");
}

/// One luma filter run, `src` into `dst`.
type LumaRun = Box<dyn FnMut(&FrameLease, &mut LumaFrame)>;

/// Every channel of the colour output equals the luma filter run on that
/// channel alone, across the packed formats, radii (and so the 3x3, 5x5,
/// 7x7 and general rows, vector ones included) and borders.
#[test]
fn color_output_equals_luma_filter_per_channel() {
    let formats = [
        FixtureFormat::Rgb3,
        FixtureFormat::Rgb3FourCc,
        FixtureFormat::Bgr3,
        FixtureFormat::Bg24,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ];
    let (width, height) = (67, 23);
    let pixel = |x: u32, y: u32, c: u32| {
        ((x * 31 + y * 17 + c * 59) ^ (x * y + c * 7)).wrapping_mul(2654435761) as u8 >> 1
            | ((x / 9 + y / 5) as u8 & 1) << 7
    };
    for format in formats {
        let src = color_frame(format, width, height, 7, pixel);
        let channels = color_channels(&src);
        let planes: Vec<FrameLease> = (0..channels as u32)
            .map(|c| {
                let values: Vec<u8> = (0..height)
                    .flat_map(|y| (0..width).map(move |x| pixel(x, y, c)))
                    .collect();
                luma_src(width, height, 3, &values)
            })
            .collect();
        for radius in [1, 2, 3, 4] {
            for border in [
                BorderMode::Clamp,
                BorderMode::Reflect101,
                BorderMode::Mirror,
            ] {
                let config = BlurConfig { radius, border };
                for kind in ["box", "gaussian", "median"] {
                    let mut dst = color_dst_like(&src, format, 1);
                    let args = ColorFrameArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    };
                    let mut run_luma: LumaRun = match kind {
                        "box" => {
                            BoxBlur::new(config).apply_color(args).expect("box");
                            let mut op = BoxBlur::new(config);
                            Box::new(move |src, dst| {
                                op.apply(FrameToFrameArgs {
                                    src: src.into(),
                                    dst,
                                })
                                .expect("box luma")
                            })
                        }
                        "gaussian" => {
                            GaussianBlur::new(config).apply_color(args).expect("gauss");
                            let mut op = GaussianBlur::new(config);
                            Box::new(move |src, dst| {
                                op.apply(FrameToFrameArgs {
                                    src: src.into(),
                                    dst,
                                })
                                .expect("gauss luma")
                            })
                        }
                        _ => {
                            MedianBlur::new(config).apply_color(args).expect("median");
                            let mut op = MedianBlur::new(config);
                            Box::new(move |src, dst| {
                                op.apply(FrameToFrameArgs {
                                    src: src.into(),
                                    dst,
                                })
                                .expect("median luma")
                            })
                        }
                    };
                    let colour = color_pixels(&dst);
                    for (c, plane) in planes.iter().enumerate() {
                        let mut luma = luma_dst(width, height, 2);
                        run_luma(plane, &mut luma);
                        let expected = luma_pixels(&luma);
                        let actual: Vec<u8> =
                            colour.iter().skip(c).step_by(channels).copied().collect();
                        assert_eq!(
                            actual, expected,
                            "{kind} {format:?} radius {radius} {border:?} channel {c}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn color_filters_reuse_planes_and_reject_mismatched_formats() {
    let src = reference_frame();
    let mut blur = GaussianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Reflect101,
    });
    let mut first = color_dst_like(&src, FixtureFormat::Rgb3, 0);
    blur.apply_color(ColorFrameArgs {
        src: (&src).into(),
        dst: &mut first,
    })
    .expect("first");
    let mut second = color_dst_like(&src, FixtureFormat::Rgb3, 0);
    blur.apply_color(ColorFrameArgs {
        src: (&src).into(),
        dst: &mut second,
    })
    .expect("second");
    assert_eq!(color_pixels(&first), color_pixels(&second));

    let mut bgr = color_dst_like(&src, FixtureFormat::Bgr3, 0);
    assert!(matches!(
        blur.apply_color(ColorFrameArgs {
            src: (&src).into(),
            dst: &mut bgr,
        }),
        Err(EidosError::UnsupportedFormat { .. })
    ));
    let grey = luma_src(WIDTH, HEIGHT, 0, &[0; (WIDTH * HEIGHT) as usize]);
    let mut grey_dst = luma_src(WIDTH, HEIGHT, 0, &[0; (WIDTH * HEIGHT) as usize]);
    assert!(matches!(
        blur.apply_color(ColorFrameArgs {
            src: (&grey).into(),
            dst: &mut grey_dst,
        }),
        Err(EidosError::UnsupportedFormat { .. })
    ));
}

#[test]
fn color_bilateral_rgba_weighs_by_colour_and_averages_alpha() {
    // A flat frame stays flat in every channel, alpha included.
    let src = color_frame(FixtureFormat::Rgba, 6, 5, 2, |_, _, c| 40 + c as u8 * 50);
    let mut dst = color_dst_like(&src, FixtureFormat::Rgba, 0);
    BilateralFilter::new(BilateralConfig {
        radius: 2,
        spatial_sigma: 2.0,
        range_sigma: 10.0,
        border: BorderMode::Constant(0),
        spatial_support: BilateralSpatialSupport::Square,
    })
    .apply_color(ColorFrameArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("rgba bilateral");
    let pixels = color_pixels(&dst);
    // Interior pixels average only their equal neighbours; the constant
    // border's zero pixels weigh almost nothing at range sigma 10.
    for pixel in pixels.chunks_exact(4) {
        assert_eq!(pixel, &[40, 90, 140, 190]);
    }
}
