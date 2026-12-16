//! Plane-sweep depth on rendered scenes of known geometry.

use super::scene::{Rect, Scene, fisheye, pinhole, pose};
use crate::{CensusCost, DepthMap, PlaneSweep, PlaneSweepConfig, SgmPaths, SweepView};
use eidos_calibration::{CameraCalibration, Se3Transform};
use eidos_frame::BorrowedLuma;

pub(super) type Camera = (CameraCalibration, usize, usize);

/// A wall at 4 m, a floor below the camera and a box in front of the wall.
pub(super) fn planes_and_box() -> Scene {
    let mut rects = vec![
        Scene::wall(4.0, 1),
        Rect {
            origin: [-3.0, 0.8, 1.0],
            u: [1.0, 0.0, 0.0],
            v: [0.0, 0.0, 1.0],
            width: 6.0,
            height: 3.0,
            seed: 2,
        },
    ];
    rects.extend(Scene::boxed([-0.5, -0.4, 2.2], [0.3, 0.4, 2.8], 10));
    Scene { rects }
}

/// Five camera poses: the reference at the origin and four around it.
pub(super) fn poses() -> Vec<Se3Transform> {
    vec![
        pose([0.0, 0.0, 0.0], 0.0, 0.0),
        pose([0.15, 0.0, 0.0], -0.02, 0.0),
        pose([-0.15, 0.0, 0.0], 0.02, 0.0),
        pose([0.0, 0.1, 0.05], 0.0, 0.02),
        pose([0.0, -0.1, -0.05], 0.0, -0.02),
    ]
}

/// Every pose's image and true depth.
pub(super) fn render(camera: &Camera, scene: &Scene) -> Vec<(Vec<u8>, Vec<f32>)> {
    let (calibration, width, height) = camera;
    poses()
        .iter()
        .map(|p| scene.render(calibration, p, *width, *height))
        .collect()
}

#[derive(Debug)]
pub(super) struct Stats {
    /// Share of pixels with a true depth that got a depth.
    pub(super) coverage: f64,
    /// Share of the depths within 3 % of the truth.
    pub(super) within_3: f64,
    /// Median relative error.
    pub(super) median: f64,
}

pub(super) fn stats(map: &DepthMap, truth: &[f32]) -> Stats {
    let mut errors = Vec::new();
    let mut total = 0;
    for (&d, &t) in map.depth.iter().zip(truth) {
        if t <= 0.0 {
            continue;
        }
        total += 1;
        if d > 0.0 {
            errors.push(f64::from((d - t).abs() / t));
        }
    }
    errors.sort_by(f64::total_cmp);
    Stats {
        coverage: errors.len() as f64 / total as f64,
        within_3: errors.iter().filter(|&&e| e < 0.03).count() as f64 / errors.len().max(1) as f64,
        median: errors.get(errors.len() / 2).copied().unwrap_or(1.0),
    }
}

/// The depth of view `reference` from all the others.
pub(super) fn sweep_view(
    camera: &Camera,
    rendered: &[(Vec<u8>, Vec<f32>)],
    reference: usize,
    config: PlaneSweepConfig,
) -> DepthMap {
    let (calibration, width, height) = camera;
    let poses = poses();
    let view = |i: usize| SweepView {
        image: BorrowedLuma::tight_grey(&rendered[i].0, *width, *height).unwrap(),
        reference_from_camera: poses[i],
        calibration: None,
    };
    let neighbours: Vec<SweepView<'_>> = (0..rendered.len())
        .filter(|&i| i != reference)
        .map(view)
        .collect();
    let mut map = DepthMap::new();
    let report = PlaneSweep::new(config)
        .compute(calibration, view(reference), &neighbours, &mut map)
        .unwrap();
    assert_eq!(report.valid, map.valid_count());
    map
}

pub(super) fn config() -> PlaneSweepConfig {
    PlaneSweepConfig {
        min_depth: 1.0,
        max_depth: 8.0,
        planes: 96,
        ..PlaneSweepConfig::default()
    }
}

