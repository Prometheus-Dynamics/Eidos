use super::*;
use crate::run_outer_contours::{
    RunComponentGate, RunOuterContourScratch, trace_run_outer_contours,
};
use eidos_core::{FrameLeaseCompat as _, MaskFrame};
use eidos_mask::CompactRunImage;
use eidos_test_fixtures::{FixtureSize, FrameFixture};

/// Small deterministic generator so the cases are reproducible.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as u32
    }

    fn below(&mut self, bound: u32) -> u32 {
        self.next() % bound.max(1)
    }
}

/// Random rectangles, rings and speckle, so the masks have nested
/// components, holes, diagonal joins and frame-touching blobs.
fn random_mask_bytes(rng: &mut Lcg, width: usize, height: usize) -> Vec<u8> {
    let mut data = vec![0u8; width * height];
    let shapes = 1 + rng.below(8);
    for _ in 0..shapes {
        let x0 = rng.below(width as u32) as usize;
        let y0 = rng.below(height as u32) as usize;
        let x1 = (x0 + 1 + rng.below(width as u32) as usize).min(width);
        let y1 = (y0 + 1 + rng.below(height as u32) as usize).min(height);
        let ring = rng.below(3) == 0;
        let value = if rng.below(5) == 0 { 0 } else { 255 };
        for y in y0..y1 {
            for x in x0..x1 {
                let edge = x == x0 || y == y0 || x + 1 == x1 || y + 1 == y1;
                if !ring || edge {
                    data[y * width + x] = value;
                }
            }
        }
    }
    let density = rng.below(60);
    for value in &mut data {
        if rng.below(100) < density / 2 {
            *value = if rng.below(2) == 0 {
                0
            } else {
                1 + rng.below(255) as u8
            };
        }
    }
    data
}

fn mask_from_bytes(data: &[u8], width: usize, height: usize, padding: usize) -> MaskFrame {
    let mut mask = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .stride_padding(padding)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[..width].copy_from_slice(&data[y * width..(y + 1) * width]);
        });
    mask
}

fn mask_contours(mask: &MaskFrame, approximation: ContourApproximationMode) -> Vec<Vec<PointI>> {
    let mut finder = ContourFinder::new(ContourFinderConfig {
        external_only: true,
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        approximation,
        ..ContourFinderConfig::default()
    });
    finder
        .apply(ContourFinderArgs { mask })
        .expect("contours")
        .items
        .iter()
        .map(|contour| contour.points.clone())
        .collect()
}

fn run_contours(
    runs: &CompactRunImage,
    gate: RunComponentGate,
    chain_approx_simple: bool,
    scratch: &mut RunOuterContourScratch,
) -> Vec<Vec<PointI>> {
    let mut contours = Vec::new();
    trace_run_outer_contours(
        runs,
        gate,
        chain_approx_simple,
        scratch,
        |contour, _, _, _| {
            contours.push(contour.points.clone());
        },
    );
    contours
}

#[test]
fn run_outer_contours_match_mask_suzuki_external_contours() {
    crate::accel::conform_scalar(&["eidos.contour.run_quad_tracer"], || {
        let mut rng = Lcg(0x5eed_1234);
        let mut scratch = RunOuterContourScratch::default();
        let mut runs = CompactRunImage::default();
        let no_gate = RunComponentGate {
            min_width: 0,
            min_height: 0,
            solid_max_side: 0,
            min_side: 0,
        };
        for case in 0..1500 {
            let width = 1 + rng.below(40) as usize;
            let height = 1 + rng.below(30) as usize;
            let data = random_mask_bytes(&mut rng, width, height);
            let mask = mask_from_bytes(&data, width, height, case % 3);
            runs.rebuild_from_mask(&mask).expect("runs");
            for (approximation, simple) in [
                (ContourApproximationMode::ChainApproxSimple, true),
                (ContourApproximationMode::None, false),
            ] {
                let expected = mask_contours(&mask, approximation);
                let actual = run_contours(&runs, no_gate, simple, &mut scratch);
                assert_eq!(
                    actual, expected,
                    "case {case} {width}x{height} simple={simple} mask={data:?}"
                );
            }
        }
    });
}

