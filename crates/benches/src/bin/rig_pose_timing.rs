//! Per-frame timing of `RigPoseSolver` on a synthetic 4-camera rig in a
//! room with 8 known tags (two per wall), one core.
//!
//! Each frame moves the rig a little, projects every tag every camera sees
//! whole, adds 0.5 px of corner noise and solves the rig pose; every 10th
//! frame one detection is pushed 20 px off (an outlier to reject). Prints
//! the per-frame solve time distribution in microseconds.
//!
//! `rig_pose_timing [--frames N]` (default 5000).
#![allow(clippy::print_stdout)]

use std::{hint::black_box, time::Instant};

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, KnownTag, KnownTagPoses,
    LensModel, PixelCoordinate, Point3, Rig, RigCamera, RigPoseConfig, RigPoseEstimate,
    RigPoseSolver, RigTagObservation, RotationMatrix3, Se3Transform, TagCorners, Translation3,
    rotation_angle_between, se3_compose, se3_inverse, transform_point,
};

fn ry(degrees: f64) -> RotationMatrix3 {
    let (s, c) = degrees.to_radians().sin_cos();
    RotationMatrix3 {
        m: [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]],
    }
}

fn rx(degrees: f64) -> RotationMatrix3 {
    let (s, c) = degrees.to_radians().sin_cos();
    RotationMatrix3 {
        m: [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
    }
}

fn pose(rotation: RotationMatrix3, t: [f64; 3]) -> Se3Transform {
    Se3Transform {
        rotation,
        translation: Translation3 {
            x: t[0],
            y: t[1],
            z: t[2],
        },
    }
}

fn mul(a: RotationMatrix3, b: RotationMatrix3) -> RotationMatrix3 {
    se3_compose(pose(a, [0.0; 3]), pose(b, [0.0; 3])).rotation
}

/// 1280x800, 600 px focal length, mild barrel distortion.
fn calibration(k1: f64) -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: 600.0,
            fy: 600.0,
            cx: 640.0,
            cy: 400.0,
            skew: 0.0,
        },
        distortion: DistortionCoefficients {
            k1,
            k2: 0.01,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 8,
        lens_model: LensModel::Pinhole,
    }
}

/// Four cameras 90 degrees apart, 12 cm out from the rig centre.
fn rig() -> Rig {
    Rig::new(
        (0..4)
            .map(|k| {
                let rotation = mul(ry(90.0 * k as f64), rx(4.0 - 2.0 * k as f64));
                let axis = transform_point(
                    &pose(rotation, [0.0; 3]),
                    Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.12,
                    },
                );
                RigCamera::new(
                    calibration(-0.05 + 0.01 * k as f64),
                    se3_inverse(pose(rotation, [axis.x, axis.y, axis.z])),
                )
            })
            .collect(),
    )
}

/// Two 16 cm tags on each of four walls about 3 m away.
fn map() -> KnownTagPoses {
    let mut tags = Vec::new();
    for (wall, yaw) in [0.0, 90.0, 180.0, 270.0].into_iter().enumerate() {
        for (k, lateral) in [-0.6, 0.55].into_iter().enumerate() {
            let centre = transform_point(
                &pose(ry(yaw), [0.0; 3]),
                Point3 {
                    x: lateral,
                    y: if k == 0 { -0.25 } else { 0.2 },
                    z: 3.0 + 0.1 * wall as f64,
                },
            );
            tags.push(KnownTag {
                id: (10 * wall + k) as u32,
                side: 0.16,
                reference_from_tag: pose(
                    mul(ry(yaw), ry(8.0 * (k as f64 - 0.5))),
                    [centre.x, centre.y, centre.z],
                ),
                placement: None,
            });
        }
    }
    KnownTagPoses::new(tags)
}

struct Noise(u64);

impl Noise {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }

    fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
    }
}

