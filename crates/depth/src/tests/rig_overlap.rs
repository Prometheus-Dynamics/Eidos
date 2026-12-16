//! Tests for multi-camera rig overlap discovery, heterogeneous per-view
//! calibration in `PlaneSweep` / `ConsistencyFilter`, wide-angle rolled
//! fisheye cross-camera stereo, and perpendicular-baseline parallax gating.

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, LensModel, RotationMatrix3, Se3Transform, Translation3,
};
use eidos_frame::BorrowedLuma;

use super::scene::{Scene, fisheye, pinhole, pose};
use super::sweep::{planes_and_box, stats};
use crate::{
    ConsistencyConfig, ConsistencyFilter, DepthMap, PlaneSweep, PlaneSweepConfig, PosedDepth,
    RigCameraSpec, RigOverlapConfig, SgmPaths, SweepView, discover_rig_overlaps,
};

/// Rigid pose with yaw (about Y), pitch (about X) and roll (about Z).
fn pose_ypr(position: [f64; 3], yaw: f64, pitch: f64, roll: f64) -> Se3Transform {
    let base = pose(position, yaw, pitch);
    let (cr, sr) = (roll.cos(), roll.sin());
    let rz = [[cr, -sr, 0.0], [sr, cr, 0.0], [0.0, 0.0, 1.0]];
    let mut m = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            m[i][j] = (0..3).map(|k| base.rotation.m[i][k] * rz[k][j]).sum();
        }
    }
    Se3Transform {
        rotation: RotationMatrix3 { m },
        translation: Translation3 {
            x: position[0],
            y: position[1],
            z: position[2],
        },
    }
}

/// 150-degree-class equidistant fisheye at 320x200 for fast unit tests.
fn wide_fisheye_320x200() -> (CameraCalibration, usize, usize) {
    let (cal, w, h) = fisheye();
    (cal.halved(1), w / 2, h / 2)
}

#[test]
fn rig_overlap_discovers_adjacent_fisheye_pairs_and_filters_non_overlapping() {
    let (cal, width, height) = wide_fisheye_320x200();
    // 4-camera robotics-style rig: front (0), front-left (1, rolled 180 deg),
    // front-right (2), and rear (3, facing opposite direction).
    let cameras = [
        RigCameraSpec {
            calibration: cal,
            width,
            height,
            rig_from_camera: pose_ypr([0.0, 0.0, 0.25], 0.0, 0.0, 0.0),
        },
        RigCameraSpec {
            calibration: cal,
            width,
            height,
            rig_from_camera: pose_ypr(
                [-0.25, 0.0, 0.05],
                -45.0f64.to_radians(),
                0.0,
                core::f64::consts::PI,
            ),
        },
        RigCameraSpec {
            calibration: cal,
            width,
            height,
            rig_from_camera: pose_ypr([0.28, 0.0, 0.05], 45.0f64.to_radians(), 0.0, 0.0),
        },
        RigCameraSpec {
            calibration: cal,
            width,
            height,
            rig_from_camera: pose_ypr([0.0, 0.0, -0.25], core::f64::consts::PI, 0.0, 0.0),
        },
    ];

    let pairs = discover_rig_overlaps(&cameras, &RigOverlapConfig::default());
    assert!(!pairs.is_empty());

    // Front (0) must overlap with front-left (1) and front-right (2), never rear (3).
    let front_pairs: Vec<_> = pairs.iter().filter(|p| p.reference == 0).collect();
    assert!(
        front_pairs.iter().any(|p| p.neighbour == 1),
        "front should overlap front-left: {front_pairs:?}"
    );
    assert!(
        front_pairs.iter().any(|p| p.neighbour == 2),
        "front should overlap front-right: {front_pairs:?}"
    );
    assert!(
        !front_pairs.iter().any(|p| p.neighbour == 3),
        "front should not overlap rear: {front_pairs:?}"
    );

    // Baselines match exact Euclidean distances between camera optical centres.
    let p01 = front_pairs.iter().find(|p| p.neighbour == 1).unwrap();
    let expected_b01 = (0.25f64.powi(2) + 0.20f64.powi(2)).sqrt();
    assert!((p01.baseline_m - expected_b01).abs() < 1e-6);
    assert!(p01.overlap_fraction > 0.25, "{p01:?}");
    assert!(p01.mean_triangulation_angle_rad > 0.05, "{p01:?}");
    assert!((p01.optical_axis_angle_rad - 45.0f64.to_radians()).abs() < 1e-4);

    // Pairs are sorted per reference descending by overlap * sin(triangulation_angle).
    for window in front_pairs.windows(2) {
        assert!(
            window[0].stereo_score() >= window[1].stereo_score(),
            "not sorted by stereo score: {front_pairs:?}"
        );
    }

    // Raising min_baseline_m above all baselines yields no pairs.
    let high_baseline = discover_rig_overlaps(
        &cameras,
        &RigOverlapConfig {
            min_baseline_m: 1.0,
            ..RigOverlapConfig::default()
        },
    );
    assert!(high_baseline.is_empty(), "{high_baseline:?}");
}

