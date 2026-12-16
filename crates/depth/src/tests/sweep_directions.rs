//! Plane families along scene directions, and the plane fill of textureless
//! regions.

use super::scene::{Rect, Scene, pinhole, pose};
use super::sweep::{config, poses, render, stats, sweep_view};
use crate::{
    CensusCost, DepthMap, FamilyCombine, MAX_SWEEP_DIRECTIONS, PlaneFill, PlaneFillConfig,
    PlaneSweepConfig, SweepView,
};
use eidos_calibration::{CameraCalibration, Point3, project_camera_point_checked};
use eidos_frame::BorrowedLuma;

/// A floor 1 m below the camera (scene `y` points down) that runs from 0.3
/// to 12 m ahead: the lower half of the image sees it at grazing angles,
/// where fronto-parallel planes cut it along lines the census windows
/// straddle.
fn floor_only() -> Scene {
    Scene {
        rects: vec![Rect {
            origin: [-12.0, 1.0, 0.3],
            u: [1.0, 0.0, 0.0],
            v: [0.0, 0.0, 1.0],
            width: 24.0,
            height: 12.0,
            seed: 5,
        }],
    }
}

fn floor_config(directions: &[[f64; 3]], combine: FamilyCombine) -> PlaneSweepConfig {
    let mut dirs = [None; MAX_SWEEP_DIRECTIONS];
    for (slot, dir) in dirs.iter_mut().zip(directions) {
        *slot = Some(*dir);
    }
    PlaneSweepConfig {
        min_depth: 0.3,
        max_depth: 14.0,
        planes: 96,
        directions: dirs,
        combine,
        ..config()
    }
}

#[test]
fn slanted_families_sharpen_the_floor() {
    // On the floor the up family sweeps the floor's own plane: fronto-parallel
    // planes only approximate it, so depths fall within 3 % less often and
    // with a larger median error. Both combinations recover it.
    let camera = pinhole();
    let rendered = render(&camera, &floor_only());
    let truth = &rendered[0].1;
    let up = [[0.0, 1.0, 0.0]];
    let fronto = stats(
        &sweep_view(
            &camera,
            &rendered,
            0,
            floor_config(&[], FamilyCombine::Cost),
        ),
        truth,
    );
    let by_cost = stats(
        &sweep_view(
            &camera,
            &rendered,
            0,
            floor_config(&up, FamilyCombine::Cost),
        ),
        truth,
    );
    let by_margin = stats(
        &sweep_view(
            &camera,
            &rendered,
            0,
            floor_config(&up, FamilyCombine::Margin),
        ),
        truth,
    );
    assert!(fronto.coverage > 0.97, "{fronto:?}");
    assert!(
        by_cost.coverage >= fronto.coverage - 0.01,
        "cost {by_cost:?} fronto {fronto:?}"
    );
    assert!(
        by_cost.within_3 > fronto.within_3 + 0.05,
        "cost {by_cost:?} fronto {fronto:?}"
    );
    assert!(
        by_cost.median < fronto.median,
        "cost {by_cost:?} fronto {fronto:?}"
    );
    assert!(
        by_margin.median < fronto.median,
        "margin {by_margin:?} fronto {fronto:?}"
    );
}

#[test]
fn a_hybrid_census_keeps_the_slanted_floor() {
    // Word costs on the fronto-parallel family and the warp on the up family:
    // the floor is swept by the warp, so its depths keep the warp's accuracy,
    // and the two families' costs share one unit (the warp costs are scaled).
    let camera = pinhole();
    let rendered = render(&camera, &floor_only());
    let truth = &rendered[0].1;
    let up = [[0.0, 1.0, 0.0]];
    let warp = stats(
        &sweep_view(
            &camera,
            &rendered,
            0,
            floor_config(&up, FamilyCombine::Cost),
        ),
        truth,
    );
    let hybrid = stats(
        &sweep_view(
            &camera,
            &rendered,
            0,
            PlaneSweepConfig {
                census_cost: CensusCost::Blend,
                slanted_cost: Some(CensusCost::Warp),
                ..floor_config(&up, FamilyCombine::Cost)
            },
        ),
        truth,
    );
    assert!(
        hybrid.coverage > 0.95 && hybrid.within_3 > 0.9 * warp.within_3,
        "warp {warp:?} hybrid {hybrid:?}"
    );
}

