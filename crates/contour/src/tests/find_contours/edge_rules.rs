use super::*;
use eidos_core::FrameLeaseCompat as _;

fn mask_from_rows(rows: &[&str]) -> eidos_core::MaskFrame {
    let mut mask = FrameFixture::new(FixtureSize {
        width: rows[0].len() as u32,
        height: rows.len() as u32,
    })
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

fn ccomp(external_only: bool) -> ContourFinderConfig {
    ContourFinderConfig {
        external_only,
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourFinderConfig::default()
    }
}

fn trace(config: ContourFinderConfig, mask: &eidos_core::MaskFrame) -> Vec<Vec<PointI>> {
    let mut finder = ContourFinder::new(config);
    let contours = finder
        .apply(ContourFinderArgs { mask })
        .expect("contours")
        .clone();
    assert_eq!(finder.hierarchy().len(), contours.items.len());
    contours.items.into_iter().map(|c| c.points).collect()
}

/// A 6x6 block with a hole, lone pixels (two at the mask's corners), and (for the 16-bit route) a lattice of more
/// lone pixels than the 8-bit labels hold.
fn gate_mask(lattice: bool) -> eidos_core::MaskFrame {
    let (w, h) = if lattice { (48, 48) } else { (12, 10) };
    let mut rows = vec![vec![b'.'; w]; h];
    for row in rows.iter_mut().take(8).skip(2) {
        row[2..8].fill(b'#');
    }
    rows[4][4] = b'.';
    rows[1][10] = b'#';
    rows[h - 1][0] = b'#';
    rows[0][w - 1] = b'#';
    if lattice {
        for y in (12..48).step_by(3) {
            for x in (1..48).step_by(3) {
                rows[y][x] = b'#';
            }
        }
    }
    let rows: Vec<String> = rows
        .into_iter()
        .map(|r| String::from_utf8(r).unwrap())
        .collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    mask_from_rows(&rows)
}

/// The output gate applies only under `external_only`: a CCOMP call with
/// a hierarchy keeps every contour on the 8- and 16-bit label routes alike.
#[test]
fn ccomp_output_gate_applies_only_to_external_only_calls() {
    let gate = ContourOutputFilterConfig {
        min_width: 3,
        min_height: 3,
        min_points: 4,
    };
    for lattice in [false, true] {
        let mask = gate_mask(lattice);
        let open = trace(ccomp(false), &mask);
        let gated = trace(
            ContourFinderConfig {
                output_filter: Some(gate),
                ..ccomp(false)
            },
            &mask,
        );
        assert_eq!(gated, open, "hierarchy call, lattice {lattice}");

        let open = trace(ccomp(true), &mask);
        let gated = trace(
            ContourFinderConfig {
                output_filter: Some(gate),
                ..ccomp(true)
            },
            &mask,
        );
        let expected: Vec<Vec<PointI>> = open
            .into_iter()
            .filter(|points| gate.accepts(measure(points)))
            .collect();
        assert_eq!(gated, expected, "external-only call, lattice {lattice}");
        assert!(!gated.is_empty());
    }
}

/// Every label route adds an `i32::MIN` offset the same way: the point is
/// the mask coordinate saturating-added to the offset.
#[test]
fn ccomp_routes_add_a_minimum_roi_offset_alike() {
    let offset = PointI {
        x: i32::MIN,
        y: i32::MIN + 1,
    };
    for lattice in [false, true] {
        for external_only in [false, true] {
            let mask = gate_mask(lattice);
            let plain = trace(ccomp(external_only), &mask);
            let shifted = trace(
                ContourFinderConfig {
                    roi_offset: offset,
                    ..ccomp(external_only)
                },
                &mask,
            );
            let expected: Vec<Vec<PointI>> = plain
                .iter()
                .map(|points| {
                    points
                        .iter()
                        .map(|p| PointI {
                            x: p.x.saturating_add(offset.x),
                            y: p.y.saturating_add(offset.y),
                        })
                        .collect()
                })
                .collect();
            assert_eq!(
                shifted, expected,
                "lattice {lattice}, external_only {external_only}"
            );
        }
    }
}

/// An all-foreground mask traces like the same block inside a larger
/// mask: one-row and one-column frames go there and back, ChainApproxSimple
/// keeps the corners only, and the output gate applies.
#[test]
fn all_foreground_frames_trace_like_the_same_block_inside_a_mask() {
    let shapes: [(usize, usize); 6] = [(1, 1), (5, 1), (1, 4), (2, 2), (5, 3), (4, 6)];
    let algorithms = [
        ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
    ];
    for (w, h) in shapes {
        let full: Vec<String> = (0..h).map(|_| "#".repeat(w)).collect();
        let full: Vec<&str> = full.iter().map(String::as_str).collect();
        let padded: Vec<String> = (0..h).map(|_| format!("{}.", "#".repeat(w))).collect();
        let padded: Vec<&str> = padded.iter().map(String::as_str).collect();
        let (full, padded) = (mask_from_rows(&full), mask_from_rows(&padded));
        for algorithm in algorithms {
            for approximation in [
                ContourApproximationMode::None,
                ContourApproximationMode::ChainApproxSimple,
            ] {
                for external_only in [false, true] {
                    let config = ContourFinderConfig {
                        external_only,
                        algorithm,
                        approximation,
                        roi_offset: PointI { x: 3, y: -2 },
                        ..ContourFinderConfig::default()
                    };
                    let case = format!("{w}x{h} {algorithm:?} {approximation:?} {external_only}");
                    assert_eq!(trace(config, &full), trace(config, &padded), "{case}");
                    let gated = ContourFinderConfig {
                        output_filter: Some(ContourOutputFilterConfig {
                            min_width: w as u32 + 1,
                            min_height: 0,
                            min_points: 0,
                        }),
                        ..config
                    };
                    assert_eq!(trace(gated, &full), trace(gated, &padded), "gated {case}");
                }
            }
        }
    }
}

fn measure(points: &[PointI]) -> ContourMeasurement {
    let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for p in points {
        (x0, y0, x1, y1) = (x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y));
    }
    ContourMeasurement {
        bounds: RectI {
            x: x0,
            y: y0,
            width: (x1 - x0 + 1) as u32,
            height: (y1 - y0 + 1) as u32,
        },
        point_count: points.len(),
    }
}

