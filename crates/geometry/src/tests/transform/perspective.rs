use super::*;

#[test]
fn warp_perspective_window_updates_only_requested_destination_region() {
    let source = [1, 2, 3, 4, 11, 12, 13, 14, 21, 22, 23, 24];
    let src = luma_frame(4, 3, 1, &source);
    let mut dst = luma_frame(4, 3, 1, &[77; 12]);

    FrameWarper::new()
        .warp_perspective_window(WarpPerspectiveWindowArgs {
            src: (&src).into(),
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
            src: (&src).into(),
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
            src: (&src).into(),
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
            src: (&src).into(),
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
fn warp_perspective_linear_packed3_uses_const_generic_fixed_point_stepping() {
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
        width: 4,
        height: 2,
    })
    .format(FixtureFormat::Rgb3)
    .stride_padding(3)
    .build()
    .expect("dst");
    let transform =
        PerspectiveTransform::new([[1.0, 0.25, 0.0], [0.125, 1.0, 0.0], [0.125, 0.0, 1.0]]);

    FrameWarper::new()
        .warp_perspective(WarpPerspectiveArgs {
            src: (&src).into(),
            dst: &mut dst,
            dst_to_src: transform,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("fixed-point perspective packed3 linear warp");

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
        visible_plane_bytes(&dst, 12, 2),
        packed3_linear_map_clamp_oracle(&source, 3, 2, &map)
    );
    assert_padding_bytes(&dst, 12, 2, 3);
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
                src: (&src).into(),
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
                src: (&src).into(),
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