#[test]
fn a_fronto_parallel_direction_changes_nothing() {
    // The reference frame's own axis: its family duplicates the fronto one,
    // whose costs win every tie.
    let camera = pinhole();
    let rendered = render(&camera, &floor_only());
    let base = sweep_view(
        &camera,
        &rendered,
        0,
        floor_config(&[], FamilyCombine::Cost),
    );
    let same = sweep_view(
        &camera,
        &rendered,
        0,
        floor_config(&[[0.0, 0.0, 3.0]], FamilyCombine::Cost),
    );
    assert_eq!(base.depth, same.depth);
    assert_eq!(base.confidence, same.confidence);
}

#[test]
fn non_finite_directions_are_rejected() {
    let (camera, width, height) = pinhole();
    let rendered = render(&(camera, width, height), &floor_only());
    let view = SweepView {
        image: BorrowedLuma::tight_grey(&rendered[0].0, width, height).unwrap(),
        reference_from_camera: poses()[0],
        calibration: None,
    };
    let mut map = DepthMap::new();
    for bad in [[0.0, 0.0, 0.0], [f64::NAN, 0.0, 1.0]] {
        let mut sweep = crate::PlaneSweep::new(floor_config(&[bad], FamilyCombine::Cost));
        assert!(
            sweep
                .compute(&camera, view.as_borrowed(), &[view.as_borrowed()], &mut map)
                .is_err()
        );
    }
}

/// A flat patch in a textured frame: the reference grey, and the depths of
/// a tilted plane outside the patch (the band the fill fits to).
fn flat_patch(flat: u8) -> (Vec<u8>, DepthMap, CameraCalibration) {
    let (camera, width, height) = pinhole();
    let mut image = vec![0u8; width * height];
    let mut map = DepthMap::new();
    map.reset(width, height);
    // Plane n.X = d with n tilted up towards the camera: depth d / (n.r).
    let n = [0.0, 0.3, 1.0];
    let norm = (n.iter().map(|v| v * v).sum::<f64>()).sqrt();
    let n = n.map(|v| v / norm);
    let d = 3.0;
    let inside = |x: usize, y: usize| (100..220).contains(&x) && (80..160).contains(&y);
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;
            image[i] = if inside(x, y) {
                flat
            } else {
                ((x * 7 + y * 13) % 40 * 4 + 60) as u8
            };
            if inside(x, y) {
                continue;
            }
            let ray = unproject(x, y, &camera);
            let dot = n[0] * ray[0] + n[1] * ray[1] + n[2];
            if dot > 0.0 {
                let z = d / dot;
                map.depth[i] = z as f32;
                map.confidence[i] = 1.0;
            }
        }
    }
    (image, map, camera)
}

/// The camera-frame ray `(x, y, 1)` of pixel `(px, py)`.
fn unproject(px: usize, py: usize, camera: &CameraCalibration) -> [f64; 3] {
    let p = eidos_calibration::unproject_pixel(
        eidos_calibration::PixelCoordinate {
            u: px as f64,
            v: py as f64,
        },
        camera,
    )
    .unwrap();
    [p.x, p.y, 1.0]
}

fn view_of(image: &[u8]) -> SweepView<'_> {
    SweepView {
        image: BorrowedLuma::tight_grey(image, 320, 240).unwrap(),
        reference_from_camera: pose([0.0, 0.0, 0.0], 0.0, 0.0),
        calibration: None,
    }
}