/// The largest corner distance between `a` and `b`, over the cyclic
/// shifts of `b`'s corners (the best one).
fn corner_distance(a: &QuadCandidate, b: &QuadCandidate) -> f32 {
    let (a, b) = (a.quad.corners, b.quad.corners);
    (0..4)
        .map(|shift| {
            (0..4)
                .map(|k| {
                    let (p, q) = (a[k], b[(k + shift) % 4]);
                    ((p.x - q.x).powi(2) + (p.y - q.y).powi(2)).sqrt()
                })
                .fold(0.0f32, f32::max)
        })
        .fold(f32::INFINITY, f32::min)
}

/// Run proposals off (the hull fallback off turns them off): the run route
/// gives exactly the byte-mask route's candidates, in its order.
#[test]
fn run_candidate_quads_match_mask_candidate_quads_without_proposals() {
    let mut rng = Lcg(0xa5a5_0042);
    let mut runs = CompactRunImage::default();
    let config = ContourCandidateQuadFinderConfig {
        solid_max_side: 0,
        dp_hull_fallback_min_side: 0,
        ..ContourCandidateQuadFinderConfig::default()
    };
    let mut mask_finder = ContourCandidateQuadFinder::new(config);
    let mut run_finder = ContourCandidateQuadFinder::new(config);
    let mut quads = Vec::new();
    for case in 0..800 {
        let width = 4 + rng.below(90) as usize;
        let height = 4 + rng.below(70) as usize;
        let data = random_mask_bytes(&mut rng, width, height);
        let mask = mask_from_bytes(&data, width, height, case % 2);
        runs.rebuild_from_mask(&mask).expect("runs");
        let (expected, _) = mask_finder
            .apply(ContourCandidateQuadFinderArgs { mask: &mask })
            .expect("mask quads");
        quads.clear();
        let report = run_finder
            .apply_runs_quads_into(&runs, &mut quads)
            .expect("run quads");
        assert_eq!(quads, expected.items, "case {case} {width}x{height}");
        assert_eq!(report.accepted_count, quads.len());
        assert!(report.traced_component_count <= report.component_count);
        assert!(report.contour_count >= report.traced_component_count);
    }
}

/// Largest corner distance between a byte-mask candidate and the run
/// route's candidate for the same component when both pick the same
/// outline vertices up to a pixel step (a proposal's corners are run hull
/// vertices, the mask route's walked outline vertices).
const PROPOSAL_CORNER_TOLERANCE_PX: f32 = 2.0;

