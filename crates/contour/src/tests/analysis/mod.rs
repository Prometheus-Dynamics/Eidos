use super::*;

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

fn contour_analysis_oracle(points: &[PointI]) -> ContourAnalysis {
    let bounds = if points.is_empty() {
        RectI {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        }
    } else {
        let min_x = points.iter().map(|point| point.x).min().expect("min x");
        let min_y = points.iter().map(|point| point.y).min().expect("min y");
        let max_x = points.iter().map(|point| point.x).max().expect("max x");
        let max_y = points.iter().map(|point| point.y).max().expect("max y");
        RectI {
            x: min_x,
            y: min_y,
            width: (max_x - min_x + 1) as u32,
            height: (max_y - min_y + 1) as u32,
        }
    };
    ContourAnalysis {
        bounds,
        point_count: points.len(),
        area: shoelace_area_oracle(points),
        perimeter: closed_perimeter_oracle(points),
        shape: match points.len() {
            0 => PolygonShape::Empty,
            3 => PolygonShape::Triangle,
            4 => PolygonShape::Quadrilateral,
            5 => PolygonShape::Pentagon,
            6 => PolygonShape::Hexagon,
            _ => PolygonShape::Polygon,
        },
    }
}

fn shoelace_area_oracle(points: &[PointI]) -> f32 {
    if points.len() < 3 {
        return 0.0;
    }
    let mut sum = 0i64;
    for index in 0..points.len() {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        sum += i64::from(a.x) * i64::from(b.y) - i64::from(b.x) * i64::from(a.y);
    }
    sum.unsigned_abs() as f32 * 0.5
}

fn closed_perimeter_oracle(points: &[PointI]) -> f32 {
    if points.len() < 2 {
        return 0.0;
    }
    let mut sum = 0.0;
    for index in 0..points.len() {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        let dx = (a.x - b.x) as f32;
        let dy = (a.y - b.y) as f32;
        sum += (dx * dx + dy * dy).sqrt();
    }
    sum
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