#[test]
fn fill_recovers_a_textureless_plane() {
    crate::accel::conform_scalar(&["eidos.depth.fill_planes"], || {
        let (image, mut map, camera) = flat_patch(128);
        let view = view_of(&image);
        // The neighbour: the same frame, which agrees through the plane.
        let mut fill = PlaneFill::new(PlaneFillConfig::default());
        let report = fill
            .fill(
                &camera,
                view.as_borrowed(),
                &[view.as_borrowed()],
                (0.5, 8.0),
                &mut map,
            )
            .unwrap();
        assert_eq!(report.regions, 1, "{report:?}");
        assert_eq!(report.planes, 1, "{report:?}");
        assert!(report.filled > 6000, "{report:?}");
        // Every filled depth is the plane's, to the fit's precision.
        let n = {
            let v = [0.0, 0.3, 1.0];
            let norm = v.iter().map(|x| x * x).sum::<f64>().sqrt();
            v.map(|x| x / norm)
        };
        for y in 80..160 {
            for x in 100..220 {
                let i = y * 320 + x;
                if map.depth[i] == 0.0 {
                    continue;
                }
                let r = unproject(x, y, &camera);
                let truth = 3.0 / (n[0] * r[0] + n[1] * r[1] + n[2]);
                let rel = (f64::from(map.depth[i]) - truth).abs() / truth;
                assert!(rel < 0.01, "pixel {x},{y}: {} vs {truth}", map.depth[i]);
            }
        }
        // The projection of the filled depth must land on the plane's own pixel.
        let p = Point3 {
            x: unproject(160, 120, &camera)[0] * f64::from(map.depth[120 * 320 + 160]),
            y: unproject(160, 120, &camera)[1] * f64::from(map.depth[120 * 320 + 160]),
            z: f64::from(map.depth[120 * 320 + 160]),
        };
        let back = project_camera_point_checked(p, &camera).unwrap();
        assert!((back.u - 160.0).abs() < 0.5 && (back.v - 120.0).abs() < 0.5);
    });
}

#[test]
fn fill_refuses_a_plane_the_neighbours_contradict() {
    // The neighbour (the same pose) sees the patch brighter: the flat region
    // disagrees with the reference's grey through the plane.
    let (image, mut map, camera) = flat_patch(128);
    let (other, _, _) = flat_patch(200);
    let view = view_of(&image);
    let neighbour = view_of(&other);
    let mut fill = PlaneFill::new(PlaneFillConfig::default());
    let report = fill
        .fill(&camera, view, &[neighbour], (0.5, 8.0), &mut map)
        .unwrap();
    assert_eq!(report.planes, 0, "{report:?}");
    assert_eq!(map.depth[120 * 320 + 160], 0.0);
}

#[test]
fn fill_leaves_textured_depths_alone() {
    let (_, mut map, camera) = flat_patch(128);
    // Only the textured frame: nothing is textureless and nothing is filled.
    let textured: Vec<u8> = (0..320 * 240)
        .map(|i| ((i % 320) * 7 % 200 + 20) as u8)
        .collect();
    let view = view_of(&textured);
    let before = map.depth.clone();
    let mut fill = PlaneFill::new(PlaneFillConfig::default());
    let report = fill
        .fill(
            &camera,
            view.as_borrowed(),
            &[view.as_borrowed()],
            (0.5, 8.0),
            &mut map,
        )
        .unwrap();
    assert_eq!(report.filled, 0, "{report:?}");
    assert_eq!(map.depth, before);
}

