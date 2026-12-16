use super::*;

fn resize_linear_double_packed_oracle(
    source: &[u8],
    src_width: usize,
    src_height: usize,
    bytes_per_pixel: usize,
) -> Vec<u8> {
    let dst_width = src_width * 2;
    let dst_height = src_height * 2;
    let mut output = vec![0u8; dst_width * dst_height * bytes_per_pixel];

    for dy in 0..dst_height {
        let (top_y, bottom_y, top_three) = if dy == 0 {
            (0, 0, false)
        } else if dy + 1 == dst_height {
            (src_height - 1, src_height - 1, true)
        } else {
            let top_y = (dy - 1) / 2;
            if dy & 1 == 1 {
                (top_y, top_y + 1, true)
            } else {
                (top_y, top_y + 1, false)
            }
        };

        for dx in 0..dst_width {
            let (left_x, right_x, left_three) = if dx == 0 {
                (0, 0, true)
            } else if dx + 1 == dst_width {
                (src_width - 1, src_width - 1, true)
            } else {
                let left_x = (dx - 1) / 2;
                (left_x, left_x + 1, dx & 1 == 1)
            };

            for channel in 0..bytes_per_pixel {
                let horizontal = |y: usize| {
                    let left =
                        u32::from(source[(y * src_width + left_x) * bytes_per_pixel + channel]);
                    let right =
                        u32::from(source[(y * src_width + right_x) * bytes_per_pixel + channel]);
                    if left_x == right_x {
                        left * 4
                    } else if left_three {
                        left * 3 + right
                    } else {
                        left + right * 3
                    }
                };
                let top = horizontal(top_y);
                let bottom = horizontal(bottom_y);
                let vertical = if top_three {
                    ((top * 3) >> 2) + (bottom >> 2)
                } else {
                    (top >> 2) + ((bottom * 3) >> 2)
                };
                output[(dy * dst_width + dx) * bytes_per_pixel + channel] =
                    ((vertical + 2) >> 2) as u8;
            }
        }
    }

    output
}

fn resize_half_packed_oracle(
    source: &[u8],
    dst_width: usize,
    dst_height: usize,
    bytes_per_pixel: usize,
) -> Vec<u8> {
    let src_width = dst_width * 2;
    let mut output = vec![0u8; dst_width * dst_height * bytes_per_pixel];
    for dy in 0..dst_height {
        for dx in 0..dst_width {
            let source_x = dx * 2;
            let source_y = dy * 2;
            for channel in 0..bytes_per_pixel {
                let at =
                    |x: usize, y: usize| source[(y * src_width + x) * bytes_per_pixel + channel];
                let sum = u16::from(at(source_x, source_y))
                    + u16::from(at(source_x + 1, source_y))
                    + u16::from(at(source_x, source_y + 1))
                    + u16::from(at(source_x + 1, source_y + 1));
                output[(dy * dst_width + dx) * bytes_per_pixel + channel] = ((sum + 2) >> 2) as u8;
            }
        }
    }
    output
}

fn rotate_direct_oracle(
    source: &[u8],
    width: usize,
    height: usize,
    bytes_per_pixel: usize,
    rotation: Rotation,
) -> Vec<u8> {
    let (destination_width, destination_height) = match rotation {
        Rotation::Rotate90 | Rotation::Rotate270 => (height, width),
        Rotation::Rotate180 => (width, height),
    };
    let mut output = vec![0u8; destination_width * destination_height * bytes_per_pixel];

    for destination_y in 0..destination_height {
        for destination_x in 0..destination_width {
            let (source_x, source_y) = match rotation {
                Rotation::Rotate90 => (destination_y, height - 1 - destination_x),
                Rotation::Rotate180 => (width - 1 - destination_x, height - 1 - destination_y),
                Rotation::Rotate270 => (width - 1 - destination_y, destination_x),
            };
            let source_start = (source_y * width + source_x) * bytes_per_pixel;
            let destination_start =
                (destination_y * destination_width + destination_x) * bytes_per_pixel;
            output[destination_start..destination_start + bytes_per_pixel]
                .copy_from_slice(&source[source_start..source_start + bytes_per_pixel]);
        }
    }

    output
}

#[test]
fn crop_reads_padded_stride_and_clips_partial_rect() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .stride_padding(2)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..4 {
                row.data()[x] = (y as u8 * 10) + x as u8;
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .build()
    .expect("dst");

    FrameCropper::new()
        .apply(CropArgs {
            src: (&src).into(),
            dst: &mut dst,
            rect: RectI {
                x: 2,
                y: 1,
                width: 4,
                height: 3,
            },
        })
        .expect("crop");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..2], &[12, 13]);
    assert_eq!(&plane.data()[2..4], &[22, 23]);
}

#[test]
fn crop_preserves_alias_read_write_and_clipped_dimension_error_precedence() {
    let size = FixtureSize {
        width: 4,
        height: 4,
    };
    let unreadable_source = FrameFixture::new(size)
        .build_gpu_only()
        .expect("GPU-only source");
    let mut read_only_destination = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .read_only()
    .build()
    .expect("read-only destination");
    let mismatched_rect = RectI {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
    };

    let unknown_alias_error = FrameCropper::new()
        .apply(CropArgs {
            src: (&unreadable_source).into(),
            dst: &mut read_only_destination,
            rect: mismatched_rect,
        })
        .expect_err("unknown alias relationship");
    assert!(
        matches!(unknown_alias_error, EidosError::InvalidFrameLayout { .. }),
        "unexpected alias precedence: {unknown_alias_error:?}"
    );

    let mut unreadable_destination = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .build_gpu_only()
    .expect("GPU-only destination");
    assert!(matches!(
        FrameCropper::new().apply(CropArgs {
            src: (&unreadable_source).into(),
            dst: &mut unreadable_destination,
            rect: mismatched_rect,
        }),
        Err(EidosError::FrameNotReadable { .. })
    ));

    let readable_source = FrameFixture::new(size).build().expect("readable source");
    assert!(matches!(
        FrameCropper::new().apply(CropArgs {
            src: (&readable_source).into(),
            dst: &mut read_only_destination,
            rect: mismatched_rect,
        }),
        Err(EidosError::FrameNotWritable { .. })
    ));

    let mut writable_destination = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .build()
    .expect("writable destination");
    writable_destination
        .write()
        .expect("write")
        .plane(0)
        .expect("plane")
        .data
        .fill(0xa5);
    let destination_before = writable_destination.planes()[0].data().to_vec();
    assert!(matches!(
        FrameCropper::new().apply(CropArgs {
            src: (&readable_source).into(),
            dst: &mut writable_destination,
            rect: RectI {
                x: i32::MAX,
                y: i32::MAX,
                width: u32::MAX,
                height: u32::MAX,
            },
        }),
        Err(EidosError::IncompatibleFrames { .. })
    ));
    assert_eq!(writable_destination.planes()[0].data(), destination_before);
}

#[test]
fn resize_nearest_and_linear_write_expected_pixels() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let values = if y == 0 { [0, 100] } else { [150, 250] };
            row.data()[0..2].copy_from_slice(&values);
        });

    let mut nearest = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build()
    .expect("nearest dst");
    NearestResizer::new()
        .apply(ResizeArgs {
            src: (&src).into(),
            dst: &mut nearest,
            interpolation: Interpolation::Nearest,
        })
        .expect("nearest resize");
    let plane = nearest.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..4], &[0, 0, 100, 100]);

    let mut linear = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .build()
    .expect("linear dst");
    NearestResizer::new()
        .apply(ResizeArgs {
            src: (&src).into(),
            dst: &mut linear,
            interpolation: Interpolation::Linear,
        })
        .expect("linear resize");
    let plane = linear.planes().pop().expect("plane");
    assert_eq!(plane.data()[4], 125);
}

#[test]
fn linear_double_packed_aliases_preserve_source_padding_and_serial_route() {
    let formats = [
        (FixtureFormat::Rgb3, 3usize),
        (FixtureFormat::Rgb3FourCc, 3),
        (FixtureFormat::Bgr3, 3),
        (FixtureFormat::Bg24, 3),
        (FixtureFormat::Rgba, 4),
        (FixtureFormat::Bgra, 4),
    ];
    let widths = [1usize, 2, 3, 4, 5, 7, 8, 9, 16, 17, 32, 33];
    let heights = [1usize, 2, 3, 4, 5];
    let source_padding = 7usize;
    let destination_padding = 11usize;

    for (format, bytes_per_pixel) in formats {
        for width in widths {
            for height in heights {
                let source_row_bytes = width * bytes_per_pixel;
                let mut src = FrameFixture::new(FixtureSize {
                    width: width as u32,
                    height: height as u32,
                })
                .format(format)
                .stride_padding(source_padding)
                .build()
                .expect("linear-double packed3 source");
                src.visible_rows_mut(0)
                    .expect("linear-double packed3 source rows")
                    .for_each_row_mut(|y, mut row| {
                        for (x, value) in row.data()[..source_row_bytes].iter_mut().enumerate() {
                            let mixed = y
                                .wrapping_mul(113)
                                .wrapping_add(x.wrapping_mul(29))
                                .wrapping_add(width.wrapping_mul(17))
                                .wrapping_add(height.wrapping_mul(11));
                            *value = match mixed % 7 {
                                0 => 0,
                                1 => 255,
                                _ => mixed as u8,
                            };
                        }
                    });
                let source = visible_plane_bytes(&src, source_row_bytes, height);
                let expected =
                    resize_linear_double_packed_oracle(&source, width, height, bytes_per_pixel);
                let source_storage_before = src
                    .planes()
                    .pop()
                    .expect("linear-double packed3 source plane")
                    .data()
                    .to_vec();

                let dst_width = width * 2;
                let dst_height = height * 2;
                let destination_row_bytes = dst_width * bytes_per_pixel;
                let mut dst = FrameFixture::new(FixtureSize {
                    width: dst_width as u32,
                    height: dst_height as u32,
                })
                .format(format)
                .stride_padding(destination_padding)
                .build()
                .expect("linear-double packed3 destination");
                let mut op = NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);
                op.apply(ResizeArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                    interpolation: Interpolation::Linear,
                })
                .expect("linear-double packed3 resize");

                assert_eq!(
                    visible_plane_bytes(&dst, destination_row_bytes, dst_height),
                    expected,
                    "format={format:?} width={width} height={height}"
                );
                assert_padding_bytes(&dst, destination_row_bytes, dst_height, destination_padding);
                assert_padding_bytes(&src, source_row_bytes, height, source_padding);
                assert_eq!(
                    src.planes()
                        .pop()
                        .expect("linear-double packed3 source plane after resize")
                        .data(),
                    source_storage_before,
                    "source format={format:?} width={width} height={height}"
                );
                assert_eq!(op.metrics().selected_path, CvPathKind::Native);
                // Rows, paired or alone, run on the lanes where they win.
                let lanes = crate::resize::linear_double_lanes(bytes_per_pixel);
                assert_eq!(
                    op.metrics().selected_backend,
                    if lanes {
                        super::vector_routes::vector_backend()
                    } else {
                        CvBackendKind::ScalarSpecialized
                    }
                );
                assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
                assert_eq!(op.metrics().worker_threads, 1);
                assert_eq!(op.metrics().input_format, Some(format.fourcc()));
                assert_eq!(op.metrics().output_format, Some(format.fourcc()));
            }
        }
    }
}

