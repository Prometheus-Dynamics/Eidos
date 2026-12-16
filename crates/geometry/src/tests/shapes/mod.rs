use super::*;

#[test]
fn line_segment_reports_length_midpoint_and_vector() {
    let segment = LineSegment::new(PointF { x: 1.0, y: 2.0 }, PointF { x: 4.0, y: 6.0 });

    assert_eq!(segment.vector(), PointF { x: 3.0, y: 4.0 });
    assert_eq!(segment.length_squared(), 25.0);
    assert_eq!(segment.length(), 5.0);
    assert_eq!(segment.midpoint(), PointF { x: 2.5, y: 4.0 });
}

#[test]
fn fit_lines_intersect_and_point_quad_area2_is_signed() {
    let horizontal = FitLineF::new(PointF { x: 0.0, y: 2.0 }, PointF { x: 1.0, y: 0.0 });
    let vertical = FitLineF::from_tuples((3.0, 0.0), (0.0, 1.0));

    assert_eq!(
        intersect_fit_lines_f32(horizontal, vertical),
        Some(PointF { x: 3.0, y: 2.0 })
    );
    assert_eq!(
        intersect_fit_lines_f32(horizontal, FitLineF::from_tuples((0.0, 4.0), (1.0, 0.0))),
        None
    );
    assert_eq!(
        signed_area2_points_f32([(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)]),
        24.0
    );
    assert_eq!(
        signed_area2_points_f32([(0.0, 0.0), (0.0, 3.0), (4.0, 3.0), (4.0, 0.0)]),
        -24.0
    );
}

#[test]
fn fit_line_pca_fits_point_cloud_axis() {
    assert_eq!(fit_line_pca_f32(&[(1.0, 2.0)]), None);

    let line = fit_line_pca_f32(&[(0.0, 1.0), (2.0, 1.0), (4.0, 1.0)]).unwrap();

    assert!((line.point.x - 2.0).abs() < 1.0e-5);
    assert!((line.point.y - 1.0).abs() < 1.0e-5);
    assert!(line.dir.x.abs() > 0.99);
    assert!(line.dir.y.abs() < 1.0e-5);
}

#[test]
fn point_quad_from_fit_lines_intersects_and_gates() {
    let original = [
        PointI { x: 10, y: 10 },
        PointI { x: 30, y: 10 },
        PointI { x: 30, y: 30 },
        PointI { x: 10, y: 30 },
    ];
    let lines = [
        FitLineF::from_tuples((20.0, 10.0), (1.0, 0.0)),
        FitLineF::from_tuples((30.0, 20.0), (0.0, 1.0)),
        FitLineF::from_tuples((20.0, 30.0), (1.0, 0.0)),
        FitLineF::from_tuples((10.0, 20.0), (0.0, 1.0)),
    ];
    let mut scratch = PointQuadIFromFitLinesScratch;

    let (corners, report) = PointQuadIFromFitLinesFinder::find_corners(
        PointQuadIFromFitLinesArgs {
            original,
            lines,
            frame_width: 64,
            frame_height: 64,
        },
        PointQuadIFromFitLinesConfig {
            max_corner_move: 1.0,
            ..Default::default()
        },
        &mut scratch,
    );

    assert!(report.accepted);
    assert_eq!(corners, Some(original));

    let (corners, report) = PointQuadIFromFitLinesFinder::find_corners(
        PointQuadIFromFitLinesArgs {
            original,
            lines,
            frame_width: 64,
            frame_height: 64,
        },
        PointQuadIFromFitLinesConfig {
            max_corner_move: 0.0,
            min_area2_abs: 2_000,
            ..Default::default()
        },
        &mut scratch,
    );

    assert!(!report.accepted);
    assert_eq!(corners, None);
}

