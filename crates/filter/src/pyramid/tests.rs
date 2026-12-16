use super::{
    FrameToOwnedPyramidArgs, ImagePyramid, ImagePyramidConfig, ImagePyramidOutput, LumaFrame,
    copy_yuyv_luma_row, downsample_2x2_native_row,
};
use crate::BorderMode;
use eidos_core::FrameLease;
use eidos_core::FrameLeaseCompat as _;
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

const FORMATS: [FixtureFormat; 10] = [
    FixtureFormat::R8,
    FixtureFormat::Grey,
    FixtureFormat::Nv12,
    FixtureFormat::Yuyv,
    FixtureFormat::Rgb3,
    FixtureFormat::Rgb3FourCc,
    FixtureFormat::Bgr3,
    FixtureFormat::Bg24,
    FixtureFormat::Rgba,
    FixtureFormat::Bgra,
];
const DIMENSIONS: [u32; 18] = [
    1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65, 67,
];

#[test]
fn word_area_row_matches_scalar_oracle_for_odd_sizes_and_extremes() {
    for width in 1usize..=67 {
        let top = (0..width)
            .map(|x| ((x * 197 + width * 29) & 0xff) as u8)
            .collect::<Vec<_>>();
        let bottom = (0..width)
            .map(|x| (255usize.wrapping_sub(x * 113 + width * 17) & 0xff) as u8)
            .collect::<Vec<_>>();
        let dst_width = (width / 2).max(1);
        let mut actual = vec![0xa5; dst_width];
        downsample_2x2_native_row(&top, &bottom, width, &mut actual);

        let expected = (0..dst_width)
            .map(|x| {
                let sx = x * 2;
                let sx1 = (sx + 1).min(width - 1);
                let sum = u32::from(top[sx])
                    + u32::from(top[sx1])
                    + u32::from(bottom[sx])
                    + u32::from(bottom[sx1]);
                ((sum + 2) / 4) as u8
            })
            .collect::<Vec<_>>();
        assert_eq!(actual, expected, "width {width}");
    }

    for value in [0u8, 1, 127, 128, 254, 255] {
        let row = [value; 16];
        let mut actual = [0; 8];
        downsample_2x2_native_row(&row, &row, row.len(), &mut actual);
        assert_eq!(actual, [value; 8]);
    }
}

#[test]
fn word_yuyv_extraction_matches_even_byte_oracle_and_stops_at_visible_width() {
    for width in 1usize..=67 {
        let mut src = vec![0xcc; width * 2 + 8];
        for x in 0..width {
            src[x * 2] = ((x * 181 + width * 47) & 0xff) as u8;
            src[x * 2 + 1] = (x as u8).wrapping_mul(31);
        }
        let mut actual = vec![0xa5; width + 5];
        copy_yuyv_luma_row(&src[..width * 2], &mut actual[..width]);
        let expected = (0..width).map(|x| src[x * 2]).collect::<Vec<_>>();
        assert_eq!(&actual[..width], expected, "width {width}");
        assert_eq!(&actual[width..], &[0xa5; 5], "guard width {width}");
    }
}

#[test]
fn fused_tight_levels_match_padded_two_stage_fallback_for_all_formats_and_sizes() {
    for (format_index, format) in FORMATS.into_iter().enumerate() {
        for width in DIMENSIONS {
            for height in DIMENSIONS {
                assert_fused_matches_fallback(
                    format,
                    format_index,
                    width,
                    height,
                    BorderMode::Clamp,
                );
            }
        }
    }
}

#[test]
fn fused_first_level_preserves_border_and_degenerate_semantics() {
    let borders = [
        BorderMode::Clamp,
        BorderMode::Mirror,
        BorderMode::Repeat,
        BorderMode::Reflect101,
        BorderMode::Constant(37),
        BorderMode::Transparent,
        BorderMode::Skip,
    ];
    let sizes = [(1, 9), (9, 1), (2, 2), (3, 5), (17, 9)];
    for (format_index, format) in [
        FixtureFormat::R8,
        FixtureFormat::Yuyv,
        FixtureFormat::Rgb3,
        FixtureFormat::Bgra,
    ]
    .into_iter()
    .enumerate()
    {
        for border in borders {
            for (width, height) in sizes {
                assert_fused_matches_fallback(format, format_index, width, height, border);
            }
        }
    }
}

