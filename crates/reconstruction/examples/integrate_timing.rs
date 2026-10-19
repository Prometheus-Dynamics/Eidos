//! Integration, raycasting and extraction times for 1280x800 depth at
//! 3 cm voxels, on one thread.
//!
//! ```text
//! cargo run --release -p eidos-reconstruction --example integrate_timing [frames]
//! ```
//!
//! The scene is a 6 x 5 x 3 m room holding a sphere and two boxes, rendered
//! as exact depth (and grey) images by a pinhole camera (fx = fy = 900, about
//! 70 degrees across) and an equidistant fisheye (fx = fy = 400, every pixel
//! within 90 degrees of the axis kept), 6 m range. For each lens the camera
//! walks `frames` poses (default 60) along an arc 1 cm and 0.3 degrees apart,
//! as a hand-held camera at 30 fps would; each frame is integrated once into
//! a fresh volume (first frame separately: it allocates most blocks). Then
//! the last frame is integrated again 10 times (steady state: no new
//! blocks), the volume is raycast at 1280x800 from the last pose 10 times,
//! and meshed, sampled as a cloud and written as binary PLY and web files 5
//! times each. Every time is the median, with the minimum in brackets.

#![allow(clippy::print_stdout)]

use std::time::{Duration, Instant};

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, PixelCoordinate,
    RotationMatrix3, Se3Transform, Translation3, unproject_pixel,
};
use eidos_reconstruction::{
    CloudConfig, CloudExtractor, DepthImage, ExtractionConfig, IntegrationConfig, MeshExtractor,
    PlyFormat, PointCloud, RaycastConfig, Raycaster, RenderedView, TriangleMesh, TsdfConfig,
    TsdfIntegrator, TsdfVolume, extract_surface_points, write_mesh_ply, write_mesh_web,
};

const W: usize = 1280;
const H: usize = 800;
const RANGE: f64 = 6.0;

type V3 = [f64; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(a: V3) -> V3 {
    let n = dot(a, a).sqrt();
    [a[0] / n, a[1] / n, a[2] / n]
}

enum Shape {
    Sphere(V3, f64),
    Box(V3, V3),
    Room(V3, V3),
}

/// The ray parameter of the nearest hit of `origin + s dir`, `s > 0`.
fn hit(shapes: &[Shape], origin: V3, dir: V3) -> Option<f64> {
    let mut best: Option<f64> = None;
    for shape in shapes {
        let s = match *shape {
            Shape::Sphere(c, r) => {
                let oc = sub(origin, c);
                let (a, b, cc) = (dot(dir, dir), 2.0 * dot(oc, dir), dot(oc, oc) - r * r);
                let disc = b * b - 4.0 * a * cc;
                (disc >= 0.0)
                    .then(|| (-b - disc.sqrt()) / (2.0 * a))
                    .filter(|&s| s > 0.0)
            }
            Shape::Box(lo, hi) | Shape::Room(lo, hi) => {
                let (mut near, mut far) = (f64::NEG_INFINITY, f64::INFINITY);
                for i in 0..3 {
                    let (t0, t1) = ((lo[i] - origin[i]) / dir[i], (hi[i] - origin[i]) / dir[i]);
                    near = near.max(t0.min(t1));
                    far = far.min(t0.max(t1));
                }
                match shape {
                    _ if near > far => None,
                    Shape::Room(..) => (near <= 0.0 && far > 0.0).then_some(far),
                    _ => (near > 0.0).then_some(near),
                }
            }
        };
        if let Some(s) = s {
            best = Some(best.map_or(s, |b: f64| b.min(s)));
        }
    }
    best
}

fn look_at(eye: V3, target: V3) -> Se3Transform {
    let z = unit(sub(target, eye));
    let x = unit(cross(z, [0.0, 0.0, 1.0]));
    let y = cross(z, x);
    Se3Transform {
        rotation: RotationMatrix3 {
            m: [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]],
        },
        translation: Translation3 {
            x: eye[0],
            y: eye[1],
            z: eye[2],
        },
    }
}

