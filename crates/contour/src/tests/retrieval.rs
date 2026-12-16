use super::opencv_reference::{ELLIPSE_CASES, FIND_CASES, LINE_CASES, POLYGON, POLYGON_TESTS};
use super::*;
use eidos_core::{FrameLeaseCompat as _, MaskFrame};
use eidos_test_fixtures::{FixtureSize, FrameFixture};

fn mask_from_rows(rows: &[&str]) -> MaskFrame {
    let width = rows[0].len();
    let mut mask = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: rows.len() as u32,
    })
    .stride_padding(3)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, byte) in rows[y].bytes().enumerate() {
                row.data()[x] = if byte == b'#' { 255 } else { 0 };
            }
        });
    mask
}

fn points(pairs: &[(i32, i32)]) -> Vec<PointI> {
    pairs.iter().map(|&(x, y)| PointI { x, y }).collect()
}

#[test]
fn find_contours_matches_opencv_for_every_mode_and_approximation() {
    for case in FIND_CASES {
        let mask = mask_from_rows(case.mask);
        for run in case.runs {
            let label = format!("{} {:?} {:?}", case.name, run.mode, run.approximation);
            let (contours, hierarchy) =
                find_contours(&mask, run.mode, run.approximation).expect("contours");
            let got: Vec<Vec<PointI>> = contours.items.into_iter().map(|c| c.points).collect();
            let expected: Vec<Vec<PointI>> = run.contours.iter().map(|c| points(c)).collect();
            assert_eq!(got.len(), expected.len(), "{label}: contour count");
            for (index, (got, expected)) in got.iter().zip(&expected).enumerate() {
                assert_eq!(got, expected, "{label}: contour {index}");
            }
            assert_eq!(hierarchy, run.hierarchy, "{label}: hierarchy");
        }
    }
}

#[test]
fn retriever_reuses_buffers_across_masks_and_modes_stay_consistent() {
    let mut retriever =
        ContourRetriever::new(ContourRetrievalMode::Tree, ContourApproximationMode::Tc89L1);
    for _ in 0..2 {
        for case in FIND_CASES {
            let mask = mask_from_rows(case.mask);
            let run = case
                .runs
                .iter()
                .find(|run| {
                    run.mode == ContourRetrievalMode::Tree
                        && run.approximation == ContourApproximationMode::Tc89L1
                })
                .expect("tree tc89 run");
            let (contours, hierarchy) = retriever.apply(&mask).expect("contours");
            assert_eq!(contours.items.len(), run.contours.len(), "{}", case.name);
            assert_eq!(hierarchy, run.hierarchy, "{}", case.name);
        }
    }
}

#[test]
fn hand_checked_tree_of_ring_in_ring() {
    // Outer ring A with a hole holding ring B, whose hole holds the dot C.
    let mask = mask_from_rows(&[
        "...........",
        ".#########.",
        ".#.......#.",
        ".#.#####.#.",
        ".#.#...#.#.",
        ".#.#.#.#.#.",
        ".#.#...#.#.",
        ".#.#####.#.",
        ".#.......#.",
        ".#########.",
        "...........",
    ]);
    let (contours, tree) = find_contours(
        &mask,
        ContourRetrievalMode::Tree,
        ContourApproximationMode::ChainApproxSimple,
    )
    .expect("tree");
    // A, A's hole, B, B's hole, C: one chain, depth first.
    assert_eq!(
        tree,
        vec![
            [-1, -1, 1, -1],
            [-1, -1, 2, 0],
            [-1, -1, 3, 1],
            [-1, -1, 4, 2],
            [-1, -1, -1, 3],
        ]
    );
    assert_eq!(
        contours.items[0].points,
        points(&[(1, 1), (1, 9), (9, 9), (9, 1)])
    );
    assert_eq!(contours.items[4].points, points(&[(5, 5)]));

    let (_, ccomp) = find_contours(
        &mask,
        ContourRetrievalMode::Ccomp,
        ContourApproximationMode::ChainApproxSimple,
    )
    .expect("ccomp");
    // Outers newest first (C, B, A), each followed by its hole.
    assert_eq!(
        ccomp,
        vec![
            [1, -1, -1, -1],
            [3, 0, 2, -1],
            [-1, -1, -1, 1],
            [-1, 1, 4, -1],
            [-1, -1, -1, 3],
        ]
    );

    let (external, links) = find_contours(
        &mask,
        ContourRetrievalMode::External,
        ContourApproximationMode::None,
    )
    .expect("external");
    assert_eq!(external.items.len(), 1);
    assert_eq!(links, vec![[-1, -1, -1, -1]]);

    let (list, links) = find_contours(
        &mask,
        ContourRetrievalMode::List,
        ContourApproximationMode::None,
    )
    .expect("list");
    assert_eq!(list.items.len(), 5);
    assert_eq!(links[0], [1, -1, -1, -1]);
    assert_eq!(links[4], [-1, 3, -1, -1]);
}

#[test]
fn empty_mask_has_no_contours() {
    let mask = mask_from_rows(&["....", "...."]);
    let (contours, hierarchy) = find_contours(
        &mask,
        ContourRetrievalMode::Tree,
        ContourApproximationMode::Tc89Kcos,
    )
    .expect("contours");
    assert!(contours.items.is_empty());
    assert!(hierarchy.is_empty());
}

