use super::*;

mod edge_coordinates;
mod support;

use support::*;

#[test]
fn analysis_reports_area_perimeter_and_shape() {
    let contour = Contour {
        points: vec![
            PointI { x: 0, y: 0 },
            PointI { x: 2, y: 0 },
            PointI { x: 2, y: 2 },
            PointI { x: 0, y: 2 },
        ],
    };

    let analysis = analyze_contour(&contour);

    assert_eq!(analysis.area, 4.0);
    assert_eq!(analysis.perimeter, 8.0);
    assert_eq!(analysis.shape, PolygonShape::Quadrilateral);
}

#[test]
fn analysis_matches_independent_concave_polygon_oracle() {
    crate::accel::conform_scalar(
        &[
            "eidos.contour.contour_area_and_hull",
            "eidos.contour.contour_perimeter",
        ],
        || {
            let contour = Contour {
                points: vec![
                    PointI { x: -1, y: 0 },
                    PointI { x: 4, y: 0 },
                    PointI { x: 4, y: 3 },
                    PointI { x: 2, y: 1 },
                    PointI { x: -1, y: 3 },
                ],
            };

            let analysis = analyze_contour(&contour);
            let expected = contour_analysis_oracle(&contour.points);

            assert_eq!(analysis.bounds, expected.bounds);
            assert_eq!(analysis.point_count, expected.point_count);
            assert!((analysis.area - expected.area).abs() < 0.0001);
            assert!((analysis.perimeter - expected.perimeter).abs() < 0.0001);
            assert_eq!(analysis.shape, expected.shape);
        },
    );
}

#[test]
fn analysis_matches_degenerate_oracles_for_empty_point_and_line_contours() {
    let cases = [
        Contour { points: vec![] },
        Contour {
            points: vec![PointI { x: 3, y: -2 }],
        },
        Contour {
            points: vec![PointI { x: -1, y: 4 }, PointI { x: 2, y: 4 }],
        },
    ];

    for contour in cases {
        let actual = analyze_contour(&contour);
        let expected = contour_analysis_oracle(&contour.points);

        assert_eq!(actual.bounds, expected.bounds);
        assert_eq!(actual.point_count, expected.point_count);
        assert_eq!(actual.area, expected.area);
        assert_eq!(actual.perimeter, expected.perimeter);
        assert_eq!(actual.shape, expected.shape);
    }
}

#[test]
fn contour_filter_can_use_area_perimeter_and_vertices() {
    let mut contours = Contours {
        items: vec![
            Contour {
                points: vec![
                    PointI { x: 0, y: 0 },
                    PointI { x: 1, y: 0 },
                    PointI { x: 0, y: 1 },
                ],
            },
            Contour {
                points: vec![
                    PointI { x: 0, y: 0 },
                    PointI { x: 3, y: 0 },
                    PointI { x: 3, y: 3 },
                    PointI { x: 0, y: 3 },
                ],
            },
        ],
    };

    ContourFilter::new(ContourFilterConfig {
        min_area: Some(4.0),
        min_perimeter: Some(8.0),
        min_vertices: Some(4),
        max_vertices: Some(4),
        ..ContourFilterConfig::default()
    })
    .apply(&mut contours);

    assert_eq!(contours.items.len(), 1);
    assert_eq!(analyze_contour(&contours.items[0]).area, 9.0);
}

#[test]
fn convex_hull_and_convexity_ignore_interior_points() {
    let contour = Contour {
        points: vec![
            PointI { x: 0, y: 0 },
            PointI { x: 2, y: 0 },
            PointI { x: 1, y: 1 },
            PointI { x: 2, y: 2 },
            PointI { x: 0, y: 2 },
        ],
    };

    let hull = convex_hull(&contour);
    let mut scratch = ConvexHullScratch::default();
    let mut reused_points = Vec::with_capacity(8);
    convex_hull_into(&contour, &mut scratch, &mut reused_points);

    assert_eq!(
        hull.points,
        vec![
            PointI { x: 0, y: 0 },
            PointI { x: 2, y: 0 },
            PointI { x: 2, y: 2 },
            PointI { x: 0, y: 2 },
        ]
    );
    assert_eq!(reused_points, hull.points);
    assert!(reused_points.capacity() >= 8);
    assert!(!is_convex(&contour));
    assert!(is_convex(&Contour {
        points: hull.points.clone()
    }));
}

