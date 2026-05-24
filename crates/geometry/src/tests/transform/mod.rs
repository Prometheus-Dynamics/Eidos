use super::*;
use eidos_core::{
    CvBackendKind, CvEventKind, CvInstrumentedOp, CvMetricsLevel, CvPathKind, FourCc, FrameLease,
    cv_path_declaration,
};
use eidos_sampling::{BorderMode, border_coord};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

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

#[test]
fn remap_and_undistort_contracts_are_destination_required() {
    struct CalibrationStub;

    let src = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build()
    .expect("src");
    let mut remap_dst = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build()
    .expect("remap dst");
    let mut undistort_dst = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build()
    .expect("undistort dst");
    let map = [PointF { x: 0.0, y: 0.0 }];
    let calibration = CalibrationStub;

    let remap = RemapArgs {
        src: &src,
        dst: &mut remap_dst,
        map: &map,
        interpolation: Interpolation::Linear,
        border: BorderMode::Clamp,
    };
    assert_eq!(remap.map[0], PointF { x: 0.0, y: 0.0 });

    let undistort = UndistortArgs {
        src: &src,
        dst: &mut undistort_dst,
        calibration: &calibration,
        interpolation: Interpolation::Linear,
    };
    assert!(matches!(undistort.interpolation, Interpolation::Linear));
}

#[test]
fn remap_grid_builds_from_affine_transform() {
    let grid =
        RemapGrid::from_affine(2, 2, AffineTransform::translation(10.0, 20.0)).expect("grid");
    let mut reusable_points = Vec::with_capacity(8);
    RemapGrid::fill_points_from_affine(
        2,
        2,
        AffineTransform::translation(10.0, 20.0),
        &mut reusable_points,
    )
    .expect("reusable points");

    assert_eq!(grid.width, 2);
    assert_eq!(grid.height, 2);
    assert_eq!(grid.storage_bytes(), 4 * std::mem::size_of::<PointF>());
    assert_eq!(reusable_points, grid.points);
    assert!(reusable_points.capacity() >= 8);
    assert_eq!(
        grid.point(0, 0).expect("point"),
        PointF { x: 10.0, y: 20.0 }
    );
    assert_eq!(
        grid.point(1, 1).expect("point"),
        PointF { x: 11.0, y: 21.0 }
    );
    assert!(RemapGrid::new(2, 2, vec![PointF::default(); 3]).is_err());
}

#[test]
fn remap_grid_reuses_output_capacity_after_unmappable_perspective() {
    let unmappable_first_point =
        PerspectiveTransform::new([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]]);
    let mut reusable_points = Vec::with_capacity(8);
    reusable_points.push(PointF { x: 99.0, y: 99.0 });

    let err =
        RemapGrid::fill_points_from_perspective(2, 2, unmappable_first_point, &mut reusable_points)
            .expect_err("unmappable perspective point should fail");

    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    assert!(reusable_points.is_empty());
    assert!(reusable_points.capacity() >= 8);
}

#[test]
fn remap_grid_reuses_output_capacity_after_unmappable_camera_model() {
    struct RejectSecondPixel;

    impl CameraMapModel for RejectSecondPixel {
        fn map_pixel(&self, dst: PointF) -> Option<PointF> {
            if dst.x >= 1.0 && dst.y == 0.0 {
                None
            } else {
                Some(dst)
            }
        }
    }

    let mut reusable_points = Vec::with_capacity(8);
    reusable_points.push(PointF { x: 99.0, y: 99.0 });

    let err =
        RemapGrid::fill_points_from_camera_model(2, 2, &RejectSecondPixel, &mut reusable_points)
            .expect_err("unmappable camera point should fail");

    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    assert!(reusable_points.is_empty());
    assert!(reusable_points.capacity() >= 8);
}

#[test]
fn geometry_policies_and_fixed_point_maps_are_explicit() {
    assert_eq!(
        Interpolation::Cubic.sampling_kernel(),
        eidos_sampling::InterpolationKernel::Bicubic { a_milli: -500 }
    );
    assert_eq!(
        Interpolation::Lanczos3.sampling_kernel(),
        eidos_sampling::InterpolationKernel::Lanczos { lobes: 3 }
    );
    assert_eq!(
        GeometryFormatPolicy::for_fourcc(eidos_core::FourCc::BGR3).support,
        GeometryFormatSupport::PackedColor8
    );
    assert_eq!(
        GeometryFormatPolicy::for_fourcc(eidos_core::FourCc::NV12).support,
        GeometryFormatSupport::MultiPlaneReadOnly
    );
    assert_eq!(
        GeometryFormatPolicy::for_fourcc(eidos_core::FourCc::R16).support,
        GeometryFormatSupport::UnsupportedHighBitDepth
    );
    assert_eq!(
        InPlaceTransformPolicy::SameSizeAllowed,
        InPlaceTransformPolicy::SameSizeAllowed
    );
    assert_eq!(
        MultiPlaneWritePolicy::ReadOnlyUntilPlaneWritersExist,
        MultiPlaneWritePolicy::ReadOnlyUntilPlaneWritersExist
    );

    let fixed = FixedPointRemapGrid::new(1, 1, 8, vec![(384, 640)]).expect("fixed");
    let mut reusable_points = Vec::with_capacity(4);
    fixed
        .fill_points(&mut reusable_points)
        .expect("fixed points");
    assert_eq!(fixed.point(0, 0).unwrap(), PointF { x: 1.5, y: 2.5 });
    assert_eq!(reusable_points, vec![PointF { x: 1.5, y: 2.5 }]);
    assert!(reusable_points.capacity() >= 4);
    assert_eq!(
        fixed.to_remap_grid().unwrap().point(0, 0).unwrap(),
        PointF { x: 1.5, y: 2.5 }
    );
}