#[test]
fn point_quad_i_helpers_transform_and_filter() {
    let quad = [
        PointI { x: 10, y: 20 },
        PointI { x: 18, y: 20 },
        PointI { x: 18, y: 28 },
        PointI { x: 10, y: 28 },
    ];

    assert_eq!(point_quad_i_center(quad), PointF { x: 14.0, y: 24.0 });
    assert_eq!(point_quad_i_center_x4(quad), (56, 96));
    assert_eq!(point_quad_i_area(quad), 64.0);
    assert!(point_quad_i_contains_f32(quad, PointF { x: 14.0, y: 24.0 }));
    assert!(!point_quad_i_contains_f32(
        quad,
        PointF { x: 24.0, y: 24.0 }
    ));
    assert_eq!(
        point_quad_i_min_cyclic_corner_dist2(
            quad,
            [
                PointI { x: 18, y: 20 },
                PointI { x: 18, y: 28 },
                PointI { x: 10, y: 28 },
                PointI { x: 10, y: 20 },
            ],
        ),
        0.0
    );
    assert_eq!(point_i_distance_x100(quad[0], quad[1]), 800);
    assert_eq!(
        lerp_point_i_ratio(quad[0], quad[1], 1, 2),
        PointI { x: 14, y: 20 }
    );
    assert_eq!(
        point_i_add_sub(quad[1], quad[3], quad[2]),
        PointI { x: 10, y: 20 }
    );
    assert_eq!(
        point_quad_i_from_bounds(10, 20, 18, 28),
        [
            PointI { x: 18, y: 28 },
            PointI { x: 10, y: 28 },
            PointI { x: 10, y: 20 },
            PointI { x: 18, y: 20 },
        ]
    );
    assert_eq!(
        translate_point_quad_i(quad, 2, -3),
        [
            PointI { x: 12, y: 17 },
            PointI { x: 20, y: 17 },
            PointI { x: 20, y: 25 },
            PointI { x: 12, y: 25 },
        ]
    );
    let mut transformed = quad;
    offset_point_quad_i_in_place(&mut transformed, PointI { x: 2, y: -3 });
    assert_eq!(transformed, translate_point_quad_i(quad, 2, -3));
    scale_point_quad_i_in_place(&mut transformed, 0.5);
    assert_eq!(
        transformed,
        [
            PointI { x: 6, y: 9 },
            PointI { x: 10, y: 9 },
            PointI { x: 10, y: 13 },
            PointI { x: 6, y: 13 },
        ]
    );
    assert_eq!(
        scale_point_quad_i_about_center(quad, 2.0),
        [
            PointI { x: 6, y: 16 },
            PointI { x: 22, y: 16 },
            PointI { x: 22, y: 32 },
            PointI { x: 6, y: 32 },
        ]
    );
    assert_eq!(point_quad_i_area2_abs(quad), 128);
    assert_eq!(point_quad_i_bounds(quad), (10, 20, 18, 28));
    assert_eq!(point_quad_i_bounding_size(quad), (8, 8));
    assert!(point_quad_i_passes_basic_filters(quad));
    assert!(!point_quad_i_passes_basic_filters([
        PointI { x: 0, y: 0 },
        PointI { x: 2, y: 0 },
        PointI { x: 2, y: 2 },
        PointI { x: 0, y: 2 },
    ]));
    assert!(point_quad_i_within_frame_slop(
        translate_point_quad_i(quad, -12, 0),
        40,
        40,
        4
    ));
    assert!(!point_quad_i_within_frame_slop(
        translate_point_quad_i(quad, -20, 0),
        40,
        40,
        4
    ));
    assert!(point_quad_i_near_center_x4(quad, &[(56, 96)], 1));
    assert!(!point_quad_i_near_center_x4(quad, &[(0, 0)], 1));
    assert_eq!(point_quad_i_key_packed(quad), point_quad_i_key_packed(quad));
    assert_ne!(
        point_quad_i_key_packed(quad),
        point_quad_i_key_packed(translate_point_quad_i(quad, 2, -3))
    );
    assert_eq!(
        point_quad_i_avg_corner_dist2(quad, translate_point_quad_i(quad, 2, -3)),
        13.0
    );
    let shaped = module_shape_point_quad_i(quad, 100, 100, 0, 0).expect("module shape");
    assert_eq!(point_quad_i_center_x4(shaped), point_quad_i_center_x4(quad));
    assert!(point_quad_i_passes_basic_filters(shaped));
    assert!(
        module_shape_point_quad_i(
            [
                PointI { x: 0, y: 0 },
                PointI { x: 2, y: 0 },
                PointI { x: 2, y: 2 },
                PointI { x: 0, y: 2 },
            ],
            100,
            100,
            0,
            0
        )
        .is_none()
    );
}

#[test]
fn point_quad_i_bounding_size_gate_applies_size_area_and_aspect_limits() {
    let quad = [
        PointI { x: 10, y: 20 },
        PointI { x: 30, y: 20 },
        PointI { x: 30, y: 28 },
        PointI { x: 10, y: 28 },
    ];
    let mut scratch = PointQuadIBoundingSizeGateScratch;

    let pass = PointQuadIBoundingSizeGate::new(PointQuadIBoundingSizeGateConfig {
        min_area: 100,
        max_area: 200,
        min_side: 4,
        max_side: 32,
        max_aspect_x100: 300,
    })
    .evaluate(
        PointQuadIBoundingSizeGateArgs { corners: quad },
        &mut scratch,
    );
    let aspect_fail = PointQuadIBoundingSizeGate::new(PointQuadIBoundingSizeGateConfig {
        max_aspect_x100: 200,
        ..PointQuadIBoundingSizeGateConfig::default()
    })
    .evaluate(
        PointQuadIBoundingSizeGateArgs { corners: quad },
        &mut scratch,
    );

    assert_eq!(pass.width, 20);
    assert_eq!(pass.height, 8);
    assert_eq!(pass.area, 160);
    assert!(pass.passes);
    assert!(!aspect_fail.passes);
}