#[test]
fn convex_hull_handles_empty_single_and_duplicate_points_without_extra_vertices() {
    let empty = Contour { points: vec![] };
    assert!(convex_hull(&empty).points.is_empty());
    assert_eq!(min_area_rect(&empty), None);
    assert_eq!(enclosing_circle(&empty), None);

    let single = Contour {
        points: vec![PointI { x: 4, y: -3 }],
    };
    assert_eq!(convex_hull(&single).points, single.points);
    let rect = min_area_rect(&single).expect("single rect");
    assert_eq!(rect.center, PointF { x: 4.0, y: -3.0 });
    assert_eq!(rect.size.width, 0.0);
    assert_eq!(rect.size.height, 0.0);
    let circle = enclosing_circle(&single).expect("single circle");
    assert_eq!(circle.center, PointF { x: 4.0, y: -3.0 });
    assert_eq!(circle.radius, 0.0);

    let duplicates = Contour {
        points: vec![
            PointI { x: 0, y: 0 },
            PointI { x: 2, y: 0 },
            PointI { x: 2, y: 0 },
            PointI { x: 0, y: 2 },
            PointI { x: 0, y: 2 },
        ],
    };
    assert_eq!(
        convex_hull(&duplicates).points,
        vec![
            PointI { x: 0, y: 0 },
            PointI { x: 2, y: 0 },
            PointI { x: 0, y: 2 },
        ]
    );
}

#[test]
fn convexity_defects_report_concave_depth() {
    let contour = Contour {
        points: vec![
            PointI { x: 0, y: 0 },
            PointI { x: 4, y: 0 },
            PointI { x: 2, y: 1 },
            PointI { x: 4, y: 4 },
            PointI { x: 0, y: 4 },
        ],
    };

    let defects = convexity_defects(&contour);
    let mut scratch = ConvexHullScratch::default();
    let mut hull_points = Vec::with_capacity(8);
    let mut reused_defects = ConvexityDefects {
        items: Vec::with_capacity(8),
    };
    convexity_defects_into(
        &contour,
        &mut scratch,
        &mut hull_points,
        &mut reused_defects,
    );

    assert!(
        defects
            .items
            .iter()
            .any(|defect| { defect.farthest == PointI { x: 2, y: 1 } && defect.depth > 1.0 })
    );
    assert_eq!(reused_defects, defects);
    assert!(hull_points.capacity() >= 8);
    assert!(reused_defects.items.capacity() >= 8);
}

#[test]
fn min_area_rect_and_enclosing_circle_cover_contour() {
    let contour = Contour {
        points: vec![
            PointI { x: 0, y: 0 },
            PointI { x: 4, y: 0 },
            PointI { x: 4, y: 2 },
            PointI { x: 0, y: 2 },
        ],
    };

    let rect = min_area_rect(&contour).expect("rect");
    assert!((rect.area() - 8.0).abs() < 0.0001);
    assert!((rect.center.x - 2.0).abs() < 0.0001);
    assert!((rect.center.y - 1.0).abs() < 0.0001);

    let circle = enclosing_circle(&contour).expect("circle");
    assert!(circle.radius >= PointF { x: 2.0, y: 1.0 }.distance(PointF { x: 4.0, y: 2.0 }));
}

#[test]
fn quad_candidate_returns_ordered_generic_quad() {
    let contour = Contour {
        points: vec![
            PointI { x: 0, y: 0 },
            PointI { x: 3, y: 0 },
            PointI { x: 3, y: 2 },
            PointI { x: 0, y: 2 },
        ],
    };

    let candidate = quad_candidate(&contour).expect("quad");

    assert_eq!(candidate.area, 6.0);
    assert_eq!(candidate.perimeter, 10.0);
    assert_eq!(candidate.score, 1.0);
    assert_eq!(candidate.quad.center(), PointF { x: 1.5, y: 1.0 });
}

#[test]
fn douglas_peucker_quad_approximation_accepts_noisy_quadrilateral() {
    let contour = Contour {
        points: vec![
            PointI { x: 0, y: 0 },
            PointI { x: 2, y: 0 },
            PointI { x: 4, y: 0 },
            PointI { x: 4, y: 2 },
            PointI { x: 4, y: 4 },
            PointI { x: 2, y: 4 },
            PointI { x: 0, y: 4 },
            PointI { x: 0, y: 2 },
        ],
    };
    let mut scratch = DouglasPeuckerQuadScratch::default();

    let candidate = approximate_quad_douglas_peucker(
        &contour,
        DouglasPeuckerConfig {
            epsilon: 1.0,
            closed: true,
            epsilon_policy: Default::default(),
        },
        &mut scratch,
    )
    .expect("quad");

    assert_eq!(candidate.quad.corners[0], PointF { x: 0.0, y: 0.0 });
    assert_eq!(candidate.quad.corners.len(), 4);
    assert_eq!(candidate.area, 16.0);
}