fn render(
    shapes: &[Shape],
    calibration: &CameraCalibration,
    pose: &Se3Transform,
) -> (Vec<f32>, Vec<u8>) {
    let m = pose.rotation.m;
    let o = [pose.translation.x, pose.translation.y, pose.translation.z];
    let mut depth = vec![0.0f32; W * H];
    let mut grey = vec![0u8; W * H];
    for y in 0..H {
        for x in 0..W {
            let Some(n) = unproject_pixel(
                PixelCoordinate {
                    u: x as f64,
                    v: y as f64,
                },
                calibration,
            ) else {
                continue;
            };
            let dir = [0, 1, 2].map(|i| m[i][0] * n.x + m[i][1] * n.y + m[i][2]);
            let per_depth = (n.x * n.x + n.y * n.y + 1.0).sqrt();
            if let Some(s) = hit(shapes, o, dir).filter(|s| s * per_depth <= RANGE) {
                depth[y * W + x] = s as f32;
                let p = [0, 1, 2].map(|i| o[i] + dir[i] * s);
                grey[y * W + x] =
                    (((p[0] * 4.0).floor() + (p[1] * 4.0).floor() + (p[2] * 4.0).floor())
                        .rem_euclid(2.0)
                        * 120.0
                        + 60.0) as u8;
            }
        }
    }
    (depth, grey)
}

fn stats(times: &mut [Duration]) -> String {
    times.sort();
    format!(
        "{:7.2} ms [{:.2}]",
        times[times.len() / 2].as_secs_f64() * 1e3,
        times[0].as_secs_f64() * 1e3
    )
}

fn time<T>(f: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let out = f();
    (out, start.elapsed())
}