#[test]
fn resize_metrics_report_native_path_roi_and_supported_paths() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let values = if y == 0 { [0, 100] } else { [150, 250] };
            row.data()[0..2].copy_from_slice(&values);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build()
    .expect("dst");
    let mut op = NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);

    op.apply_roi(ResizeRoiArgs {
        src: (&src).into(),
        dst: &mut dst,
        src_roi: RectI {
            x: 0,
            y: 0,
            width: 2,
            height: 2,
        },
        interpolation: Interpolation::Nearest,
    })
    .expect("resize");

    assert_eq!(op.metrics().selected_path, CvPathKind::Native);
    assert_eq!(op.metrics().input_format, Some(FourCc::R8));
    assert_eq!(op.metrics().roi_dimensions.expect("roi").width, 2);
    assert_eq!(op.metrics().counters.input_pixels_read, 4);
    assert_eq!(op.metrics().counters.output_pixels_written, 16);
    assert_eq!(op.metrics().counters.input_bytes_read, 4);
    assert_eq!(op.metrics().counters.output_bytes_written, 16);
    assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(op.metrics().worker_threads, 1);
    assert_eq!(op.metrics().events[0].kind, CvEventKind::SelectedNativePath);

    let path = cv_path_declaration(NearestResizer::supported_paths(), FourCc::R8, FourCc::R8)
        .expect("path");
    assert_eq!(path.path_kind, CvPathKind::Native);
    assert_eq!(path.io_shape.input_reads_per_pixel, 1);
}

#[cfg(feature = "rayon")]
#[test]
fn linear_double_large_r8_rayon_matches_exact_serial_oracle_and_preserves_storage() {
    const SRC_WIDTH: usize = 513;
    const SRC_HEIGHT: usize = 257;
    const DST_WIDTH: usize = SRC_WIDTH * 2;
    const DST_HEIGHT: usize = SRC_HEIGHT * 2;
    const SOURCE_PADDING: usize = 7;
    const DESTINATION_PADDING: usize = 11;

    let src = FrameFixture::new(FixtureSize {
        width: SRC_WIDTH as u32,
        height: SRC_HEIGHT as u32,
    })
    .stride_padding(SOURCE_PADDING)
    .pattern(FixturePattern::DeterministicNoise {
        seed: 0x2d0_b1e5,
        low: 0,
        high: 255,
    })
    .build()
    .expect("large exact-2x R8 source");
    let source_visible = visible_luma_bytes(&src, SRC_WIDTH, SRC_HEIGHT);
    let expected = resize_linear_double_packed_oracle(&source_visible, SRC_WIDTH, SRC_HEIGHT, 1);
    let source_storage_before = src
        .planes()
        .pop()
        .expect("large exact-2x R8 source plane")
        .data()
        .to_vec();

    let destination_size = FixtureSize {
        width: DST_WIDTH as u32,
        height: DST_HEIGHT as u32,
    };
    let mut serial_dst = FrameFixture::new(destination_size)
        .stride_padding(DESTINATION_PADDING)
        .build()
        .expect("large exact-2x serial destination");
    let mut rayon_dst = FrameFixture::new(destination_size)
        .stride_padding(DESTINATION_PADDING)
        .build()
        .expect("large exact-2x Rayon destination");
    let mut serial_op = NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);
    let mut rayon_op = NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("single-thread exact-2x pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("two-thread exact-2x pool");

    serial_pool
        .install(|| {
            serial_op.apply(ResizeArgs {
                src: (&src).into(),
                dst: &mut serial_dst,
                interpolation: Interpolation::Linear,
            })
        })
        .expect("large exact-2x serial resize");
    parallel_pool
        .install(|| {
            rayon_op.apply(ResizeArgs {
                src: (&src).into(),
                dst: &mut rayon_dst,
                interpolation: Interpolation::Linear,
            })
        })
        .expect("large exact-2x Rayon resize");

    assert_eq!(
        visible_luma_bytes(&serial_dst, DST_WIDTH, DST_HEIGHT),
        expected,
        "serial exact-2x output must match the fixed-point oracle"
    );
    assert_eq!(
        visible_luma_bytes(&rayon_dst, DST_WIDTH, DST_HEIGHT),
        expected,
        "Rayon exact-2x output must match the fixed-point oracle"
    );
    assert_padding_bytes(&serial_dst, DST_WIDTH, DST_HEIGHT, DESTINATION_PADDING);
    assert_padding_bytes(&rayon_dst, DST_WIDTH, DST_HEIGHT, DESTINATION_PADDING);
    assert_padding_bytes(&src, SRC_WIDTH, SRC_HEIGHT, SOURCE_PADDING);
    assert_eq!(
        src.planes()
            .pop()
            .expect("large exact-2x R8 source plane after resize")
            .data(),
        source_storage_before,
        "exact-2x resize must not mutate source pixels or padding"
    );

    // Row pairs, serial or on Rayon bands, run on the lanes where they win.
    let backend = if crate::resize::linear_double_lanes(1) {
        super::vector_routes::vector_backend()
    } else {
        CvBackendKind::ScalarSpecialized
    };
    for (op, parallelism, workers, backend) in [
        (&serial_op, CvParallelismKind::Serial, 1u16, backend),
        (&rayon_op, CvParallelismKind::Rayon, 2u16, backend),
    ] {
        let metrics = op.metrics();
        assert_eq!(metrics.selected_path, CvPathKind::Native);
        assert_eq!(metrics.selected_backend, backend);
        assert_eq!(metrics.selected_parallelism, parallelism);
        assert_eq!(metrics.worker_threads, workers);
        assert_eq!(metrics.input_format, Some(FourCc::R8));
        assert_eq!(metrics.output_format, Some(FourCc::R8));
        assert_eq!(
            metrics.counters.input_pixels_read,
            (SRC_WIDTH * SRC_HEIGHT) as u64
        );
        assert_eq!(
            metrics.counters.output_pixels_written,
            (DST_WIDTH * DST_HEIGHT) as u64
        );
        assert_eq!(
            metrics.counters.input_bytes_read,
            (SRC_WIDTH * SRC_HEIGHT) as u64
        );
        assert_eq!(
            metrics.counters.output_bytes_written,
            (DST_WIDTH * DST_HEIGHT) as u64
        );
    }
}

#[cfg(feature = "rayon")]
#[test]
fn linear_resize_parallel_rows_match_serial_rows_and_preserve_padding() {
    let src_size = FixtureSize {
        width: 513,
        height: 513,
    };
    let dst_size = FixtureSize {
        width: 512,
        height: 512,
    };
    let src = FrameFixture::new(src_size)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x6e0_2026,
            low: 0,
            high: 255,
        })
        .build()
        .expect("src");
    let mut serial_dst = FrameFixture::new(dst_size)
        .stride_padding(5)
        .build()
        .expect("serial dst");
    let mut rayon_dst = FrameFixture::new(dst_size)
        .stride_padding(5)
        .build()
        .expect("rayon dst");
    let mut serial_op = NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);
    let mut rayon_op = NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");

    serial_pool
        .install(|| {
            serial_op.apply(ResizeArgs {
                src: (&src).into(),
                dst: &mut serial_dst,
                interpolation: Interpolation::Linear,
            })
        })
        .expect("serial resize");
    parallel_pool
        .install(|| {
            rayon_op.apply(ResizeArgs {
                src: (&src).into(),
                dst: &mut rayon_dst,
                interpolation: Interpolation::Linear,
            })
        })
        .expect("parallel resize");

    assert_eq!(
        visible_luma_bytes(&rayon_dst, 512, 512),
        visible_luma_bytes(&serial_dst, 512, 512)
    );
    assert_padding_bytes(&serial_dst, 512, 512, 5);
    assert_padding_bytes(&rayon_dst, 512, 512, 5);
    assert_eq!(
        serial_op.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(serial_op.metrics().worker_threads, 1);
    assert_eq!(
        rayon_op.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(rayon_op.metrics().worker_threads, 2);
}

#[test]
fn area_resize_downscales_integer_ratios() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..4 {
                row.data()[x] = (y as u8 * 10) + x as u8;
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .build()
    .expect("dst");

    NearestResizer::new()
        .apply(ResizeArgs {
            src: (&src).into(),
            dst: &mut dst,
            interpolation: Interpolation::Area,
        })
        .expect("area resize");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..4], &[6, 8, 26, 28]);
}

#[test]
fn half_area_and_linear_packed_aliases_match_oracle_and_preserve_storage() {
    let widths = [
        1usize, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65,
    ];
    let heights = [1usize, 2, 3, 5];
    let source_padding = 7usize;
    let destination_padding = 11usize;

    for (format, bpp) in [
        (FixtureFormat::Rgb3, 3usize),
        (FixtureFormat::Rgb3FourCc, 3),
        (FixtureFormat::Bgr3, 3),
        (FixtureFormat::Bg24, 3),
        (FixtureFormat::Rgba, 4),
        (FixtureFormat::Bgra, 4),
    ] {
        for dst_width in widths {
            for dst_height in heights {
                let src_width = dst_width * 2;
                let src_height = dst_height * 2;
                let source_row_bytes = src_width * bpp;
                let mut src = FrameFixture::new(FixtureSize {
                    width: src_width as u32,
                    height: src_height as u32,
                })
                .format(format)
                .stride_padding(source_padding)
                .build()
                .expect("packed half source");
                src.visible_rows_mut(0)
                    .expect("packed half source rows")
                    .for_each_row_mut(|y, mut row| {
                        for (x, value) in row.data()[..source_row_bytes].iter_mut().enumerate() {
                            let mixed = y
                                .wrapping_mul(113)
                                .wrapping_add(x.wrapping_mul(29))
                                .wrapping_add(dst_width.wrapping_mul(17))
                                .wrapping_add(dst_height.wrapping_mul(11));
                            *value = match mixed % 7 {
                                0 => 0,
                                1 => 255,
                                _ => mixed as u8,
                            };
                        }
                    });
                let source = visible_plane_bytes(&src, source_row_bytes, src_height);
                let source_storage = src.planes()[0].data().to_vec();
                let expected = resize_half_packed_oracle(&source, dst_width, dst_height, bpp);
                let destination_row_bytes = dst_width * bpp;
                let mut mode_outputs = Vec::with_capacity(2);

                for interpolation in [Interpolation::Area, Interpolation::Linear] {
                    let mut dst = FrameFixture::new(FixtureSize {
                        width: dst_width as u32,
                        height: dst_height as u32,
                    })
                    .format(format)
                    .stride_padding(destination_padding)
                    .build()
                    .expect("packed half destination");
                    let mut op = NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);
                    op.apply(ResizeArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        interpolation,
                    })
                    .expect("packed half resize");

                    let actual = visible_plane_bytes(&dst, destination_row_bytes, dst_height);
                    assert_eq!(
                        actual, expected,
                        "format={format:?} interpolation={interpolation:?} \
                         width={dst_width} height={dst_height}"
                    );
                    assert_padding_bytes(
                        &dst,
                        destination_row_bytes,
                        dst_height,
                        destination_padding,
                    );
                    assert_eq!(op.metrics().selected_path, CvPathKind::Native);
                    // Packed rows run the vector lanes where their route
                    // takes them; the rest stay on word code.
                    let lanes = match bpp {
                        3 => crate::resize::half_lanes(crate::resize::HalfRow::AreaPacked3),
                        4 => crate::resize::half_lanes(crate::resize::HalfRow::AreaPacked4),
                        _ => false,
                    };
                    assert_eq!(
                        op.metrics().selected_backend != CvBackendKind::ScalarSpecialized,
                        lanes,
                        "backend {:?}",
                        op.metrics().selected_backend
                    );
                    assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
                    assert_eq!(op.metrics().worker_threads, 1);
                    mode_outputs.push(actual);
                }

                assert_eq!(
                    mode_outputs[0], mode_outputs[1],
                    "area/linear format={format:?} width={dst_width} height={dst_height}"
                );
                assert_padding_bytes(&src, source_row_bytes, src_height, source_padding);
                assert_eq!(
                    src.planes()[0].data(),
                    source_storage,
                    "source format={format:?} width={dst_width} height={dst_height}"
                );
            }
        }
    }
}