#[test]
fn douglas_peucker_quad_approximation_rejects_non_quad_shapes() {
    let non_convex = Contour {
        points: vec![
            PointI { x: 0, y: 0 },
            PointI { x: 4, y: 0 },
            PointI { x: 2, y: 2 },
            PointI { x: 4, y: 4 },
            PointI { x: 0, y: 4 },
        ],
    };
    let triangle = Contour {
        points: vec![
            PointI { x: 0, y: 0 },
            PointI { x: 4, y: 0 },
            PointI { x: 2, y: 3 },
        ],
    };
    let mut scratch = DouglasPeuckerQuadScratch::default();
    let config = DouglasPeuckerConfig {
        epsilon: 1.0,
        closed: true,
        epsilon_policy: Default::default(),
    };

    assert!(approximate_quad_douglas_peucker(&non_convex, config, &mut scratch).is_none());
    assert!(approximate_quad_douglas_peucker(&triangle, config, &mut scratch).is_none());
}

#[test]
fn douglas_peucker_perimeter_fraction_matches_opencv_approx_poly_dp_cases() {
    crate::accel::conform_scalar(&["eidos.contour.approximate_douglas_peucker"], || {
        let cases: &[(&str, &[PointI], &[PointI])] = &[
            (
                "exact rectangle",
                &[
                    PointI { x: 0, y: 0 },
                    PointI { x: 10, y: 0 },
                    PointI { x: 10, y: 8 },
                    PointI { x: 0, y: 8 },
                ],
                &[
                    PointI { x: 0, y: 0 },
                    PointI { x: 10, y: 0 },
                    PointI { x: 10, y: 8 },
                    PointI { x: 0, y: 8 },
                ],
            ),
            (
                "rotated quad",
                &[
                    PointI { x: 5, y: 0 },
                    PointI { x: 12, y: 4 },
                    PointI { x: 8, y: 12 },
                    PointI { x: 0, y: 8 },
                ],
                &[
                    PointI { x: 5, y: 0 },
                    PointI { x: 12, y: 4 },
                    PointI { x: 8, y: 12 },
                    PointI { x: 0, y: 8 },
                ],
            ),
            (
                "noisy quad",
                &[
                    PointI { x: 0, y: 0 },
                    PointI { x: 3, y: 0 },
                    PointI { x: 6, y: 0 },
                    PointI { x: 10, y: 1 },
                    PointI { x: 10, y: 4 },
                    PointI { x: 10, y: 8 },
                    PointI { x: 6, y: 8 },
                    PointI { x: 3, y: 8 },
                    PointI { x: 0, y: 7 },
                    PointI { x: 0, y: 3 },
                ],
                &[
                    PointI { x: 0, y: 0 },
                    PointI { x: 10, y: 1 },
                    PointI { x: 10, y: 8 },
                    PointI { x: 0, y: 7 },
                ],
            ),
            (
                "zigzag edge",
                &[
                    PointI { x: 0, y: 0 },
                    PointI { x: 2, y: 1 },
                    PointI { x: 4, y: 0 },
                    PointI { x: 6, y: 1 },
                    PointI { x: 8, y: 0 },
                    PointI { x: 10, y: 0 },
                    PointI { x: 10, y: 8 },
                    PointI { x: 0, y: 8 },
                ],
                &[
                    PointI { x: 0, y: 0 },
                    PointI { x: 10, y: 0 },
                    PointI { x: 10, y: 8 },
                    PointI { x: 0, y: 8 },
                ],
            ),
            (
                "concave",
                &[
                    PointI { x: 0, y: 0 },
                    PointI { x: 10, y: 0 },
                    PointI { x: 6, y: 4 },
                    PointI { x: 10, y: 8 },
                    PointI { x: 0, y: 8 },
                ],
                &[
                    PointI { x: 0, y: 0 },
                    PointI { x: 10, y: 0 },
                    PointI { x: 6, y: 4 },
                    PointI { x: 10, y: 8 },
                    PointI { x: 0, y: 8 },
                ],
            ),
            (
                "tiny",
                &[
                    PointI { x: 0, y: 0 },
                    PointI { x: 1, y: 0 },
                    PointI { x: 1, y: 1 },
                    PointI { x: 0, y: 1 },
                ],
                &[PointI { x: 0, y: 0 }, PointI { x: 1, y: 1 }],
            ),
        ];
        let config = DouglasPeuckerConfig {
            epsilon: 0.0,
            closed: true,
            epsilon_policy: DouglasPeuckerEpsilonPolicy::PerimeterFraction {
                fraction: 0.05,
                min: 1.0,
            },
        };
        let mut output = Vec::new();

        for (name, input, expected) in cases {
            approximate_contour_douglas_peucker_into(input, config, &mut output);
            assert_eq!(&output, expected, "{name}");
        }
    });
}