#[test]
fn low_mounted_camera_floor_recovered_with_slanted_min_offset() {
    // World Z-up frame: horizontal floor at z_world = 0, camera mounted at
    // height h = 0.20 m (strictly below min_depth = 0.35 m). Camera optical
    // +z looks along +X_world, +x along -Y_world, +y along -Z_world.
    let (camera, width, height) = pinhole();
    let floor = Scene {
        rects: vec![Rect {
            origin: [0.3, -10.0, 0.0],
            u: [1.0, 0.0, 0.0],
            v: [0.0, 1.0, 0.0],
            width: 10.0,
            height: 20.0,
            seed: 19,
        }],
    };
    let z_up_rot = eidos_calibration::RotationMatrix3 {
        m: [[0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0]],
    };
    let cam_poses = [
        eidos_calibration::Se3Transform {
            rotation: z_up_rot,
            translation: eidos_calibration::Translation3 {
                x: 0.0,
                y: 0.0,
                z: 0.20,
            },
        },
        eidos_calibration::Se3Transform {
            rotation: z_up_rot,
            translation: eidos_calibration::Translation3 {
                x: 0.0,
                y: 0.22,
                z: 0.20,
            },
        },
        eidos_calibration::Se3Transform {
            rotation: z_up_rot,
            translation: eidos_calibration::Translation3 {
                x: 0.0,
                y: -0.22,
                z: 0.20,
            },
        },
    ];
    let rendered: Vec<(Vec<u8>, Vec<f32>)> = cam_poses
        .iter()
        .map(|p| floor.render(&camera, p, width, height))
        .collect();
    let truth = &rendered[0].1;

    let mut dirs = [None; MAX_SWEEP_DIRECTIONS];
    dirs[0] = Some([0.0, 0.0, -1.0]);
    let cfg = PlaneSweepConfig {
        min_depth: 0.35,
        max_depth: 9.0,
        planes: 96,
        directions: dirs,
        opposite: false,
        slanted_min_offset: Some(0.06),
        combine: FamilyCombine::Cost,
        ..config()
    };

    let make_views = || {
        (
            SweepView::new(
                BorrowedLuma::tight_grey(&rendered[0].0, width, height).unwrap(),
                cam_poses[0],
            ),
            vec![
                SweepView::new(
                    BorrowedLuma::tight_grey(&rendered[1].0, width, height).unwrap(),
                    cam_poses[1],
                ),
                SweepView::new(
                    BorrowedLuma::tight_grey(&rendered[2].0, width, height).unwrap(),
                    cam_poses[2],
                ),
            ],
        )
    };

    let eval_floor = |map: &DepthMap| -> (f64, f64, f64) {
        let mut total = 0usize;
        let mut valid = 0usize;
        let mut abs_depth_errs = Vec::new();
        let mut abs_z_errs = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let i = y * width + x;
                let t = f64::from(truth[i]);
                if !(0.5..=5.0).contains(&t) {
                    continue;
                }
                total += 1;
                let d = f64::from(map.depth[i]);
                if d > 0.0 && d.is_finite() {
                    valid += 1;
                    abs_depth_errs.push((d - t).abs());
                    let r = unproject(x, y, &camera);
                    // World Z of the estimated 3D point: z_cam_origin + R[2] . (r * d) = 0.20 - r[1] * d
                    let z_world = 0.20 - r[1] * d;
                    abs_z_errs.push(z_world.abs());
                }
            }
        }
        abs_depth_errs.sort_by(f64::total_cmp);
        abs_z_errs.sort_by(f64::total_cmp);
        let cov = valid as f64 / total.max(1) as f64;
        let med_depth = abs_depth_errs[abs_depth_errs.len() / 2];
        let med_z = abs_z_errs[abs_z_errs.len() / 2];
        (cov, med_depth, med_z)
    };

    // Full sweep
    let mut map_full = DepthMap::new();
    let (r0, n0) = make_views();
    crate::PlaneSweep::new(cfg)
        .compute(&camera, r0, &n0, &mut map_full)
        .unwrap();
    let (cov_full, med_d_full, med_z_full) = eval_floor(&map_full);
    assert!(
        cov_full > 0.90 && med_d_full < 0.02 && med_z_full < 0.01,
        "full sweep low floor: cov={cov_full:.3}, med_depth_err={med_d_full:.4}m, med_z_err={med_z_full:.4}m"
    );

    // Coarse-to-fine sweep
    let mut map_ctf = DepthMap::new();
    let (r1, n1) = make_views();
    crate::PlaneSweep::new(cfg)
        .compute_coarse_to_fine(&camera, r1, &n1, &mut map_ctf, 3, 1, 24)
        .unwrap();
    let (cov_ctf, med_d_ctf, med_z_ctf) = eval_floor(&map_ctf);
    assert!(
        cov_ctf > 0.90 && med_d_ctf < 0.02 && med_z_ctf < 0.01,
        "coarse-to-fine low floor: cov={cov_ctf:.3}, med_depth_err={med_d_ctf:.4}m, med_z_err={med_z_ctf:.4}m"
    );

    // Tight slanted_max_offset packs floor planes into [0.06..1.0] m for even
    // sharper vertical resolution while keeping >90% coverage.
    let mut map_bounded = DepthMap::new();
    let (r2, n2) = make_views();
    crate::PlaneSweep::new(PlaneSweepConfig {
        slanted_max_offset: Some(1.0),
        ..cfg
    })
    .compute_coarse_to_fine(&camera, r2, &n2, &mut map_bounded, 3, 1, 24)
    .unwrap();
    let (cov_b, med_d_b, med_z_b) = eval_floor(&map_bounded);
    assert!(
        cov_b > 0.90 && med_d_b < 0.015 && med_z_b < 0.008,
        "bounded slanted_max_offset low floor: cov={cov_b:.3}, med_depth_err={med_d_b:.4}m, med_z_err={med_z_b:.4}m"
    );

    // Validation rejects out-of-range slanted_min_offset and slanted_max_offset values.
    for bad in [0.0, -0.05, 9.0, 12.0, f64::NAN] {
        let bad_cfg = PlaneSweepConfig {
            slanted_min_offset: Some(bad),
            ..cfg
        };
        let (rv, nv) = make_views();
        let mut out = DepthMap::new();
        assert!(
            crate::PlaneSweep::new(bad_cfg)
                .compute(&camera, rv, &nv, &mut out)
                .is_err(),
            "expected error for slanted_min_offset={bad}"
        );
    }
    for bad in [0.0, 0.06, 12.0, f64::NAN] {
        let bad_cfg = PlaneSweepConfig {
            slanted_max_offset: Some(bad),
            ..cfg
        };
        let (rv, nv) = make_views();
        let mut out = DepthMap::new();
        assert!(
            crate::PlaneSweep::new(bad_cfg)
                .compute(&camera, rv, &nv, &mut out)
                .is_err(),
            "expected error for slanted_max_offset={bad}"
        );
    }
}