#[test]
fn nearest_half_packed3_aliases_match_even_pixel_oracle_and_preserve_storage() {
    let widths = [
        1usize, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65,
    ];
    let heights = [1usize, 2, 3, 5];
    let source_padding = 7usize;
    let destination_padding = 11usize;

    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Rgb3FourCc,
        FixtureFormat::Bgr3,
        FixtureFormat::Bg24,
    ] {
        for dst_width in widths {
            for dst_height in heights {
                let src_width = dst_width * 2;
                let src_height = dst_height * 2;
                let source_row_bytes = src_width * 3;
                let mut src = FrameFixture::new(FixtureSize {
                    width: src_width as u32,
                    height: src_height as u32,
                })
                .format(format)
                .stride_padding(source_padding)
                .build()
                .expect("packed3 nearest-half source");
                src.visible_rows_mut(0)
                    .expect("packed3 nearest-half source rows")
                    .for_each_row_mut(|y, mut row| {
                        for (x, value) in row.data()[..source_row_bytes].iter_mut().enumerate() {
                            let mixed = y
                                .wrapping_mul(113)
                                .wrapping_add(x.wrapping_mul(29))
                                .wrapping_add(dst_width.wrapping_mul(17))
                                .wrapping_add(dst_height.wrapping_mul(11));
                            *value = match mixed % 7 {
                                0 => 0,
                                1 => 255,
                                _ => mixed as u8,
                            };
                        }
                    });
                let source = visible_plane_bytes(&src, source_row_bytes, src_height);
                let source_storage = src.planes()[0].data().to_vec();
                let mut expected = Vec::with_capacity(dst_width * dst_height * 3);
                for destination_y in 0..dst_height {
                    let source_row = destination_y * 2 * source_row_bytes;
                    for destination_x in 0..dst_width {
                        let source_pixel = source_row + destination_x * 6;
                        expected.extend_from_slice(&source[source_pixel..source_pixel + 3]);
                    }
                }

                let destination_row_bytes = dst_width * 3;
                let mut dst = FrameFixture::new(FixtureSize {
                    width: dst_width as u32,
                    height: dst_height as u32,
                })
                .format(format)
                .stride_padding(destination_padding)
                .build()
                .expect("packed3 nearest-half destination");
                dst.write()
                    .expect("write")
                    .plane(0)
                    .expect("plane")
                    .data
                    .fill(0xa5);
                let mut op = NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);
                op.apply(ResizeArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                    interpolation: Interpolation::Nearest,
                })
                .expect("packed3 nearest-half resize");

                assert_eq!(
                    visible_plane_bytes(&dst, destination_row_bytes, dst_height),
                    expected,
                    "format={format:?} width={dst_width} height={dst_height}"
                );
                assert_padding_bytes(&dst, destination_row_bytes, dst_height, destination_padding);
                assert_padding_bytes(&src, source_row_bytes, src_height, source_padding);
                assert_eq!(
                    src.planes()[0].data(),
                    source_storage,
                    "source format={format:?} width={dst_width} height={dst_height}"
                );
                assert_eq!(op.metrics().selected_path, CvPathKind::Native);
                assert_eq!(
                    op.metrics().selected_backend != CvBackendKind::ScalarSpecialized,
                    crate::resize::half_lanes(crate::resize::HalfRow::NearestPacked3),
                    "backend {:?}",
                    op.metrics().selected_backend
                );
                assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
                assert_eq!(op.metrics().worker_threads, 1);
            }
        }
    }
}

#[test]
fn luma_area_pyramid_allocates_and_builds_levels() {
    let src = eidos_core::LumaFrame::from_frame_unchecked(luma_frame(
        4,
        4,
        0,
        &[0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
    ));
    let mut pyramid = allocate_luma_area_pyramid(4, 4, 2).expect("pyramid");
    let mut resizer = NearestResizer::new();

    build_luma_area_pyramid(&mut resizer, &src, &mut pyramid).expect("build pyramid");

    assert_eq!(pyramid.len(), 2);
    assert_eq!(pyramid[0].as_frame().descriptor().width, 4);
    assert_eq!(pyramid[1].as_frame().descriptor().width, 2);
    assert_eq!(
        visible_luma_bytes(pyramid[1].as_frame(), 2, 2),
        vec![5, 9, 21, 25]
    );
}

#[test]
fn half_area_resize_reports_specialized_backend() {
    let source = [
        0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150,
    ];
    let src = luma_frame(4, 4, 0, &source);
    let mut dst = luma_frame(2, 2, 0, &[0; 4]);
    let mut op = NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);

    op.apply(ResizeArgs {
        src: (&src).into(),
        dst: &mut dst,
        interpolation: Interpolation::Area,
    })
    .expect("half area resize");

    assert_eq!(visible_luma_bytes(&dst, 2, 2), vec![25, 45, 105, 125]);
    let backend = op.metrics().selected_backend;
    assert!(
        matches!(
            backend,
            CvBackendKind::ScalarSpecialized
                | CvBackendKind::PortableSimd
                | CvBackendKind::X86Sse2
                | CvBackendKind::X86Avx2
                | eidos_frame::NEON_BACKEND
                | CvBackendKind::Rvv
        ),
        "unexpected backend: {backend:?}"
    );
}

#[cfg(feature = "simd")]
fn expected_half_resize_backend(interpolation: Interpolation, dst_width: usize) -> CvBackendKind {
    if interpolation == Interpolation::Area
        && crate::resize::half_lanes(crate::resize::HalfRow::AreaLuma)
    {
        return super::vector_routes::vector_backend();
    }
    if dst_width < eidos_frame::row_kernels::simd::U8_LANES {
        return CvBackendKind::ScalarSpecialized;
    }
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    {
        if eidos_frame::neon_ready() {
            eidos_frame::NEON_BACKEND
        } else {
            CvBackendKind::ScalarSpecialized
        }
    }
    #[cfg(all(
        not(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        )),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    {
        CvBackendKind::X86Sse2
    }
    #[cfg(not(any(
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    {
        if eidos_frame::row_kernels::simd::is_hardware_accelerated() {
            CvBackendKind::PortableSimd
        } else {
            CvBackendKind::ScalarSpecialized
        }
    }
}

#[cfg(feature = "simd")]
#[test]
fn half_resize_simd_prefixes_and_scalar_tails_match_full_frame_oracles() {
    for dst_width in [1usize, 7, 15, 16, 17, 31, 32, 33, 257] {
        let src_width = dst_width * 2;
        let src_height = 4usize;
        let dst_height = 2usize;
        let source = (0..src_width * src_height)
            .map(|index| {
                index
                    .wrapping_mul(73)
                    .wrapping_add(index.wrapping_mul(index).wrapping_mul(19)) as u8
            })
            .collect::<Vec<_>>();
        let src = luma_frame(src_width as u32, src_height as u32, 11, &source);

        for interpolation in [Interpolation::Nearest, Interpolation::Area] {
            let mut dst = luma_frame(
                dst_width as u32,
                dst_height as u32,
                7,
                &vec![0; dst_width * dst_height],
            );
            let mut op = NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);
            op.apply(ResizeArgs {
                src: (&src).into(),
                dst: &mut dst,
                interpolation,
            })
            .expect("half resize");

            let expected = match interpolation {
                Interpolation::Nearest => {
                    resize_nearest_oracle(&source, src_width, src_height, dst_width, dst_height)
                }
                Interpolation::Area => {
                    resize_area_oracle(&source, src_width, src_height, dst_width, dst_height)
                }
                _ => unreachable!("test covers half nearest and area only"),
            };
            assert_eq!(
                visible_luma_bytes(&dst, dst_width, dst_height),
                expected,
                "{interpolation:?} width={dst_width}"
            );
            assert_padding_bytes(&dst, dst_width, dst_height, 7);
            assert_eq!(
                op.metrics().selected_backend,
                expected_half_resize_backend(interpolation, dst_width),
                "{interpolation:?} width={dst_width}"
            );
        }
    }
}

#[cfg(all(feature = "simd", feature = "rayon"))]
#[test]
fn half_resize_simd_rayon_matches_serial_on_large_padded_frames() {
    let src_size = FixtureSize {
        width: 2050,
        height: 1026,
    };
    let dst_size = FixtureSize {
        width: 1025,
        height: 513,
    };
    let src = FrameFixture::new(src_size)
        .stride_padding(13)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x2d5c_a11e,
            low: 0,
            high: 255,
        })
        .build()
        .expect("src");
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .expect("parallel pool");

    for interpolation in [Interpolation::Nearest, Interpolation::Area] {
        let mut serial_dst = FrameFixture::new(dst_size)
            .stride_padding(9)
            .build()
            .expect("serial dst");
        let mut parallel_dst = FrameFixture::new(dst_size)
            .stride_padding(9)
            .build()
            .expect("parallel dst");
        let mut serial_op = NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);
        let mut parallel_op = NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);

        serial_pool
            .install(|| {
                serial_op.apply(ResizeArgs {
                    src: (&src).into(),
                    dst: &mut serial_dst,
                    interpolation,
                })
            })
            .expect("serial resize");
        parallel_pool
            .install(|| {
                parallel_op.apply(ResizeArgs {
                    src: (&src).into(),
                    dst: &mut parallel_dst,
                    interpolation,
                })
            })
            .expect("parallel resize");

        assert_eq!(
            visible_luma_bytes(&parallel_dst, 1025, 513),
            visible_luma_bytes(&serial_dst, 1025, 513),
            "{interpolation:?}"
        );
        assert_padding_bytes(&serial_dst, 1025, 513, 9);
        assert_padding_bytes(&parallel_dst, 1025, 513, 9);
        assert_eq!(
            serial_op.metrics().selected_backend,
            expected_half_resize_backend(interpolation, 1025)
        );
        assert_eq!(
            parallel_op.metrics().selected_backend,
            expected_half_resize_backend(interpolation, 1025)
        );
        assert_eq!(
            serial_op.metrics().selected_parallelism,
            CvParallelismKind::Serial
        );
        assert_eq!(serial_op.metrics().worker_threads, 1);
        if cfg!(target_arch = "aarch64") {
            assert_eq!(
                parallel_op.metrics().selected_parallelism,
                CvParallelismKind::Serial
            );
            assert_eq!(parallel_op.metrics().worker_threads, 1);
        } else {
            assert_eq!(
                parallel_op.metrics().selected_parallelism,
                CvParallelismKind::Rayon
            );
            assert_eq!(parallel_op.metrics().worker_threads, 4);
        }
    }
}