#[test]
fn quad_reports_area_center_bounds_and_edges() {
    let quad = Quad::new([
        PointF { x: 1.0, y: 1.0 },
        PointF { x: 5.0, y: 1.0 },
        PointF { x: 4.0, y: 4.0 },
        PointF { x: 0.0, y: 4.0 },
    ]);

    assert_eq!(quad.area(), 12.0);
    assert_eq!(quad.signed_area(), 12.0);
    assert_eq!(quad.center(), PointF { x: 2.5, y: 2.5 });
    assert_eq!(
        quad.bounds(),
        RectF {
            x: 0.0,
            y: 1.0,
            width: 5.0,
            height: 3.0,
        }
    );
    assert_eq!(
        quad.edge(3),
        LineSegment::new(PointF { x: 0.0, y: 4.0 }, PointF { x: 1.0, y: 1.0 })
    );
}

#[test]
fn quad_contains_accepts_inside_and_edge_points() {
    let quad = Quad::from_points_i([
        PointI { x: 0, y: 0 },
        PointI { x: 4, y: 0 },
        PointI { x: 4, y: 4 },
        PointI { x: 0, y: 4 },
    ]);

    assert!(quad.contains(PointF { x: 2.0, y: 2.0 }));
    assert!(quad.contains(PointF { x: 4.0, y: 2.0 }));
    assert!(!quad.contains(PointF { x: 5.0, y: 2.0 }));
}

#[test]
fn rotated_rect_builds_clockwise_corners_and_bounds() {
    let rect = RotatedRect::new(
        PointF { x: 10.0, y: 20.0 },
        SizeF {
            width: 4.0,
            height: 2.0,
        },
        90.0,
    );

    let corners = rect.corners();
    assert!((corners[0].x - 11.0).abs() < 0.0001);
    assert!((corners[0].y - 18.0).abs() < 0.0001);
    assert!((corners[2].x - 9.0).abs() < 0.0001);
    assert!((corners[2].y - 22.0).abs() < 0.0001);
    assert_eq!(rect.area(), 8.0);
    let bounds = rect.bounds();
    assert!((bounds.x - 9.0).abs() < 0.0001);
    assert!((bounds.y - 18.0).abs() < 0.0001);
    assert!((bounds.width - 2.0).abs() < 0.0001);
    assert!((bounds.height - 4.0).abs() < 0.0001);
}

#[test]
fn affine_transform_applies_composes_and_inverts() {
    let transform = AffineTransform::translation(10.0, 2.0).then(AffineTransform::scale(2.0, 3.0));
    let point = PointF { x: 1.0, y: 4.0 };
    let transformed = transform.apply(point);

    assert_eq!(transformed, PointF { x: 22.0, y: 18.0 });
    let restored = transform.inverse().expect("inverse").apply(transformed);
    assert!((restored.x - point.x).abs() < 0.0001);
    assert!((restored.y - point.y).abs() < 0.0001);
    assert!(AffineTransform::scale(0.0, 1.0).inverse().is_none());
}

#[test]
fn perspective_transform_applies_composes_and_inverts() {
    let perspective =
        PerspectiveTransform::new([[2.0, 0.0, 10.0], [0.0, 2.0, 20.0], [0.0, 0.5, 1.0]]);
    let point = PointF { x: 2.0, y: 2.0 };
    let transformed = perspective.apply(point).expect("mapped point");

    assert!((transformed.x - 7.0).abs() < 0.0001);
    assert!((transformed.y - 12.0).abs() < 0.0001);
    let restored = perspective
        .inverse()
        .expect("inverse")
        .apply(transformed)
        .expect("restored");
    assert!((restored.x - point.x).abs() < 0.0001);
    assert!((restored.y - point.y).abs() < 0.0001);

    let composed = AffineTransform::translation(1.0, 2.0)
        .to_perspective()
        .then(AffineTransform::scale(3.0, 4.0).to_perspective());
    assert_eq!(
        composed.apply(PointF { x: 1.0, y: 1.0 }).expect("composed"),
        PointF { x: 6.0, y: 12.0 }
    );
    assert!(
        PerspectiveTransform::new([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0]])
            .inverse()
            .is_none()
    );
}

/// The integer point helpers take exact differences: points `i32::MAX`
/// apart measure that far, not a wrapped pixel.
#[test]
fn integer_point_helpers_take_exact_differences_across_the_i32_range() {
    let p = |x, y| PointI { x, y };
    let (lo, hi) = (p(i32::MIN, 0), p(i32::MAX, 0));
    let span = 4_294_967_296.0f32;
    assert_eq!(point_i_distance(lo, hi), span);
    assert_eq!(point_i_side_angle(hi, lo), std::f32::consts::PI);
    let quad = [lo, hi, p(i32::MAX, 1), p(i32::MIN, 1)];
    let flipped = [hi, lo, p(i32::MIN, 1), p(i32::MAX, 1)];
    assert_eq!(point_quad_i_avg_corner_dist2(quad, flipped), span * span);
    assert_eq!(point_quad_i_min_cyclic_corner_dist2(quad, quad), 0.0);
    assert_eq!(point_quad_i_min_cyclic_corner_dist2(quad, flipped), 0.0);
    let wide = [
        p(i32::MIN, i32::MIN),
        p(i32::MAX, i32::MIN),
        p(i32::MAX, i32::MAX),
        p(i32::MIN, i32::MAX),
    ];
    assert!(point_quad_i_contains_f32(wide, PointF { x: 0.0, y: 0.0 }));
}