/// Distance from `p` to the outline of `quad`.
fn outline_distance(p: PointF, quad: &QuadCandidate) -> f32 {
    let c = quad.quad.corners;
    (0..4)
        .map(|k| {
            let (a, b) = (c[k], c[(k + 1) % 4]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 {
                (((p.x - a.x) * dx + (p.y - a.y) * dy) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            ((a.x + t * dx - p.x).powi(2) + (a.y + t * dy - p.y).powi(2)).sqrt()
        })
        .fold(f32::INFINITY, f32::min)
}

/// `got` stands for `want`: the same corners up to
/// [`PROPOSAL_CORNER_TOLERANCE_PX`], or every corner of `want` within the
/// two simplification tolerances (5% of each perimeter, at least 1 px, the
/// finder's default) of `got`'s outline: the same boundary, simplified
/// twice to other vertices.
fn stands_for(got: &QuadCandidate, want: &QuadCandidate) -> bool {
    let tolerance = (0.05 * got.perimeter).max(1.0) + (0.05 * want.perimeter).max(1.0);
    corner_distance(want, got) <= PROPOSAL_CORNER_TOLERANCE_PX
        || want
            .quad
            .corners
            .iter()
            .all(|&corner| outline_distance(corner, got) <= tolerance)
}

/// With the default settings (run proposals on) the run route covers the
/// byte-mask route: every mask candidate has a run candidate that stands
/// for it ([`stands_for`]), and the run route may have more (outlines the
/// walk loses, such as a thin border with a break).
#[test]
fn run_candidate_quads_cover_mask_candidate_quads() {
    let mut rng = Lcg(0xa5a5_0042);
    let mut runs = CompactRunImage::default();
    let config = ContourCandidateQuadFinderConfig {
        solid_max_side: 0,
        ..ContourCandidateQuadFinderConfig::default()
    };
    let mut mask_finder = ContourCandidateQuadFinder::new(config);
    let mut run_finder = ContourCandidateQuadFinder::new(config);
    let mut quads = Vec::new();
    let (mut mask_total, mut run_total) = (0usize, 0usize);
    for case in 0..800 {
        let width = 4 + rng.below(90) as usize;
        let height = 4 + rng.below(70) as usize;
        let data = random_mask_bytes(&mut rng, width, height);
        let mask = mask_from_bytes(&data, width, height, case % 2);
        runs.rebuild_from_mask(&mask).expect("runs");
        let (expected, _) = mask_finder
            .apply(ContourCandidateQuadFinderArgs { mask: &mask })
            .expect("mask quads");
        quads.clear();
        let report = run_finder
            .apply_runs_quads_into(&runs, &mut quads)
            .expect("run quads");
        assert_eq!(report.accepted_count, quads.len());
        for want in &expected.items {
            assert!(
                quads.iter().any(|got| stands_for(got, want)),
                "case {case} {width}x{height}: no run candidate stands for mask candidate \
                 {want:?}: {quads:?}"
            );
        }
        mask_total += expected.items.len();
        run_total += quads.len();
    }
    assert!(run_total >= mask_total, "{run_total} < {mask_total}");
}

#[test]
fn run_candidate_quads_reject_unsupported_contour_setups() {
    let runs = CompactRunImage::new(4, 4);
    let mut quads = Vec::new();
    let mut holes = ContourCandidateQuadFinder::new_with_external_only(
        ContourCandidateQuadFinderConfig::default(),
        false,
    );
    assert!(holes.apply_runs_quads_into(&runs, &mut quads).is_err());
    let mut raster = ContourCandidateQuadFinder::new(ContourCandidateQuadFinderConfig {
        contour_algorithm: ContourTraceAlgorithm::RasterBoundaryScan,
        ..ContourCandidateQuadFinderConfig::default()
    });
    assert!(raster.apply_runs_quads_into(&runs, &mut quads).is_err());
}

#[test]
fn run_candidate_quads_handle_empty_and_full_frames() {
    let mut finder = ContourCandidateQuadFinder::new(ContourCandidateQuadFinderConfig::default());
    let mut mask_finder =
        ContourCandidateQuadFinder::new(ContourCandidateQuadFinderConfig::default());
    let mut runs = CompactRunImage::default();
    let mut quads = Vec::new();
    for (width, height, value) in [(9, 7, 0u8), (9, 7, 255), (1, 1, 255), (5, 1, 255)] {
        let data = vec![value; width * height];
        let mask = mask_from_bytes(&data, width, height, 1);
        runs.rebuild_from_mask(&mask).expect("runs");
        let (expected, _) = mask_finder
            .apply(ContourCandidateQuadFinderArgs { mask: &mask })
            .expect("mask quads");
        quads.clear();
        finder
            .apply_runs_quads_into(&runs, &mut quads)
            .expect("run quads");
        assert_eq!(quads, expected.items, "{width}x{height} value {value}");
    }
}

/// The RVV or AVX2 lanes of the run quad tracer (neighbour codes for the
/// border walk) against the scalar code, on the
/// whole-frame call and on the row-slice call fed a few rows at a time:
/// the same contours, in the same order, and the same counts. Without V
/// (RVV) both sides run the scalar code.
#[cfg(any(
    all(feature = "rvv", target_arch = "riscv64"),
    all(feature = "x86", target_arch = "x86_64"),
    all(feature = "neon", target_arch = "aarch64")
))]
fn run_quad_tracer_lanes_match_scalar_exactly(
    backend: daedalus_accel::Backend,
    width_of: fn(usize, &mut Lcg) -> usize,
) {
    use crate::run_outer_contours::trace_closed_components;
    crate::accel::conform("eidos.contour.run_quad_tracer", backend, || {
        let mut rng = Lcg(0x0bad_5eed);
        let mut runs = CompactRunImage::default();
        let mut lanes = RunOuterContourScratch::default();
        let mut scalar = RunOuterContourScratch::default();
        scalar.set_lanes_off(true);
        let gate = RunComponentGate {
            min_width: 2,
            min_height: 2,
            solid_max_side: 0,
            min_side: 0,
        };
        for case in 0..300 {
            let width = width_of(case, &mut rng);
            let height = 1 + rng.below(60) as usize;
            let data = random_mask_bytes(&mut rng, width, height);
            let mask = mask_from_bytes(&data, width, height, case % 3);
            runs.rebuild_from_mask(&mask).expect("runs");
            for simple in [true, false] {
                let expected = run_contours(&runs, gate, simple, &mut scalar);
                let actual = run_contours(&runs, gate, simple, &mut lanes);
                assert_eq!(
                    actual, expected,
                    "case {case} {width}x{height} simple={simple}"
                );
            }
            if crate::run_outer_contours::is_all_foreground_image(&runs) {
                continue;
            }
            let step = 1 + rng.below(7) as usize;
            let mut sliced = [Vec::new(), Vec::new()];
            let mut reports = [None, None];
            for (side, scratch) in [&mut scalar, &mut lanes].into_iter().enumerate() {
                scratch.reset_join();
                let mut rows = 0;
                while rows < height {
                    rows = (rows + step).min(height);
                    let report = trace_closed_components(
                        &runs,
                        rows,
                        gate,
                        true,
                        scratch,
                        |index, contour, _, _, _| {
                            sliced[side].push((index, contour.points.clone()));
                        },
                    );
                    reports[side] =
                        Some((report.components, report.kept_components, report.contours));
                }
            }
            assert_eq!(sliced[1], sliced[0], "case {case} sliced by {step}");
            assert_eq!(reports[1], reports[0], "case {case} sliced counts");
        }
    });
}