#[test]
fn contour_quad_extractor_reports_accepts_and_rejects() {
    let contours = Contours {
        items: vec![
            Contour {
                points: vec![
                    PointI { x: 0, y: 0 },
                    PointI { x: 3, y: 0 },
                    PointI { x: 3, y: 3 },
                    PointI { x: 0, y: 3 },
                ],
            },
            Contour {
                points: vec![PointI { x: 10, y: 10 }, PointI { x: 11, y: 10 }],
            },
            Contour {
                points: vec![
                    PointI { x: 20, y: 20 },
                    PointI { x: 22, y: 20 },
                    PointI { x: 24, y: 20 },
                    PointI { x: 24, y: 22 },
                    PointI { x: 24, y: 24 },
                    PointI { x: 20, y: 24 },
                ],
            },
        ],
    };
    let mut extractor = ContourQuadExtractor::new(ContourQuadExtractionConfig {
        min_width: 3,
        min_height: 3,
        min_points: 4,
        douglas_peucker: Some(DouglasPeuckerConfig {
            epsilon: 1.0,
            closed: true,
            epsilon_policy: Default::default(),
        }),
        hull_fallback_min_side: 0,
    });

    let (candidates, report) = extractor.apply(&contours);

    assert_eq!(report.contour_count, 3);
    assert_eq!(report.accepted_count, 2);
    assert_eq!(report.rejected_count, 1);
    assert_eq!(report.below_min_points_count, 1);
    assert_eq!(report.below_min_bounds_count, 0);
    assert_eq!(report.approximation_not_four_count, 0);
    assert_eq!(report.non_convex_count, 0);
    assert_eq!(report.degenerate_area_count, 0);
    assert_eq!(candidates.items.len(), 2);
}

#[test]
fn quad_extraction_can_consume_precomputed_measurements() {
    let contours = Contours {
        items: vec![Contour {
            points: vec![
                PointI { x: 0, y: 0 },
                PointI { x: 4, y: 0 },
                PointI { x: 4, y: 4 },
                PointI { x: 0, y: 4 },
            ],
        }],
    };
    let measurements = ContourMeasurements {
        items: vec![ContourMeasurement {
            bounds: RectI {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
            },
            point_count: 4,
        }],
    };
    let mut extractor = ContourQuadExtractor::new(ContourQuadExtractionConfig {
        min_width: 3,
        min_height: 3,
        min_points: 4,
        douglas_peucker: None,
        hull_fallback_min_side: 0,
    });

    let (candidates, report) = extractor
        .apply_with_measurements(&contours, &measurements)
        .expect("precomputed measurements");

    assert!(candidates.items.is_empty());
    assert_eq!(report.below_min_bounds_count, 1);
    assert_eq!(report.rejected_count, 1);
}

#[test]
fn quad_extraction_rejects_misaligned_precomputed_measurements() {
    let contours = Contours {
        items: vec![Contour {
            points: vec![PointI { x: 0, y: 0 }],
        }],
    };
    let measurements = ContourMeasurements::default();
    let mut extractor = ContourQuadExtractor::new(ContourQuadExtractionConfig::default());

    let err = extractor
        .apply_with_measurements(&contours, &measurements)
        .expect_err("misaligned measurements");

    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
}