/// External-only CCOMP returns exactly the outer borders of the hierarchy
/// call, in its order: a hole whose left pixel lies on a traced border is
/// still traced as a hole, never emitted as an outer border.
#[test]
fn external_only_returns_exactly_the_hierarchy_outer_borders() {
    let check = |mask: &eidos_core::MaskFrame, case: &str| {
        for approximation in [
            ContourApproximationMode::None,
            ContourApproximationMode::ChainApproxSimple,
        ] {
            let mut finder = ContourFinder::new(ContourFinderConfig {
                approximation,
                ..ccomp(false)
            });
            let contours = finder
                .apply(ContourFinderArgs { mask })
                .expect("contours")
                .clone();
            let outers: Vec<Vec<PointI>> = contours
                .items
                .into_iter()
                .zip(finder.hierarchy())
                .filter(|(_, entry)| !entry.is_hole)
                .map(|(contour, _)| contour.points)
                .collect();
            let external = trace(
                ContourFinderConfig {
                    approximation,
                    ..ccomp(true)
                },
                mask,
            );
            assert_eq!(external, outers, "{case} {approximation:?}");
        }
    };
    let ring = mask_from_rows(&[".##.", "#.##", ".##.", "...."]);
    check(&ring, "ring");
    assert_eq!(
        trace(ccomp(true), &ring),
        vec![vec![
            PointI { x: 1, y: 0 },
            PointI { x: 2, y: 0 },
            PointI { x: 3, y: 1 },
            PointI { x: 2, y: 2 },
            PointI { x: 1, y: 2 },
            PointI { x: 0, y: 1 },
        ]]
    );
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = |bound: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % bound
    };
    for case in 0..3000 {
        let w = 1 + next(24) as usize;
        let h = 1 + next(20) as usize;
        let density = 30 + next(50);
        let rows: Vec<String> = (0..h)
            .map(|_| {
                (0..w)
                    .map(|_| if next(100) < density { '#' } else { '.' })
                    .collect()
            })
            .collect();
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        check(&mask_from_rows(&rows), &format!("case {case} {rows:?}"));
    }
}