fn observe(
    rig: &Rig,
    map: &KnownTagPoses,
    reference_from_rig: &Se3Transform,
    noise: &mut Noise,
    out: &mut Vec<RigTagObservation>,
) {
    out.clear();
    for camera in 0..rig.len() {
        for tag in &map.tags {
            let camera_from_tag = se3_compose(
                se3_compose(
                    rig.cameras[camera].camera_from_rig,
                    se3_inverse(*reference_from_rig),
                ),
                tag.reference_from_tag,
            );
            if camera_from_tag.rotation.m[2][2] <= 0.1 {
                continue;
            }
            let mut corners = [PixelCoordinate { u: 0.0, v: 0.0 }; 4];
            let mut visible = true;
            for (corner, point) in corners.iter_mut().zip(tag.reference_corners()) {
                match rig.project(camera, reference_from_rig, point) {
                    Some(pixel)
                        if (2.0..1278.0).contains(&pixel.u) && (2.0..798.0).contains(&pixel.v) =>
                    {
                        *corner = PixelCoordinate {
                            u: pixel.u + 0.5 * noise.normal(),
                            v: pixel.v + 0.5 * noise.normal(),
                        };
                    }
                    _ => visible = false,
                }
            }
            if visible {
                out.push(RigTagObservation {
                    camera,
                    tag: TagCorners {
                        id: tag.id,
                        corners,
                    },
                });
            }
        }
    }
}

fn main() {
    let mut frames = 5000usize;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--frames" => {
                frames = args
                    .next()
                    .and_then(|value| value.parse().ok())
                    .expect("--frames N");
            }
            other => panic!("unknown argument {other}"),
        }
    }
    let rig = rig();
    let map = map();
    let mut solver = RigPoseSolver::new(RigPoseConfig {
        pixel_sigma: 0.5,
        ..RigPoseConfig::default()
    });
    solver.reserve(map.tags.len() * rig.len());
    let mut estimate = RigPoseEstimate::default();
    estimate.tags.reserve(map.tags.len() * rig.len());
    let mut observations = Vec::with_capacity(map.tags.len() * rig.len());
    let mut noise = Noise(0x5eed);
    let mut times = Vec::with_capacity(frames);
    let mut tags_seen = 0usize;
    let mut cameras_used = 0usize;
    let mut worst_position = 0.0f64;
    let mut worst_angle = 0.0f64;
    let mut failures = 0usize;
    for frame in 0..frames {
        let f = frame as f64;
        let truth = pose(
            mul(
                ry(25.0 + 10.0 * (f * 0.01).sin()),
                rx(3.0 * (f * 0.013).cos()),
            ),
            [0.2 * (f * 0.007).sin(), -0.05, -0.3 * (f * 0.005).cos()],
        );
        observe(&rig, &map, &truth, &mut noise, &mut observations);
        if frame % 10 == 0 && observations.len() > 2 {
            for corner in &mut observations[1].tag.corners {
                corner.u += 20.0;
            }
        }
        let start = Instant::now();
        let valid = solver.solve_into(
            black_box(&observations),
            &rig,
            &map,
            frame as u64,
            &mut estimate,
        );
        times.push(start.elapsed().as_secs_f64() * 1e6);
        black_box(&estimate);
        if !valid {
            failures += 1;
            continue;
        }
        tags_seen += observations.len();
        cameras_used += estimate.cameras_used as usize;
        let p = estimate.pose.reference_from_rig.translation;
        let dx = p.x - truth.translation.x;
        let dy = p.y - truth.translation.y;
        let dz = p.z - truth.translation.z;
        worst_position = worst_position.max((dx * dx + dy * dy + dz * dz).sqrt());
        worst_angle = worst_angle.max(
            rotation_angle_between(&estimate.pose.reference_from_rig.rotation, &truth.rotation)
                .to_degrees(),
        );
    }
    let solved = frames - failures;
    let mut sorted = times.clone();
    sorted.sort_by(f64::total_cmp);
    let at = |q: f64| sorted[((sorted.len() - 1) as f64 * q).round() as usize];
    let mean = times.iter().sum::<f64>() / times.len() as f64;
    println!("rig_pose_timing: 4 cameras, 8 known tags, 0.5 px noise, outlier every 10th frame");
    println!(
        "frames {frames}, solved {solved}, mean tag observations {:.1}, mean cameras used {:.2}",
        tags_seen as f64 / solved.max(1) as f64,
        cameras_used as f64 / solved.max(1) as f64
    );
    println!(
        "solve us: mean {mean:.1}, p50 {:.1}, p90 {:.1}, p99 {:.1}, max {:.1}",
        at(0.5),
        at(0.9),
        at(0.99),
        at(1.0)
    );
    println!("worst error: {worst_position:.4} m, {worst_angle:.3} deg");
}