#[test]
fn stationary_cross_camera_fisheye_sweep_handles_yaw_and_180_roll() {
    let (cal_ref, w_ref, h_ref) = wide_fisheye_320x200();
    // Sibling camera with a slightly different focal length & image resolution
    // (288x180), yawed 28 degrees and mounted upside-down (180-degree roll).
    let (w_sib, h_sib) = (288usize, 180usize);
    let cal_sib = CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: cal_ref.intrinsics.fx * 0.92,
            fy: cal_ref.intrinsics.fy * 0.92,
            cx: (w_sib as f64) * 0.5,
            cy: (h_sib as f64) * 0.5,
            skew: 0.0,
        },
        distortion: cal_ref.distortion,
        undistort_iters: cal_ref.undistort_iters,
        lens_model: LensModel::Fisheye,
    };

    let pose_ref = pose_ypr([0.0, 0.0, 0.0], 0.0, 0.0, 0.0);
    let pose_sib = pose_ypr(
        [0.35, 0.02, -0.04],
        -28.0f64.to_radians(),
        0.0,
        core::f64::consts::PI,
    );

    let scene = planes_and_box();
    let (img_ref, truth_ref) = scene.render(&cal_ref, &pose_ref, w_ref, h_ref);
    let (img_sib, _) = scene.render(&cal_sib, &pose_sib, w_sib, h_sib);

    for (grid_step, plane_step) in [(2usize, 2usize), (4, 4)] {
        let cfg = PlaneSweepConfig {
            min_depth: 1.0,
            max_depth: 8.0,
            planes: 96,
            best_views: 1,
            min_views: 1,
            grid_step,
            plane_step,
            paths: Some(SgmPaths::Eight),
            ..PlaneSweepConfig::default()
        };
        let mut sweep = PlaneSweep::new(cfg);
        let mut map = DepthMap::new();
        let ref_view = SweepView::new(
            BorrowedLuma::tight_grey(&img_ref, w_ref, h_ref).unwrap(),
            pose_ref,
        );
        let sib_view = SweepView::with_calibration(
            BorrowedLuma::tight_grey(&img_sib, w_sib, h_sib).unwrap(),
            pose_sib,
            &cal_sib,
        );
        let report = sweep
            .compute(&cal_ref, ref_view, &[sib_view], &mut map)
            .unwrap();
        assert_eq!(report.valid, map.valid_count());

        let s = stats(&map, &truth_ref);
        assert!(
            s.coverage > 0.70 && s.within_3 > 0.78 && s.median < 0.02,
            "grid_step={grid_step}, plane_step={plane_step}: {s:?}"
        );
    }
}