#[test]
fn resize_luma_modes_match_full_frame_oracles() {
    let source = [
        3, 17, 29, 43, 61, 71, 83, 97, 109, 127, 139, 149, 163, 181, 193, 211, 223, 227, 239, 251,
    ];
    let src = luma_frame(5, 4, 3, &source);

    let mut nearest = luma_frame(7, 3, 2, &[0; 21]);
    NearestResizer::new()
        .apply(ResizeArgs {
            src: (&src).into(),
            dst: &mut nearest,
            interpolation: Interpolation::Nearest,
        })
        .expect("nearest resize");
    assert_eq!(
        visible_luma_bytes(&nearest, 7, 3),
        resize_nearest_oracle(&source, 5, 4, 7, 3)
    );

    let mut linear = luma_frame(4, 6, 1, &[0; 24]);
    NearestResizer::new()
        .apply(ResizeArgs {
            src: (&src).into(),
            dst: &mut linear,
            interpolation: Interpolation::Linear,
        })
        .expect("linear resize");
    assert_eq!(
        visible_luma_bytes(&linear, 4, 6),
        resize_linear_oracle(&source, 5, 4, 4, 6)
    );

    let area_source = [
        2, 4, 6, 8, 10, 12, 20, 22, 24, 26, 28, 30, 40, 42, 44, 46, 48, 50, 60, 62, 64, 66, 68, 70,
    ];
    let area_src = luma_frame(6, 4, 5, &area_source);
    let mut area = luma_frame(3, 2, 4, &[0; 6]);
    NearestResizer::new()
        .apply(ResizeArgs {
            src: (&area_src).into(),
            dst: &mut area,
            interpolation: Interpolation::Area,
        })
        .expect("area resize");
    assert_eq!(
        visible_luma_bytes(&area, 3, 2),
        resize_area_oracle(&area_source, 6, 4, 3, 2)
    );
}

#[test]
fn area_quarter_fast_path_matches_packed_oracle_and_preserves_padding() {
    for (format, bpp) in [
        (FixtureFormat::R8, 1usize),
        (FixtureFormat::Rgb3, 3),
        (FixtureFormat::Rgba, 4),
    ] {
        let src_width = 12usize;
        let src_height = 8usize;
        let dst_width = 3usize;
        let dst_height = 2usize;
        let src = FrameFixture::new(FixtureSize {
            width: src_width as u32,
            height: src_height as u32,
        })
        .format(format)
        .stride_padding(5)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x0A4E_A004,
            low: 0,
            high: 255,
        })
        .build()
        .expect("quarter-area source");
        let source = visible_plane_bytes(&src, src_width * bpp, src_height);
        let mut dst = FrameFixture::new(FixtureSize {
            width: dst_width as u32,
            height: dst_height as u32,
        })
        .format(format)
        .stride_padding(7)
        .build()
        .expect("quarter-area destination");

        NearestResizer::new()
            .apply(ResizeArgs {
                src: (&src).into(),
                dst: &mut dst,
                interpolation: Interpolation::Area,
            })
            .expect("quarter-area resize");

        let mut expected = vec![0u8; dst_width * dst_height * bpp];
        for dy in 0..dst_height {
            for dx in 0..dst_width {
                for channel in 0..bpp {
                    let mut sum = 0u16;
                    for oy in 0..4 {
                        for ox in 0..4 {
                            let source_index =
                                ((dy * 4 + oy) * src_width + dx * 4 + ox) * bpp + channel;
                            sum += u16::from(source[source_index]);
                        }
                    }
                    expected[(dy * dst_width + dx) * bpp + channel] = ((sum + 8) >> 4) as u8;
                }
            }
        }
        assert_eq!(
            visible_plane_bytes(&dst, dst_width * bpp, dst_height),
            expected,
            "format {format:?}"
        );
        assert_padding_bytes(&dst, dst_width * bpp, dst_height, 7);
    }
}

#[test]
fn packed4_nearest_quarter_facade_matches_oracle_padding_and_scalar_route() {
    const SOURCE_PADDING: usize = 7;
    const DESTINATION_PADDING: usize = 11;

    for format in [FixtureFormat::Rgba, FixtureFormat::Bgra] {
        for dst_width in [1usize, 3, 4, 5, 17, 33] {
            for dst_height in [1usize, 3, 5] {
                let src_width = dst_width * 4;
                let src_height = dst_height * 4;
                let source_row_bytes = src_width * 4;
                let mut src = FrameFixture::new(FixtureSize {
                    width: src_width as u32,
                    height: src_height as u32,
                })
                .format(format)
                .stride_padding(SOURCE_PADDING)
                .build()
                .expect("packed4 nearest-quarter source");
                src.visible_rows_mut(0)
                    .expect("packed4 nearest-quarter source rows")
                    .for_each_row_mut(|y, mut row| {
                        for (x, value) in row.data()[..source_row_bytes].iter_mut().enumerate() {
                            let mixed = y
                                .wrapping_mul(113)
                                .wrapping_add(x.wrapping_mul(29))
                                .wrapping_add(dst_width.wrapping_mul(17))
                                .wrapping_add(dst_height.wrapping_mul(11));
                            *value = match mixed % 7 {
                                0 => 0,
                                1 => 255,
                                _ => mixed as u8,
                            };
                        }
                    });
                let source = visible_plane_bytes(&src, source_row_bytes, src_height);
                let source_storage = src.planes()[0].data().to_vec();
                let mut expected = Vec::with_capacity(dst_width * dst_height * 4);
                for destination_y in 0..dst_height {
                    let source_row = destination_y * 4 * source_row_bytes;
                    for destination_x in 0..dst_width {
                        let source_pixel = source_row + destination_x * 16;
                        expected.extend_from_slice(&source[source_pixel..source_pixel + 4]);
                    }
                }

                let destination_row_bytes = dst_width * 4;
                let mut dst = FrameFixture::new(FixtureSize {
                    width: dst_width as u32,
                    height: dst_height as u32,
                })
                .format(format)
                .stride_padding(DESTINATION_PADDING)
                .build()
                .expect("packed4 nearest-quarter destination");
                dst.write()
                    .expect("write")
                    .plane(0)
                    .expect("plane")
                    .data
                    .fill(0xa5);
                let mut op = NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);
                op.apply(ResizeArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                    interpolation: Interpolation::Nearest,
                })
                .expect("packed4 nearest-quarter resize");

                assert_eq!(
                    visible_plane_bytes(&dst, destination_row_bytes, dst_height),
                    expected,
                    "format={format:?} width={dst_width} height={dst_height}"
                );
                assert_padding_bytes(&dst, destination_row_bytes, dst_height, DESTINATION_PADDING);
                assert_padding_bytes(&src, source_row_bytes, src_height, SOURCE_PADDING);
                assert_eq!(
                    src.planes()[0].data(),
                    source_storage,
                    "source format={format:?} width={dst_width} height={dst_height}"
                );
                assert_eq!(op.metrics().selected_path, CvPathKind::Native);
                assert_eq!(
                    op.metrics().selected_backend,
                    CvBackendKind::ScalarSpecialized
                );
                assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
                assert_eq!(op.metrics().worker_threads, 1);
                assert_eq!(op.metrics().input_format, Some(format.fourcc()));
                assert_eq!(op.metrics().output_format, Some(format.fourcc()));
            }
        }
    }
}

#[test]
fn resize_luma_modes_preserve_padding_on_one_column_frames() {
    let source = [10, 35, 60, 90, 120];
    let src = luma_frame(1, 5, 3, &source);

    let mut nearest = luma_frame(1, 3, 2, &[0; 3]);
    NearestResizer::new()
        .apply(ResizeArgs {
            src: (&src).into(),
            dst: &mut nearest,
            interpolation: Interpolation::Nearest,
        })
        .expect("one-column nearest resize");
    assert_eq!(
        visible_luma_bytes(&nearest, 1, 3),
        resize_nearest_oracle(&source, 1, 5, 1, 3)
    );
    assert_padding_bytes(&nearest, 1, 3, 2);

    let mut linear = luma_frame(1, 4, 2, &[0; 4]);
    NearestResizer::new()
        .apply(ResizeArgs {
            src: (&src).into(),
            dst: &mut linear,
            interpolation: Interpolation::Linear,
        })
        .expect("one-column linear resize");
    assert_eq!(
        visible_luma_bytes(&linear, 1, 4),
        resize_linear_oracle(&source, 1, 5, 1, 4)
    );
    assert_padding_bytes(&linear, 1, 4, 2);
}

#[test]
fn packed_color_and_roi_resize_paths_use_first_plane_pixels() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("packed src");
    src.visible_rows_mut(0)
        .expect("packed rows")
        .for_each_row_mut(|_, mut row| row.data()[0..6].copy_from_slice(&[0, 1, 2, 3, 4, 5]));
    let mut packed = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("packed dst");

    NearestResizer::new()
        .apply(ResizeArgs {
            src: (&src).into(),
            dst: &mut packed,
            interpolation: Interpolation::Nearest,
        })
        .expect("packed resize");
    let plane = packed.planes().pop().expect("packed plane");
    assert_eq!(&plane.data()[0..12], &[0, 1, 2, 0, 1, 2, 3, 4, 5, 3, 4, 5]);

    let mut roi_src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .build()
    .expect("roi src");
    roi_src
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[0..4].copy_from_slice(&[9, 10, 11, 12]));
    let mut roi_dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("roi dst");

    NearestResizer::new()
        .apply_roi(ResizeRoiArgs {
            src: (&roi_src).into(),
            dst: &mut roi_dst,
            src_roi: RectI {
                x: 1,
                y: 0,
                width: 2,
                height: 1,
            },
            interpolation: Interpolation::Nearest,
        })
        .expect("roi resize");
    let plane = roi_dst.planes().pop().expect("roi plane");
    assert_eq!(&plane.data()[0..2], &[10, 11]);
}

