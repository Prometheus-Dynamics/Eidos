//! Fusion and extraction against analytic ground truth: planes, spheres
//! and boxes rendered as exact depth images from known poses, through
//! both lens models.

mod common;

use common::*;
use eidos_calibration::CameraCalibration;
use eidos_reconstruction::{
    CloudConfig, DepthImage, ExtractionConfig, IntegrationConfig, MeshExtractor, PointCloud,
    RaycastConfig, Raycaster, RenderedView, TriangleMesh, TsdfConfig, TsdfIntegrator, TsdfVolume,
    extract_surface_points,
};

const W: usize = 320;
const H: usize = 240;

fn lenses() -> [(&'static str, CameraCalibration); 2] {
    [("pinhole", pinhole(W, H)), ("fisheye", fisheye(W, H))]
}

fn integrate_views(
    volume: &mut TsdfVolume,
    integrator: &mut TsdfIntegrator,
    scene: &Scene,
    calibration: &CameraCalibration,
    poses: &[eidos_calibration::Se3Transform],
    grey: impl Fn(V3) -> u8 + Copy,
) {
    for pose in poses {
        let (depth, greys) = render(scene, calibration, pose, W, H, grey);
        let image = DepthImage::tight(&depth, W, H)
            .and_then(|i| i.with_grey(&greys, W))
            .expect("image");
        integrator
            .integrate(volume, &image, calibration, pose)
            .expect("integrate");
    }
}

fn extract(volume: &TsdfVolume) -> TriangleMesh {
    let mut mesh = TriangleMesh::default();
    MeshExtractor::new().extract(volume, &ExtractionConfig::default(), &mut mesh);
    mesh
}

#[test]
fn a_plane_from_one_view_is_flat_and_complete() {
    for (lens, calibration) in lenses() {
        let voxel = 0.02f32;
        let plane = Shape::Plane {
            point: [0.0, 0.0, 0.0],
            normal: unit([0.3, -0.2, 1.0]),
        };
        let scene = Scene {
            shapes: vec![plane],
        };
        let pose = look_at([0.4, -0.3, 1.8], [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let mut volume = TsdfVolume::new(TsdfConfig::with_voxel_size(voxel)).expect("volume");
        let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
        integrate_views(
            &mut volume,
            &mut integrator,
            &scene,
            &calibration,
            &[pose; 3],
            |_| 128,
        );
        let mesh = extract(&volume);
        assert!(
            mesh.vertex_count() > 1000,
            "{lens}: {} vertices",
            mesh.vertex_count()
        );
        let mut errors: Vec<f64> = mesh
            .positions
            .iter()
            .map(|&p| plane.distance(f64x3(p)) / f64::from(voxel))
            .collect();
        let mean = errors.iter().sum::<f64>() / errors.len() as f64;
        let p99 = quantile(&mut errors, 0.99);
        let max = quantile(&mut errors, 1.0);
        // The worst vertices sit on the edge of what the view measured.
        assert!(
            mean < 0.02 && p99 < 0.1 && max < 0.75,
            "{lens}: plane error mean {mean:.4} p99 {p99:.4} max {max:.4} voxels"
        );

        // Completeness: rendered from the same pose, the model covers the
        // image the plane filled.
        let (truth, _) = render(&scene, &calibration, &pose, W, H, |_| 0);
        let mut view = RenderedView::default();
        Raycaster::new()
            .render(
                &volume,
                &calibration,
                &pose,
                W,
                H,
                &RaycastConfig::default(),
                &mut view,
            )
            .expect("render");
        // The TSDF needs observed voxels on both sides of a cube, so the
        // model ends about a voxel inside the image border: count the
        // pixels at least 10 px in.
        let interior =
            |i: usize| (10..W - 10).contains(&(i % W)) && (10..H - 10).contains(&(i / W));
        let seen = (0..W * H)
            .filter(|&i| interior(i) && truth[i] > 0.0)
            .count();
        let close = (0..W * H)
            .filter(|&i| {
                interior(i)
                    && truth[i] > 0.0
                    && view.depth[i] > 0.0
                    && (truth[i] - view.depth[i]).abs() < 0.1 * voxel
            })
            .count();
        let completeness = close as f64 / seen as f64;
        assert!(
            completeness > 0.99,
            "{lens}: completeness {completeness:.4}"
        );
    }
}

fn check_sphere(lens: &str, calibration: &CameraCalibration) {
    let voxel = 0.02f32;
    let centre = [0.1, -0.05, 0.02];
    let radius = 0.4;
    let sphere = Shape::Sphere { centre, radius };
    let scene = Scene {
        shapes: vec![sphere],
    };
    let poses = orbit(centre, 1.3, 5, 6);
    let mut volume = TsdfVolume::new(TsdfConfig::with_voxel_size(voxel)).expect("volume");
    let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
    // Grey: dark below the centre, light above.
    let grey = move |p: V3| if p[2] < centre[2] { 40 } else { 220 };
    integrate_views(
        &mut volume,
        &mut integrator,
        &scene,
        calibration,
        &poses,
        grey,
    );
    let mesh = extract(&volume);

    assert_closed(&mesh);
    let (euler, components) = euler_and_components(&mesh);
    assert_eq!(
        (euler, components),
        (2, 1),
        "{lens}: Euler characteristic and components"
    );

    let mut errors: Vec<f64> = mesh
        .positions
        .iter()
        .map(|&p| sphere.distance(f64x3(p)) / f64::from(voxel))
        .collect();
    let mean = errors.iter().sum::<f64>() / errors.len() as f64;
    let max = quantile(&mut errors, 1.0);
    assert!(
        mean < 0.06 && max < 0.4,
        "{lens}: sphere error mean {mean:.4} max {max:.4} voxels"
    );

    // Normals: the gradient's and the triangles' winding face outwards.
    let mut normal_dots: Vec<f64> = mesh
        .positions
        .iter()
        .zip(&mesh.normals)
        .map(|(&p, &n)| dot(f64x3(n), sphere.normal(f64x3(p))))
        .collect();
    let worst_normal = quantile(&mut normal_dots, 0.0);
    let p01_normal = quantile(&mut normal_dots, 0.01);
    // Projective distances scale with each view's angle to the surface,
    // which tilts the TSDF's gradient by up to about 25 degrees where
    // different voxels average different views.
    assert!(
        worst_normal > 0.85 && p01_normal > 0.94,
        "{lens}: normal agreement worst {worst_normal:.4}, 1st percentile {p01_normal:.4}"
    );
    let inward = mesh
        .triangles
        .iter()
        .filter(|t| {
            let [a, b, c] = t.map(|i| f64x3(mesh.positions[i as usize]));
            let n = cross(sub(b, a), sub(c, a));
            let mid = scale(add(add(a, b), c), 1.0 / 3.0);
            dot(n, sphere.normal(mid)) < 0.0
        })
        .count();
    assert_eq!(inward, 0, "{lens}: triangles wound inwards");

    // Completeness: every point of the true sphere has a vertex within a voxel.
    let grid = PointGrid::new(mesh.positions.iter().map(|&p| f64x3(p)), f64::from(voxel));
    let missing = fibonacci_sphere(4000)
        .into_iter()
        .filter(|&u| {
            grid.nearest_within_cell(add(centre, scale(u, radius)))
                .is_none()
        })
        .count();
    assert_eq!(
        missing, 0,
        "{lens}: sphere points without a vertex within a voxel"
    );

    // Grey follows the pattern away from its boundary.
    let wrong_grey = mesh
        .positions
        .iter()
        .zip(&mesh.grey)
        .filter(|&(&p, &g)| {
            let z = f64::from(p[2]) - centre[2];
            (z < -0.05 && g.abs_diff(40) > 2) || (z > 0.05 && g.abs_diff(220) > 2)
        })
        .count();
    assert_eq!(wrong_grey, 0, "{lens}: vertices with the wrong grey");

    // The surface voxels as points lie on the sphere with radial normals.
    let mut cloud = PointCloud::default();
    extract_surface_points(&volume, &CloudConfig::default(), &mut cloud);
    // About one point per voxel of surface (4 pi r^2 / s^2 = 5,027).
    assert!(
        (4000..8000).contains(&cloud.len()),
        "{lens}: {} points",
        cloud.len()
    );
    let mut cloud_errors: Vec<f64> = cloud
        .positions
        .iter()
        .map(|&p| sphere.distance(f64x3(p)) / f64::from(voxel))
        .collect();
    let cloud_p99 = quantile(&mut cloud_errors, 0.99);
    let cloud_max = quantile(&mut cloud_errors, 1.0);
    assert!(
        cloud_p99 < 0.25 && cloud_max < 0.6,
        "{lens}: cloud error p99 {cloud_p99:.4} max {cloud_max:.4} voxels"
    );
    let mut cloud_dots: Vec<f64> = cloud
        .positions
        .iter()
        .zip(&cloud.normals)
        .map(|(&p, &n)| dot(f64x3(n), sphere.normal(f64x3(p))))
        .collect();
    let cloud_worst = quantile(&mut cloud_dots, 0.0);
    let cloud_p01 = quantile(&mut cloud_dots, 0.01);
    assert!(
        cloud_worst > 0.85 && cloud_p01 > 0.94,
        "{lens}: cloud normal agreement worst {cloud_worst:.4}, 1st percentile {cloud_p01:.4}"
    );
}

#[test]
fn a_sphere_seen_from_around_is_closed_accurate_and_complete_pinhole() {
    check_sphere("pinhole", &pinhole(W, H));
}

#[test]
fn a_sphere_seen_from_around_is_closed_accurate_and_complete_fisheye() {
    check_sphere("fisheye", &fisheye(W, H));
}

#[test]
fn a_box_seen_from_around_is_closed_and_accurate() {
    for (lens, calibration) in lenses() {
        let voxel = 0.025f32;
        let shape = Shape::Box {
            min: [-0.41, -0.29, -0.2],
            max: [0.38, 0.31, 0.21],
        };
        let scene = Scene {
            shapes: vec![shape],
        };
        let poses = orbit([0.0, 0.0, 0.0], 1.6, 5, 8);
        let mut volume = TsdfVolume::new(TsdfConfig::with_voxel_size(voxel)).expect("volume");
        let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
        integrate_views(
            &mut volume,
            &mut integrator,
            &scene,
            &calibration,
            &poses,
            |_| 100,
        );
        let mesh = extract(&volume);
        assert_closed(&mesh);
        assert_eq!(euler_and_components(&mesh), (2, 1), "{lens}");
        let (min, max) = ([-0.41, -0.29, -0.2], [0.38, 0.31, 0.21]);
        let truncation = f64::from(volume.config().truncation);
        let mut errors: Vec<f64> = Vec::new();
        let mut face_errors: Vec<f64> = Vec::new();
        for &p in &mesh.positions {
            let p = f64x3(p);
            let error = shape.distance(p) / f64::from(voxel);
            errors.push(error);
            // Distance to the nearest edge: the second-nearest face plane.
            let mut planes: Vec<f64> = (0..3)
                .flat_map(|i| [(p[i] - min[i]).abs(), (p[i] - max[i]).abs()])
                .collect();
            planes.sort_by(f64::total_cmp);
            if planes[1] > truncation + f64::from(voxel) {
                face_errors.push(error);
            }
        }
        // More than a truncation distance from the edges the faces are
        // flat. Within it, rays that reach a voxel through the
        // neighbouring face mark it as behind the surface, so edges and
        // corners round off by up to about a voxel.
        let face_median = quantile(&mut face_errors, 0.5);
        let face_p99 = quantile(&mut face_errors, 0.99);
        let face_max = quantile(&mut face_errors, 1.0);
        let p95 = quantile(&mut errors, 0.95);
        let worst = quantile(&mut errors, 1.0);
        assert!(
            face_errors.len() > 200,
            "{lens}: {} face vertices",
            face_errors.len()
        );
        assert!(
            face_median < 0.06 && face_p99 < 0.4 && face_max < 0.5 && p95 < 0.35 && worst < 0.6,
            "{lens}: box error on faces median {face_median:.4} p99 {face_p99:.4} max {face_max:.4}, overall p95 {p95:.4} max {worst:.4} voxels"
        );
    }
}

/// A wall seen at 2 m moves back to 3 m. With carving, the new views
/// clear the old wall's voxels; without, the old surface stays.
#[test]
fn free_space_carving_removes_a_surface_that_moved_away() {
    for (lens, calibration) in lenses() {
        let voxel = 0.03f32;
        let pose = look_at([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]);
        let near = Scene {
            shapes: vec![Shape::Plane {
                point: [0.0, 0.0, 2.0],
                normal: [0.0, 0.0, -1.0],
            }],
        };
        let far = Scene {
            shapes: vec![Shape::Plane {
                point: [0.0, 0.0, 3.0],
                normal: [0.0, 0.0, -1.0],
            }],
        };
        for carving in [true, false] {
            let mut volume = TsdfVolume::new(TsdfConfig::with_voxel_size(voxel)).expect("volume");
            let config = IntegrationConfig {
                free_space_carving: carving,
                ..IntegrationConfig::default()
            };
            let mut integrator = TsdfIntegrator::new(config).expect("integrator");
            integrate_views(
                &mut volume,
                &mut integrator,
                &near,
                &calibration,
                &[pose; 5],
                |_| 0,
            );
            integrate_views(
                &mut volume,
                &mut integrator,
                &far,
                &calibration,
                &[pose; 10],
                |_| 0,
            );
            let mesh = extract(&volume);
            // Only where the new views measure the far wall (within the
            // sensor range of 6 m, 60 degrees off axis): elsewhere nothing
            // was observed, so nothing is carved.
            let stale = mesh
                .positions
                .iter()
                .filter(|p| (p[2] - 2.0).abs() < 0.1 && p[0].hypot(p[1]) < 3.0)
                .count();
            let current = mesh
                .positions
                .iter()
                .filter(|p| (p[2] - 3.0).abs() < 0.1)
                .count();
            assert!(
                current > 500,
                "{lens} carving {carving}: {current} vertices on the new wall"
            );
            if carving {
                assert_eq!(stale, 0, "{lens}: the old wall survived carving");
            } else {
                assert!(
                    stale > 500,
                    "{lens}: without carving the old wall should stay ({stale})"
                );
            }
        }
    }
}

#[test]
fn weights_stop_at_the_cap_and_the_newest_view_keeps_its_share() {
    let calibration = pinhole(W, H);
    let voxel = 0.03f32;
    let cap = 8.0;
    let config = TsdfConfig {
        max_weight: cap,
        ..TsdfConfig::with_voxel_size(voxel)
    };
    let pose = look_at([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]);
    let wall = |z: f64| Scene {
        shapes: vec![Shape::Plane {
            point: [0.0, 0.0, z],
            normal: [0.0, 0.0, -1.0],
        }],
    };
    let mut volume = TsdfVolume::new(config).expect("volume");
    let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
    integrate_views(
        &mut volume,
        &mut integrator,
        &wall(2.0),
        &calibration,
        &[pose; 30],
        |_| 0,
    );
    let max_weight = (0..volume.block_count())
        .flat_map(|b| volume.block_voxels(b).map(|v| v.weight).collect::<Vec<_>>())
        .fold(0.0f32, f32::max);
    assert_eq!(max_weight, cap);
    // Move the wall one voxel back: each view moves a capped voxel's value
    // by 1/(cap+1) of the change, so the surface follows within a few views.
    integrate_views(
        &mut volume,
        &mut integrator,
        &wall(2.0 + f64::from(voxel)),
        &calibration,
        &[pose; 40],
        |_| 0,
    );
    let mut view = RenderedView::default();
    Raycaster::new()
        .render(
            &volume,
            &calibration,
            &pose,
            W,
            H,
            &RaycastConfig::default(),
            &mut view,
        )
        .expect("render");
    let centre = view.depth[H / 2 * W + W / 2];
    assert!(
        (centre - (2.0 + voxel)).abs() < 0.05 * voxel,
        "centre depth {centre}"
    );
}

#[test]
fn zero_weight_pixels_are_skipped() {
    let calibration = pinhole(W, H);
    let pose = look_at([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]);
    let scene = Scene {
        shapes: vec![Shape::Plane {
            point: [0.0, 0.0, 2.0],
            normal: [0.0, 0.0, -1.0],
        }],
    };
    let (depth, _) = render(&scene, &calibration, &pose, W, H, |_| 0);
    // Weight zero on the left half of the image.
    let weights: Vec<f32> = (0..W * H)
        .map(|i| if i % W < W / 2 { 0.0 } else { 1.0 })
        .collect();
    let image = DepthImage::tight(&depth, W, H)
        .and_then(|i| i.with_weight(&weights))
        .expect("image");
    let mut volume = TsdfVolume::new(TsdfConfig::with_voxel_size(0.03)).expect("volume");
    let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
    let report = integrator
        .integrate(&mut volume, &image, &calibration, &pose)
        .expect("integrate");
    assert_eq!(report.valid_pixels, W * H / 2);
    let mesh = extract(&volume);
    assert!(mesh.vertex_count() > 300);
    // In the camera (reference) frame x grows to the right of the image.
    let left = mesh.positions.iter().filter(|p| p[0] < -0.1).count();
    assert_eq!(left, 0, "vertices from zero-weight pixels");
}

#[test]
fn raycasting_from_a_new_pose_matches_the_scene() {
    // The scalar lane's evidence for reconstruction.tsdf_raycast.
    let check = || {
        for (lens, calibration) in lenses() {
            let voxel = 0.03f32;
            let scene = Scene {
                shapes: vec![
                    Shape::Room {
                        min: [-2.0, -1.5, -0.2],
                        max: [2.0, 1.5, 2.4],
                    },
                    Shape::Sphere {
                        centre: [0.4, 0.3, 0.6],
                        radius: 0.35,
                    },
                    Shape::Box {
                        min: [-1.0, -0.6, -0.2],
                        max: [-0.4, 0.1, 0.5],
                    },
                ],
            };
            let target = [0.0, 0.0, 0.5];
            let mut poses = Vec::new();
            for k in 0..12 {
                let a = k as f64 / 12.0 * std::f64::consts::TAU;
                poses.push(look_at(
                    [1.3 * a.cos(), 1.0 * a.sin(), 1.4],
                    target,
                    [0.0, 0.0, 1.0],
                ));
            }
            let mut volume = TsdfVolume::new(TsdfConfig::with_voxel_size(voxel)).expect("volume");
            let mut integrator =
                TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
            integrate_views(
                &mut volume,
                &mut integrator,
                &scene,
                &calibration,
                &poses,
                |_| 90,
            );

            let novel = look_at([0.5, -0.7, 1.2], [0.1, 0.2, 0.4], [0.0, 0.0, 1.0]);
            let (truth, _) = render(&scene, &calibration, &novel, W, H, |_| 0);
            let mut view = RenderedView::default();
            Raycaster::new()
                .render(
                    &volume,
                    &calibration,
                    &novel,
                    W,
                    H,
                    &RaycastConfig::default(),
                    &mut view,
                )
                .expect("render");
            let mut errors = Vec::new();
            let mut misses = 0;
            let mut normal_errors = 0;
            let pose_m = novel.rotation.m;
            let origin = [
                novel.translation.x,
                novel.translation.y,
                novel.translation.z,
            ];
            for y in 0..H {
                for x in 0..W {
                    let t = truth[y * W + x];
                    if t <= 0.0 {
                        continue;
                    }
                    let r = view.depth[y * W + x];
                    if r <= 0.0 {
                        misses += 1;
                        continue;
                    }
                    errors.push(f64::from((r - t).abs() / voxel));
                    // The rendered normal (camera frame) against the shape's.
                    let n = f64x3(view.normals[y * W + x]);
                    let n_ref = [0, 1, 2]
                        .map(|i| pose_m[i][0] * n[0] + pose_m[i][1] * n[1] + pose_m[i][2] * n[2]);
                    let ray = eidos_calibration::unproject_pixel(
                        eidos_calibration::PixelCoordinate {
                            u: x as f64,
                            v: y as f64,
                        },
                        &calibration,
                    )
                    .expect("ray");
                    let dir = [0, 1, 2]
                        .map(|i| pose_m[i][0] * ray.x + pose_m[i][1] * ray.y + pose_m[i][2]);
                    let p = add(origin, scale(dir, f64::from(t)));
                    let (_, shape) = scene.hit(origin, dir).expect("hit");
                    if dot(n_ref, scene.shapes[shape].normal(p)) < 0.9 {
                        normal_errors += 1;
                    }
                }
            }
            let seen = errors.len() + misses;
            let p90 = quantile(&mut errors, 0.9);
            let median = quantile(&mut errors, 0.5);
            // The fisheye's novel view takes in floor and ceiling that no
            // training view saw.
            assert!(
                misses * 20 < seen,
                "{lens}: {misses} of {seen} pixels missed"
            );
            let p75 = quantile(&mut errors, 0.75);
            // The tail is the rounded room corners and object edges.
            assert!(
                median < 0.02 && p75 < 0.1 && p90 < 0.2,
                "{lens}: depth error median {median:.4} p75 {p75:.4} p90 {p90:.4} voxels"
            );
            assert!(
                normal_errors * 20 < seen,
                "{lens}: {normal_errors} of {seen} normals off by over 25 degrees"
            );
        }
    };
    let recorded = std::env::var_os("ACCEL_SCALAR_LANE").is_some()
        && ["eidos.reconstruction.tsdf_raycast"].iter().all(|op| {
            daedalus_accel::conform(op, daedalus_accel::Backend::Scalar, || {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(&check)).is_ok()
            })
        });
    if !recorded {
        check();
    }
}

#[test]
fn the_block_limit_drops_new_surface_and_reports_it() {
    let calibration = pinhole(W, H);
    let pose = look_at([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]);
    let scene = Scene {
        shapes: vec![Shape::Plane {
            point: [0.0, 0.0, 2.0],
            normal: [0.0, 0.0, -1.0],
        }],
    };
    let (depth, _) = render(&scene, &calibration, &pose, W, H, |_| 0);
    let image = DepthImage::tight(&depth, W, H).expect("image");
    let config = TsdfConfig {
        max_blocks: 10,
        ..TsdfConfig::with_voxel_size(0.03)
    };
    let mut volume = TsdfVolume::new(config).expect("volume");
    let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
    let report = integrator
        .integrate(&mut volume, &image, &calibration, &pose)
        .expect("integrate");
    assert_eq!(volume.block_count(), 10);
    assert_eq!(report.new_blocks, 10);
    assert!(report.dropped_blocks > 0);
}

#[test]
fn invalid_input_is_rejected() {
    assert!(TsdfVolume::new(TsdfConfig::with_voxel_size(0.0)).is_err());
    assert!(
        TsdfVolume::new(TsdfConfig {
            truncation: 0.01,
            ..TsdfConfig::with_voxel_size(0.03)
        })
        .is_err()
    );
    assert!(
        TsdfVolume::new(TsdfConfig {
            max_weight: f32::NAN,
            ..TsdfConfig::default()
        })
        .is_err()
    );
    assert!(
        TsdfIntegrator::new(IntegrationConfig {
            allocation_stride: 0,
            ..IntegrationConfig::default()
        })
        .is_err()
    );
    assert!(
        TsdfIntegrator::new(IntegrationConfig {
            min_depth: 2.0,
            max_depth: 1.0,
            ..IntegrationConfig::default()
        })
        .is_err()
    );
    let depth = vec![1.0f32; 100];
    assert!(DepthImage::new(&depth, 10, 11, 10).is_err());
    assert!(DepthImage::new(&depth, 10, 10, 9).is_err());
    let image = DepthImage::tight(&depth, 10, 10).expect("image");
    assert!(image.with_grey(&[0u8; 99], 10).is_err());
    assert!(image.with_weight(&[1.0f32; 50]).is_err());
    let mut volume = TsdfVolume::new(TsdfConfig::default()).expect("volume");
    let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
    let mut pose = look_at([0.0; 3], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]);
    pose.translation.x = f64::NAN;
    assert!(
        integrator
            .integrate(&mut volume, &image, &pinhole(10, 10), &pose)
            .is_err()
    );
    let mut view = RenderedView::default();
    assert!(
        Raycaster::new()
            .render(
                &volume,
                &pinhole(10, 10),
                &pose,
                0,
                10,
                &RaycastConfig::default(),
                &mut view
            )
            .is_err()
    );
}
