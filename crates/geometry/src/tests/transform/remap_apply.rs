use super::*;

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