#[test]
fn parallax_gating_prevents_forward_epipole_from_corrupting_sibling_stereo() {
    let (cal, width, height) = pinhole();
    let scene = Scene {
        rects: vec![Scene::wall(2.5, 7)],
    };
    let pose_ref = pose([0.0, 0.0, 0.0], 0.0, 0.0);
    // Wide-baseline sideways sibling camera (35 cm lateral baseline).
    let pose_sibling = pose([0.35, 0.0, 0.0], 0.0, 0.0);
    // Two near-zero forward-motion temporal frames whose epipole lies dead
    // center at (cx, cy): zero disparity at optical axis produces flat low
    // census cost across all wrong depths.
    let pose_fwd_1 = pose([0.0, 0.0, 0.015], 0.0, 0.0);
    let pose_fwd_2 = pose([0.0, 0.0, 0.030], 0.0, 0.0);

    let (img_ref, truth_ref) = scene.render(&cal, &pose_ref, width, height);
    let (img_sib, _) = scene.render(&cal, &pose_sibling, width, height);
    let (img_f1, _) = scene.render(&cal, &pose_fwd_1, width, height);
    let (img_f2, _) = scene.render(&cal, &pose_fwd_2, width, height);

    let make_ref = || {
        SweepView::new(
            BorrowedLuma::tight_grey(&img_ref, width, height).unwrap(),
            pose_ref,
        )
    };
    let neighbours = [
        SweepView::new(
            BorrowedLuma::tight_grey(&img_sib, width, height).unwrap(),
            pose_sibling,
        ),
        SweepView::new(
            BorrowedLuma::tight_grey(&img_f1, width, height).unwrap(),
            pose_fwd_1,
        ),
        SweepView::new(
            BorrowedLuma::tight_grey(&img_f2, width, height).unwrap(),
            pose_fwd_2,
        ),
    ];

    let base_cfg = PlaneSweepConfig {
        min_depth: 1.0,
        max_depth: 6.0,
        planes: 64,
        best_views: 2,
        min_views: 1,
        paths: None,
        ..PlaneSweepConfig::default()
    };

    let mut ungated_map = DepthMap::new();
    PlaneSweep::new(base_cfg)
        .compute(&cal, make_ref(), &neighbours, &mut ungated_map)
        .unwrap();

    let mut gated_map = DepthMap::new();
    PlaneSweep::new(PlaneSweepConfig {
        min_perp_baseline_m: 0.08,
        ..base_cfg
    })
    .compute(&cal, make_ref(), &neighbours, &mut gated_map)
    .unwrap();

    // Measure accuracy in the central 80x60 box around the forward epipole.
    let center_median_err = |map: &DepthMap| -> (f64, usize) {
        let mut errs = Vec::new();
        for y in (height / 2 - 30)..(height / 2 + 30) {
            for x in (width / 2 - 40)..(width / 2 + 40) {
                let i = y * width + x;
                let d = map.depth[i];
                let t = truth_ref[i];
                if d > 0.0 && t > 0.0 {
                    errs.push(f64::from((d - t).abs() / t));
                }
            }
        }
        errs.sort_by(f64::total_cmp);
        let med = errs.get(errs.len() / 2).copied().unwrap_or(1.0);
        (med, errs.len())
    };

    let (ungated_err, _) = center_median_err(&ungated_map);
    let (gated_err, gated_count) = center_median_err(&gated_map);
    assert!(
        gated_count > 4000 && gated_err < 0.015,
        "gated center error too high: err={gated_err:.4}, count={gated_count}"
    );
    assert!(
        gated_err < ungated_err * 0.5,
        "expected parallax gating to dramatically improve forward-epipole accuracy: gated={gated_err:.4}, ungated={ungated_err:.4}"
    );

    // Fallback safety: when ONLY the small forward-motion views exist (no
    // sibling passes min_perp_baseline_m), the min_views largest-parallax
    // fallback still preserves coverage instead of clearing the frame.
    let mut fallback_map = DepthMap::new();
    let report = PlaneSweep::new(PlaneSweepConfig {
        min_perp_baseline_m: 0.25,
        min_views: 1,
        ..base_cfg
    })
    .compute(&cal, make_ref(), &neighbours[1..], &mut fallback_map)
    .unwrap();
    assert!(
        report.valid > width * height / 2,
        "fallback should retain coverage when no view clears min_perp_baseline_m: valid={}",
        report.valid
    );
}