#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[test]
fn rvv_run_quad_tracer_matches_scalar_exactly() {
    run_quad_tracer_lanes_match_scalar_exactly(daedalus_accel::Backend::Rvv, |_, rng| {
        1 + rng.below(300) as usize
    });
}

/// Every width to 72 first (each tail of the padded plane words), then
/// random ones.
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
#[test]
fn x86_run_quad_tracer_matches_scalar_exactly() {
    assert!(
        crate::accel::host_x86_avx2(),
        "the x86 lane runs on AVX2 hosts"
    );
    run_quad_tracer_lanes_match_scalar_exactly(daedalus_accel::Backend::X86Avx2, |case, rng| {
        if case < 72 {
            case + 1
        } else {
            1 + rng.below(300) as usize
        }
    });
}

/// Every width to 72 first (each tail of the padded plane words), then
/// random ones. The NEON codes run on the in-order core class only, so the
/// class is forced in order: the check is the class's variant too.
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_run_quad_tracer_matches_scalar_exactly() {
    crate::accel::conform_in_order("eidos.contour.run_quad_tracer", false, || {
        run_quad_tracer_lanes_match_scalar_exactly(daedalus_accel::Backend::Neon64, |case, rng| {
            if case < 72 {
                case + 1
            } else {
                1 + rng.below(300) as usize
            }
        });
    });
}

/// `min_side` drops a component whose larger box side is under it, and
/// keeps the rest as they are.
#[test]
fn run_candidate_quads_min_side_drops_small_components() {
    let (width, height) = (24usize, 12usize);
    let mut data = vec![0u8; width * height];
    // A 5x5 ring at (1, 1) and a 6x6 ring at (10, 2).
    for (x0, y0, side) in [(1usize, 1usize, 5usize), (10, 2, 6)] {
        for y in y0..y0 + side {
            for x in x0..x0 + side {
                let edge = x == x0 || y == y0 || x == x0 + side - 1 || y == y0 + side - 1;
                data[y * width + x] = if edge { 255 } else { 0 };
            }
        }
    }
    let mask = mask_from_bytes(&data, width, height, 0);
    let mut runs = CompactRunImage::default();
    runs.rebuild_from_mask(&mask).expect("runs");
    let quads_with = |min_side: u32| {
        let mut finder = ContourCandidateQuadFinder::new(ContourCandidateQuadFinderConfig {
            min_side,
            ..ContourCandidateQuadFinderConfig::default()
        });
        let mut quads = Vec::new();
        finder
            .apply_runs_quads_into(&runs, &mut quads)
            .expect("run quads");
        quads
    };
    let all = quads_with(0);
    assert_eq!(all.len(), 2);
    assert_eq!(quads_with(5), all);
    assert_eq!(quads_with(6), all[1..]);
    assert!(quads_with(7).is_empty());
}

