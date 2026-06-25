use super::*;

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
            src: &src,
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
            src: &src,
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
            src: &src,
            dst: &mut linear,
            interpolation: Interpolation::Linear,
        })
        .expect("linear resize");
    let plane = linear.planes().pop().expect("plane");
    assert_eq!(plane.data()[4], 125);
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
        src: &src,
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
    assert_eq!(op.metrics().events[0].kind, CvEventKind::SelectedNativePath);

    let path = cv_path_declaration(NearestResizer::supported_paths(), FourCc::R8, FourCc::R8)
        .expect("path");
    assert_eq!(path.path_kind, CvPathKind::Native);
    assert_eq!(path.io_shape.input_reads_per_pixel, 1);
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
            src: &src,
            dst: &mut dst,
            interpolation: Interpolation::Area,
        })
        .expect("area resize");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..4], &[6, 8, 26, 28]);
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
        src: &src,
        dst: &mut dst,
        interpolation: Interpolation::Area,
    })
    .expect("half area resize");

    assert_eq!(visible_luma_bytes(&dst, 2, 2), vec![25, 45, 105, 125]);
    let backend = op.metrics().selected_backend;
    assert!(
        matches!(
            backend,
            CvBackendKind::ScalarSpecialized | CvBackendKind::X86Sse2 | CvBackendKind::Neon
        ),
        "unexpected backend: {backend:?}"
    );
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
            src: &src,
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
            src: &src,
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
            src: &area_src,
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
fn resize_luma_modes_preserve_padding_on_one_column_frames() {
    let source = [10, 35, 60, 90, 120];
    let src = luma_frame(1, 5, 3, &source);

    let mut nearest = luma_frame(1, 3, 2, &[0; 3]);
    NearestResizer::new()
        .apply(ResizeArgs {
            src: &src,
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
            src: &src,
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
            src: &src,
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
            src: &roi_src,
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
        src: &src,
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

    FrameFlipper::new()
        .apply(FlipArgs {
            src: &src,
            dst: &mut dst,
            axis: FlipAxis::Both,
        })
        .expect("flip");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[6, 5, 4]);
    assert_eq!(&plane.data()[3..6], &[3, 2, 1]);
}

#[test]
fn rotate_flip_and_crop_luma_match_full_frame_oracles() {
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
                src: &src,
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
                src: &src,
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
            src: &src,
            dst: &mut crop,
            rect,
        })
        .expect("crop");
    assert_eq!(
        visible_luma_bytes(&crop, 2, 2),
        crop_luma_oracle(&source, 4, rect)
    );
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
                src: &src,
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
                src: &src,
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
            src: &src,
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
            src: &src,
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
