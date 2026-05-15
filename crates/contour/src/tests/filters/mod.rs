use super::*;

#[test]
fn contour_measurement_handles_empty_contour() {
    let contours = Contours {
        items: vec![Contour { points: Vec::new() }],
    };

    let measurements = ContourMeasurer::new().apply(&contours).clone();

    assert_eq!(
        measurements.items[0],
        ContourMeasurement {
            bounds: RectI {
                x: 0,
                y: 0,
                width: 0,
                height: 0,
            },
            point_count: 0,
        }
    );
}

#[test]
fn contour_filter_mutates_owned_contours_in_place() {
    let mut contours = Contours {
        items: vec![
            Contour {
                points: vec![PointI { x: 0, y: 0 }],
            },
            Contour {
                points: vec![
                    PointI { x: 2, y: 2 },
                    PointI { x: 3, y: 2 },
                    PointI { x: 2, y: 3 },
                ],
            },
        ],
    };

    ContourFilter::new(ContourFilterConfig {
        min_points: Some(2),
        max_points: None,
        min_width: Some(2),
        min_height: Some(2),
        ..ContourFilterConfig::default()
    })
    .apply(&mut contours);

    assert_eq!(contours.items.len(), 1);
    assert_eq!(contours.items[0].points.len(), 3);
}

#[test]
fn largest_contour_selects_by_metric() {
    let contours = Contours {
        items: vec![
            Contour {
                points: vec![
                    PointI { x: 0, y: 0 },
                    PointI { x: 1, y: 0 },
                    PointI { x: 2, y: 0 },
                ],
            },
            Contour {
                points: vec![PointI { x: 10, y: 10 }, PointI { x: 12, y: 12 }],
            },
        ],
    };

    let by_points = LargestContour::new(LargestContourMetric::PointCount)
        .apply(&contours)
        .expect("largest");
    assert_eq!(by_points.points.len(), 3);

    let by_bounds = LargestContour::new(LargestContourMetric::BoundsArea)
        .apply(&contours)
        .expect("largest");
    assert_eq!(by_bounds.points.len(), 2);
}

#[test]
fn empty_contour_sets_keep_filter_rank_and_largest_selection_well_defined() {
    let mut empty = Contours::default();
    ContourFilter::new(ContourFilterConfig {
        min_points: Some(1),
        ..ContourFilterConfig::default()
    })
    .apply(&mut empty);
    assert!(empty.items.is_empty());

    assert!(
        LargestContour::new(LargestContourMetric::PointCount)
            .apply(&empty)
            .is_none()
    );
    assert!(
        select_top_n(&empty, LargestContourMetric::PointCount, 4)
            .indices
            .is_empty()
    );

    let mut reusable = ContourRankings {
        indices: Vec::with_capacity(8),
    };
    select_top_n_into(&empty, LargestContourMetric::BoundsArea, 4, &mut reusable);
    assert!(reusable.indices.is_empty());
    assert!(reusable.indices.capacity() >= 8);
}

#[test]
fn simplifier_preserves_endpoints_and_respects_epsilon() {
    let mut contours = Contours {
        items: vec![Contour {
            points: vec![
                PointI { x: 0, y: 0 },
                PointI { x: 1, y: 0 },
                PointI { x: 2, y: 0 },
                PointI { x: 3, y: 0 },
            ],
        }],
    };

    ContourSimplifier::new(SimplifyConfig {
        epsilon: 0.1,
        closed: false,
        ..SimplifyConfig::default()
    })
    .apply(&mut contours);

    assert_eq!(
        contours.items[0].points,
        vec![PointI { x: 0, y: 0 }, PointI { x: 3, y: 0 }]
    );
}

#[test]
fn douglas_peucker_simplifier_matches_expected_polyline_vertices() {
    let mut contours = Contours {
        items: vec![Contour {
            points: vec![
                PointI { x: 0, y: 0 },
                PointI { x: 1, y: 0 },
                PointI { x: 2, y: 3 },
                PointI { x: 3, y: 0 },
                PointI { x: 4, y: 0 },
                PointI { x: 5, y: 2 },
                PointI { x: 6, y: 0 },
            ],
        }],
    };

    ContourSimplifier::new(SimplifyConfig {
        epsilon: 1.0,
        closed: false,
        mode: SimplifyMode::DouglasPeucker,
    })
    .apply(&mut contours);

    assert_eq!(
        contours.items[0].points,
        vec![
            PointI { x: 0, y: 0 },
            PointI { x: 2, y: 3 },
            PointI { x: 3, y: 0 },
            PointI { x: 5, y: 2 },
            PointI { x: 6, y: 0 },
        ]
    );
}

#[test]
fn simplifier_none_mode_leaves_contours_unchanged() {
    let original = Contour {
        points: vec![
            PointI { x: 0, y: 0 },
            PointI { x: 1, y: 0 },
            PointI { x: 2, y: 0 },
            PointI { x: 3, y: 0 },
        ],
    };
    let mut contours = Contours {
        items: vec![original.clone()],
    };

    ContourSimplifier::new(SimplifyConfig {
        epsilon: 10.0,
        closed: false,
        mode: SimplifyMode::None,
    })
    .apply(&mut contours);

    assert_eq!(contours.items[0], original);
}