#[test]
fn rotate_non_square_frame_requires_destination_with_swapped_dimensions() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 3,
    })
    .build()
    .expect("src");
    let mut wrong = FrameFixture::new(FixtureSize {
        width: 2,
        height: 3,
    })
    .build()
    .expect("wrong dst");

    let err = match FrameRotator::new().apply(RotateArgs {
        src: (&src).into(),
        dst: &mut wrong,
        rotation: Rotation::Rotate90,
    }) {
        Ok(_) => panic!("rotation with wrong destination shape should fail"),
        Err(err) => err,
    };

    assert!(matches!(err, EidosError::IncompatibleFrames { .. }));
}

#[test]
fn flip_writes_to_matching_destination() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let values = if y == 0 { [1, 2, 3] } else { [4, 5, 6] };
            row.data()[0..3].copy_from_slice(&values);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .build()
    .expect("dst");

    let mut op = FrameFlipper::new().with_metrics_level(CvMetricsLevel::Summary);
    op.apply(FlipArgs {
        src: (&src).into(),
        dst: &mut dst,
        axis: FlipAxis::Both,
    })
    .expect("flip");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[6, 5, 4]);
    assert_eq!(&plane.data()[3..6], &[3, 2, 1]);
    assert_eq!(op.metrics().selected_path, CvPathKind::Native);
    assert_eq!(
        op.metrics().selected_backend,
        super::vector_routes::expected_reverse_backend(1)
    );
    assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(op.metrics().worker_threads, 1);
    assert!(cv_path_declaration(FrameFlipper::supported_paths(), FourCc::R8, FourCc::R8).is_some());
}

#[test]
fn flip_rotate_and_crop_supported_paths_are_exactly_the_direct_writable_layouts() {
    let expected = [
        FourCc::R8,
        FourCc::GREY,
        FourCc::RG24,
        FourCc::RGB3,
        FourCc::BGR3,
        FourCc::BG24,
        FourCc::RGBA,
        FourCc::BGRA,
    ];

    for (operation_id, paths) in [
        (
            CvOperationId::GeometryFrameFlipper,
            FrameFlipper::supported_paths(),
        ),
        (
            CvOperationId::GeometryFrameRotator,
            FrameRotator::supported_paths(),
        ),
        (
            CvOperationId::GeometryFrameCropper,
            FrameCropper::supported_paths(),
        ),
    ] {
        assert_eq!(paths.len(), expected.len());
        for (path, format) in paths.iter().zip(expected) {
            assert_eq!(path.operation_id, operation_id);
            assert_eq!(path.path_kind, CvPathKind::Native);
            assert_eq!(path.input_format, format);
            assert_eq!(path.output_format, format);
        }
    }
}

#[test]
fn crop_direct_layouts_share_rectangular_copy_and_preserve_padding_source_and_metrics() {
    let formats = [
        (FixtureFormat::R8, 1usize),
        (FixtureFormat::Grey, 1),
        (FixtureFormat::Rgb3, 3),
        (FixtureFormat::Rgb3FourCc, 3),
        (FixtureFormat::Bgr3, 3),
        (FixtureFormat::Bg24, 3),
        (FixtureFormat::Rgba, 4),
        (FixtureFormat::Bgra, 4),
    ];
    const SOURCE_WIDTH: u32 = 9;
    const SOURCE_HEIGHT: u32 = 7;
    const DESTINATION_WIDTH: u32 = 4;
    const DESTINATION_HEIGHT: u32 = 3;
    let rect = RectI {
        x: 2,
        y: 2,
        width: DESTINATION_WIDTH,
        height: DESTINATION_HEIGHT,
    };

    for (format, bytes_per_pixel) in formats {
        let source_row_bytes = SOURCE_WIDTH as usize * bytes_per_pixel;
        let destination_row_bytes = DESTINATION_WIDTH as usize * bytes_per_pixel;
        let source = FrameFixture::new(FixtureSize {
            width: SOURCE_WIDTH,
            height: SOURCE_HEIGHT,
        })
        .format(format)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xc20f_0000 ^ bytes_per_pixel as u32,
            low: 0,
            high: 255,
        })
        .build()
        .expect("crop source");
        let source_visible = visible_plane_bytes(&source, source_row_bytes, SOURCE_HEIGHT as usize);
        let source_storage = source.planes()[0].data().to_vec();
        let expected = (0..DESTINATION_HEIGHT as usize)
            .flat_map(|dy| {
                let start =
                    (rect.y as usize + dy) * source_row_bytes + rect.x as usize * bytes_per_pixel;
                source_visible[start..start + destination_row_bytes]
                    .iter()
                    .copied()
            })
            .collect::<Vec<_>>();
        let mut destination = FrameFixture::new(FixtureSize {
            width: DESTINATION_WIDTH,
            height: DESTINATION_HEIGHT,
        })
        .format(format)
        .stride_padding(11)
        .build()
        .expect("crop destination");
        destination
            .write()
            .expect("write")
            .plane(0)
            .expect("plane")
            .data
            .fill(0xa5);
        let mut operation = FrameCropper::new().with_metrics_level(CvMetricsLevel::Summary);

        operation
            .apply(CropArgs {
                src: (&source).into(),
                dst: &mut destination,
                rect,
            })
            .expect("direct-layout crop");

        assert_eq!(
            visible_plane_bytes(
                &destination,
                destination_row_bytes,
                DESTINATION_HEIGHT as usize,
            ),
            expected,
            "format={format:?}"
        );
        assert_padding_bytes(
            &destination,
            destination_row_bytes,
            DESTINATION_HEIGHT as usize,
            11,
        );
        assert_eq!(
            source.planes()[0].data(),
            source_storage,
            "source changed for {format:?}"
        );
        assert_eq!(operation.metrics().selected_path, CvPathKind::Native);
        assert_eq!(
            operation.metrics().selected_backend,
            CvBackendKind::ScalarSpecialized
        );
        assert_eq!(
            operation.metrics().selected_parallelism,
            CvParallelismKind::Serial
        );
        assert_eq!(operation.metrics().worker_threads, 1);
        let visible_bytes =
            u64::from(DESTINATION_WIDTH) * u64::from(DESTINATION_HEIGHT) * bytes_per_pixel as u64;
        assert_eq!(operation.metrics().counters.input_bytes_read, visible_bytes);
        assert_eq!(
            operation.metrics().counters.output_bytes_written,
            visible_bytes
        );
    }
}

#[test]
fn vertical_flip_direct_layouts_preserve_pixels_padding_source_and_metrics() {
    let formats = [
        (FixtureFormat::R8, 1usize),
        (FixtureFormat::Grey, 1),
        (FixtureFormat::Rgb3, 3),
        (FixtureFormat::Rgb3FourCc, 3),
        (FixtureFormat::Bgr3, 3),
        (FixtureFormat::Bg24, 3),
        (FixtureFormat::Rgba, 4),
        (FixtureFormat::Bgra, 4),
    ];
    let width = 17u32;
    let height = 5u32;

    for (format, bytes_per_pixel) in formats {
        let row_bytes = width as usize * bytes_per_pixel;
        let src = FrameFixture::new(FixtureSize { width, height })
            .format(format)
            .stride_padding(7)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x51de_7001 ^ bytes_per_pixel as u32,
                low: 0,
                high: 255,
            })
            .build()
            .expect("vertical source");
        let source_visible = visible_plane_bytes(&src, row_bytes, height as usize);
        let source_storage = src.planes()[0].data().to_vec();
        let expected = source_visible
            .chunks_exact(row_bytes)
            .rev()
            .flatten()
            .copied()
            .collect::<Vec<_>>();
        let mut dst = FrameFixture::new(FixtureSize { width, height })
            .format(format)
            .stride_padding(11)
            .build()
            .expect("vertical destination");
        dst.write()
            .expect("write")
            .plane(0)
            .expect("plane")
            .data
            .fill(0xa5);
        let mut op = FrameFlipper::new().with_metrics_level(CvMetricsLevel::Summary);

        op.apply(FlipArgs {
            src: (&src).into(),
            dst: &mut dst,
            axis: FlipAxis::Vertical,
        })
        .expect("vertical flip");

        assert_eq!(
            visible_plane_bytes(&dst, row_bytes, height as usize),
            expected,
            "format={format:?}"
        );
        assert_padding_bytes(&dst, row_bytes, height as usize, 11);
        assert_eq!(src.planes()[0].data(), source_storage, "format={format:?}");
        assert_eq!(op.metrics().selected_path, CvPathKind::Native);
        assert_eq!(
            op.metrics().selected_backend,
            CvBackendKind::ScalarSpecialized
        );
        assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
        assert_eq!(op.metrics().worker_threads, 1);
        let visible_bytes = u64::from(width) * u64::from(height) * bytes_per_pixel as u64;
        assert_eq!(op.metrics().counters.input_bytes_read, visible_bytes);
        assert_eq!(op.metrics().counters.output_bytes_written, visible_bytes);
    }
}