/// A hole whose left pixel lies on the outer border is traced as a hole:
/// the run tracer emits only the outer border.
#[test]
fn run_outer_contours_keep_a_hole_touching_the_outer_border_a_hole() {
    let data: Vec<u8> = ".##.#.##.##....."
        .bytes()
        .map(|b| u8::from(b == b'#') * 255)
        .collect();
    let mask = mask_from_bytes(&data, 4, 4, 0);
    let mut runs = CompactRunImage::default();
    runs.rebuild_from_mask(&mask).expect("runs");
    let no_gate = RunComponentGate {
        min_width: 0,
        min_height: 0,
        solid_max_side: 0,
        min_side: 0,
    };
    let contours = run_contours(
        &runs,
        no_gate,
        false,
        &mut RunOuterContourScratch::default(),
    );
    let p = |x, y| PointI { x, y };
    assert_eq!(
        contours,
        vec![vec![p(1, 0), p(2, 0), p(3, 1), p(2, 2), p(1, 2), p(0, 1)]]
    );
}

/// The row-slice join and tracer on the scalar path: each image cut into
/// row slices gives the whole-frame call's contours (sorted by the run that
/// emitted them), on one scratch shared by every image. Between images the
/// join is also run once without its reset, on a taller image, so it joins
/// rows under another image's labels: the tables' invariant keeps every
/// such label in range (only the sets come out wrong), which the debug
/// assertions and Miri check here.
#[test]
fn sliced_run_join_matches_the_whole_frame_and_stale_tables_stay_in_range() {
    use crate::run_outer_contours::{join_run_rows, trace_closed_components};
    let mut rng = Lcg(0x5eed_51ce);
    let mut runs = CompactRunImage::default();
    let mut scratch = RunOuterContourScratch::default();
    let gate = RunComponentGate {
        min_width: 2,
        min_height: 2,
        solid_max_side: 0,
        min_side: 0,
    };
    let cases = if cfg!(miri) { 12 } else { 200 };
    for case in 0..cases {
        let width = 1 + rng.below(40) as usize;
        let height = 1 + rng.below(30) as usize;
        let data = random_mask_bytes(&mut rng, width, height);
        let mask = mask_from_bytes(&data, width, height, case % 3);
        runs.rebuild_from_mask(&mask).expect("runs");
        if crate::run_outer_contours::is_all_foreground_image(&runs) {
            continue;
        }
        let whole = run_contours(&runs, gate, true, &mut scratch);
        let step = 1 + rng.below(7) as usize;
        let mut sliced = Vec::new();
        scratch.reset_join();
        let mut rows = 0;
        while rows < height {
            rows = (rows + step).min(height);
            trace_closed_components(
                &runs,
                rows,
                gate,
                true,
                &mut scratch,
                |index, contour, _, _, _| {
                    sliced.push((index, contour.points.clone()));
                },
            );
        }
        sliced.sort_by_key(|&(index, _)| index);
        let sliced: Vec<_> = sliced.into_iter().map(|(_, points)| points).collect();
        assert_eq!(
            sliced, whole,
            "case {case} {width}x{height} sliced by {step}"
        );

        // No reset: a taller image joined from where this one stopped reads
        // this image's labels for its row above.
        let taller = height + 1 + rng.below(20) as usize;
        let data = random_mask_bytes(&mut rng, width, taller);
        let mask = mask_from_bytes(&data, width, taller, 0);
        runs.rebuild_from_mask(&mask).expect("runs");
        join_run_rows(&runs, taller, &mut scratch);
    }
}