#[test]
fn polygon_convexity_accepts_rotated_quad_and_rejects_concave_points() {
    let rotated = [
        PointI { x: 2, y: 0 },
        PointI { x: 4, y: 2 },
        PointI { x: 2, y: 4 },
        PointI { x: 0, y: 2 },
    ];
    let concave = [
        PointI { x: 0, y: 0 },
        PointI { x: 4, y: 0 },
        PointI { x: 2, y: 1 },
        PointI { x: 4, y: 4 },
        PointI { x: 0, y: 4 },
    ];

    assert!(polygon_is_convex(&rotated));
    assert!(!polygon_is_convex(&concave));
}

#[test]
fn contour_moments_report_spatial_and_hu_values() {
    let contour = Contour {
        points: vec![
            PointI { x: 0, y: 0 },
            PointI { x: 2, y: 0 },
            PointI { x: 0, y: 2 },
            PointI { x: 2, y: 2 },
        ],
    };

    let moments = contour_spatial_moments(&contour);
    assert_eq!(moments.m00, 4.0);
    assert_eq!(moments.m10, 4.0);
    assert_eq!(moments.m01, 4.0);

    let hu = contour_hu_moments(&contour);
    assert!(hu.values[0] > 0.0);
    assert!(hu.values.iter().all(|value| value.is_finite()));
}

#[test]
fn contour_hierarchy_audit_reports_suzuki_abe_style_contract() {
    let contours = Contours {
        items: vec![Contour::default(), Contour::default()],
    };
    let hierarchy = [
        ContourHierarchyEntry {
            parent: None,
            first_child: Some(1),
            next_sibling: None,
            is_hole: false,
        },
        ContourHierarchyEntry {
            parent: Some(0),
            first_child: None,
            next_sibling: None,
            is_hole: true,
        },
    ];

    let audit = audit_contour_hierarchy(&contours, &hierarchy);

    assert_eq!(audit.contour_count, 2);
    assert_eq!(audit.external_count, 1);
    assert_eq!(audit.hole_count, 1);
    assert!(audit.valid_suzuki_abe_style_hierarchy);
}

#[test]
fn contour_shape_matching_uses_hu_moment_distances() {
    let left = Contour {
        points: vec![
            PointI { x: 0, y: 0 },
            PointI { x: 4, y: 0 },
            PointI { x: 4, y: 2 },
            PointI { x: 0, y: 2 },
        ],
    };
    let same = Contour {
        points: left.points.clone(),
    };
    let different = Contour {
        points: vec![
            PointI { x: 0, y: 0 },
            PointI { x: 5, y: 0 },
            PointI { x: 0, y: 5 },
        ],
    };

    let same_score = match_contour_shapes(&left, &same, ShapeMatchMetric::HuI2);
    let different_score = match_contour_shapes(&left, &different, ShapeMatchMetric::HuI2);

    assert_eq!(same_score.score, 0.0);
    assert!(different_score.score > same_score.score);
    assert_eq!(same_score.metric, ShapeMatchMetric::HuI2);
}

#[test]
fn contour_shape_metrics_cover_compactness_and_axes() {
    let contour = Contour {
        points: vec![
            PointI { x: 0, y: 0 },
            PointI { x: 4, y: 0 },
            PointI { x: 4, y: 2 },
            PointI { x: 0, y: 2 },
        ],
    };

    let metrics = contour_shape_metrics(&contour);

    assert!(metrics.circularity > 0.0);
    assert_eq!(metrics.solidity, 1.0);
    assert_eq!(metrics.extent, 8.0 / 15.0);
    assert!(metrics.major_axis >= 4.0);
    assert!(metrics.minor_axis >= 2.0);
    assert!(metrics.aspect_ratio >= 2.0);
    assert!(metrics.eccentricity > 0.0);
}