fn main() {
    let frames: usize = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(60);
    let shapes = [
        Shape::Room([-3.0, -2.5, 0.0], [3.0, 2.5, 3.0]),
        Shape::Sphere([0.8, 0.6, 0.6], 0.5),
        Shape::Box([-1.6, -1.2, 0.0], [-0.6, -0.4, 0.8]),
        Shape::Box([0.5, -1.5, 0.0], [1.5, -0.9, 1.1]),
    ];
    let lenses = [
        (
            "pinhole",
            CameraCalibration {
                intrinsics: CameraIntrinsics {
                    fx: 900.0,
                    fy: 900.0,
                    cx: 639.5,
                    cy: 399.5,
                    skew: 0.0,
                },
                distortion: DistortionCoefficients {
                    k1: -0.05,
                    k2: 0.01,
                    ..Default::default()
                },
                undistort_iters: 20,
                lens_model: LensModel::Pinhole,
            },
        ),
        (
            "fisheye",
            CameraCalibration {
                intrinsics: CameraIntrinsics {
                    fx: 400.0,
                    fy: 400.0,
                    cx: 639.5,
                    cy: 399.5,
                    skew: 0.0,
                },
                distortion: DistortionCoefficients {
                    k1: 0.02,
                    k2: -0.005,
                    ..Default::default()
                },
                undistort_iters: 20,
                lens_model: LensModel::Fisheye,
            },
        ),
    ];
    println!(
        "1280x800 depth, 3 cm voxels (truncation 12 cm, 8^3 blocks), {frames} frames 1 cm apart, one thread"
    );
    for (lens, calibration) in &lenses {
        let poses: Vec<Se3Transform> = (0..frames)
            .map(|k| {
                let a = -0.6 + k as f64 * 0.01 / 2.2;
                look_at(
                    [2.2 * a.cos(), 2.2 * a.sin(), 1.5],
                    [0.0, 0.0, 0.8 + 0.002 * k as f64],
                )
            })
            .collect();
        let images: Vec<(Vec<f32>, Vec<u8>)> = poses
            .iter()
            .map(|p| render(&shapes, calibration, p))
            .collect();
        let valid = images[0].0.iter().filter(|&&d| d > 0.0).count();

        let mut volume = TsdfVolume::new(TsdfConfig::with_voxel_size(0.03)).expect("volume");
        let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
        let image = |i: usize| {
            DepthImage::tight(&images[i].0, W, H)
                .and_then(|d| d.with_grey(&images[i].1, W))
                .expect("image")
        };
        // The ray table is built on the first call; time it apart.
        let (_, rays) = time(|| {
            integrator
                .integrate(
                    &mut TsdfVolume::new(TsdfConfig::with_voxel_size(0.03)).expect("volume"),
                    &image(0),
                    calibration,
                    &poses[0],
                )
                .expect("integrate")
        });
        let (first, first_time) = time(|| {
            integrator
                .integrate(&mut volume, &image(0), calibration, &poses[0])
                .expect("integrate")
        });
        let mut walk = Vec::new();
        let mut new_blocks = 0;
        for i in 1..frames {
            let (report, t) = time(|| {
                integrator
                    .integrate(&mut volume, &image(i), calibration, &poses[i])
                    .expect("integrate")
            });
            new_blocks += report.new_blocks;
            walk.push(t);
        }
        let last = frames - 1;
        let mut steady = Vec::new();
        let mut report = first;
        for _ in 0..10 {
            let (r, t) = time(|| {
                integrator
                    .integrate(&mut volume, &image(last), calibration, &poses[last])
                    .expect("integrate")
            });
            report = r;
            steady.push(t);
        }
        println!("\n{lens}: {valid} valid pixels per frame");
        println!(
            "  first frame (ray table built before) {:7.2} ms, {} blocks; ray table {:.2} ms",
            first_time.as_secs_f64() * 1e3,
            first.new_blocks,
            rays.as_secs_f64() * 1e3
        );
        println!(
            "  walking frames                       {}  ({} new blocks over {} frames)",
            stats(&mut walk),
            new_blocks,
            frames - 1
        );
        println!(
            "  steady state (same view again)       {}  ({} blocks visited, {} voxel updates)",
            stats(&mut steady),
            report.visited_blocks,
            report.updated_voxels
        );
        println!(
            "  volume: {} blocks, {:.1} MB",
            volume.block_count(),
            volume.memory_bytes() as f64 / 1e6
        );

        let mut raycaster = Raycaster::new();
        let mut view = RenderedView::default();
        let config = RaycastConfig {
            max_depth: 6.0,
            ..RaycastConfig::default()
        };
        let mut render_times = Vec::new();
        for _ in 0..10 {
            let (_, t) = time(|| {
                raycaster
                    .render(&volume, calibration, &poses[last], W, H, &config, &mut view)
                    .expect("render")
            });
            render_times.push(t);
        }
        let truth = &images[last].0;
        let mut errors: Vec<f32> = truth
            .iter()
            .zip(&view.depth)
            .filter(|&(&t, &r)| t > 0.0 && r > 0.0)
            .map(|(&t, &r)| (t - r).abs())
            .collect();
        errors.sort_by(f32::total_cmp);
        let hits = view.hits();
        println!(
            "  raycast 1280x800                     {}  ({} hits; depth error median {:.2} mm, p90 {:.2} mm)",
            stats(&mut render_times),
            hits,
            errors[errors.len() / 2] * 1e3,
            errors[errors.len() * 9 / 10] * 1e3
        );

        let mut mesh = TriangleMesh::default();
        let mut cloud = PointCloud::default();
        let (mut mesh_times, mut cloud_times, mut ply_times, mut web_times) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let (mut ply, mut web) = (Vec::new(), Vec::new());
        for _ in 0..5 {
            // A fresh extractor each time: a from-scratch extraction.
            mesh_times.push(
                time(|| {
                    MeshExtractor::new().extract(&volume, &ExtractionConfig::default(), &mut mesh)
                })
                .1,
            );
            cloud_times.push(
                time(|| extract_surface_points(&volume, &CloudConfig::default(), &mut cloud)).1,
            );
            ply.clear();
            ply_times
                .push(time(|| write_mesh_ply(&mesh, PlyFormat::BinaryLittleEndian, &mut ply)).1);
            web.clear();
            web_times.push(time(|| write_mesh_web(&mesh, &mut web)).1);
        }
        println!(
            "  marching cubes                       {}  ({} vertices, {} triangles)",
            stats(&mut mesh_times),
            mesh.vertex_count(),
            mesh.triangle_count()
        );
        println!(
            "  surface points                       {}  ({} points)",
            stats(&mut cloud_times),
            cloud.len()
        );
        println!(
            "  binary PLY                           {}  ({:.1} MB)",
            stats(&mut ply_times),
            ply.len() as f64 / 1e6
        );
        println!(
            "  web layout                           {}  ({:.1} MB)",
            stats(&mut web_times),
            web.len() as f64 / 1e6
        );

        // The same walk again, with a surface every 5 frames from extractors
        // kept across the calls (the first, cold, is reported apart).
        let mut inc_volume = TsdfVolume::new(TsdfConfig::with_voxel_size(0.03)).expect("volume");
        let mut inc_integrator =
            TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
        let mut mesher = MeshExtractor::new();
        let mut clouder = CloudExtractor::new();
        let mut inc_mesh = TriangleMesh::default();
        let mut inc_cloud = PointCloud::default();
        let (mut inc_mesh_times, mut inc_cloud_times, mut rebuilt) =
            (Vec::new(), Vec::new(), Vec::new());
        let mut cold = (Duration::ZERO, Duration::ZERO);
        for (i, pose) in poses.iter().enumerate() {
            inc_integrator
                .integrate(&mut inc_volume, &image(i), calibration, pose)
                .expect("integrate");
            if i % 5 != 4 {
                continue;
            }
            let mesh_time =
                time(|| mesher.extract(&inc_volume, &ExtractionConfig::default(), &mut inc_mesh)).1;
            let cloud_time =
                time(|| clouder.extract(&inc_volume, &CloudConfig::default(), &mut inc_cloud)).1;
            if i == 4 {
                cold = (mesh_time, cloud_time);
            } else {
                inc_mesh_times.push(mesh_time);
                inc_cloud_times.push(cloud_time);
                rebuilt.push(mesher.rebuilt_blocks());
            }
        }
        let mut full_mesh = TriangleMesh::default();
        let mut full_cloud = PointCloud::default();
        let (mut full_mesh_times, mut full_cloud_times) = (Vec::new(), Vec::new());
        for _ in 0..3 {
            full_mesh_times.push(
                time(|| {
                    MeshExtractor::new().extract(
                        &inc_volume,
                        &ExtractionConfig::default(),
                        &mut full_mesh,
                    )
                })
                .1,
            );
            full_cloud_times.push(
                time(|| {
                    extract_surface_points(&inc_volume, &CloudConfig::default(), &mut full_cloud)
                })
                .1,
            );
        }
        rebuilt.sort_unstable();
        let matches = inc_mesh == full_mesh && inc_cloud == full_cloud;
        println!(
            "  keyframes every 5 frames: first (cold) {:.2} ms mesh, {:.2} ms points; {} blocks in the volume",
            cold.0.as_secs_f64() * 1e3,
            cold.1.as_secs_f64() * 1e3,
            inc_volume.block_count()
        );
        println!(
            "    marching cubes, incremental          {}  (median {} blocks rebuilt)",
            stats(&mut inc_mesh_times),
            rebuilt.get(rebuilt.len() / 2).copied().unwrap_or(0)
        );
        println!(
            "    surface points, incremental          {}",
            stats(&mut inc_cloud_times)
        );
        println!(
            "    marching cubes, full (same volume)   {}",
            stats(&mut full_mesh_times)
        );
        println!(
            "    surface points, full (same volume)   {}",
            stats(&mut full_cloud_times)
        );
        println!(
            "    incremental output equals the full one: {}",
            if matches { "yes" } else { "NO" }
        );
    }
}