#[test]
fn flip_and_rotate_reject_read_only_chroma_layouts_without_writing_or_claiming_a_route() {
    for format in [FixtureFormat::Nv12, FixtureFormat::Yuyv] {
        let src = FrameFixture::new(FixtureSize {
            width: 4,
            height: 4,
        })
        .format(format)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xc470_4a01,
            low: 0,
            high: 255,
        })
        .build()
        .expect("read-only chroma source");
        let source_before = src
            .planes()
            .into_iter()
            .map(|plane| plane.data().to_vec())
            .collect::<Vec<_>>();

        let mut flip_dst = FrameFixture::new(FixtureSize {
            width: 4,
            height: 4,
        })
        .format(format)
        .build()
        .expect("read-only chroma flip destination");
        {
            let mut write = flip_dst.write().expect("write");
            for plane_idx in 0..write.planes() {
                write.plane(plane_idx).expect("plane").data.fill(0xa5);
            }
        }
        let flip_before = flip_dst
            .planes()
            .into_iter()
            .map(|plane| plane.data().to_vec())
            .collect::<Vec<_>>();
        let mut flipper = FrameFlipper::new().with_metrics_level(CvMetricsLevel::Summary);

        let flip_error = flipper
            .apply(FlipArgs {
                src: (&src).into(),
                dst: &mut flip_dst,
                axis: FlipAxis::Both,
            })
            .expect_err("read-only chroma flip must be rejected");

        assert!(matches!(flip_error, EidosError::UnsupportedFormat { .. }));
        assert_eq!(
            flip_dst
                .planes()
                .into_iter()
                .map(|plane| plane.data().to_vec())
                .collect::<Vec<_>>(),
            flip_before,
            "format={format:?}"
        );
        assert_eq!(flipper.metrics().selected_path, CvPathKind::Unsupported);
        assert_eq!(flipper.metrics().selected_backend, CvBackendKind::Unknown);
        assert_eq!(
            flipper.metrics().selected_parallelism,
            CvParallelismKind::Unknown
        );
        assert_eq!(
            src.planes()
                .into_iter()
                .map(|plane| plane.data().to_vec())
                .collect::<Vec<_>>(),
            source_before,
            "flip source format={format:?}"
        );

        for rotation in [Rotation::Rotate90, Rotation::Rotate270, Rotation::Rotate180] {
            let mut rotate_dst = FrameFixture::new(FixtureSize {
                width: 4,
                height: 4,
            })
            .format(format)
            .build()
            .expect("read-only chroma rotate destination");
            {
                let mut write = rotate_dst.write().expect("write");
                for plane_idx in 0..write.planes() {
                    write.plane(plane_idx).expect("plane").data.fill(0x5a);
                }
            }
            let rotate_before = rotate_dst
                .planes()
                .into_iter()
                .map(|plane| plane.data().to_vec())
                .collect::<Vec<_>>();
            let mut rotator = FrameRotator::new().with_metrics_level(CvMetricsLevel::Summary);

            let rotate_error = rotator
                .apply(RotateArgs {
                    src: (&src).into(),
                    dst: &mut rotate_dst,
                    rotation,
                })
                .expect_err("read-only chroma rotation must be rejected");

            assert!(matches!(rotate_error, EidosError::UnsupportedFormat { .. }));
            assert_eq!(
                rotate_dst
                    .planes()
                    .into_iter()
                    .map(|plane| plane.data().to_vec())
                    .collect::<Vec<_>>(),
                rotate_before,
                "destination format={format:?} rotation={rotation:?}"
            );
            assert_eq!(rotator.metrics().selected_path, CvPathKind::Unsupported);
            assert_eq!(rotator.metrics().selected_backend, CvBackendKind::Unknown);
            assert_eq!(
                rotator.metrics().selected_parallelism,
                CvParallelismKind::Unknown
            );
            assert_eq!(rotator.metrics().worker_threads, 0);
            assert_eq!(
                src.planes()
                    .into_iter()
                    .map(|plane| plane.data().to_vec())
                    .collect::<Vec<_>>(),
                source_before,
                "source format={format:?} rotation={rotation:?}"
            );
        }
    }
}

#[cfg(feature = "rayon")]
#[test]
fn flip_parallel_rows_match_full_frame_oracle_and_preserve_padding() {
    // Over a megabyte: flips are copies, which run on Rayon only from there.
    let size = FixtureSize {
        width: 1024,
        height: 1040,
    };
    let src = FrameFixture::new(size)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xf11f_2026,
            low: 0,
            high: 255,
        })
        .build()
        .expect("src");
    let source = visible_luma_bytes(&src, 1024, 1040);
    let expected = flip_luma_oracle(&source, 1024, 1040, FlipAxis::Both);
    let mut dst = FrameFixture::new(size)
        .stride_padding(5)
        .build()
        .expect("dst");
    let mut op = FrameFlipper::new().with_metrics_level(CvMetricsLevel::Summary);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("pool");

    pool.install(|| {
        op.apply(FlipArgs {
            src: (&src).into(),
            dst: &mut dst,
            axis: FlipAxis::Both,
        })
    })
    .expect("flip");

    assert_eq!(visible_luma_bytes(&dst, 1024, 1040), expected);
    assert_padding_bytes(&dst, 1024, 1040, 5);
    if cfg!(target_arch = "aarch64") {
        assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
        assert_eq!(op.metrics().worker_threads, 1);
    } else {
        assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Rayon);
        assert_eq!(op.metrics().worker_threads, 2);
    }
}

#[test]
fn rotate_flip_and_crop_luma_match_full_frame_oracles() {
    crate::accel::conform_scalar(&["eidos.geometry.crop"], || {
        let source = [1, 2, 3, 4, 10, 20, 30, 40, 100, 110, 120, 130];
        let src = luma_frame(4, 3, 3, &source);

        for (rotation, dst_width, dst_height) in [
            (Rotation::Rotate90, 3, 4),
            (Rotation::Rotate180, 4, 3),
            (Rotation::Rotate270, 3, 4),
        ] {
            let mut dst = luma_frame(
                dst_width as u32,
                dst_height as u32,
                2,
                &vec![0; dst_width * dst_height],
            );
            FrameRotator::new()
                .apply(RotateArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                    rotation,
                })
                .expect("rotate");
            assert_eq!(
                visible_luma_bytes(&dst, dst_width, dst_height),
                rotate_luma_oracle(&source, 4, 3, rotation),
                "rotation {rotation:?}"
            );
        }

        for axis in [FlipAxis::Horizontal, FlipAxis::Vertical, FlipAxis::Both] {
            let mut dst = luma_frame(4, 3, 2, &[0; 12]);
            FrameFlipper::new()
                .apply(FlipArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                    axis,
                })
                .expect("flip");
            assert_eq!(
                visible_luma_bytes(&dst, 4, 3),
                flip_luma_oracle(&source, 4, 3, axis),
                "axis {axis:?}"
            );
        }

        let mut crop = luma_frame(2, 2, 4, &[0; 4]);
        let rect = RectI {
            x: 1,
            y: 1,
            width: 2,
            height: 2,
        };
        FrameCropper::new()
            .apply(CropArgs {
                src: (&src).into(),
                dst: &mut crop,
                rect,
            })
            .expect("crop");
        assert_eq!(
            visible_luma_bytes(&crop, 2, 2),
            crop_luma_oracle(&source, 4, rect)
        );
    });
}

#[test]
fn rotate_flip_and_crop_luma_match_one_column_oracles_without_touching_padding() {
    let source = [4, 30, 80, 150, 220];
    let src = luma_frame(1, 5, 2, &source);

    for (rotation, dst_width, dst_height) in [
        (Rotation::Rotate90, 5, 1),
        (Rotation::Rotate180, 1, 5),
        (Rotation::Rotate270, 5, 1),
    ] {
        let mut dst = luma_frame(
            dst_width as u32,
            dst_height as u32,
            3,
            &vec![0; dst_width * dst_height],
        );
        FrameRotator::new()
            .apply(RotateArgs {
                src: (&src).into(),
                dst: &mut dst,
                rotation,
            })
            .expect("one-column rotate");

        assert_eq!(
            visible_luma_bytes(&dst, dst_width, dst_height),
            rotate_luma_oracle(&source, 1, 5, rotation),
            "rotation {rotation:?}"
        );
        assert_padding_bytes(&dst, dst_width, dst_height, 3);
    }

    for axis in [FlipAxis::Horizontal, FlipAxis::Vertical, FlipAxis::Both] {
        let mut dst = luma_frame(1, 5, 3, &[0; 5]);
        FrameFlipper::new()
            .apply(FlipArgs {
                src: (&src).into(),
                dst: &mut dst,
                axis,
            })
            .expect("one-column flip");

        assert_eq!(
            visible_luma_bytes(&dst, 1, 5),
            flip_luma_oracle(&source, 1, 5, axis),
            "axis {axis:?}"
        );
        assert_padding_bytes(&dst, 1, 5, 3);
    }

    let rect = RectI {
        x: 0,
        y: 1,
        width: 1,
        height: 3,
    };
    let mut crop = luma_frame(1, 3, 3, &[0; 3]);
    FrameCropper::new()
        .apply(CropArgs {
            src: (&src).into(),
            dst: &mut crop,
            rect,
        })
        .expect("one-column crop");
    assert_eq!(
        visible_luma_bytes(&crop, 1, 3),
        crop_luma_oracle(&source, 1, rect)
    );
    assert_padding_bytes(&crop, 1, 3, 3);
}

#[test]
fn rotate_preserves_packed_pixel_channel_groups() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 3,
    })
    .format(FixtureFormat::Bgr3)
    .stride_padding(2)
    .build()
    .expect("packed src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let values = match y {
                0 => [1, 2, 3, 4, 5, 6],
                1 => [10, 11, 12, 13, 14, 15],
                _ => [20, 21, 22, 23, 24, 25],
            };
            row.data()[0..6].copy_from_slice(&values);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Bgr3)
    .stride_padding(1)
    .build()
    .expect("packed dst");

    FrameRotator::new()
        .apply(RotateArgs {
            src: (&src).into(),
            dst: &mut dst,
            rotation: Rotation::Rotate90,
        })
        .expect("packed rotate");

    let plane = dst.planes().pop().expect("plane");
    let stride = plane.stride();
    assert_eq!(&plane.data()[0..9], &[20, 21, 22, 10, 11, 12, 1, 2, 3]);
    assert_eq!(
        &plane.data()[stride..stride + 9],
        &[23, 24, 25, 13, 14, 15, 4, 5, 6]
    );
}

#[test]
fn quarter_turn_word_tiles_cover_all_direct_layout_tails_and_padding() {
    let formats = [
        (FixtureFormat::R8, 1usize),
        (FixtureFormat::Grey, 1),
        (FixtureFormat::Rgb3, 3),
        (FixtureFormat::Rgb3FourCc, 3),
        (FixtureFormat::Bgr3, 3),
        (FixtureFormat::Bg24, 3),
        (FixtureFormat::Rgba, 4),
        (FixtureFormat::Bgra, 4),
    ];
    let heights = [1u32, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17];

    for (format, bpp) in formats {
        for width in 1..=41u32 {
            for height in heights {
                let row_bytes = width as usize * bpp;
                let mut src = FrameFixture::new(FixtureSize { width, height })
                    .format(format)
                    .stride_padding((width as usize % 7) + 1)
                    .build()
                    .expect("quarter-turn source");
                src.visible_rows_mut(0)
                    .expect("quarter-turn source rows")
                    .for_each_row_mut(|y, mut row| {
                        for (x, value) in row.data()[..row_bytes].iter_mut().enumerate() {
                            *value = y
                                .wrapping_mul(131)
                                .wrapping_add(x.wrapping_mul(29))
                                .wrapping_add(width as usize * 17)
                                .wrapping_add(height as usize * 11)
                                as u8;
                        }
                    });
                let source = visible_plane_bytes(&src, row_bytes, height as usize);
                let source_storage = src.planes()[0].data().to_vec();

                for rotation in [Rotation::Rotate90, Rotation::Rotate270] {
                    let destination_padding = (height as usize % 5) + 3;
                    let mut dst = FrameFixture::new(FixtureSize {
                        width: height,
                        height: width,
                    })
                    .format(format)
                    .stride_padding(destination_padding)
                    .build()
                    .expect("quarter-turn destination");
                    dst.write()
                        .expect("write")
                        .plane(0)
                        .expect("plane")
                        .data
                        .fill(0xa5);

                    FrameRotator::new()
                        .apply(RotateArgs {
                            src: (&src).into(),
                            dst: &mut dst,
                            rotation,
                        })
                        .expect("quarter-turn");

                    assert_eq!(
                        visible_plane_bytes(&dst, height as usize * bpp, width as usize),
                        rotate_direct_oracle(
                            &source,
                            width as usize,
                            height as usize,
                            bpp,
                            rotation,
                        ),
                        "format={format:?} width={width} height={height} rotation={rotation:?}"
                    );
                    assert_padding_bytes(
                        &dst,
                        height as usize * bpp,
                        width as usize,
                        destination_padding,
                    );
                }
                assert_eq!(
                    src.planes()[0].data(),
                    source_storage,
                    "source format={format:?} width={width} height={height}"
                );
            }
        }
    }
}