#[test]
fn ranking_top_n_and_custom_metric_select_expected_contours() {
    let contours = Contours {
        items: vec![
            Contour {
                points: vec![
                    PointI { x: 0, y: 0 },
                    PointI { x: 1, y: 0 },
                    PointI { x: 1, y: 1 },
                    PointI { x: 0, y: 1 },
                ],
            },
            Contour {
                points: vec![
                    PointI { x: 0, y: 0 },
                    PointI { x: 4, y: 0 },
                    PointI { x: 4, y: 3 },
                    PointI { x: 0, y: 3 },
                ],
            },
            Contour {
                points: vec![PointI { x: 0, y: 0 }, PointI { x: 10, y: 0 }],
            },
        ],
    };

    assert_eq!(
        select_top_n(&contours, LargestContourMetric::Area, 2).indices,
        vec![1, 0]
    );
    let mut reusable_rankings = ContourRankings {
        indices: Vec::with_capacity(8),
    };
    select_top_n_into(
        &contours,
        LargestContourMetric::Area,
        2,
        &mut reusable_rankings,
    );
    assert_eq!(reusable_rankings.indices, vec![1, 0]);
    assert!(reusable_rankings.indices.capacity() >= 8);
    assert_eq!(
        select_top_n_by(&contours, 1, |contour| contour.points.len() as f32).indices,
        vec![0]
    );
    select_top_n_by_into(
        &contours,
        1,
        |contour: &Contour| contour.points.len() as f32,
        &mut reusable_rankings,
    );
    assert_eq!(reusable_rankings.indices, vec![0]);
    assert!(reusable_rankings.indices.capacity() >= 8);

    let mut ranker = ContourRanker::new(ContourRankConfig {
        metric: LargestContourMetric::BoundsArea,
        order: ContourSortOrder::Ascending,
        limit: Some(1),
    });
    assert_eq!(ranker.apply(&contours).indices, vec![0]);
}

#[test]
fn quad_extraction_reports_rejection_reason_and_accepts_candidates() {
    let line = Contour {
        points: vec![PointI { x: 0, y: 0 }, PointI { x: 1, y: 0 }],
    };
    assert_eq!(
        extract_quad_candidate(
            &line,
            QuadExtractionConfig {
                min_area: 1.0,
                min_score: 0.0,
            },
        )
        .rejection,
        Some(QuadRejectionReason::NotFourHullPoints)
    );

    let rectangle = Contour {
        points: vec![
            PointI { x: 0, y: 0 },
            PointI { x: 3, y: 0 },
            PointI { x: 3, y: 2 },
            PointI { x: 0, y: 2 },
        ],
    };
    let accepted = extract_quad_candidate(
        &rectangle,
        QuadExtractionConfig {
            min_area: 5.0,
            min_score: 0.9,
        },
    );
    assert!(accepted.candidate.is_some());
    assert_eq!(accepted.rejection, None);
}

#[test]
fn rotated_rect_intersection_and_policy_boundaries_are_explicit() {
    let a = RotatedRect::new(
        PointF { x: 0.0, y: 0.0 },
        SizeF {
            width: 4.0,
            height: 2.0,
        },
        30.0,
    );
    let b = RotatedRect::new(
        PointF { x: 1.0, y: 0.0 },
        SizeF {
            width: 2.0,
            height: 2.0,
        },
        -15.0,
    );
    let c = RotatedRect::new(
        PointF { x: 20.0, y: 20.0 },
        SizeF {
            width: 1.0,
            height: 1.0,
        },
        0.0,
    );

    assert!(rotated_rects_intersect(a, b));
    assert!(!rotated_rects_intersect(a, c));
    assert_eq!(
        minimum_enclosing_triangle_policy(),
        MinimumEnclosingTrianglePolicy::Deferred
    );
    assert_eq!(
        subpixel_refinement_policy(),
        SubpixelRefinementPolicy::HookOnly
    );
}

#[test]
fn hull_fallback_recovers_a_quad_with_a_notched_side() {
    // A 40x40 square outline whose top side dips into a deep notch (where
    // clutter cut into the outline): plain Douglas-Peucker keeps the notch
    // vertices, the hull fallback keeps the four corners in the contour's
    // winding.
    let mut points = Vec::new();
    for x in 0..40 {
        let dip = (12 - (x - 20i32).abs()).max(0);
        points.push(PointI { x, y: dip });
    }
    for y in 0..40 {
        points.push(PointI { x: 40, y });
    }
    for x in (1..=40).rev() {
        points.push(PointI { x, y: 40 });
    }
    for y in (1..=40).rev() {
        points.push(PointI { x: 0, y });
    }
    let contours = Contours {
        items: vec![Contour { points }],
    };
    let config = |hull_fallback_min_side| ContourQuadExtractionConfig {
        min_width: 4,
        min_height: 4,
        min_points: 4,
        douglas_peucker: Some(DouglasPeuckerConfig {
            epsilon: 0.0,
            closed: true,
            epsilon_policy: DouglasPeuckerEpsilonPolicy::PerimeterFraction {
                fraction: 0.05,
                min: 1.0,
            },
        }),
        hull_fallback_min_side,
    };
    let mut plain = ContourQuadExtractor::new(config(0));
    assert!(plain.apply(&contours).0.items.is_empty());
    // Too small for the fallback: still nothing.
    let mut large_only = ContourQuadExtractor::new(config(100));
    assert!(large_only.apply(&contours).0.items.is_empty());
    let mut fallback = ContourQuadExtractor::new(config(16));
    let (candidates, report) = fallback.apply(&contours);
    assert_eq!(report.accepted_count, 1);
    let corners = candidates.items[0].quad.corners;
    let area2: f32 = (0..4)
        .map(|i| {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            a.x * b.y - b.x * a.y
        })
        .sum();
    let contour_area2: i64 = {
        let p = &contours.items[0].points;
        (0..p.len())
            .map(|i| {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                i64::from(a.x) * i64::from(b.y) - i64::from(b.x) * i64::from(a.y)
            })
            .sum()
    };
    assert_eq!(
        area2 > 0.0,
        contour_area2 > 0,
        "winding follows the contour"
    );
    for corner in corners {
        let near = |v: f32, a: f32| (v - a).abs() <= 1.0;
        assert!(
            (near(corner.x, 0.0) || near(corner.x, 40.0))
                && (near(corner.y, 0.0) || near(corner.y, 40.0)),
            "{corners:?}"
        );
    }
}

