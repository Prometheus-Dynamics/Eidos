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