#[test]
fn teh_chin_keeps_points_that_do_not_form_a_chain() {
    let gappy = points(&[(0, 0), (5, 0), (5, 5)]);
    let mut output = Vec::new();
    let mut scratch = TehChinScratch::default();
    assert!(!approximate_contour_teh_chin_into(
        &gappy,
        TehChinCurvature::L1,
        &mut output,
        &mut scratch
    ));
    assert_eq!(output, gappy);
    let single = points(&[(3, 4)]);
    assert!(approximate_contour_teh_chin_into(
        &single,
        TehChinCurvature::KCosine,
        &mut output,
        &mut scratch
    ));
    assert_eq!(output, single);
}

#[test]
fn contour_finder_applies_teh_chin_and_remeasures() {
    let mask = mask_from_rows(FIND_CASES[2].mask);
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        approximation: ContourApproximationMode::Tc89Kcos,
        ..ContourFinderConfig::default()
    });
    let (contours, measurements) = finder
        .apply_roi_with_measurements(ContourFinderRoiArgs {
            mask: &mask,
            roi: eidos_frame::FrameRoi {
                x: 0,
                y: 0,
                width: 40,
                height: 32,
            },
        })
        .expect("contours");
    assert_eq!(measurements.items.len(), contours.items.len());
    for (contour, measurement) in contours.items.iter().zip(&measurements.items) {
        assert_eq!(measurement.point_count, contour.points.len());
    }
}

#[test]
fn fit_ellipse_matches_opencv_fit_ellipse_direct() {
    for (index, (pairs, ((cx, cy), (width, height), angle))) in ELLIPSE_CASES.iter().enumerate() {
        let fit = fit_ellipse(&points(pairs)).expect("ellipse");
        let close = |a: f32, b: f32, tolerance: f32| (a - b).abs() <= tolerance * b.abs().max(1.0);
        assert!(close(fit.center.x, *cx, 1e-4), "{index}: {fit:?}");
        assert!(close(fit.center.y, *cy, 1e-4), "{index}: {fit:?}");
        assert!(close(fit.size.width, *width, 1e-4), "{index}: {fit:?}");
        assert!(close(fit.size.height, *height, 1e-4), "{index}: {fit:?}");
        // Near-circles leave the angle loosely defined.
        let angle_tolerance = if height / width < 1.1 { 0.5 } else { 0.01 };
        let mut delta = (fit.angle_degrees - angle).abs();
        delta = delta.min(180.0 - delta);
        assert!(delta <= angle_tolerance, "{index}: {fit:?} vs {angle}");
    }
}

#[test]
fn fit_ellipse_rejects_too_few_or_collinear_points() {
    assert!(fit_ellipse(&points(&[(0, 0), (1, 1), (2, 0), (1, -1)])).is_none());
    assert!(fit_ellipse(&points(&[(0, 0), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5)])).is_none());
}

#[test]
fn fit_ellipse_hand_checked_axis_aligned() {
    // x²/100 + y²/25 = 1 around (10, 20): major 20 along x, minor 10 along
    // y, so the width axis points down (90°).
    let on_ellipse: Vec<PointI> = [(10, 0), (8, 3), (6, 4), (0, 5), (-6, 4), (-8, 3), (-10, 0)]
        .into_iter()
        .flat_map(|(x, y)| [(x, y), (x, -y)])
        .map(|(x, y)| PointI {
            x: x + 10,
            y: y + 20,
        })
        .collect();
    let fit = fit_ellipse(&on_ellipse).expect("ellipse");
    assert!((fit.center.x - 10.0).abs() < 1e-4, "{fit:?}");
    assert!((fit.center.y - 20.0).abs() < 1e-4, "{fit:?}");
    assert!((fit.size.width - 10.0).abs() < 1e-3, "{fit:?}");
    assert!((fit.size.height - 20.0).abs() < 1e-3, "{fit:?}");
    assert!((fit.angle_degrees - 90.0).abs() < 1e-3, "{fit:?}");
}

#[test]
fn point_polygon_test_matches_opencv() {
    let polygon = points(POLYGON);
    for &((x, y), side, distance) in POLYGON_TESTS {
        let point = PointF { x, y };
        assert_eq!(
            point_polygon_test(&polygon, point, false),
            side,
            "({x}, {y})"
        );
        let got = point_polygon_test(&polygon, point, true);
        assert!(
            (got - distance).abs() < 1e-6,
            "({x}, {y}): {got} vs {distance}"
        );
    }
    assert_eq!(
        point_polygon_test(&[], PointF { x: 0.0, y: 0.0 }, false),
        -1.0
    );
    assert_eq!(
        point_polygon_test(&[], PointF { x: 0.0, y: 0.0 }, true),
        -f64::MAX
    );
}

#[test]
fn fit_line_matches_opencv_l2() {
    for (pairs, (vx, vy, x0, y0)) in LINE_CASES {
        let line = fit_line(&Contour {
            points: points(pairs),
        })
        .expect("line");
        // A line's direction is defined up to sign.
        let sign = if line.dir.x * vx + line.dir.y * vy < 0.0 {
            -1.0
        } else {
            1.0
        };
        assert!((sign * line.dir.x - vx).abs() < 1e-5, "{line:?}");
        assert!((sign * line.dir.y - vy).abs() < 1e-5, "{line:?}");
        assert!((line.point.x - x0).abs() < 1e-4, "{line:?}");
        assert!((line.point.y - y0).abs() < 1e-4, "{line:?}");
    }
    assert!(
        fit_line(&Contour {
            points: points(&[(1, 1)])
        })
        .is_none()
    );
}