#[test]
fn remapper_applies_fixed_point_grid_without_materializing_float_map() {
    let source = [10, 30, 50, 70, 90, 110, 130, 150, 170];
    let src = luma_frame(3, 3, 1, &source);
    let mut fixed_dst = luma_frame(2, 2, 2, &[0; 4]);
    let mut float_dst = luma_frame(2, 2, 2, &[0; 4]);
    let fixed = FixedPointRemapGrid::new(2, 2, 8, vec![(0, 0), (384, 0), (0, 384), (384, 384)])
        .expect("fixed map");
    let float = fixed.to_remap_grid().expect("float map");

    Remapper::new()
        .apply_fixed_point(FixedPointRemapArgs {
            src: &src,
            dst: &mut fixed_dst,
            map: &fixed,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("fixed remap");
    Remapper::new()
        .apply(RemapArgs {
            src: &src,
            dst: &mut float_dst,
            map: &float.points,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("float remap");

    assert_eq!(visible_luma_bytes(&fixed_dst, 2, 2), vec![10, 40, 100, 130]);
    assert_eq!(
        visible_luma_bytes(&fixed_dst, 2, 2),
        visible_luma_bytes(&float_dst, 2, 2)
    );
}

#[test]
fn fixed_point_remapper_window_updates_only_requested_destination_region() {
    let source = [1, 2, 3, 4, 11, 12, 13, 14, 21, 22, 23, 24];
    let src = luma_frame(4, 3, 1, &source);
    let mut dst = luma_frame(4, 3, 1, &[77; 12]);
    let map =
        FixedPointRemapGrid::new(2, 1, 8, vec![(512, 256), (768, 256)]).expect("fixed window map");

    Remapper::new()
        .apply_fixed_point_window(FixedPointRemapWindowArgs {
            src: &src,
            dst: &mut dst,
            dst_window: RectI {
                x: 1,
                y: 1,
                width: 2,
                height: 1,
            },
            map: &map,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("fixed windowed remap");

    assert_eq!(
        visible_luma_bytes(&dst, 4, 3),
        vec![77, 77, 77, 77, 77, 13, 14, 77, 77, 77, 77, 77]
    );
}

#[test]
fn prepared_remap_plan_reuses_compact_fixed_point_map_across_frames() {
    let source_a = [10, 30, 50, 70, 90, 110, 130, 150, 170];
    let source_b = [20, 40, 60, 80, 100, 120, 140, 160, 180];
    let src_a = luma_frame(3, 3, 1, &source_a);
    let src_b = luma_frame(3, 3, 1, &source_b);
    let mut dst_a = luma_frame(2, 2, 2, &[0; 4]);
    let mut dst_b = luma_frame(2, 2, 2, &[0; 4]);
    let plan = PreparedRemapPlan::from_fixed_point_grid(
        FixedPointRemapGrid::new(2, 2, 8, vec![(0, 0), (384, 0), (0, 384), (384, 384)])
            .expect("fixed map"),
    );

    assert_eq!(plan.point_count(), 4);
    assert_eq!(plan.storage_bytes(), 4 * std::mem::size_of::<(i32, i32)>());

    let mut remapper = Remapper::new();
    remapper
        .apply_prepared(PreparedRemapArgs {
            src: &src_a,
            dst: &mut dst_a,
            plan: &plan,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("first prepared remap");
    remapper
        .apply_prepared(PreparedRemapArgs {
            src: &src_b,
            dst: &mut dst_b,
            plan: &plan,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("second prepared remap");

    assert_eq!(visible_luma_bytes(&dst_a, 2, 2), vec![10, 40, 100, 130]);
    assert_eq!(visible_luma_bytes(&dst_b, 2, 2), vec![20, 50, 110, 140]);
}

#[test]
fn prepared_remap_plan_supports_compact_fixed_point_map_storage() {
    let source = [10, 30, 50, 70, 90, 110, 130, 150, 170];
    let src = luma_frame(3, 3, 1, &source);
    let mut compact_dst = luma_frame(2, 2, 2, &[0; 4]);
    let mut fixed_dst = luma_frame(2, 2, 2, &[0; 4]);
    let compact =
        CompactFixedPointRemapGrid::new(2, 2, 4, vec![(0, 0), (24, 0), (0, 24), (24, 24)])
            .expect("compact fixed map");
    let fixed = FixedPointRemapGrid::new(2, 2, 4, vec![(0, 0), (24, 0), (0, 24), (24, 24)])
        .expect("fixed map");
    let compact_plan = PreparedRemapPlan::from_compact_fixed_point_grid(compact);
    let fixed_plan = PreparedRemapPlan::from_fixed_point_grid(fixed);

    assert_eq!(compact_plan.point_count(), 4);
    assert_eq!(
        compact_plan.storage_bytes(),
        4 * std::mem::size_of::<(i16, i16)>()
    );
    assert_eq!(
        fixed_plan.storage_bytes(),
        4 * std::mem::size_of::<(i32, i32)>()
    );
    assert!(compact_plan.storage_bytes() < fixed_plan.storage_bytes());

    Remapper::new()
        .apply_prepared(PreparedRemapArgs {
            src: &src,
            dst: &mut compact_dst,
            plan: &compact_plan,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("compact prepared remap");
    Remapper::new()
        .apply_prepared(PreparedRemapArgs {
            src: &src,
            dst: &mut fixed_dst,
            plan: &fixed_plan,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("fixed prepared remap");

    assert_eq!(
        visible_luma_bytes(&compact_dst, 2, 2),
        vec![10, 40, 100, 130]
    );
    assert_eq!(
        visible_luma_bytes(&compact_dst, 2, 2),
        visible_luma_bytes(&fixed_dst, 2, 2)
    );
}

#[test]
fn prepared_remap_window_uses_full_plan_for_requested_destination_region() {
    let source = [1, 2, 3, 4, 11, 12, 13, 14, 21, 22, 23, 24];
    let src = luma_frame(4, 3, 1, &source);
    let mut dst = luma_frame(4, 3, 1, &[77; 12]);
    let plan = PreparedRemapPlan::from_translation(4, 3, 1.0, 0.0);

    Remapper::new()
        .apply_prepared_window(PreparedRemapWindowArgs {
            src: &src,
            dst: &mut dst,
            dst_window: RectI {
                x: 1,
                y: 1,
                width: 2,
                height: 1,
            },
            plan: &plan,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("prepared windowed remap");

    assert_eq!(
        visible_luma_bytes(&dst, 4, 3),
        vec![77, 77, 77, 77, 77, 13, 14, 77, 77, 77, 77, 77]
    );
}

#[test]
fn prepared_remap_plan_supports_zero_storage_translation_and_affine_maps() {
    let source = [1, 2, 3, 4, 5, 6];
    let src = luma_frame(3, 2, 1, &source);
    let mut translated = luma_frame(3, 2, 1, &[0; 6]);
    let mut affine = luma_frame(3, 2, 1, &[0; 6]);
    let translation_plan = PreparedRemapPlan::from_translation(3, 2, 1.0, 0.0);
    let affine_plan = PreparedRemapPlan::from_affine(
        3,
        2,
        AffineTransform::new([[1.0, 0.0, 1.0], [0.0, 1.0, 0.0]]),
    );

    assert_eq!(translation_plan.storage_bytes(), 0);
    assert_eq!(affine_plan.storage_bytes(), 0);

    Remapper::new()
        .apply_prepared(PreparedRemapArgs {
            src: &src,
            dst: &mut translated,
            plan: &translation_plan,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("translation plan");
    Remapper::new()
        .apply_prepared(PreparedRemapArgs {
            src: &src,
            dst: &mut affine,
            plan: &affine_plan,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("affine plan");

    assert_eq!(
        visible_luma_bytes(&translated, 3, 2),
        vec![2, 3, 3, 5, 6, 6]
    );
    assert_eq!(
        visible_luma_bytes(&translated, 3, 2),
        visible_luma_bytes(&affine, 3, 2)
    );
}

fn luma_frame(width: u32, height: u32, stride_padding: usize, pixels: &[u8]) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .stride_padding(stride_padding)
        .build()
        .expect("frame");
    {
        let mut planes = frame.planes_mut();
        let mut plane = planes.pop().expect("plane");
        let stride = plane.stride();
        let width = width as usize;
        for (index, value) in pixels.iter().enumerate() {
            let y = index / width;
            let x = index % width;
            plane.data()[y * stride + x] = *value;
        }
    }
    frame
}

fn visible_luma_bytes(frame: &FrameLease, width: usize, height: usize) -> Vec<u8> {
    visible_plane_bytes(frame, width, height)
}

fn visible_plane_bytes(frame: &FrameLease, row_bytes: usize, height: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(row_bytes * height);
    let plane = frame.planes().pop().expect("plane");
    let stride = plane.stride();
    for y in 0..height {
        let start = y * stride;
        out.extend_from_slice(&plane.data()[start..start + row_bytes]);
    }
    out
}

fn assert_padding_bytes(
    frame: &FrameLease,
    visible_row_bytes: usize,
    height: usize,
    padding: usize,
) {
    let plane = frame.planes().pop().expect("plane");
    let stride = plane.stride();
    for y in 0..height {
        let start = y * stride + visible_row_bytes;
        assert_eq!(
            &plane.data()[start..start + padding],
            vec![0xA5; padding].as_slice(),
            "padding row {y}"
        );
    }
}

fn resize_nearest_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
) -> Vec<u8> {
    let mut out = vec![0; dst_width * dst_height];
    for dy in 0..dst_height {
        let sy = dy * src_height / dst_height;
        for dx in 0..dst_width {
            let sx = dx * src_width / dst_width;
            out[dy * dst_width + dx] = src[sy * src_width + sx];
        }
    }
    out
}

fn resize_linear_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
) -> Vec<u8> {
    let mut out = vec![0; dst_width * dst_height];
    for dy in 0..dst_height {
        let fy = if dst_height <= 1 {
            0.0
        } else {
            dy as f32 * (src_height - 1) as f32 / (dst_height - 1) as f32
        };
        let y0 = fy.floor() as usize;
        let y1 = (y0 + 1).min(src_height - 1);
        let wy = fy - y0 as f32;
        for dx in 0..dst_width {
            let fx = if dst_width <= 1 {
                0.0
            } else {
                dx as f32 * (src_width - 1) as f32 / (dst_width - 1) as f32
            };
            let x0 = fx.floor() as usize;
            let x1 = (x0 + 1).min(src_width - 1);
            let wx = fx - x0 as f32;
            let p00 = src[y0 * src_width + x0] as f32;
            let p10 = src[y0 * src_width + x1] as f32;
            let p01 = src[y1 * src_width + x0] as f32;
            let p11 = src[y1 * src_width + x1] as f32;
            let top = p00 * (1.0 - wx) + p10 * wx;
            let bottom = p01 * (1.0 - wx) + p11 * wx;
            out[dy * dst_width + dx] = (top * (1.0 - wy) + bottom * wy).round() as u8;
        }
    }
    out
}

fn resize_area_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
) -> Vec<u8> {
    let scale_x = src_width / dst_width;
    let scale_y = src_height / dst_height;
    let area = (scale_x * scale_y) as u32;
    let mut out = vec![0; dst_width * dst_height];
    for dy in 0..dst_height {
        for dx in 0..dst_width {
            let mut sum = 0u32;
            for oy in 0..scale_y {
                for ox in 0..scale_x {
                    sum += u32::from(src[(dy * scale_y + oy) * src_width + (dx * scale_x + ox)]);
                }
            }
            out[dy * dst_width + dx] = ((sum + area / 2) / area) as u8;
        }
    }
    out
}

fn rotate_luma_oracle(src: &[u8], width: usize, height: usize, rotation: Rotation) -> Vec<u8> {
    let (dst_width, dst_height) = match rotation {
        Rotation::Rotate90 | Rotation::Rotate270 => (height, width),
        Rotation::Rotate180 => (width, height),
    };
    let mut out = vec![0; dst_width * dst_height];
    for dy in 0..dst_height {
        for dx in 0..dst_width {
            let (sx, sy) = match rotation {
                Rotation::Rotate90 => (dy, height - 1 - dx),
                Rotation::Rotate180 => (width - 1 - dx, height - 1 - dy),
                Rotation::Rotate270 => (width - 1 - dy, dx),
            };
            out[dy * dst_width + dx] = src[sy * width + sx];
        }
    }
    out
}

fn flip_luma_oracle(src: &[u8], width: usize, height: usize, axis: FlipAxis) -> Vec<u8> {
    let mut out = vec![0; width * height];
    for dy in 0..height {
        for dx in 0..width {
            let sx = match axis {
                FlipAxis::Horizontal | FlipAxis::Both => width - 1 - dx,
                FlipAxis::Vertical => dx,
            };
            let sy = match axis {
                FlipAxis::Vertical | FlipAxis::Both => height - 1 - dy,
                FlipAxis::Horizontal => dy,
            };
            out[dy * width + dx] = src[sy * width + sx];
        }
    }
    out
}

fn crop_luma_oracle(src: &[u8], src_width: usize, rect: RectI) -> Vec<u8> {
    let mut out = Vec::with_capacity((rect.width * rect.height) as usize);
    for y in rect.y..rect.y + rect.height as i32 {
        let start = y as usize * src_width + rect.x as usize;
        out.extend_from_slice(&src[start..start + rect.width as usize]);
    }
    out
}

fn remap_linear_constant_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    map: &[PointF],
    border_value: u8,
) -> Vec<u8> {
    map.iter()
        .map(|point| {
            if !point.x.is_finite() || !point.y.is_finite() {
                return border_value;
            }
            let x0 = point.x.floor();
            let y0 = point.y.floor();
            let wx = point.x - x0;
            let wy = point.y - y0;
            let x0 = x0 as i32;
            let y0 = y0 as i32;
            let p00 = sample_constant(src, src_width, src_height, x0, y0, border_value) as f32;
            let p10 = sample_constant(src, src_width, src_height, x0 + 1, y0, border_value) as f32;
            let p01 = sample_constant(src, src_width, src_height, x0, y0 + 1, border_value) as f32;
            let p11 =
                sample_constant(src, src_width, src_height, x0 + 1, y0 + 1, border_value) as f32;
            let top = p00 * (1.0 - wx) + p10 * wx;
            let bottom = p01 * (1.0 - wx) + p11 * wx;
            (top * (1.0 - wy) + bottom * wy).round().clamp(0.0, 255.0) as u8
        })
        .collect()
}

fn remap_nearest_luma_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    map: &[PointF],
    border: BorderMode,
) -> Vec<u8> {
    map.iter()
        .map(|point| {
            if !point.x.is_finite() || !point.y.is_finite() {
                return border_fallback(border);
            }
            sample_border(
                src,
                src_width,
                src_height,
                point.x.round() as i32,
                point.y.round() as i32,
                border,
            )
        })
        .collect()
}

fn remap_linear_luma_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    map: &[PointF],
    border: BorderMode,
) -> Vec<u8> {
    map.iter()
        .map(|point| {
            if !point.x.is_finite() || !point.y.is_finite() {
                return border_fallback(border);
            }
            let x0 = point.x.floor();
            let y0 = point.y.floor();
            let wx = point.x - x0;
            let wy = point.y - y0;
            let x0 = x0 as i32;
            let y0 = y0 as i32;
            let p00 = sample_border(src, src_width, src_height, x0, y0, border) as f32;
            let p10 = sample_border(src, src_width, src_height, x0 + 1, y0, border) as f32;
            let p01 = sample_border(src, src_width, src_height, x0, y0 + 1, border) as f32;
            let p11 = sample_border(src, src_width, src_height, x0 + 1, y0 + 1, border) as f32;
            let top = p00 * (1.0 - wx) + p10 * wx;
            let bottom = p01 * (1.0 - wx) + p11 * wx;
            (top * (1.0 - wy) + bottom * wy).round().clamp(0.0, 255.0) as u8
        })
        .collect()
}

fn packed4_linear_clamp_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
    tx: f32,
    ty: f32,
) -> Vec<u8> {
    let mut out = vec![0; dst_width * dst_height * 4];
    for y in 0..dst_height {
        for x in 0..dst_width {
            let sx = x as f32 + tx;
            let sy = y as f32 + ty;
            let x0 = sx.floor() as i32;
            let y0 = sy.floor() as i32;
            let wx = sx - x0 as f32;
            let wy = sy - y0 as f32;
            for channel in 0..4 {
                let p00 = packed4_clamp_sample(src, src_width, src_height, x0, y0, channel) as f32;
                let p10 =
                    packed4_clamp_sample(src, src_width, src_height, x0 + 1, y0, channel) as f32;
                let p01 =
                    packed4_clamp_sample(src, src_width, src_height, x0, y0 + 1, channel) as f32;
                let p11 = packed4_clamp_sample(src, src_width, src_height, x0 + 1, y0 + 1, channel)
                    as f32;
                let top = p00 * (1.0 - wx) + p10 * wx;
                let bottom = p01 * (1.0 - wx) + p11 * wx;
                out[(y * dst_width + x) * 4 + channel] =
                    (top * (1.0 - wy) + bottom * wy).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

fn packed4_linear_map_clamp_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    map: &[PointF],
) -> Vec<u8> {
    let mut out = vec![0; map.len() * 4];
    for (index, point) in map.iter().enumerate() {
        let x0 = point.x.floor() as i32;
        let y0 = point.y.floor() as i32;
        let wx = point.x - x0 as f32;
        let wy = point.y - y0 as f32;
        for channel in 0..4 {
            let p00 = packed4_clamp_sample(src, src_width, src_height, x0, y0, channel) as f32;
            let p10 = packed4_clamp_sample(src, src_width, src_height, x0 + 1, y0, channel) as f32;
            let p01 = packed4_clamp_sample(src, src_width, src_height, x0, y0 + 1, channel) as f32;
            let p11 =
                packed4_clamp_sample(src, src_width, src_height, x0 + 1, y0 + 1, channel) as f32;
            let top = p00 * (1.0 - wx) + p10 * wx;
            let bottom = p01 * (1.0 - wx) + p11 * wx;
            out[index * 4 + channel] =
                (top * (1.0 - wy) + bottom * wy).round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

fn packed3_linear_clamp_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
    tx: f32,
    ty: f32,
) -> Vec<u8> {
    let mut out = vec![0; dst_width * dst_height * 3];
    for y in 0..dst_height {
        for x in 0..dst_width {
            let sx = x as f32 + tx;
            let sy = y as f32 + ty;
            let x0 = sx.floor() as i32;
            let y0 = sy.floor() as i32;
            let wx = sx - x0 as f32;
            let wy = sy - y0 as f32;
            for channel in 0..3 {
                let p00 = packed3_clamp_sample(src, src_width, src_height, x0, y0, channel) as f32;
                let p10 =
                    packed3_clamp_sample(src, src_width, src_height, x0 + 1, y0, channel) as f32;
                let p01 =
                    packed3_clamp_sample(src, src_width, src_height, x0, y0 + 1, channel) as f32;
                let p11 = packed3_clamp_sample(src, src_width, src_height, x0 + 1, y0 + 1, channel)
                    as f32;
                let top = p00 * (1.0 - wx) + p10 * wx;
                let bottom = p01 * (1.0 - wx) + p11 * wx;
                out[(y * dst_width + x) * 3 + channel] =
                    (top * (1.0 - wy) + bottom * wy).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

fn packed3_clamp_sample(
    src: &[u8],
    width: usize,
    height: usize,
    x: i32,
    y: i32,
    channel: usize,
) -> u8 {
    let x = x.clamp(0, width.saturating_sub(1) as i32) as usize;
    let y = y.clamp(0, height.saturating_sub(1) as i32) as usize;
    src[(y * width + x) * 3 + channel]
}

fn packed4_clamp_sample(
    src: &[u8],
    width: usize,
    height: usize,
    x: i32,
    y: i32,
    channel: usize,
) -> u8 {
    let x = x.clamp(0, width.saturating_sub(1) as i32) as usize;
    let y = y.clamp(0, height.saturating_sub(1) as i32) as usize;
    src[(y * width + x) * 4 + channel]
}

fn sample_border(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    x: i32,
    y: i32,
    border: BorderMode,
) -> u8 {
    let Some((x, y)) = border_coord(border, src_width, src_height, x, y) else {
        return border_fallback(border);
    };
    src[y * src_width + x]
}

fn border_fallback(border: BorderMode) -> u8 {
    match border {
        BorderMode::Constant(value) => value,
        BorderMode::Transparent => 0,
        BorderMode::Skip => panic!("skip border is an error path, not a pixel fallback"),
        BorderMode::Clamp | BorderMode::Mirror | BorderMode::Repeat | BorderMode::Reflect101 => 0,
    }
}

fn sample_constant(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    x: i32,
    y: i32,
    border_value: u8,
) -> u8 {
    if x < 0 || y < 0 || x as usize >= src_width || y as usize >= src_height {
        border_value
    } else {
        src[y as usize * src_width + x as usize]
    }
}

#[test]
fn remap_grid_supports_roi_origin_and_camera_model_generation() {
    let grid = RemapGrid::from_affine_with_origin(
        1,
        1,
        CoordinateOrigin {
            src: PointF { x: 10.0, y: 20.0 },
            dst: PointF { x: 2.0, y: 3.0 },
        },
        AffineTransform::translation(10.0, 20.0),
    )
    .expect("origin grid");
    assert_eq!(grid.point(0, 0).unwrap(), PointF { x: 2.0, y: 3.0 });

    struct IdentityCamera;
    impl CameraMapModel for IdentityCamera {
        fn map_pixel(&self, dst: PointF) -> Option<PointF> {
            Some(PointF {
                x: dst.x + 1.0,
                y: dst.y + 2.0,
            })
        }
    }

    let camera = RemapGrid::from_camera_model(1, 1, &IdentityCamera).expect("camera map");
    assert_eq!(camera.point(0, 0).unwrap(), PointF { x: 1.0, y: 2.0 });
}

#[test]
fn remapper_uses_coordinate_map_with_linear_interpolation() {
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
        width: 1,
        height: 1,
    })
    .build()
    .expect("dst");
    let map = [PointF { x: 0.5, y: 0.5 }];

    Remapper::new()
        .apply(RemapArgs {
            src: &src,
            dst: &mut dst,
            map: &map,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("remap");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(plane.data()[0], 125);
}

#[test]
fn remapper_window_updates_only_requested_destination_region() {
    let source = [1, 2, 3, 4, 11, 12, 13, 14, 21, 22, 23, 24];
    let src = luma_frame(4, 3, 1, &source);
    let mut dst = luma_frame(4, 3, 1, &[77; 12]);
    let map = [PointF { x: 2.0, y: 1.0 }, PointF { x: 3.0, y: 1.0 }];

    Remapper::new()
        .apply_window(RemapWindowArgs {
            src: &src,
            dst: &mut dst,
            dst_window: RectI {
                x: 1,
                y: 1,
                width: 2,
                height: 1,
            },
            map: &map,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("windowed remap");

    assert_eq!(
        visible_luma_bytes(&dst, 4, 3),
        vec![77, 77, 77, 77, 77, 13, 14, 77, 77, 77, 77, 77]
    );
}

#[test]
fn remap_linear_matches_coordinate_oracle_with_constant_border() {
    let source = [5, 20, 35, 50, 65, 80, 95, 110, 125, 140, 155, 170];
    let src = luma_frame(4, 3, 2, &source);
    let mut dst = luma_frame(3, 3, 4, &[0; 9]);
    let map = [
        PointF { x: -0.25, y: 0.0 },
        PointF { x: 0.5, y: 0.5 },
        PointF { x: 3.2, y: 1.0 },
        PointF { x: 1.25, y: 1.75 },
        PointF { x: 2.0, y: 2.0 },
        PointF { x: 1.5, y: -0.5 },
        PointF { x: 0.0, y: 2.25 },
        PointF { x: 2.7, y: 1.4 },
        PointF { x: 4.0, y: 3.0 },
    ];

    Remapper::new()
        .apply(RemapArgs {
            src: &src,
            dst: &mut dst,
            map: &map,
            interpolation: Interpolation::Linear,
            border: BorderMode::Constant(9),
        })
        .expect("remap");

    assert_eq!(
        visible_luma_bytes(&dst, 3, 3),
        remap_linear_constant_oracle(&source, 4, 3, &map, 9)
    );
}

#[test]
fn remap_nearest_luma_matches_border_mode_matrix() {
    let source = [10, 20, 30, 40, 50, 60];
    let src = luma_frame(3, 2, 1, &source);
    let map = [
        PointF { x: -1.0, y: 0.0 },
        PointF { x: 3.0, y: 1.0 },
        PointF { x: 1.0, y: -1.0 },
        PointF { x: 1.0, y: 2.0 },
        PointF { x: 2.4, y: 0.49 },
        PointF { x: -2.0, y: -1.0 },
    ];
    let modes = [
        BorderMode::Clamp,
        BorderMode::Mirror,
        BorderMode::Repeat,
        BorderMode::Reflect101,
        BorderMode::Constant(7),
        BorderMode::Transparent,
    ];

    for border in modes {
        let mut dst = luma_frame(map.len() as u32, 1, 2, &vec![0; map.len()]);
        Remapper::new()
            .apply(RemapArgs {
                src: &src,
                dst: &mut dst,
                map: &map,
                interpolation: Interpolation::Nearest,
                border,
            })
            .expect("remap");

        assert_eq!(
            visible_luma_bytes(&dst, map.len(), 1),
            remap_nearest_luma_oracle(&source, 3, 2, &map, border),
            "border mode {border:?}"
        );
    }

    let mut dst = luma_frame(1, 1, 0, &[0]);
    let err = Remapper::new()
        .apply(RemapArgs {
            src: &src,
            dst: &mut dst,
            map: &[PointF { x: -1.0, y: 0.0 }],
            interpolation: Interpolation::Nearest,
            border: BorderMode::Skip,
        })
        .expect_err("skip border should reject skipped samples");
    assert!(err.to_string().contains("skipped by border policy"));
}

#[test]
fn remap_linear_fractional_offsets_match_reflect101_oracle() {
    let source = [5, 20, 35, 50, 65, 80, 95, 110, 125, 140, 155, 170];
    let src = luma_frame(4, 3, 2, &source);
    let map = [
        PointF { x: -0.25, y: 0.25 },
        PointF { x: 0.5, y: 0.5 },
        PointF { x: 3.2, y: 1.4 },
        PointF { x: 1.25, y: 2.25 },
        PointF { x: 2.7, y: -0.4 },
    ];
    let mut dst = luma_frame(map.len() as u32, 1, 3, &vec![0; map.len()]);

    Remapper::new()
        .apply(RemapArgs {
            src: &src,
            dst: &mut dst,
            map: &map,
            interpolation: Interpolation::Linear,
            border: BorderMode::Reflect101,
        })
        .expect("remap");

    assert_eq!(
        visible_luma_bytes(&dst, map.len(), 1),
        remap_linear_luma_oracle(&source, 4, 3, &map, BorderMode::Reflect101)
    );
}

#[test]
fn remap_nearest_preserves_packed_bgra_groups_and_constant_border() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Bgra)
    .stride_padding(2)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let values = match y {
                0 => [30, 20, 10, 1, 60, 50, 40, 2],
                1 => [90, 80, 70, 3, 120, 110, 100, 4],
                _ => unreachable!(),
            };
            row.data()[0..8].copy_from_slice(&values);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Bgra)
    .stride_padding(1)
    .build()
    .expect("dst");
    let map = [
        PointF { x: 1.0, y: 0.0 },
        PointF { x: 0.0, y: 1.0 },
        PointF { x: -1.0, y: 0.0 },
        PointF { x: 0.49, y: 0.49 },
        PointF { x: 1.0, y: 1.0 },
        PointF { x: 2.0, y: 2.0 },
    ];

    Remapper::new()
        .apply(RemapArgs {
            src: &src,
            dst: &mut dst,
            map: &map,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Constant(7),
        })
        .expect("remap");

    assert_eq!(
        visible_plane_bytes(&dst, 12, 2),
        vec![
            60, 50, 40, 2, 90, 80, 70, 3, 7, 7, 7, 7, 30, 20, 10, 1, 120, 110, 100, 4, 7, 7, 7, 7,
        ]
    );
    let plane = dst.planes().pop().expect("plane");
    assert_eq!(plane.data()[12], 0xA5);
    assert_eq!(plane.data()[25], 0xA5);
}

#[test]
fn warp_affine_translates_destination_to_source_coordinates() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[0..4].copy_from_slice(&[9, 10, 11, 12]));
    let mut dst = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("dst");

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: AffineTransform::translation(1.0, 0.0),
            interpolation: Interpolation::Nearest,
            border: BorderMode::Constant(0),
        })
        .expect("warp");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[10, 11, 12]);
}

#[test]
fn warp_affine_integer_translation_clamps_with_direct_row_copy() {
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
        width: 5,
        height: 3,
    })
    .build()
    .expect("dst");

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: AffineTransform::translation(1.0, -1.0),
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("warp");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..5], &[2, 3, 3, 3, 3]);
    assert_eq!(&plane.data()[5..10], &[2, 3, 3, 3, 3]);
    assert_eq!(&plane.data()[10..15], &[5, 6, 6, 6, 6]);
}

#[test]
fn warp_affine_nearest_axis_aligned_scale_clamps_with_direct_row_path() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let values = match y {
                0 => [1, 2, 3, 4],
                1 => [5, 6, 7, 8],
                _ => [9, 10, 11, 12],
            };
            row.data()[0..4].copy_from_slice(&values);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build()
    .expect("dst");

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: AffineTransform::new([[1.5, 0.0, -0.4], [0.0, 0.75, 0.6]]),
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("warp");

    assert_eq!(
        visible_luma_bytes(&dst, 4, 3),
        vec![5, 6, 8, 8, 5, 6, 8, 8, 9, 10, 12, 12]
    );
}

#[test]
fn warp_affine_nearest_axis_aligned_scale_preserves_packed_pixels() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()[0..9].copy_from_slice(&[1, 2, 3, 10, 20, 30, 100, 110, 120]);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("dst");

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: AffineTransform::new([[0.75, 0.0, 0.0], [0.0, 1.0, 0.0]]),
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("warp");

    assert_eq!(
        visible_luma_bytes(&dst, 12, 1),
        vec![1, 2, 3, 10, 20, 30, 100, 110, 120, 100, 110, 120]
    );
}

#[test]
fn warp_affine_nearest_uses_fixed_point_stepping_for_shear() {
    let source = [1, 2, 3, 4, 11, 12, 13, 14, 21, 22, 23, 24];
    let src = luma_frame(4, 3, 1, &source);
    let mut dst = luma_frame(4, 3, 2, &[0; 12]);
    let transform = AffineTransform::new([[1.0, 0.5, 0.0], [0.0, 1.0, 0.0]]);

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: transform,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("fixed-point affine nearest warp");

    let map = (0..3)
        .flat_map(|y| {
            (0..4).map(move |x| {
                transform.apply(PointF {
                    x: x as f32,
                    y: y as f32,
                })
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(
        visible_luma_bytes(&dst, 4, 3),
        remap_nearest_luma_oracle(&source, 4, 3, &map, BorderMode::Clamp)
    );
    assert_padding_bytes(&dst, 4, 3, 2);
}

#[test]
fn warp_affine_window_updates_only_requested_destination_region() {
    let source = [1, 2, 3, 4, 11, 12, 13, 14, 21, 22, 23, 24];
    let src = luma_frame(4, 3, 1, &source);
    let mut dst = luma_frame(4, 3, 1, &[99; 12]);

    FrameWarper::new()
        .warp_affine_window(WarpAffineWindowArgs {
            src: &src,
            dst: &mut dst,
            dst_window: RectI {
                x: 1,
                y: 1,
                width: 2,
                height: 1,
            },
            dst_to_src: AffineTransform::translation(1.0, 0.0),
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("windowed warp");

    assert_eq!(
        visible_luma_bytes(&dst, 4, 3),
        vec![99, 99, 99, 99, 99, 13, 14, 99, 99, 99, 99, 99]
    );
}

#[test]
fn warp_affine_window_uses_fixed_point_stepping_for_shear() {
    let source = [1, 2, 3, 4, 11, 12, 13, 14, 21, 22, 23, 24];
    let src = luma_frame(4, 3, 1, &source);
    let mut dst = luma_frame(5, 4, 1, &[99; 20]);
    let transform = AffineTransform::new([[1.0, 0.5, -1.0], [0.0, 1.0, -1.0]]);

    FrameWarper::new()
        .warp_affine_window(WarpAffineWindowArgs {
            src: &src,
            dst: &mut dst,
            dst_window: RectI {
                x: 1,
                y: 1,
                width: 3,
                height: 2,
            },
            dst_to_src: transform,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("fixed-point windowed affine nearest warp");

    let full_map = (0..4)
        .flat_map(|y| {
            (0..5).map(move |x| {
                transform.apply(PointF {
                    x: x as f32,
                    y: y as f32,
                })
            })
        })
        .collect::<Vec<_>>();
    let full_expected = remap_nearest_luma_oracle(&source, 4, 3, &full_map, BorderMode::Clamp);
    let mut expected = vec![99; 20];
    for y in 1..3 {
        for x in 1..4 {
            expected[y * 5 + x] = full_expected[y * 5 + x];
        }
    }
    assert_eq!(visible_luma_bytes(&dst, 5, 4), expected);
}

#[test]
fn warp_affine_linear_luma_uses_fixed_point_stepping_for_shear() {
    let source = [1, 9, 17, 33, 49, 65, 81, 97, 113, 129, 145, 161];
    let src = luma_frame(4, 3, 1, &source);
    let mut dst = luma_frame(4, 3, 2, &[0; 12]);
    let transform = AffineTransform::new([[1.0, 0.25, 0.0], [0.125, 1.0, 0.0]]);

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: transform,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("fixed-point affine linear warp");

    let map = (0..3)
        .flat_map(|y| {
            (0..4).map(move |x| {
                transform.apply(PointF {
                    x: x as f32,
                    y: y as f32,
                })
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(
        visible_luma_bytes(&dst, 4, 3),
        remap_linear_luma_oracle(&source, 4, 3, &map, BorderMode::Clamp)
    );
    assert_padding_bytes(&dst, 4, 3, 2);
}

#[test]
fn warp_affine_window_linear_luma_uses_fixed_point_stepping_for_shear() {
    let source = [1, 9, 17, 33, 49, 65, 81, 97, 113, 129, 145, 161];
    let src = luma_frame(4, 3, 1, &source);
    let mut dst = luma_frame(5, 4, 1, &[77; 20]);
    let transform = AffineTransform::new([[1.0, 0.25, -1.0], [0.125, 1.0, -1.0]]);

    FrameWarper::new()
        .warp_affine_window(WarpAffineWindowArgs {
            src: &src,
            dst: &mut dst,
            dst_window: RectI {
                x: 1,
                y: 1,
                width: 3,
                height: 2,
            },
            dst_to_src: transform,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("fixed-point affine linear window warp");

    let full_map = (0..4)
        .flat_map(|y| {
            (0..5).map(move |x| {
                transform.apply(PointF {
                    x: x as f32,
                    y: y as f32,
                })
            })
        })
        .collect::<Vec<_>>();
    let full_expected = remap_linear_luma_oracle(&source, 4, 3, &full_map, BorderMode::Clamp);
    let mut expected = vec![77; 20];
    for y in 1..3 {
        for x in 1..4 {
            expected[y * 5 + x] = full_expected[y * 5 + x];
        }
    }
    assert_eq!(visible_luma_bytes(&dst, 5, 4), expected);
}

#[test]
fn warp_affine_linear_packed4_uses_fixed_point_stepping_for_shear() {
    let source = [
        0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160, 170, 180, 190,
        200, 210, 220, 230,
    ];
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(2)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0..12].copy_from_slice(&source[y * 12..y * 12 + 12]);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(3)
    .build()
    .expect("dst");
    let transform = AffineTransform::new([[1.0, 0.25, 0.0], [0.125, 1.0, 0.0]]);

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: transform,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("fixed-point affine packed linear warp");

    let map = (0..2)
        .flat_map(|y| {
            (0..4).map(move |x| {
                transform.apply(PointF {
                    x: x as f32,
                    y: y as f32,
                })
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(
        visible_plane_bytes(&dst, 16, 2),
        packed4_linear_map_clamp_oracle(&source, 3, 2, &map)
    );
    assert_padding_bytes(&dst, 16, 2, 3);
}

#[test]
fn warp_affine_window_linear_packed4_uses_fixed_point_stepping_for_shear() {
    let source = [
        0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160, 170, 180, 190,
        200, 210, 220, 230,
    ];
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(2)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0..12].copy_from_slice(&source[y * 12..y * 12 + 12]);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(1)
    .build()
    .expect("dst");
    let transform = AffineTransform::new([[1.0, 0.25, -1.0], [0.125, 1.0, -1.0]]);

    FrameWarper::new()
        .warp_affine_window(WarpAffineWindowArgs {
            src: &src,
            dst: &mut dst,
            dst_window: RectI {
                x: 1,
                y: 1,
                width: 3,
                height: 2,
            },
            dst_to_src: transform,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("fixed-point affine packed linear window warp");

    let full_map = (0..3)
        .flat_map(|y| {
            (0..5).map(move |x| {
                transform.apply(PointF {
                    x: x as f32,
                    y: y as f32,
                })
            })
        })
        .collect::<Vec<_>>();
    let full_expected = packed4_linear_map_clamp_oracle(&source, 3, 2, &full_map);
    let mut expected = vec![0; 5 * 3 * 4];
    for y in 1..3 {
        for x in 1..4 {
            let dst_start = (y * 5 + x) * 4;
            expected[dst_start..dst_start + 4]
                .copy_from_slice(&full_expected[dst_start..dst_start + 4]);
        }
    }
    assert_eq!(visible_plane_bytes(&dst, 20, 3), expected);
}

#[test]
fn warp_affine_window_rejects_out_of_bounds_destination_region() {
    let src = luma_frame(2, 2, 0, &[1, 2, 3, 4]);
    let mut dst = luma_frame(2, 2, 0, &[0; 4]);

    let err = FrameWarper::new()
        .warp_affine_window(WarpAffineWindowArgs {
            src: &src,
            dst: &mut dst,
            dst_window: RectI {
                x: 1,
                y: 0,
                width: 2,
                height: 1,
            },
            dst_to_src: AffineTransform::IDENTITY,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect_err("window outside destination should fail");

    assert!(matches!(
        err,
        eidos_core::EidosError::InvalidFrameDescriptor { .. }
    ));
}

#[test]
fn warp_perspective_window_updates_only_requested_destination_region() {
    let source = [1, 2, 3, 4, 11, 12, 13, 14, 21, 22, 23, 24];
    let src = luma_frame(4, 3, 1, &source);
    let mut dst = luma_frame(4, 3, 1, &[77; 12]);

    FrameWarper::new()
        .warp_perspective_window(WarpPerspectiveWindowArgs {
            src: &src,
            dst: &mut dst,
            dst_window: RectI {
                x: 1,
                y: 1,
                width: 2,
                height: 1,
            },
            dst_to_src: PerspectiveTransform::new([
                [1.0, 0.0, 1.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 1.0],
            ]),
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("windowed perspective warp");

    assert_eq!(
        visible_luma_bytes(&dst, 4, 3),
        vec![77, 77, 77, 77, 77, 13, 14, 77, 77, 77, 77, 77]
    );
}

#[test]
fn warp_perspective_nearest_uses_fixed_point_stepping() {
    let source = [1, 2, 3, 4, 11, 12, 13, 14, 21, 22, 23, 24];
    let src = luma_frame(4, 3, 1, &source);
    let mut dst = luma_frame(4, 3, 2, &[0; 12]);
    let transform =
        PerspectiveTransform::new([[1.0, 0.25, 0.0], [0.0, 1.0, 0.0], [0.125, 0.0, 1.0]]);

    FrameWarper::new()
        .warp_perspective(WarpPerspectiveArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: transform,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("fixed-point perspective nearest warp");

    let map = (0..3)
        .flat_map(|y| {
            (0..4).map(move |x| {
                transform
                    .apply(PointF {
                        x: x as f32,
                        y: y as f32,
                    })
                    .unwrap()
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(
        visible_luma_bytes(&dst, 4, 3),
        remap_nearest_luma_oracle(&source, 4, 3, &map, BorderMode::Clamp)
    );
    assert_padding_bytes(&dst, 4, 3, 2);
}

#[test]
fn warp_perspective_window_uses_fixed_point_stepping() {
    let source = [1, 2, 3, 4, 11, 12, 13, 14, 21, 22, 23, 24];
    let src = luma_frame(4, 3, 1, &source);
    let mut dst = luma_frame(5, 4, 1, &[77; 20]);
    let transform =
        PerspectiveTransform::new([[1.0, 0.25, -1.0], [0.0, 1.0, -1.0], [0.125, 0.0, 1.0]]);

    FrameWarper::new()
        .warp_perspective_window(WarpPerspectiveWindowArgs {
            src: &src,
            dst: &mut dst,
            dst_window: RectI {
                x: 1,
                y: 1,
                width: 3,
                height: 2,
            },
            dst_to_src: transform,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("fixed-point perspective window warp");

    let full_map = (0..4)
        .flat_map(|y| {
            (0..5).map(move |x| {
                transform
                    .apply(PointF {
                        x: x as f32,
                        y: y as f32,
                    })
                    .unwrap()
            })
        })
        .collect::<Vec<_>>();
    let full_expected = remap_nearest_luma_oracle(&source, 4, 3, &full_map, BorderMode::Clamp);
    let mut expected = vec![77; 20];
    for y in 1..3 {
        for x in 1..4 {
            expected[y * 5 + x] = full_expected[y * 5 + x];
        }
    }
    assert_eq!(visible_luma_bytes(&dst, 5, 4), expected);
}

#[test]
fn warp_perspective_linear_luma_uses_fixed_point_stepping() {
    let source = [1, 9, 17, 33, 49, 65, 81, 97, 113, 129, 145, 161];
    let src = luma_frame(4, 3, 1, &source);
    let mut dst = luma_frame(4, 3, 2, &[0; 12]);
    let transform =
        PerspectiveTransform::new([[1.0, 0.25, 0.0], [0.0, 1.0, 0.0], [0.125, 0.0, 1.0]]);

    FrameWarper::new()
        .warp_perspective(WarpPerspectiveArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: transform,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("fixed-point linear perspective warp");

    let map = (0..3)
        .flat_map(|y| {
            (0..4).map(move |x| {
                transform
                    .apply(PointF {
                        x: x as f32,
                        y: y as f32,
                    })
                    .unwrap()
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(
        visible_luma_bytes(&dst, 4, 3),
        remap_linear_luma_oracle(&source, 4, 3, &map, BorderMode::Clamp)
    );
    assert_padding_bytes(&dst, 4, 3, 2);
}

#[test]
fn warp_perspective_window_linear_luma_uses_fixed_point_stepping() {
    let source = [1, 9, 17, 33, 49, 65, 81, 97, 113, 129, 145, 161];
    let src = luma_frame(4, 3, 1, &source);
    let mut dst = luma_frame(5, 4, 1, &[77; 20]);
    let transform =
        PerspectiveTransform::new([[1.0, 0.25, -1.0], [0.0, 1.0, -1.0], [0.125, 0.0, 1.0]]);

    FrameWarper::new()
        .warp_perspective_window(WarpPerspectiveWindowArgs {
            src: &src,
            dst: &mut dst,
            dst_window: RectI {
                x: 1,
                y: 1,
                width: 3,
                height: 2,
            },
            dst_to_src: transform,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("fixed-point linear perspective window warp");

    let full_map = (0..4)
        .flat_map(|y| {
            (0..5).map(move |x| {
                transform
                    .apply(PointF {
                        x: x as f32,
                        y: y as f32,
                    })
                    .unwrap()
            })
        })
        .collect::<Vec<_>>();
    let full_expected = remap_linear_luma_oracle(&source, 4, 3, &full_map, BorderMode::Clamp);
    let mut expected = vec![77; 20];
    for y in 1..3 {
        for x in 1..4 {
            expected[y * 5 + x] = full_expected[y * 5 + x];
        }
    }
    assert_eq!(visible_luma_bytes(&dst, 5, 4), expected);
}

#[test]
fn warp_perspective_linear_packed4_uses_fixed_point_stepping() {
    let source = [
        0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160, 170, 180, 190,
        200, 210, 220, 230,
    ];
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(2)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0..12].copy_from_slice(&source[y * 12..y * 12 + 12]);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(3)
    .build()
    .expect("dst");
    let transform =
        PerspectiveTransform::new([[1.0, 0.25, 0.0], [0.125, 1.0, 0.0], [0.125, 0.0, 1.0]]);

    FrameWarper::new()
        .warp_perspective(WarpPerspectiveArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: transform,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("fixed-point perspective packed linear warp");

    let map = (0..2)
        .flat_map(|y| {
            (0..4).map(move |x| {
                transform
                    .apply(PointF {
                        x: x as f32,
                        y: y as f32,
                    })
                    .unwrap()
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(
        visible_plane_bytes(&dst, 16, 2),
        packed4_linear_map_clamp_oracle(&source, 3, 2, &map)
    );
    assert_padding_bytes(&dst, 16, 2, 3);
}

#[test]
fn warp_perspective_window_linear_packed4_uses_fixed_point_stepping() {
    let source = [
        0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160, 170, 180, 190,
        200, 210, 220, 230,
    ];
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(2)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0..12].copy_from_slice(&source[y * 12..y * 12 + 12]);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(1)
    .build()
    .expect("dst");
    let transform =
        PerspectiveTransform::new([[1.0, 0.25, -1.0], [0.125, 1.0, -1.0], [0.125, 0.0, 1.0]]);

    FrameWarper::new()
        .warp_perspective_window(WarpPerspectiveWindowArgs {
            src: &src,
            dst: &mut dst,
            dst_window: RectI {
                x: 1,
                y: 1,
                width: 3,
                height: 2,
            },
            dst_to_src: transform,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("fixed-point perspective packed linear window warp");

    let full_map = (0..3)
        .flat_map(|y| {
            (0..5).map(move |x| {
                transform
                    .apply(PointF {
                        x: x as f32,
                        y: y as f32,
                    })
                    .unwrap()
            })
        })
        .collect::<Vec<_>>();
    let full_expected = packed4_linear_map_clamp_oracle(&source, 3, 2, &full_map);
    let mut expected = vec![0; 5 * 3 * 4];
    for y in 1..3 {
        for x in 1..4 {
            let dst_start = (y * 5 + x) * 4;
            expected[dst_start..dst_start + 4]
                .copy_from_slice(&full_expected[dst_start..dst_start + 4]);
        }
    }
    assert_eq!(visible_plane_bytes(&dst, 20, 3), expected);
}

#[test]
fn fixed_point_warp_luma_paths_match_oracles_across_fixture_patterns() {
    let patterns = [
        (
            "random",
            FixturePattern::DeterministicNoise {
                seed: 0xA11CE,
                low: 0,
                high: 255,
            },
        ),
        ("gradient", FixturePattern::HorizontalGradient),
        (
            "sparse",
            FixturePattern::Checkerboard {
                tile: 8,
                low: 0,
                high: 240,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 1,
                low: 16,
                high: 240,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 20,
                x_step: 11,
                y_step: 0,
            },
        ),
        ("flat", FixturePattern::Solid(73)),
        (
            "camera_like",
            FixturePattern::CalibrationGrid {
                rows: 2,
                cols: 3,
                spacing: 3,
                dot_radius: 1,
                foreground: 220,
                background: 0,
            },
        ),
    ];
    let affine = AffineTransform::new([[1.0, 0.25, 0.0], [0.125, 1.0, 0.0]]);
    let perspective =
        PerspectiveTransform::new([[1.0, 0.25, 0.0], [0.125, 1.0, 0.0], [0.125, 0.0, 1.0]]);

    for (name, pattern) in patterns {
        let src = FrameFixture::new(FixtureSize {
            width: 8,
            height: 6,
        })
        .format(FixtureFormat::R8)
        .pattern(pattern)
        .stride_padding(2)
        .build()
        .expect("fixture source");
        let source = visible_luma_bytes(&src, 8, 6);

        let mut affine_dst = luma_frame(8, 6, 1, &[0; 48]);
        FrameWarper::new()
            .warp_affine(WarpAffineArgs {
                src: &src,
                dst: &mut affine_dst,
                dst_to_src: affine,
                interpolation: Interpolation::Linear,
                border: BorderMode::Clamp,
            })
            .expect("affine fixture warp");
        let affine_map = (0..6)
            .flat_map(|y| {
                (0..8).map(move |x| {
                    affine.apply(PointF {
                        x: x as f32,
                        y: y as f32,
                    })
                })
            })
            .collect::<Vec<_>>();
        assert_eq!(
            visible_luma_bytes(&affine_dst, 8, 6),
            remap_linear_luma_oracle(&source, 8, 6, &affine_map, BorderMode::Clamp),
            "affine fixture {name}"
        );

        let mut perspective_dst = luma_frame(8, 6, 1, &[0; 48]);
        FrameWarper::new()
            .warp_perspective(WarpPerspectiveArgs {
                src: &src,
                dst: &mut perspective_dst,
                dst_to_src: perspective,
                interpolation: Interpolation::Linear,
                border: BorderMode::Clamp,
            })
            .expect("perspective fixture warp");
        let perspective_map = (0..6)
            .flat_map(|y| {
                (0..8).map(move |x| {
                    perspective
                        .apply(PointF {
                            x: x as f32,
                            y: y as f32,
                        })
                        .unwrap()
                })
            })
            .collect::<Vec<_>>();
        assert_eq!(
            visible_luma_bytes(&perspective_dst, 8, 6),
            remap_linear_luma_oracle(&source, 8, 6, &perspective_map, BorderMode::Clamp),
            "perspective fixture {name}"
        );
    }
}

#[test]
fn warp_affine_linear_translation_clamps_with_direct_luma_path() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let values = if y == 0 { [10, 30, 50] } else { [90, 110, 130] };
            row.data()[0..3].copy_from_slice(&values);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build()
    .expect("dst");

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: AffineTransform::translation(0.5, 0.5),
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("warp");

    assert_eq!(
        visible_luma_bytes(&dst, 4, 3),
        vec![60, 80, 90, 90, 100, 120, 130, 130, 100, 120, 130, 130]
    );
}

#[test]
fn warp_affine_linear_translation_luma_fast_path_matches_clamp_oracle_for_odd_width() {
    let source = [
        10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150,
    ];
    let src = luma_frame(5, 3, 2, &source);
    let mut dst = luma_frame(7, 2, 3, &[0; 14]);
    let transform = AffineTransform::translation(0.5, 0.5);

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: transform,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("warp");

    let map = (0..2)
        .flat_map(|y| {
            (0..7).map(move |x| {
                transform.apply(PointF {
                    x: x as f32,
                    y: y as f32,
                })
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(
        visible_luma_bytes(&dst, 7, 2),
        remap_linear_luma_oracle(&source, 5, 3, &map, BorderMode::Clamp)
    );
    assert_padding_bytes(&dst, 7, 2, 3);
}

#[test]
fn warp_affine_linear_translation_clamps_with_direct_packed_path() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let values = if y == 0 {
                [0, 10, 20, 30, 40, 50, 60, 70]
            } else {
                [80, 90, 100, 110, 120, 130, 140, 150]
            };
            row.data()[0..8].copy_from_slice(&values);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("dst");

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: AffineTransform::translation(0.5, 0.5),
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("warp");

    assert_eq!(
        visible_luma_bytes(&dst, 12, 2),
        vec![
            60, 70, 80, 90, 80, 90, 100, 110, 80, 90, 100, 110, 100, 110, 120, 130, 120, 130, 140,
            150, 120, 130, 140, 150,
        ]
    );
}

#[test]
fn warp_affine_linear_translation_packed4_fast_path_matches_clamp_oracle_for_odd_width() {
    let source = [
        0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160, 170, 180, 190,
        200, 210, 220, 230,
    ];
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(2)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0..12].copy_from_slice(&source[y * 12..y * 12 + 12]);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(3)
    .build()
    .expect("dst");

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: AffineTransform::translation(0.5, 0.5),
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("warp");

    assert_eq!(
        visible_plane_bytes(&dst, 20, 1),
        packed4_linear_clamp_oracle(&source, 3, 2, 5, 1, 0.5, 0.5)
    );
    assert_padding_bytes(&dst, 20, 1, 3);
}

#[test]
fn warp_affine_linear_translation_packed3_fast_path_matches_clamp_oracle_for_odd_width() {
    let source = [
        0, 10, 20, 40, 50, 60, 80, 90, 100, 120, 130, 140, 160, 170, 180, 200, 210, 220,
    ];
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgb3)
    .stride_padding(2)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0..9].copy_from_slice(&source[y * 9..y * 9 + 9]);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .stride_padding(3)
    .build()
    .expect("dst");

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: AffineTransform::translation(0.5, 0.5),
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("warp");

    assert_eq!(
        visible_plane_bytes(&dst, 15, 1),
        packed3_linear_clamp_oracle(&source, 3, 2, 5, 1, 0.5, 0.5)
    );
    assert_padding_bytes(&dst, 15, 1, 3);
}

#[test]
fn warp_perspective_supports_constant_border_for_unmappable_points() {
    let src = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build()
    .expect("src");
    let mut dst = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build()
    .expect("dst");

    FrameWarper::new()
        .warp_perspective(WarpPerspectiveArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: PerspectiveTransform::new([
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0],
            ]),
            interpolation: Interpolation::Nearest,
            border: BorderMode::Constant(42),
        })
        .expect("warp");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(plane.data()[0], 42);
}

#[test]
fn affine_and_perspective_warp_cover_packed_color_and_reject_multiplane_writes() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("packed src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[0..6].copy_from_slice(&[1, 2, 3, 4, 5, 6]));
    let mut affine = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("affine dst");
    let mut perspective = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("perspective dst");

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut affine,
            dst_to_src: AffineTransform::IDENTITY,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("packed affine");
    FrameWarper::new()
        .warp_perspective(WarpPerspectiveArgs {
            src: &src,
            dst: &mut perspective,
            dst_to_src: PerspectiveTransform::IDENTITY,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("packed perspective");

    assert_eq!(
        &affine.planes().pop().expect("affine plane").data()[0..6],
        &[1, 2, 3, 4, 5, 6]
    );
    assert_eq!(
        &perspective
            .planes()
            .pop()
            .expect("perspective plane")
            .data()[0..6],
        &[1, 2, 3, 4, 5, 6]
    );

    let nv12 = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Nv12)
    .build()
    .expect("nv12 src");
    let mut nv12_dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Nv12)
    .build()
    .expect("nv12 dst");
    assert!(
        FrameWarper::new()
            .warp_affine(WarpAffineArgs {
                src: &nv12,
                dst: &mut nv12_dst,
                dst_to_src: AffineTransform::IDENTITY,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
            .is_err()
    );
}