#[test]
fn odd_padded_yuyv_pyramid_matches_native_at_every_level() {
    const WIDTH: usize = 17;
    const HEIGHT: usize = 9;

    let mut native = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .format(FixtureFormat::R8)
    .stride_padding(7)
    .build()
    .expect("native pyramid source");
    let mut yuyv = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .format(FixtureFormat::Yuyv)
    .stride_padding(11)
    .build()
    .expect("YUYV pyramid source");

    native
        .visible_rows_mut(0)
        .expect("native rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..WIDTH {
                row.data()[x] = pyramid_test_value(x, y);
            }
        });
    yuyv.visible_rows_mut(0)
        .expect("YUYV rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..WIDTH {
                row.data()[x * 2] = pyramid_test_value(x, y);
                row.data()[x * 2 + 1] = (x as u8).wrapping_mul(29).wrapping_add(y as u8);
            }
        });
    let native_before = native.planes()[0].data().to_vec();
    let yuyv_before = yuyv.planes()[0].data().to_vec();

    let config = ImagePyramidConfig {
        levels: 4,
        border: BorderMode::Clamp,
    };
    let native_output = ImagePyramid::new(config)
        .apply(FrameToOwnedPyramidArgs {
            src: (&native).into(),
        })
        .expect("native pyramid");
    let yuyv_output = ImagePyramid::new(config)
        .apply(FrameToOwnedPyramidArgs {
            src: (&yuyv).into(),
        })
        .expect("YUYV pyramid");

    assert_outputs_match(&native_output, &yuyv_output, "native/YUYV");
    assert_eq!(native.planes()[0].data(), native_before);
    assert_eq!(yuyv.planes()[0].data(), yuyv_before);
}

fn assert_fused_matches_fallback(
    format: FixtureFormat,
    format_index: usize,
    width: u32,
    height: u32,
    border: BorderMode,
) {
    let mut src = FrameFixture::new(FixtureSize { width, height })
        .format(format)
        .stride_padding(3 + (format_index + width as usize + height as usize) % 7)
        .build()
        .unwrap_or_else(|error| panic!("{format:?} {width}x{height} source: {error}"));
    let mut entry = *src.entry();
    entry.timestamp_ns = 10_000 + u64::from(width) * 100 + u64::from(height);
    src.set_entry(entry).expect("set entry");
    src.visible_rows_mut(0)
        .expect("source rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate() {
                *value = ((x * 73
                    + y * 151
                    + format_index * 29
                    + width as usize * 17
                    + height as usize * 11)
                    & 0xff) as u8;
            }
        });
    let source_before = snapshot_planes(&src);
    let config = ImagePyramidConfig { levels: 8, border };

    let mut tight = ImagePyramidOutput::default();
    let tight_result = ImagePyramid::new(config)
        .apply_into(FrameToOwnedPyramidArgs { src: (&src).into() }, &mut tight);
    let mut padded = padded_first_two_levels(width, height);
    let padded_result = ImagePyramid::new(config)
        .apply_into(FrameToOwnedPyramidArgs { src: (&src).into() }, &mut padded);

    let context = format!("{format:?} {width}x{height} {border:?}");
    assert_eq!(
        tight_result.as_ref().err().map(core::mem::discriminant),
        padded_result.as_ref().err().map(core::mem::discriminant),
        "result mismatch for {context}: {tight_result:?} / {padded_result:?}"
    );
    if tight_result.is_ok() {
        assert_outputs_match(&tight, &padded, &context);
    }
    assert_eq!(
        snapshot_planes(&src),
        source_before,
        "source changed for {context}"
    );
    for level in padded.levels.iter().take(2) {
        assert_padding(level.as_frame(), 0xa5, &context);
    }
}

fn padded_first_two_levels(width: u32, height: u32) -> ImagePyramidOutput {
    let mut levels = Vec::with_capacity(2);
    for (width, height) in [(width, height), ((width / 2).max(1), (height / 2).max(1))] {
        let mut frame = FrameFixture::new(FixtureSize { width, height })
            .format(FixtureFormat::R8)
            .stride_padding(5)
            .build()
            .expect("padded pyramid level");
        {
            let mut write = frame.write().expect("write");
            for plane_idx in 0..write.planes() {
                write.plane(plane_idx).expect("plane").data.fill(0xa5);
            }
        }
        levels.push(LumaFrame::from_frame_unchecked(frame));
    }
    ImagePyramidOutput { levels }
}

fn assert_outputs_match(expected: &ImagePyramidOutput, actual: &ImagePyramidOutput, context: &str) {
    assert_eq!(expected.levels.len(), actual.levels.len(), "{context}");
    for (level, (expected, actual)) in expected.levels.iter().zip(&actual.levels).enumerate() {
        let expected_descriptor = expected.as_frame().descriptor();
        let actual_descriptor = actual.as_frame().descriptor();
        assert_eq!(
            (
                expected_descriptor.width,
                expected_descriptor.height,
                expected_descriptor.fourcc,
                expected_descriptor.timestamp,
                expected_descriptor.color_space,
            ),
            (
                actual_descriptor.width,
                actual_descriptor.height,
                actual_descriptor.fourcc,
                actual_descriptor.timestamp,
                actual_descriptor.color_space,
            ),
            "logical descriptor level {level} for {context}"
        );
        assert_eq!(
            visible_plane(expected.as_frame()),
            visible_plane(actual.as_frame()),
            "pixels level {level} for {context}"
        );
    }
}

