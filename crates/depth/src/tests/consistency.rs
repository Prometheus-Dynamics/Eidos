//! The multi-view consistency check on plane-sweep depth maps.

use super::scene::pinhole;
use super::sweep::{config, planes_and_box, poses, render, stats, sweep_view};
use crate::{ConsistencyConfig, ConsistencyFilter, PosedDepth};

#[test]
fn consistent_depths_survive_and_wrong_ones_go() {
    crate::accel::conform_scalar(&["eidos.depth.depth_consistency"], || {
        let camera = pinhole();
        let rendered = render(&camera, &planes_and_box());
        let poses = poses();
        let maps: Vec<_> = (0..3)
            .map(|i| sweep_view(&camera, &rendered, i, config()))
            .collect();
        let before = stats(&maps[0], &rendered[0].1);
        let mut filtered = maps[0].clone();
        let others: Vec<PosedDepth<'_>> = (1..3)
            .map(|i| PosedDepth {
                map: &maps[i],
                reference_from_camera: poses[i],
                calibration: None,
            })
            .collect();
        let mut agreeing = Vec::new();
        let mut filter = ConsistencyFilter::new(ConsistencyConfig {
            max_relative_depth: 0.02,
            ..ConsistencyConfig::default()
        });
        let kept = filter
            .apply(&camera.0, &mut filtered, poses[0], &others, &mut agreeing)
            .unwrap();
        assert_eq!(kept, filtered.valid_count());
        let after = stats(&filtered, &rendered[0].1);
        assert!(after.coverage > 0.85, "{after:?}");
        assert!(
            after.within_3 > before.within_3 && after.within_3 > 0.995,
            "{before:?} {after:?}"
        );
        // A map that disagrees everywhere (every depth 20 % off) keeps nothing.
        let mut wrong = maps[1].clone();
        wrong.depth.iter_mut().for_each(|d| *d *= 1.2);
        let wrong_view = [PosedDepth {
            map: &wrong,
            reference_from_camera: poses[1],
            calibration: None,
        }];
        let mut again = maps[0].clone();
        let kept = filter
            .apply(&camera.0, &mut again, poses[0], &wrong_view, &mut agreeing)
            .unwrap();
        assert!(kept < maps[0].valid_count() / 50, "{kept}");
    });
}

#[test]
fn search_radius_preserves_grazing_angle_floor_depths() {
    use crate::DepthMap;
    use eidos_calibration::{
        PixelCoordinate, Point3, Se3Transform, Translation3, project_camera_point_checked,
        se3_compose, se3_identity, se3_inverse, transform_point, unproject_pixel,
    };

    let (camera, width, height) = pinhole();
    let pose_a = se3_identity();
    let pose_b = Se3Transform {
        rotation: pose_a.rotation,
        translation: Translation3 {
            x: 0.25,
            y: 0.0,
            z: 0.0,
        },
    };
    let b_from_a = se3_compose(se3_inverse(pose_b), pose_a);

    // Build a steep grazing-angle floor (y = 0.20 m below camera optical center,
    // optical y down) where each vertical pixel shifts depth by ~10% near the
    // horizon, plus shift view B's depth map by 1 pixel in v to simulate a
    // grazing-angle half-pixel rounding shift.
    let mut map_a = DepthMap::new();
    map_a.reset(width, height);
    let mut map_b = DepthMap::new();
    map_b.reset(width, height);
    for y in (height / 2 + 6)..height {
        for x in 0..width {
            let r = unproject_pixel(
                PixelCoordinate {
                    u: x as f64,
                    v: y as f64,
                },
                &camera,
            )
            .unwrap();
            if r.y > 0.02 {
                let z = 0.20 / r.y;
                if (0.4..=8.0).contains(&z) {
                    let i = y * width + x;
                    map_a.depth[i] = z as f32;
                    map_a.confidence[i] = 1.0;
                    // Place the true depth 1 pixel higher in map_b and put a
                    // grazing-shifted depth at the rounded pixel itself.
                    let p_b = transform_point(
                        &b_from_a,
                        Point3 {
                            x: r.x * z,
                            y: r.y * z,
                            z,
                        },
                    );
                    if let Some(px) = project_camera_point_checked(p_b, &camera) {
                        let bu = px.u.round() as isize;
                        let bv = px.v.round() as isize;
                        if bu >= 0 && bu < width as isize && bv >= 1 && bv < height as isize {
                            let bi = bv as usize * width + bu as usize;
                            // Rounded pixel has a grazing mismatch (+12%), while
                            // neighbour pixel (bv - 1) has the exact depth.
                            map_b.depth[bi] = (p_b.z * 1.12) as f32;
                            map_b.depth[bi - width] = p_b.z as f32;
                        }
                    }
                }
            }
        }
    }

    let mut agreeing = Vec::new();
    let other = [PosedDepth::new(&map_b, pose_b)];

    // With search_radius = 0, the rounded pixel's +12% grazing shift rejects the floor.
    let mut strict_map = map_a.clone();
    let mut strict = ConsistencyFilter::new(ConsistencyConfig {
        max_reprojection_px: 2.0,
        max_relative_depth: 0.05,
        min_views: 1,
        search_radius: 0,
    });
    let kept_strict = strict
        .apply(&camera, &mut strict_map, pose_a, &other, &mut agreeing)
        .unwrap();

    // With search_radius = 1, the 3x3 neighborhood recovers the grazing-angle floor.
    let mut radius_map = map_a.clone();
    let mut radius = ConsistencyFilter::new(ConsistencyConfig {
        max_reprojection_px: 2.0,
        max_relative_depth: 0.05,
        min_views: 1,
        search_radius: 1,
    });
    let kept_radius = radius
        .apply(&camera, &mut radius_map, pose_a, &other, &mut agreeing)
        .unwrap();

    assert!(
        kept_radius > kept_strict + 500 && kept_radius > map_a.valid_count() / 2,
        "radius=1 should recover grazing floor: kept_strict={kept_strict}, kept_radius={kept_radius}, total={}",
        map_a.valid_count()
    );

    // Real depth outliers (+30% everywhere in map_b) are still rejected at search_radius = 1.
    let mut wrong_b = map_b.clone();
    wrong_b.depth.iter_mut().for_each(|d| *d *= 1.35);
    let mut outlier_map = map_a.clone();
    let kept_outlier = radius
        .apply(
            &camera,
            &mut outlier_map,
            pose_a,
            &[PosedDepth::new(&wrong_b, pose_b)],
            &mut agreeing,
        )
        .unwrap();
    assert!(
        kept_outlier < kept_radius / 5,
        "search_radius=1 must still reject gross depth outliers: kept_outlier={kept_outlier} vs kept_radius={kept_radius}"
    );
}