/// A 15x15 px square outline whose top side dips `depth` px over
/// `half_width` px either side of its middle.
fn small_dipped_square(depth: i32, half_width: i32) -> Contours {
    let mut points = Vec::new();
    for x in 0..14 {
        let dip = (depth * (half_width - (x - 7i32).abs())).max(0) / half_width;
        points.push(PointI { x, y: dip });
    }
    for y in 0..14 {
        points.push(PointI { x: 14, y });
    }
    for x in (1..=14).rev() {
        points.push(PointI { x, y: 14 });
    }
    for y in (1..=14).rev() {
        points.push(PointI { x: 0, y });
    }
    Contours {
        items: vec![Contour { points }],
    }
}

#[test]
fn hull_fallback_keeps_a_small_marker_and_turns_away_a_small_blob() {
    let douglas_peucker = DouglasPeuckerConfig {
        epsilon: 0.0,
        closed: true,
        epsilon_policy: DouglasPeuckerEpsilonPolicy::PerimeterFraction {
            fraction: 0.05,
            min: 1.0,
        },
    };
    let config = |hull_fallback_min_side| ContourQuadExtractionConfig {
        min_width: 4,
        min_height: 4,
        min_points: 4,
        douglas_peucker: Some(douglas_peucker),
        hull_fallback_min_side,
    };
    // A small marker whose outline is bent 4 px on one side (blur, a
    // pixel-scale step): Douglas-Peucker keeps five to seven vertices.
    let marker = small_dipped_square(4, 4);
    let mut vertices = Vec::new();
    approximate_contour_douglas_peucker_into(
        &marker.items[0].points,
        douglas_peucker,
        &mut vertices,
    );
    assert!((5..=7).contains(&vertices.len()), "{vertices:?}");
    // From 16 px on only: no quad at 15 px.
    let mut large_only = ContourQuadExtractor::new(config(16));
    assert!(large_only.apply(&marker).0.items.is_empty());
    // From 12 px: the four corners, the contour filling over 88% of them.
    let mut fallback = ContourQuadExtractor::new(config(12));
    let (candidates, report) = fallback.apply(&marker);
    assert_eq!(report.accepted_count, 1);
    for corner in candidates.items[0].quad.corners {
        let near = |v: f32, a: f32| (v - a).abs() <= 1.0;
        assert!(
            (near(corner.x, 0.0) || near(corner.x, 14.0))
                && (near(corner.y, 0.0) || near(corner.y, 14.0)),
            "{:?}",
            candidates.items[0].quad.corners
        );
    }
    // A blob of the same size cut 9 px deep fills about 72% of its hull
    // quad: turned away below 16 px, kept from 16 px on.
    let blob = small_dipped_square(9, 6);
    assert!(fallback.apply(&blob).0.items.is_empty());
    let mut any_size = ContourQuadExtractor::new(config(12));
    let scaled = Contours {
        items: vec![Contour {
            points: blob.items[0]
                .points
                .iter()
                .map(|p| PointI {
                    x: p.x * 2,
                    y: p.y * 2,
                })
                .collect(),
        }],
    };
    assert_eq!(any_size.apply(&scaled).1.accepted_count, 1);
}