fn pyramid_test_value(x: usize, y: usize) -> u8 {
    ((x * 181 + y * 73 + (x ^ y) * 19) & 0xff) as u8
}

fn visible_plane(frame: &FrameLease) -> Vec<u8> {
    let rows = frame.visible_rows(0).expect("visible pyramid rows");
    let mut values = Vec::with_capacity(rows.row_bytes() * rows.len());
    for y in 0..rows.len() {
        values.extend_from_slice(rows.row(y).expect("pyramid row").data());
    }
    values
}

fn snapshot_planes(frame: &FrameLease) -> Vec<Vec<u8>> {
    frame
        .planes()
        .into_iter()
        .map(|plane| plane.data().to_vec())
        .collect()
}

fn assert_padding(frame: &FrameLease, expected: u8, context: &str) {
    let rows = frame.visible_rows(0).expect("padded rows");
    let row_bytes = rows.row_bytes();
    let stride = rows.stride();
    let plane = frame.planes().pop().expect("padded plane");
    for y in 0..rows.len() {
        let padding = &plane.data()[y * stride + row_bytes..(y + 1) * stride];
        assert!(
            padding.iter().all(|&value| value == expected),
            "padding level row {y} changed for {context}: {padding:?}"
        );
    }
}

/// Every level of every layout matches a clamp 2x2 area oracle built from
/// the source luma, at every tail width; wide frames report the backend
/// that reduced them.
#[test]
fn every_level_matches_area_oracle_and_reports_reducing_backend() {
    crate::accel::conform_all(
        &[
            (
                "eidos.filter.build_pyramid",
                daedalus_accel::Backend::Neon32,
            ),
            ("eidos.filter.build_pyramid", daedalus_accel::Backend::Rvv),
            (
                "eidos.filter.build_pyramid",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.filter.build_pyramid",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.filter.build_pyramid",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            use eidos_core::{CvBackendKind, CvInstrumentedOp};
            use eidos_test_fixtures::FixturePattern;

            fn reduce(level: &[u8], width: usize, height: usize) -> (Vec<u8>, usize, usize) {
                let (out_width, out_height) = ((width / 2).max(1), (height / 2).max(1));
                let at = |x: usize, y: usize| {
                    u32::from(level[y.min(height - 1) * width + x.min(width - 1)])
                };
                let out = (0..out_width * out_height)
                    .map(|index| {
                        let (x, y) = (2 * (index % out_width), 2 * (index / out_width));
                        ((at(x, y) + at(x + 1, y) + at(x, y + 1) + at(x + 1, y + 1) + 2) / 4) as u8
                    })
                    .collect();
                (out, out_width, out_height)
            }

            for width in (1..=70u32).chain([130, 257, 515]) {
                for format in FORMATS {
                    if format == FixtureFormat::Nv12 && width % 2 == 1 {
                        continue;
                    }
                    let height = if format == FixtureFormat::Nv12 {
                        6
                    } else {
                        5 + width % 3
                    };
                    let src = FrameFixture::new(FixtureSize { width, height })
                        .format(format)
                        .stride_padding(3)
                        .pattern(FixturePattern::DeterministicNoise {
                            seed: 0x9E_0000 ^ width,
                            low: 0,
                            high: 255,
                        })
                        .build()
                        .expect("pyramid source");
                    let rows =
                        eidos_frame::luma_source(&src, eidos_frame::LumaPolicy::PreferNative)
                            .expect("luma")
                            .rows()
                            .expect("rows");
                    let mut level: Vec<u8> = (0..rows.len())
                        .flat_map(|y| {
                            let row = rows.row(y).expect("row");
                            (0..rows.width())
                                .map(|x| row.value(x).expect("luma"))
                                .collect::<Vec<_>>()
                        })
                        .collect();
                    let mut op = ImagePyramid::new(ImagePyramidConfig {
                        levels: 5,
                        border: BorderMode::Clamp,
                    });
                    let output = op
                        .apply(FrameToOwnedPyramidArgs { src: (&src).into() })
                        .expect("pyramid");
                    let (mut level_width, mut level_height) = (width as usize, height as usize);
                    for (index, frame) in output.levels.iter().enumerate() {
                        if index > 0 {
                            (level, level_width, level_height) =
                                reduce(&level, level_width, level_height);
                        }
                        assert_eq!(
                            visible_plane(frame.as_frame()),
                            level,
                            "{format:?} {width}x{height} level {index}"
                        );
                    }
                    if width >= 257 {
                        let (_, backend) = crate::lanes::dispatched_lanes();
                        let expected = if super::vector::vector_reduction() {
                            backend
                        } else {
                            CvBackendKind::ScalarSpecialized
                        };
                        assert_eq!(
                            op.metrics().selected_backend,
                            expected,
                            "{format:?} {width}"
                        );
                    }
                }
            }
        },
    );
}