#[test]
fn fill_min_inlier_ratio_handles_mixed_border() {
    let (image, mut map_strict, camera) = flat_patch(128);
    // Contaminate half of the border around the [100..220, 80..160] flat patch
    // with a closer perpendicular wall (depth = 1.2 m), leaving ~50% border inliers
    // on the original plane.
    for y in 74..166 {
        for x in 94..226 {
            let inside = (100..220).contains(&x) && (80..160).contains(&y);
            if !inside && x < 160 {
                let i = y * 320 + x;
                map_strict.depth[i] = 1.2;
                map_strict.confidence[i] = 1.0;
            }
        }
    }
    let mut map_relaxed = map_strict.clone();
    let view = view_of(&image);

    // Strict default (min_inlier_ratio = 0.6) rejects the mixed border.
    let mut strict = PlaneFill::new(PlaneFillConfig::default());
    let rep_strict = strict
        .fill(
            &camera,
            view.as_borrowed(),
            &[view.as_borrowed()],
            (0.5, 8.0),
            &mut map_strict,
        )
        .unwrap();
    assert_eq!(rep_strict.planes, 0, "{rep_strict:?}");

    // Relaxed min_inlier_ratio = 0.40 fits the dominant plane cleanly.
    let mut relaxed = PlaneFill::new(PlaneFillConfig {
        min_inlier_ratio: 0.40,
        ..PlaneFillConfig::default()
    });
    let rep_relaxed = relaxed
        .fill(
            &camera,
            view.as_borrowed(),
            &[view.as_borrowed()],
            (0.5, 8.0),
            &mut map_relaxed,
        )
        .unwrap();
    assert_eq!(rep_relaxed.planes, 1, "{rep_relaxed:?}");
    assert!(rep_relaxed.filled > 6000, "{rep_relaxed:?}");
}

#[test]
fn fill_tolerates_vignetting_shift_but_rejects_misaligned_structure() {
    // Neighbour shifted by +20 grey levels (typical cross-camera vignetting /
    // exposure offset <= max_brightness_delta 35): zero-mean residual is 0, so
    // the uniform plane fills cleanly.
    let (image, mut map_vignette, camera) = flat_patch(128);
    let (vignetted, _, _) = flat_patch(148);
    let mut fill = PlaneFill::new(PlaneFillConfig::default());
    let rep_ok = fill
        .fill(
            &camera,
            view_of(&image),
            &[view_of(&vignetted)],
            (0.5, 8.0),
            &mut map_vignette,
        )
        .unwrap();
    assert_eq!(
        rep_ok.planes, 1,
        "expected +20 exposure offset to pass: {rep_ok:?}"
    );
    assert!(rep_ok.filled > 6000, "{rep_ok:?}");

    // Neighbour with the SAME mean brightness (128) but a strong dark/bright
    // split (88 vs 168) inside the region (simulating a misaligned obstacle or
    // edge): zero-mean residual is 40 > max_photometric (12), so it is rejected!
    let (_, mut map_edge, _) = flat_patch(128);
    let mut split = image.clone();
    for y in 80..160 {
        for x in 100..220 {
            split[y * 320 + x] = if x < 160 { 88 } else { 168 };
        }
    }
    let rep_edge = fill
        .fill(
            &camera,
            view_of(&image),
            &[view_of(&split)],
            (0.5, 8.0),
            &mut map_edge,
        )
        .unwrap();
    assert_eq!(
        rep_edge.planes, 0,
        "expected same-mean misaligned edge to be rejected: {rep_edge:?}"
    );
    assert_eq!(map_edge.depth[120 * 320 + 160], 0.0);
}