#[test]
fn quarter_turn_later_bands_and_tiles_cover_all_direct_layouts() {
    let formats = [
        (FixtureFormat::R8, 1usize),
        (FixtureFormat::Grey, 1),
        (FixtureFormat::Rgb3, 3),
        (FixtureFormat::Rgb3FourCc, 3),
        (FixtureFormat::Bgr3, 3),
        (FixtureFormat::Bg24, 3),
        (FixtureFormat::Rgba, 4),
        (FixtureFormat::Bgra, 4),
    ];
    let widths = [47u32, 48, 49, 63, 64, 65, 95, 96, 97];
    let heights = [23u32, 24, 25, 31, 32, 33, 64, 70];

    for (format, bytes_per_pixel) in formats {
        for width in widths {
            for height in heights {
                let source_row_bytes = width as usize * bytes_per_pixel;
                let mut src = FrameFixture::new(FixtureSize { width, height })
                    .format(format)
                    .stride_padding(17)
                    .build()
                    .expect("later-band quarter-turn source");
                src.visible_rows_mut(0)
                    .expect("later-band quarter-turn source rows")
                    .for_each_row_mut(|y, mut row| {
                        for (x, value) in row.data()[..source_row_bytes].iter_mut().enumerate() {
                            *value = y
                                .wrapping_mul(193)
                                .wrapping_add(x.wrapping_mul(47))
                                .wrapping_add(width as usize * 23)
                                .wrapping_add(height as usize * 31)
                                as u8;
                        }
                    });
                let source = visible_plane_bytes(&src, source_row_bytes, height as usize);
                let source_storage = src.planes()[0].data().to_vec();

                for rotation in [Rotation::Rotate90, Rotation::Rotate270] {
                    let destination_row_bytes = height as usize * bytes_per_pixel;
                    let mut dst = FrameFixture::new(FixtureSize {
                        width: height,
                        height: width,
                    })
                    .format(format)
                    .stride_padding(13)
                    .build()
                    .expect("later-band quarter-turn destination");
                    dst.write()
                        .expect("write")
                        .plane(0)
                        .expect("plane")
                        .data
                        .fill(0xa5);

                    FrameRotator::new()
                        .apply(RotateArgs {
                            src: (&src).into(),
                            dst: &mut dst,
                            rotation,
                        })
                        .expect("later-band quarter-turn");

                    assert_eq!(
                        visible_plane_bytes(&dst, destination_row_bytes, width as usize),
                        rotate_direct_oracle(
                            &source,
                            width as usize,
                            height as usize,
                            bytes_per_pixel,
                            rotation,
                        ),
                        "format={format:?} width={width} height={height} rotation={rotation:?}"
                    );
                    assert_padding_bytes(&dst, destination_row_bytes, width as usize, 13);
                }

                assert_eq!(
                    src.planes()[0].data(),
                    source_storage,
                    "source format={format:?} width={width} height={height}"
                );
            }
        }
    }
}

#[test]
fn quarter_turn_luma_source_blocks_cover_block_boundaries_and_padding() {
    // Heights straddle the 128-row source blocks of the paired luma tiles,
    // including partial final blocks and non-multiple-of-8 row tails.
    let widths = [16u32, 40, 48];
    let heights = [127u32, 128, 129, 136, 263];

    for width in widths {
        for height in heights {
            let mut src = FrameFixture::new(FixtureSize { width, height })
                .format(FixtureFormat::Grey)
                .stride_padding(9)
                .build()
                .expect("blocked luma quarter-turn source");
            src.visible_rows_mut(0)
                .expect("blocked luma quarter-turn source rows")
                .for_each_row_mut(|y, mut row| {
                    for (x, value) in row.data()[..width as usize].iter_mut().enumerate() {
                        *value = y.wrapping_mul(131).wrapping_add(x.wrapping_mul(29)) as u8;
                    }
                });
            let source = visible_plane_bytes(&src, width as usize, height as usize);

            for rotation in [Rotation::Rotate90, Rotation::Rotate270] {
                let mut dst = FrameFixture::new(FixtureSize {
                    width: height,
                    height: width,
                })
                .format(FixtureFormat::Grey)
                .stride_padding(11)
                .build()
                .expect("blocked luma quarter-turn destination");
                dst.write()
                    .expect("write")
                    .plane(0)
                    .expect("plane")
                    .data
                    .fill(0xa5);

                FrameRotator::new()
                    .apply(RotateArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        rotation,
                    })
                    .expect("blocked luma quarter-turn");

                assert_eq!(
                    visible_plane_bytes(&dst, height as usize, width as usize),
                    rotate_direct_oracle(&source, width as usize, height as usize, 1, rotation),
                    "width={width} height={height} rotation={rotation:?}"
                );
                assert_padding_bytes(&dst, height as usize, width as usize, 11);
            }
        }
    }
}

#[test]
fn quarter_turn_scalar_metrics_cover_luma_packed3_and_packed4() {
    let width = 37u32;
    let height = 29u32;

    for (format, bytes_per_pixel) in [
        (FixtureFormat::R8, 1usize),
        (FixtureFormat::Rgb3, 3),
        (FixtureFormat::Bgra, 4),
    ] {
        let source_row_bytes = width as usize * bytes_per_pixel;
        let src = FrameFixture::new(FixtureSize { width, height })
            .format(format)
            .stride_padding(7)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x90c0_2026 ^ bytes_per_pixel as u32,
                low: 0,
                high: 255,
            })
            .build()
            .expect("scalar-metrics quarter-turn source");
        let source = visible_plane_bytes(&src, source_row_bytes, height as usize);
        let source_storage = src.planes()[0].data().to_vec();
        let pixels = u64::from(width) * u64::from(height);
        let visible_bytes = pixels * bytes_per_pixel as u64;

        for rotation in [Rotation::Rotate90, Rotation::Rotate270] {
            let destination_row_bytes = height as usize * bytes_per_pixel;
            let mut dst = FrameFixture::new(FixtureSize {
                width: height,
                height: width,
            })
            .format(format)
            .stride_padding(5)
            .build()
            .expect("scalar-metrics quarter-turn destination");
            dst.write()
                .expect("write")
                .plane(0)
                .expect("plane")
                .data
                .fill(0xa5);
            let mut op = FrameRotator::new().with_metrics_level(CvMetricsLevel::Summary);

            op.apply(RotateArgs {
                src: (&src).into(),
                dst: &mut dst,
                rotation,
            })
            .expect("scalar-metrics quarter-turn");

            assert_eq!(
                visible_plane_bytes(&dst, destination_row_bytes, width as usize),
                rotate_direct_oracle(
                    &source,
                    width as usize,
                    height as usize,
                    bytes_per_pixel,
                    rotation,
                ),
                "format={format:?} rotation={rotation:?}"
            );
            assert_padding_bytes(&dst, destination_row_bytes, width as usize, 5);
            assert_eq!(
                src.planes()[0].data(),
                source_storage,
                "source format={format:?} rotation={rotation:?}"
            );
            assert_eq!(
                op.metrics().operation_id,
                CvOperationId::GeometryFrameRotator
            );
            assert_eq!(op.metrics().selected_path, CvPathKind::Native);
            // Luma turns run lane tiles where `store2` zips natively.
            let lanes = crate::transform::rotate_lanes(bytes_per_pixel);
            assert_eq!(
                op.metrics().selected_backend != CvBackendKind::ScalarSpecialized,
                lanes,
                "backend {:?}",
                op.metrics().selected_backend
            );
            assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
            assert_eq!(op.metrics().worker_threads, 1);
            assert_eq!(op.metrics().input_format, Some(format.fourcc()));
            assert_eq!(op.metrics().output_format, Some(format.fourcc()));
            assert_eq!(
                op.metrics().dimensions,
                Some(eidos_core::CvDimensions { width, height })
            );
            assert_eq!(op.metrics().counters.input_pixels_read, pixels);
            assert_eq!(op.metrics().counters.output_pixels_written, pixels);
            assert_eq!(op.metrics().counters.input_bytes_read, visible_bytes);
            assert_eq!(op.metrics().counters.output_bytes_written, visible_bytes);
        }
    }
}

#[cfg(feature = "rayon")]
#[test]
fn quarter_turn_parallel_bands_match_oracles_and_preserve_padding() {
    let width = 513usize;
    let height = 512usize;
    let src = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .stride_padding(7)
    .pattern(FixturePattern::DeterministicNoise {
        seed: 0x9027_2026,
        low: 0,
        high: 255,
    })
    .build()
    .expect("parallel quarter-turn source");
    let source = visible_luma_bytes(&src, width, height);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel quarter-turn pool");

    for rotation in [Rotation::Rotate90, Rotation::Rotate270] {
        let mut dst = FrameFixture::new(FixtureSize {
            width: height as u32,
            height: width as u32,
        })
        .stride_padding(5)
        .build()
        .expect("parallel quarter-turn destination");
        dst.write()
            .expect("write")
            .plane(0)
            .expect("plane")
            .data
            .fill(0xa5);
        let mut op = FrameRotator::new().with_metrics_level(CvMetricsLevel::Summary);

        pool.install(|| {
            op.apply(RotateArgs {
                src: (&src).into(),
                dst: &mut dst,
                rotation,
            })
        })
        .expect("parallel quarter-turn");

        assert_eq!(
            visible_luma_bytes(&dst, height, width),
            rotate_luma_oracle(&source, width, height, rotation),
            "rotation={rotation:?}"
        );
        assert_padding_bytes(&dst, height, width, 5);
        if cfg!(target_arch = "aarch64") {
            assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
            assert_eq!(op.metrics().worker_threads, 1);
        } else {
            assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Rayon);
            assert_eq!(op.metrics().worker_threads, 2);
        }
    }
}