#[test]
fn pinhole_depth_of_planes_and_a_box() {
    let camera = pinhole();
    let rendered = render(&camera, &planes_and_box());
    for paths in [Some(SgmPaths::Eight), Some(SgmPaths::Four)] {
        let map = sweep_view(
            &camera,
            &rendered,
            0,
            PlaneSweepConfig { paths, ..config() },
        );
        let s = stats(&map, &rendered[0].1);
        assert!(
            s.coverage > 0.99 && s.within_3 > 0.98 && s.median < 0.006,
            "{paths:?}: {s:?}"
        );
        // Views: every neighbour sees most of the reference image.
        let seen = map.views.iter().filter(|&&v| v == 4).count();
        assert!(seen as f64 > 0.8 * map.valid_count() as f64);
    }
    // Without aggregation the raw census costs still find most depths.
    let raw = sweep_view(
        &camera,
        &rendered,
        0,
        PlaneSweepConfig {
            paths: None,
            ..config()
        },
    );
    let s = stats(&raw, &rendered[0].1);
    assert!(s.within_3 > 0.95, "{s:?}");
}

#[test]
fn fisheye_depth_of_planes_and_a_box() {
    // The recorded camera at half resolution, about 130 degrees across: no
    // rectification, the warps go through the equidistant model.
    let camera = fisheye();
    let rendered = render(&camera, &planes_and_box());
    let map = sweep_view(&camera, &rendered, 0, config());
    let s = stats(&map, &rendered[0].1);
    assert!(
        s.coverage > 0.99 && s.within_3 > 0.95 && s.median < 0.008,
        "{s:?}"
    );
}

#[test]
fn census_word_costs_find_the_planes_and_box() {
    // The census words (nearest, blended, blended on the upsampled census)
    // against the warped census, on the pinhole planes and box.
    let camera = pinhole();
    let rendered = render(&camera, &planes_and_box());
    let warp = sweep_view(&camera, &rendered, 0, config());
    let exact = stats(&warp, &rendered[0].1);
    for census_cost in [
        CensusCost::Nearest,
        CensusCost::Blend,
        CensusCost::Upsampled,
    ] {
        let map = sweep_view(
            &camera,
            &rendered,
            0,
            PlaneSweepConfig {
                census_cost,
                ..config()
            },
        );
        let s = stats(&map, &rendered[0].1);
        assert!(
            s.coverage > 0.95 && s.within_3 > 0.9 && s.median < 0.02,
            "{census_cost:?}: {s:?} (warp {exact:?})"
        );
    }
}

/// The census word costs compiled with Zbb (`cpop`) against the plain build
/// on the same core: the same depth maps, bit for bit.
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[test]
fn zbb_word_costs_match_the_plain_build() {
    if !eidos_frame::rvv::zbb() {
        return;
    }
    let camera = pinhole();
    let rendered = render(&camera, &planes_and_box());
    let evidence =
        daedalus_accel::Evidence::new("eidos.depth.plane_sweep", daedalus_accel::Backend::Rvv)
            .variant("zbb")
            .extensions(&[daedalus_accel::Ext::Zbb]);
    let check = || {
        for census_cost in [
            CensusCost::Nearest,
            CensusCost::Blend,
            CensusCost::Upsampled,
        ] {
            let run = |off: bool| {
                crate::sweep::ZBB_OFF.store(off, core::sync::atomic::Ordering::Relaxed);
                sweep_view(
                    &camera,
                    &rendered,
                    0,
                    PlaneSweepConfig {
                        census_cost,
                        ..config()
                    },
                )
            };
            let (zbb, plain) = (run(false), run(true));
            crate::sweep::ZBB_OFF.store(false, core::sync::atomic::Ordering::Relaxed);
            if zbb != plain {
                return Err(std::format!("{census_cost:?}: the Zbb depth map differs"));
            }
        }
        Ok(())
    };
    if std::env::var_os("ACCEL_SCALAR_LANE").is_some()
        || !daedalus_accel::conform_with(evidence, check)
    {
        check().unwrap();
    }
}

#[test]
fn interpolated_warps_match_exact_warps() {
    // The grid and plane interpolation of the warps against projecting
    // every pixel at every plane.
    let camera = pinhole();
    let rendered = render(&camera, &planes_and_box());
    let base = PlaneSweepConfig {
        planes: 48,
        ..config()
    };
    let fast = sweep_view(&camera, &rendered, 0, base);
    let exact = sweep_view(
        &camera,
        &rendered,
        0,
        PlaneSweepConfig {
            grid_step: 1,
            plane_step: 1,
            ..base
        },
    );
    let mut close = 0;
    for (&a, &b) in fast.depth.iter().zip(&exact.depth) {
        if a > 0.0 && b > 0.0 && (a - b).abs() <= 0.005 * b {
            close += 1;
        }
    }
    assert!(close as f64 > 0.99 * exact.valid_count() as f64, "{close}");
}

