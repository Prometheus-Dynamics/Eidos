use super::*;

#[test]
fn remap_contract_is_destination_required() {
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
    let map = [PointF { x: 0.0, y: 0.0 }];

    let remap = RemapArgs {
        src: (&src).into(),
        dst: &mut remap_dst,
        map: &map,
        interpolation: Interpolation::Linear,
        border: BorderMode::Clamp,
    };
    assert_eq!(remap.map[0], PointF { x: 0.0, y: 0.0 });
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
        eidos_sampling::InterpolationKernel::Bicubic { a_milli: -750 }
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
            src: (&src).into(),
            dst: &mut fixed_dst,
            map: &fixed,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("fixed remap");
    Remapper::new()
        .apply(RemapArgs {
            src: (&src).into(),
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
            src: (&src).into(),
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
            src: (&src_a).into(),
            dst: &mut dst_a,
            plan: &plan,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("first prepared remap");
    remapper
        .apply_prepared(PreparedRemapArgs {
            src: (&src_b).into(),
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
            src: (&src).into(),
            dst: &mut compact_dst,
            plan: &compact_plan,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("compact prepared remap");
    Remapper::new()
        .apply_prepared(PreparedRemapArgs {
            src: (&src).into(),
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
            src: (&src).into(),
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
    crate::accel::conform_scalar(
        &["eidos.geometry.remap_prepared_translation_nearest"],
        || {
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
                    src: (&src).into(),
                    dst: &mut translated,
                    plan: &translation_plan,
                    interpolation: Interpolation::Nearest,
                    border: BorderMode::Clamp,
                })
                .expect("translation plan");
            Remapper::new()
                .apply_prepared(PreparedRemapArgs {
                    src: (&src).into(),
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
        },
    );
}

#[test]
fn nearest_clamp_fixed_compact_and_prepared_maps_match_raw_full_and_window_routes() {
    let width = 4u32;
    let height = 3u32;
    let scale_bits = 4u8;
    let fixed_points: Vec<(i32, i32)> = vec![
        (-80, -80),
        (-8, 8),
        (7, 7),
        (8, 8),
        (23, 23),
        (24, 24),
        (39, 39),
        (40, 40),
        (56, 40),
        (80, 16),
        (16, 80),
        (32, -80),
    ];
    let float_points = fixed_points
        .iter()
        .map(|&(x, y)| PointF {
            x: x as f32 / 16.0,
            y: y as f32 / 16.0,
        })
        .collect::<Vec<_>>();
    let compact_points = fixed_points
        .iter()
        .map(|&(x, y)| (x as i16, y as i16))
        .collect::<Vec<_>>();
    let window = RectI {
        x: 1,
        y: 1,
        width: 2,
        height: 2,
    };
    let window_float_points = (window.y as usize..window.bottom() as usize)
        .flat_map(|y| {
            let points = &float_points;
            (window.x as usize..window.right() as usize)
                .map(move |x| points[y * width as usize + x])
        })
        .collect::<Vec<_>>();
    let window_fixed_points = (window.y as usize..window.bottom() as usize)
        .flat_map(|y| {
            let points = &fixed_points;
            (window.x as usize..window.right() as usize)
                .map(move |x| points[y * width as usize + x])
        })
        .collect::<Vec<_>>();

    for (format, bpp) in [
        (FixtureFormat::R8, 1usize),
        (FixtureFormat::Bgr3, 3usize),
        (FixtureFormat::Bgra, 4usize),
    ] {
        let src = FrameFixture::new(FixtureSize { width, height })
            .format(format)
            .stride_padding(7)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x91d5_2026,
                low: 0,
                high: 255,
            })
            .build()
            .expect("source");
        let make_dst = || {
            FrameFixture::new(FixtureSize { width, height })
                .format(format)
                .stride_padding(5)
                .pattern(FixturePattern::DeterministicNoise {
                    seed: 0x51ed_2026,
                    low: 0,
                    high: 255,
                })
                .build()
                .expect("destination")
        };
        let fixed_grid = FixedPointRemapGrid::new(width, height, scale_bits, fixed_points.clone())
            .expect("fixed map");
        let float_plan = PreparedRemapPlan::from_remap_grid(
            RemapGrid::new(width, height, float_points.clone()).expect("float map"),
        );
        let fixed_plan = PreparedRemapPlan::from_fixed_point_grid(fixed_grid.clone());
        let compact_plan = PreparedRemapPlan::from_compact_fixed_point_grid(
            CompactFixedPointRemapGrid::new(width, height, scale_bits, compact_points.clone())
                .expect("compact map"),
        );

        let mut raw_dst = make_dst();
        let mut fixed_dst = make_dst();
        let mut prepared_float_dst = make_dst();
        let mut prepared_fixed_dst = make_dst();
        let mut prepared_compact_dst = make_dst();
        Remapper::new()
            .apply(RemapArgs {
                src: (&src).into(),
                dst: &mut raw_dst,
                map: &float_points,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
            .expect("raw full remap");
        Remapper::new()
            .apply_fixed_point(FixedPointRemapArgs {
                src: (&src).into(),
                dst: &mut fixed_dst,
                map: &fixed_grid,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
            .expect("fixed full remap");
        for (dst, plan) in [
            (&mut prepared_float_dst, &float_plan),
            (&mut prepared_fixed_dst, &fixed_plan),
            (&mut prepared_compact_dst, &compact_plan),
        ] {
            Remapper::new()
                .apply_prepared(PreparedRemapArgs {
                    src: (&src).into(),
                    dst,
                    plan,
                    interpolation: Interpolation::Nearest,
                    border: BorderMode::Clamp,
                })
                .expect("prepared full remap");
        }
        let expected = visible_plane_bytes(&raw_dst, width as usize * bpp, height as usize);
        for candidate in [
            &fixed_dst,
            &prepared_float_dst,
            &prepared_fixed_dst,
            &prepared_compact_dst,
        ] {
            assert_eq!(
                visible_plane_bytes(candidate, width as usize * bpp, height as usize),
                expected,
                "full route format {format:?}"
            );
            assert_padding_bytes(candidate, width as usize * bpp, height as usize, 5);
        }

        let fixed_window_grid = FixedPointRemapGrid::new(
            window.width,
            window.height,
            scale_bits,
            window_fixed_points.clone(),
        )
        .expect("fixed window map");
        let mut raw_window_dst = make_dst();
        let mut fixed_window_dst = make_dst();
        let mut prepared_float_window_dst = make_dst();
        let mut prepared_fixed_window_dst = make_dst();
        let mut prepared_compact_window_dst = make_dst();
        Remapper::new()
            .apply_window(RemapWindowArgs {
                src: (&src).into(),
                dst: &mut raw_window_dst,
                dst_window: window,
                map: &window_float_points,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
            .expect("raw window remap");
        Remapper::new()
            .apply_fixed_point_window(FixedPointRemapWindowArgs {
                src: (&src).into(),
                dst: &mut fixed_window_dst,
                dst_window: window,
                map: &fixed_window_grid,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
            .expect("fixed window remap");
        for (dst, plan) in [
            (&mut prepared_float_window_dst, &float_plan),
            (&mut prepared_fixed_window_dst, &fixed_plan),
            (&mut prepared_compact_window_dst, &compact_plan),
        ] {
            Remapper::new()
                .apply_prepared_window(PreparedRemapWindowArgs {
                    src: (&src).into(),
                    dst,
                    dst_window: window,
                    plan,
                    interpolation: Interpolation::Nearest,
                    border: BorderMode::Clamp,
                })
                .expect("prepared window remap");
        }
        let expected_window =
            visible_plane_bytes(&raw_window_dst, width as usize * bpp, height as usize);
        for candidate in [
            &fixed_window_dst,
            &prepared_float_window_dst,
            &prepared_fixed_window_dst,
            &prepared_compact_window_dst,
        ] {
            assert_eq!(
                visible_plane_bytes(candidate, width as usize * bpp, height as usize),
                expected_window,
                "window route format {format:?}"
            );
            assert_padding_bytes(candidate, width as usize * bpp, height as usize, 5);
        }
    }
}