#[cfg(feature = "rayon")]
#[test]
fn quarter_turn_parallel_packed_layouts_match_oracles_padding_and_metrics() {
    let width = 513usize;
    let height = 512usize;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel packed quarter-turn pool");

    for (format, bytes_per_pixel) in [(FixtureFormat::Rgb3, 3usize), (FixtureFormat::Bgra, 4)] {
        let source_row_bytes = width * bytes_per_pixel;
        let src = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .format(format)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x90ca_2026 ^ bytes_per_pixel as u32,
            low: 0,
            high: 255,
        })
        .build()
        .expect("parallel packed quarter-turn source");
        let source = visible_plane_bytes(&src, source_row_bytes, height);
        let source_storage = src.planes()[0].data().to_vec();
        let pixels = (width as u64) * (height as u64);
        let visible_bytes = pixels * bytes_per_pixel as u64;

        for rotation in [Rotation::Rotate90, Rotation::Rotate270] {
            let destination_row_bytes = height * bytes_per_pixel;
            let mut dst = FrameFixture::new(FixtureSize {
                width: height as u32,
                height: width as u32,
            })
            .format(format)
            .stride_padding(5)
            .build()
            .expect("parallel packed quarter-turn destination");
            dst.write()
                .expect("write")
                .plane(0)
                .expect("plane")
                .data
                .fill(0xa5);
            let mut op = FrameRotator::new().with_metrics_level(CvMetricsLevel::Summary);

            pool.install(|| {
                op.apply(RotateArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                    rotation,
                })
            })
            .expect("parallel packed quarter-turn");

            assert_eq!(
                visible_plane_bytes(&dst, destination_row_bytes, width),
                rotate_direct_oracle(&source, width, height, bytes_per_pixel, rotation),
                "format={format:?} rotation={rotation:?}"
            );
            assert_padding_bytes(&dst, destination_row_bytes, width, 5);
            assert_eq!(
                src.planes()[0].data(),
                source_storage,
                "source format={format:?} rotation={rotation:?}"
            );
            assert_eq!(
                op.metrics().operation_id,
                CvOperationId::GeometryFrameRotator
            );
            assert_eq!(op.metrics().selected_path, CvPathKind::Native);
            assert_eq!(
                op.metrics().selected_backend,
                if crate::transform::rotate_lanes(bytes_per_pixel) {
                    super::vector_routes::vector_backend()
                } else {
                    CvBackendKind::ScalarSpecialized
                }
            );
            if cfg!(target_arch = "aarch64") {
                assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
                assert_eq!(op.metrics().worker_threads, 1);
            } else {
                assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Rayon);
                assert_eq!(op.metrics().worker_threads, 2);
            }
            assert_eq!(op.metrics().input_format, Some(format.fourcc()));
            assert_eq!(op.metrics().output_format, Some(format.fourcc()));
            assert_eq!(
                op.metrics().dimensions,
                Some(eidos_core::CvDimensions {
                    width: width as u32,
                    height: height as u32,
                })
            );
            assert_eq!(op.metrics().counters.input_pixels_read, pixels);
            assert_eq!(op.metrics().counters.output_pixels_written, pixels);
            assert_eq!(op.metrics().counters.input_bytes_read, visible_bytes);
            assert_eq!(op.metrics().counters.output_bytes_written, visible_bytes);
        }
    }
}

#[test]
fn horizontal_flip_and_rotate_180_cover_word_tails_for_every_direct_layout() {
    let formats = [
        (FixtureFormat::R8, 1usize),
        (FixtureFormat::Grey, 1),
        (FixtureFormat::Rgb3, 3),
        (FixtureFormat::Rgb3FourCc, 3),
        (FixtureFormat::Bgr3, 3),
        (FixtureFormat::Bg24, 3),
        (FixtureFormat::Rgba, 4),
        (FixtureFormat::Bgra, 4),
    ];
    let widths = [
        1u32, 2, 3, 4, 5, 7, 8, 9, 11, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129,
    ];
    for (format, bpp) in formats {
        for width in widths {
            let height = 3u32;
            let row_bytes = width as usize * bpp;
            let mut src = FrameFixture::new(FixtureSize { width, height })
                .format(format)
                .stride_padding(7)
                .build()
                .expect("tail-layout source");
            src.visible_rows_mut(0)
                .expect("tail-layout rows")
                .for_each_row_mut(|y, mut row| {
                    for (x, value) in row.data()[..row_bytes].iter_mut().enumerate() {
                        *value = (y * 67 + x * 13 + width as usize) as u8;
                    }
                });
            let source = visible_plane_bytes(&src, row_bytes, height as usize);
            let reversed_rows = source
                .chunks_exact(row_bytes)
                .map(|row| {
                    row.chunks_exact(bpp)
                        .rev()
                        .flatten()
                        .copied()
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();

            let mut flipped = FrameFixture::new(FixtureSize { width, height })
                .format(format)
                .stride_padding(5)
                .build()
                .expect("tail-layout flip destination");
            FrameFlipper::new()
                .apply(FlipArgs {
                    src: (&src).into(),
                    dst: &mut flipped,
                    axis: FlipAxis::Horizontal,
                })
                .expect("tail-layout horizontal flip");
            assert_eq!(
                visible_plane_bytes(&flipped, row_bytes, height as usize),
                reversed_rows.concat(),
                "horizontal flip format={format:?} width={width}"
            );
            assert_padding_bytes(&flipped, row_bytes, height as usize, 5);

            let mut rotated = FrameFixture::new(FixtureSize { width, height })
                .format(format)
                .stride_padding(5)
                .build()
                .expect("tail-layout rotate destination");
            FrameRotator::new()
                .apply(RotateArgs {
                    src: (&src).into(),
                    dst: &mut rotated,
                    rotation: Rotation::Rotate180,
                })
                .expect("tail-layout rotate 180");
            let expected_rotated = reversed_rows
                .iter()
                .rev()
                .flat_map(|row| row.iter().copied())
                .collect::<Vec<_>>();
            assert_eq!(
                visible_plane_bytes(&rotated, row_bytes, height as usize),
                expected_rotated,
                "rotate 180 format={format:?} width={width}"
            );
            assert_padding_bytes(&rotated, row_bytes, height as usize, 5);
        }
    }
}

#[test]
fn packed_horizontal_flip_and_rotate_180_cover_every_odd_width_through_129() {
    let formats = [
        (FixtureFormat::Rgb3, 3usize),
        (FixtureFormat::Rgb3FourCc, 3),
        (FixtureFormat::Bgr3, 3),
        (FixtureFormat::Bg24, 3),
        (FixtureFormat::Rgba, 4),
        (FixtureFormat::Bgra, 4),
    ];

    for (format, bpp) in formats {
        for width in (1..=129u32).step_by(2) {
            let height = 5u32;
            let row_bytes = width as usize * bpp;
            let mut src = FrameFixture::new(FixtureSize { width, height })
                .format(format)
                .stride_padding(11)
                .build()
                .expect("odd-width packed source");
            src.visible_rows_mut(0)
                .expect("odd-width packed rows")
                .for_each_row_mut(|y, mut row| {
                    for (x, value) in row.data()[..row_bytes].iter_mut().enumerate() {
                        *value =
                            y.wrapping_mul(113)
                                .wrapping_add(x.wrapping_mul(29))
                                .wrapping_add(width as usize * 7) as u8;
                    }
                });
            let source = visible_plane_bytes(&src, row_bytes, height as usize);
            let reversed_rows = source
                .chunks_exact(row_bytes)
                .map(|row| {
                    row.chunks_exact(bpp)
                        .rev()
                        .flatten()
                        .copied()
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();

            let mut flipped = FrameFixture::new(FixtureSize { width, height })
                .format(format)
                .stride_padding(13)
                .build()
                .expect("odd-width flip destination");
            FrameFlipper::new()
                .apply(FlipArgs {
                    src: (&src).into(),
                    dst: &mut flipped,
                    axis: FlipAxis::Horizontal,
                })
                .expect("odd-width horizontal flip");
            assert_eq!(
                visible_plane_bytes(&flipped, row_bytes, height as usize),
                reversed_rows.concat(),
                "horizontal flip format={format:?} width={width}"
            );
            assert_padding_bytes(&flipped, row_bytes, height as usize, 13);

            let mut rotated = FrameFixture::new(FixtureSize { width, height })
                .format(format)
                .stride_padding(13)
                .build()
                .expect("odd-width rotate destination");
            FrameRotator::new()
                .apply(RotateArgs {
                    src: (&src).into(),
                    dst: &mut rotated,
                    rotation: Rotation::Rotate180,
                })
                .expect("odd-width rotate 180");
            let expected_rotated = reversed_rows
                .iter()
                .rev()
                .flat_map(|row| row.iter().copied())
                .collect::<Vec<_>>();
            assert_eq!(
                visible_plane_bytes(&rotated, row_bytes, height as usize),
                expected_rotated,
                "rotate 180 format={format:?} width={width}"
            );
            assert_padding_bytes(&rotated, row_bytes, height as usize, 13);
        }
    }
}

#[test]
fn packed_horizontal_flip_covers_tiled_row_and_group_boundaries() {
    let formats = [
        (FixtureFormat::Rgb3, 3usize),
        (FixtureFormat::Rgb3FourCc, 3),
        (FixtureFormat::Bgr3, 3),
        (FixtureFormat::Bg24, 3),
        (FixtureFormat::Rgba, 4),
        (FixtureFormat::Bgra, 4),
    ];

    for (format, bytes_per_pixel) in formats {
        let (widths, heights): (&[u32], &[u32]) = if bytes_per_pixel == 3 {
            (&[127, 128, 129, 255, 256, 257], &[7, 8, 9])
        } else {
            (&[47, 48, 49, 95, 96, 97], &[3, 4, 5])
        };
        for &width in widths {
            for &height in heights {
                let row_bytes = width as usize * bytes_per_pixel;
                let mut src = FrameFixture::new(FixtureSize { width, height })
                    .format(format)
                    .stride_padding(17)
                    .build()
                    .expect("tiled horizontal source");
                src.visible_rows_mut(0)
                    .expect("tiled horizontal source rows")
                    .for_each_row_mut(|y, mut row| {
                        for (x, value) in row.data()[..row_bytes].iter_mut().enumerate() {
                            *value = y
                                .wrapping_mul(137)
                                .wrapping_add(x.wrapping_mul(31))
                                .wrapping_add(width as usize * 11)
                                as u8;
                        }
                    });
                let source_visible = visible_plane_bytes(&src, row_bytes, height as usize);
                let source_storage = src.planes()[0].data().to_vec();
                let expected = source_visible
                    .chunks_exact(row_bytes)
                    .flat_map(|row| row.chunks_exact(bytes_per_pixel).rev().flatten().copied())
                    .collect::<Vec<_>>();
                let mut dst = FrameFixture::new(FixtureSize { width, height })
                    .format(format)
                    .stride_padding(13)
                    .build()
                    .expect("tiled horizontal destination");
                dst.write()
                    .expect("write")
                    .plane(0)
                    .expect("plane")
                    .data
                    .fill(0xa5);

                FrameFlipper::new()
                    .apply(FlipArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                        axis: FlipAxis::Horizontal,
                    })
                    .expect("tiled horizontal flip");

                assert_eq!(
                    visible_plane_bytes(&dst, row_bytes, height as usize),
                    expected,
                    "format={format:?} width={width} height={height}"
                );
                assert_padding_bytes(&dst, row_bytes, height as usize, 13);
                assert_eq!(
                    src.planes()[0].data(),
                    source_storage,
                    "source changed for format={format:?} width={width} height={height}"
                );
            }
        }
    }
}