#[test]
fn margin_threshold_removes_the_weak_depths() {
    let camera = pinhole();
    let rendered = render(&camera, &planes_and_box());
    let all = sweep_view(&camera, &rendered, 0, config());
    let strict = sweep_view(
        &camera,
        &rendered,
        0,
        PlaneSweepConfig {
            min_margin: 0.3,
            ..config()
        },
    );
    assert!(strict.valid_count() < all.valid_count());
    assert!(strict.confidence.iter().all(|&c| c == 0.0 || c >= 0.3));
    let (a, b) = (stats(&all, &rendered[0].1), stats(&strict, &rendered[0].1));
    assert!(b.within_3 >= a.within_3, "{a:?} {b:?}");
}

#[test]
fn rejects_bad_input() {
    let (calibration, width, height) = pinhole();
    let image = vec![0u8; width * height];
    let view = SweepView {
        image: BorrowedLuma::tight_grey(&image, width, height).unwrap(),
        reference_from_camera: poses()[0],
        calibration: None,
    };
    let mut map = DepthMap::new();
    let mut sweep = PlaneSweep::new(config());
    assert!(
        sweep
            .compute(&calibration, view.as_borrowed(), &[], &mut map)
            .is_err()
    );
    for bad in [
        PlaneSweepConfig {
            min_depth: 0.0,
            ..config()
        },
        PlaneSweepConfig {
            planes: 2,
            ..config()
        },
        PlaneSweepConfig {
            census_radius: 4,
            ..config()
        },
    ] {
        sweep.set_config(bad);
        assert!(
            sweep
                .compute(
                    &calibration,
                    view.as_borrowed(),
                    &[view.as_borrowed()],
                    &mut map
                )
                .is_err()
        );
    }
    let small = vec![0u8; 16];
    let other = SweepView {
        image: BorrowedLuma::tight_grey(&small, 4, 4).unwrap(),
        reference_from_camera: poses()[1],
        calibration: None,
    };
    sweep.set_config(config());
    assert!(
        sweep
            .compute(&calibration, view.as_borrowed(), &[other], &mut map)
            .is_err()
    );
}

/// A sweep run one unit at a time gives the depth, the confidence, the views
/// and the report of `compute` exactly, for every aggregation and for a
/// coarse-to-fine sweep.
#[test]
fn stepped_sweep_is_compute() {
    use crate::CoarseToFine;
    let camera = pinhole();
    let rendered = render(&camera, &planes_and_box());
    let (calibration, width, height) = &camera;
    let poses = poses();
    let view = |i: usize| SweepView {
        image: BorrowedLuma::tight_grey(&rendered[i].0, *width, *height).unwrap(),
        reference_from_camera: poses[i],
        calibration: None,
    };
    let neighbours: Vec<SweepView<'_>> = (1..rendered.len()).map(view).collect();
    let coarse = Some(CoarseToFine {
        band: 6,
        halvings: 1,
        planes: 24,
    });
    for (paths, coarse) in [
        (Some(SgmPaths::Eight), None),
        (Some(SgmPaths::Four), coarse),
        (None, coarse),
    ] {
        let config = PlaneSweepConfig { paths, ..config() };
        let mut whole = PlaneSweep::new(config);
        let mut expected = DepthMap::new();
        let expected_report = match coarse {
            None => whole.compute(calibration, view(0), &neighbours, &mut expected),
            Some(c) => whole.compute_coarse_to_fine(
                calibration,
                view(0),
                &neighbours,
                &mut expected,
                c.band,
                c.halvings,
                c.planes,
            ),
        }
        .unwrap();

        let mut stepped = PlaneSweep::new(config);
        let mut got = DepthMap::new();
        stepped
            .begin(calibration, view(0), &neighbours, coarse)
            .unwrap();
        let mut steps = 0;
        let report = loop {
            steps += 1;
            if let Some(report) = stepped
                .advance(calibration, &neighbours, &mut got, 1)
                .unwrap()
            {
                break report;
            }
        };
        assert!(steps > 100, "{paths:?}: {steps} steps");
        assert_eq!(report, expected_report, "{paths:?}");
        assert_eq!(got.width(), expected.width());
        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&got.depth), bits(&expected.depth), "{paths:?} depth");
        assert_eq!(
            bits(&got.confidence),
            bits(&expected.confidence),
            "{paths:?}"
        );
        assert_eq!(got.views, expected.views, "{paths:?} views");
        // Advancing past the end keeps returning the report.
        assert_eq!(
            stepped
                .advance(calibration, &neighbours, &mut got, 0)
                .unwrap(),
            Some(report)
        );
    }
}
