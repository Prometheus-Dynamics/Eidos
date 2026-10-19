//! Surface extraction on a large volume: a room scanned by noisy depth at
//! 4 cm voxels, so the volume holds a shell of tens of thousands of blocks.
//! Marching cubes and surface points are timed from scratch, and marching
//! cubes again after each of a few more integrated frames from one extractor
//! kept across the calls (a live viewer's keyframes).
//!
//! ```text
//! cargo run --release -p eidos-reconstruction --example surface_timing [frames]
//! ```
//!
//! The room is 8 x 6 x 3 m with a sphere and a box in it; each frame is a
//! 1280x800 pinhole depth image (fx = 900) from a random pose inside the
//! room, with about 3 cm of depth noise and 5 % dropout. Every time is the
//! median of the runs with the minimum in brackets.

#![allow(clippy::print_stdout)]

use std::time::{Duration, Instant};

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, PixelCoordinate,
    RotationMatrix3, Se3Transform, Translation3, unproject_pixel,
};
use eidos_reconstruction::{
    CloudConfig, DepthImage, ExtractionConfig, IntegrationConfig, MeshExtractor, PointCloud,
    TriangleMesh, TsdfConfig, TsdfIntegrator, TsdfVolume, extract_surface_points,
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

/// The nearest hit along `origin + s dir`, `s > 0`, against the room's
/// inside (seen from within), a sphere and a box.
fn hit(origin: V3, dir: V3) -> Option<f64> {
    let (room_lo, room_hi) = ([-4.0, -3.0, 0.0], [4.0, 3.0, 3.0]);
    let (mut near, mut far) = (f64::NEG_INFINITY, f64::INFINITY);
    for i in 0..3 {
        let (t0, t1) = (
            (room_lo[i] - origin[i]) / dir[i],
            (room_hi[i] - origin[i]) / dir[i],
        );
        near = near.max(t0.min(t1));
        far = far.min(t0.max(t1));
    }
    let mut best = (near <= 0.0 && far > 0.0).then_some(far);
    let mut consider = |s: Option<f64>| {
        if let Some(s) = s {
            best = Some(best.map_or(s, |b: f64| b.min(s)));
        }
    };
    let (c, r) = ([0.9, 0.6, 0.7], 0.55);
    let oc = sub(origin, c);
    let (a, b, cc) = (dot(dir, dir), 2.0 * dot(oc, dir), dot(oc, oc) - r * r);
    let disc = b * b - 4.0 * a * cc;
    consider(
        (disc >= 0.0)
            .then(|| (-b - disc.sqrt()) / (2.0 * a))
            .filter(|&s| s > 0.0),
    );
    let (lo, hi) = ([-1.8, -1.4, 0.0], [-0.7, -0.5, 1.2]);
    let (mut bn, mut bf) = (f64::NEG_INFINITY, f64::INFINITY);
    for i in 0..3 {
        let (t0, t1) = ((lo[i] - origin[i]) / dir[i], (hi[i] - origin[i]) / dir[i]);
        bn = bn.max(t0.min(t1));
        bf = bf.min(t0.max(t1));
    }
    consider((bn <= bf && bn > 0.0).then_some(bn));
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

/// A depth image of the room from `pose`, with noise and dropout from `rng`.
fn render(calibration: &CameraCalibration, pose: &Se3Transform, rng: &mut u64) -> Vec<f32> {
    let m = pose.rotation.m;
    let o = [pose.translation.x, pose.translation.y, pose.translation.z];
    let mut depth = vec![0.0f32; W * H];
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
            *rng = rng
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let r = (*rng >> 11) as f64 / (1u64 << 53) as f64;
            if r < 0.05 {
                continue;
            }
            if let Some(s) = hit(o, dir).filter(|s| s * per_depth <= RANGE) {
                let noise = 0.03 * (((*rng >> 40) as f64 / (1u64 << 24) as f64) - 0.5);
                depth[y * W + x] = (s + noise) as f32;
            }
        }
    }
    depth
}

fn stats(times: &mut [Duration]) -> String {
    times.sort();
    format!(
        "{:8.2} ms [{:.2}]",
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
        .unwrap_or(120);
    let calibration = CameraCalibration {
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
    };
    let mut rng = 0x2545_f491_4f6c_dd1du64;
    let mut next = |lo: f64, hi: f64| {
        rng = rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        lo + (hi - lo) * ((rng >> 11) as f64 / (1u64 << 53) as f64)
    };
    let mut poses = Vec::new();
    for _ in 0..frames + 8 {
        let eye = [next(-3.0, 3.0), next(-2.5, 2.5), next(0.8, 1.8)];
        let target = [next(-3.5, 3.5), next(-2.5, 2.5), next(0.2, 1.5)];
        poses.push(look_at(eye, target));
    }
    let keyframes = 8;

    let mut volume = TsdfVolume::new(TsdfConfig::with_voxel_size(0.04)).expect("volume");
    let mut integrator = TsdfIntegrator::new(IntegrationConfig::default()).expect("integrator");
    let mut depth_rng = 0x9e37_79b9_7f4a_7c15u64;
    let mut integrate = |volume: &mut TsdfVolume, pose: &Se3Transform, rng: &mut u64| {
        let depth = render(&calibration, pose, rng);
        let image = DepthImage::tight(&depth, W, H).expect("image");
        integrator
            .integrate(volume, &image, &calibration, pose)
            .expect("integrate");
    };
    let (_, build) = time(|| {
        for pose in &poses[..frames] {
            integrate(&mut volume, pose, &mut depth_rng);
        }
    });
    println!(
        "{W}x{H} noisy depth, 4 cm voxels: {frames} frames integrated in {:.1} s",
        build.as_secs_f64()
    );
    println!(
        "volume: {} blocks, {:.1} MB",
        volume.block_count(),
        volume.memory_bytes() as f64 / 1e6
    );

    let mut mesh = TriangleMesh::default();
    let mut cloud = PointCloud::default();
    let mut mesh_times = Vec::new();
    let mut cloud_times = Vec::new();
    for _ in 0..15 {
        mesh_times.push(
            time(|| MeshExtractor::new().extract(&volume, &ExtractionConfig::default(), &mut mesh))
                .1,
        );
        cloud_times
            .push(time(|| extract_surface_points(&volume, &CloudConfig::default(), &mut cloud)).1);
    }
    println!(
        "  marching cubes, from scratch         {}  ({} vertices, {} triangles)",
        stats(&mut mesh_times),
        mesh.vertex_count(),
        mesh.triangle_count()
    );
    println!(
        "  surface points, from scratch         {}  ({} points)",
        stats(&mut cloud_times),
        cloud.len()
    );

    // Keyframes: one more frame, then the surface again from one extractor.
    let mut extractor = MeshExtractor::new();
    let mut keyframe_times = Vec::new();
    extractor.extract(&volume, &ExtractionConfig::default(), &mut mesh);
    for pose in &poses[frames..frames + keyframes] {
        integrate(&mut volume, pose, &mut depth_rng);
        keyframe_times
            .push(time(|| extractor.extract(&volume, &ExtractionConfig::default(), &mut mesh)).1);
    }
    println!(
        "  marching cubes, per keyframe         {}  ({} vertices after {} keyframes)",
        stats(&mut keyframe_times),
        mesh.vertex_count(),
        keyframes
    );
}