#[test]
fn cross_camera_consistency_filter_supports_per_view_calibrations() {
    let (cal_a, wa, ha) = pinhole();
    let (cal_b, wb, hb) = wide_fisheye_320x200();
    let pose_a = pose_ypr([0.0, 0.0, 0.0], 0.0, 0.0, 0.0);
    let pose_b = pose_ypr(
        [0.30, 0.0, 0.0],
        -18.0f64.to_radians(),
        0.0,
        core::f64::consts::PI,
    );

    let scene = planes_and_box();
    let (img_a, truth_a) = scene.render(&cal_a, &pose_a, wa, ha);
    let (img_b, _) = scene.render(&cal_b, &pose_b, wb, hb);

    let cfg = PlaneSweepConfig {
        min_depth: 1.0,
        max_depth: 8.0,
        planes: 96,
        best_views: 1,
        min_views: 1,
        grid_step: 2,
        plane_step: 2,
        ..PlaneSweepConfig::default()
    };
    let mut map_a = DepthMap::new();
    PlaneSweep::new(cfg)
        .compute(
            &cal_a,
            SweepView::new(BorrowedLuma::tight_grey(&img_a, wa, ha).unwrap(), pose_a),
            &[SweepView::with_calibration(
                BorrowedLuma::tight_grey(&img_b, wb, hb).unwrap(),
                pose_b,
                &cal_b,
            )],
            &mut map_a,
        )
        .unwrap();

    let mut map_b = DepthMap::new();
    PlaneSweep::new(cfg)
        .compute(
            &cal_b,
            SweepView::new(BorrowedLuma::tight_grey(&img_b, wb, hb).unwrap(), pose_b),
            &[SweepView::with_calibration(
                BorrowedLuma::tight_grey(&img_a, wa, ha).unwrap(),
                pose_a,
                &cal_a,
            )],
            &mut map_b,
        )
        .unwrap();

    let mut filtered = map_a.clone();
    let mut agreeing = Vec::new();
    let mut filter = ConsistencyFilter::new(ConsistencyConfig {
        max_reprojection_px: 2.0,
        max_relative_depth: 0.03,
        min_views: 1,
        ..ConsistencyConfig::default()
    });
    let kept = filter
        .apply(
            &cal_a,
            &mut filtered,
            pose_a,
            &[PosedDepth::with_calibration(&map_b, pose_b, &cal_b)],
            &mut agreeing,
        )
        .unwrap();
    assert_eq!(kept, filtered.valid_count());
    let s = stats(&filtered, &truth_a);
    assert!(
        s.coverage > 0.70 && s.within_3 > 0.94 && s.median < 0.015,
        "cross-camera consistency stats: {s:?}"
    );

    // Corrupted sibling depth (+25% off) must be rejected cleanly.
    let mut bad_b = map_b.clone();
    for d in &mut bad_b.depth {
        *d *= 1.25;
    }
    let mut rejected = map_a.clone();
    let kept_bad = filter
        .apply(
            &cal_a,
            &mut rejected,
            pose_a,
            &[PosedDepth::with_calibration(&bad_b, pose_b, &cal_b)],
            &mut agreeing,
        )
        .unwrap();
    assert!(
        kept_bad < map_a.valid_count() / 20,
        "corrupted sibling depth should be rejected: kept={kept_bad} of {}",
        map_a.valid_count()
    );
}

#[test]
fn rig_overlap_handles_pinhole_and_fisheye_mixed_cameras() {
    let (cal_pin, wp, hp) = pinhole();
    let (cal_fish, wf, hf) = wide_fisheye_320x200();
    let cameras = [
        RigCameraSpec {
            calibration: cal_pin,
            width: wp,
            height: hp,
            rig_from_camera: pose([0.0, 0.0, 0.0], 0.0, 0.0),
        },
        RigCameraSpec {
            calibration: cal_fish,
            width: wf,
            height: hf,
            rig_from_camera: pose([0.25, 0.0, 0.0], -10.0f64.to_radians(), 0.0),
        },
    ];
    let pairs = discover_rig_overlaps(&cameras, &RigOverlapConfig::default());
    assert_eq!(pairs.len(), 2);
    // Narrow-FOV pinhole sees almost all of its FOV inside the wide fisheye;
    // the reverse fraction equals the FOV ratio (~20%).
    assert!(pairs[0].overlap_fraction > 0.8, "{:?}", pairs[0]);
    assert!(
        pairs[1].overlap_fraction > 0.15 && pairs[1].overlap_fraction < 0.45,
        "{:?}",
        pairs[1]
    );
}
