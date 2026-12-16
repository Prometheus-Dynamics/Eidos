use super::*;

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
            src: (&src).into(),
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
    crate::accel::conform_scalar(&["eidos.geometry.warp_affine_translation_nearest"], || {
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
                src: (&src).into(),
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
    });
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
            src: (&src).into(),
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
            src: (&src).into(),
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
            src: (&src).into(),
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
            src: (&src).into(),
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
            src: (&src).into(),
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
            src: (&src).into(),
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
            src: (&src).into(),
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
            src: (&src).into(),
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
            src: (&src).into(),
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
            src: (&src).into(),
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
fn warp_affine_identity_nearest_clamp_copies_every_layout_and_keeps_padding() {
    crate::accel::conform_scalar(&["eidos.geometry.warp_affine_identity_copy"], || {
        for (format, bpp) in [
            (FixtureFormat::Grey, 1),
            (FixtureFormat::Bgr3, 3),
            (FixtureFormat::Rgba, 4),
        ] {
            let (width, height) = (37usize, 5usize);
            let size = FixtureSize {
                width: width as u32,
                height: height as u32,
            };
            let row_bytes = width * bpp;
            let source = (0..row_bytes * height)
                .map(|i| (i * 37 + i / 7) as u8)
                .collect::<Vec<_>>();
            let mut src = FrameFixture::new(size)
                .format(format)
                .stride_padding(3)
                .build()
                .expect("src");
            src.visible_rows_mut(0)
                .expect("rows")
                .for_each_row_mut(|y, mut row| {
                    row.data()[..row_bytes].copy_from_slice(&source[y * row_bytes..][..row_bytes]);
                });
            let mut dst = FrameFixture::new(size)
                .format(format)
                .stride_padding(2)
                .build()
                .expect("dst");

            FrameWarper::new()
                .warp_affine(WarpAffineArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                    dst_to_src: AffineTransform::IDENTITY,
                    interpolation: Interpolation::Nearest,
                    border: BorderMode::Clamp,
                })
                .expect("identity warp");

            assert_eq!(
                visible_plane_bytes(&dst, row_bytes, height),
                source,
                "{format:?}"
            );
            assert_padding_bytes(&dst, row_bytes, height, 2);
        }
    });
}
