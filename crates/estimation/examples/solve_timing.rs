//! Solve times for representative problem sizes on synthetic ground truth.
//!
//! ```text
//! cargo run --release -p eidos-estimation --example solve_timing [repeats]
//! ```
//!
//! Each case builds its problem once, then times `Solver::solve` from the
//! same initial values `repeats` times (default 5) with one reused solver,
//! so every solve after the first reuses the analysis and allocates
//! nothing. It prints the first solve (analysis included), the median and
//! the minimum of the rest, the steps taken, and the accuracy against the
//! truth. One thread throughout.
//!
//! - `pose graph N`: N poses 20 cm apart around a loop, odometry plus a
//!   closure across the loop every tenth pose and one closing it (2 cm,
//!   0.3 degree noise). The closures span the loop's diameter, so on the
//!   large loops their rotation noise alone leaves the optimum metres from
//!   the truth (the optimum reached from the truth is the same).
//! - `BA P x L`: a stereo rig (two pinhole cameras 30 cm apart) at P poses
//!   0.4 m apart seeing L landmarks, 0.5 px noise; landmarks eliminated by
//!   Schur complement (and once without, for comparison).
//! - `localize`: one rig pose (pinhole and fisheye cameras) from 100
//!   landmarks with known positions, as multi-camera PnP refinement.
#![allow(clippy::print_stdout)]

use std::time::{Duration, Instant};

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, PixelCoordinate,
    Point3, RobustLoss, Se3Transform, Translation3, project_camera_point_checked,
};
use eidos_estimation::{
    FactorGraph, LandmarkId, PixelObservation, PoseGraph, PoseId, RelativePoseConstraint,
    RigCamera, SolveReport, Solver, SolverConfig, Timestamp, pose_information, se3_act,
    se3_compose, se3_exp, se3_inverse, se3_log, so3_exp,
};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.next()
    }

    fn normal(&mut self) -> f64 {
        let (u1, u2) = (self.next().max(1e-300), self.next());
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }

    fn normal6(&mut self, t: f64, r: f64) -> [f64; 6] {
        [
            t * self.normal(),
            t * self.normal(),
            t * self.normal(),
            r * self.normal(),
            r * self.normal(),
            r * self.normal(),
        ]
    }
}

fn perturb(pose: Se3Transform, delta: [f64; 6]) -> Se3Transform {
    se3_compose(pose, se3_exp(delta))
}

fn relative(a: &Se3Transform, b: &Se3Transform) -> Se3Transform {
    se3_compose(se3_inverse(*a), *b)
}

fn translation_error(a: &Se3Transform, b: &Se3Transform) -> f64 {
    let (x, y, z) = (
        a.translation.x - b.translation.x,
        a.translation.y - b.translation.y,
        a.translation.z - b.translation.z,
    );
    (x * x + y * y + z * z).sqrt()
}

fn rotation_error(a: &Se3Transform, b: &Se3Transform) -> f64 {
    let xi = se3_log(relative(a, b));
    (xi[3] * xi[3] + xi[4] * xi[4] + xi[5] * xi[5]).sqrt()
}

fn pinhole() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics::new(700.0, 702.0, 640.5, 399.0),
        distortion: DistortionCoefficients {
            k1: -0.12,
            k2: 0.03,
            p1: 0.0005,
            p2: -0.0003,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 10,
        lens_model: LensModel::Pinhole,
    }
}

fn fisheye() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics::new(380.0, 380.0, 640.0, 400.0),
        distortion: DistortionCoefficients {
            k1: 0.05,
            k2: -0.01,
            k3: 0.002,
            k4: -0.0004,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 10,
        lens_model: LensModel::Fisheye,
    }
}

struct Timing {
    first: Duration,
    median: Duration,
    min: Duration,
    report: SolveReport,
}

fn time_solves(
    graph: &FactorGraph,
    config: &SolverConfig,
    repeats: usize,
) -> (Timing, FactorGraph) {
    let mut solver = Solver::new();
    let mut times = Vec::new();
    let mut last = None;
    for _ in 0..repeats.max(2) {
        let mut g = graph.clone();
        let start = Instant::now();
        let report = solver.solve(&mut g, config);
        times.push(start.elapsed());
        last = Some((report, g));
    }
    let first = times[0];
    let mut rest = times[1..].to_vec();
    rest.sort();
    let (report, g) = last.unwrap();
    (
        Timing {
            first,
            median: rest[rest.len() / 2],
            min: rest[0],
            report,
        },
        g,
    )
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1e3
}

fn print_row(name: &str, timing: &Timing, accuracy: &str) {
    let r = &timing.report;
    let per_step = ms(timing.median) / f64::from(r.iterations.max(1));
    println!(
        "{name:<26} {:>9.3} {:>9.3} {:>9.3} {:>5} {:>8.3} {:>7} {:>7}  {:?}  {accuracy}",
        ms(timing.first),
        ms(timing.median),
        ms(timing.min),
        r.iterations,
        per_step,
        r.unknowns,
        r.factored_unknowns,
        r.termination,
    );
}

fn pose_graph_case(n: usize, repeats: usize) {
    let mut rng = Rng(n as u64);
    let truth: Vec<Se3Transform> = (0..n)
        .map(|i| {
            let a = 2.0 * std::f64::consts::PI * i as f64 / n as f64;
            let radius = 0.2 * n as f64 / (2.0 * std::f64::consts::PI);
            Se3Transform {
                rotation: so3_exp([0.05 * (5.0 * a).sin(), 0.0, a + std::f64::consts::FRAC_PI_2]),
                translation: Translation3 {
                    x: radius * a.cos(),
                    y: radius * a.sin(),
                    z: 0.5 * (3.0 * a).sin(),
                },
            }
        })
        .collect();
    let (st, sr) = (0.02, 0.005);
    let mut measure = |a: usize, b: usize| {
        RelativePoseConstraint::new(
            Timestamp(a as i64),
            Timestamp(b as i64),
            perturb(relative(&truth[a], &truth[b]), rng.normal6(st, sr)),
            pose_information(st, sr),
        )
    };
    let mut constraints: Vec<_> = (0..n - 1).map(|i| measure(i, i + 1)).collect();
    for i in (0..n / 2).step_by(10) {
        constraints.push(measure(i, i + n / 2));
    }
    constraints.push(measure(n - 1, 0));
    let mut graph = PoseGraph::new();
    for (i, t) in truth.iter().enumerate() {
        graph.add_pose(Timestamp(i as i64), *t);
    }
    for c in &constraints {
        graph.add_constraint(*c, RobustLoss::L2).unwrap();
    }
    graph.initialize_from_constraints(PoseId(0));
    graph.set_fixed(PoseId(0), true).unwrap();
    let initial: f64 = rms(graph
        .poses()
        .iter()
        .zip(&truth)
        .map(|(a, b)| translation_error(a, b)));
    let (timing, solved) = time_solves(graph.graph(), &SolverConfig::default(), repeats);
    let error = rms(solved
        .poses()
        .iter()
        .zip(&truth)
        .map(|(a, b)| translation_error(a, b)));
    print_row(
        &format!("pose graph {n}"),
        &timing,
        &format!("translation rms {initial:.3} -> {error:.3} m"),
    );
}

fn rms(values: impl Iterator<Item = f64>) -> f64 {
    let (mut s, mut n) = (0.0, 0usize);
    for v in values {
        s += v * v;
        n += 1;
    }
    (s / n.max(1) as f64).sqrt()
}

struct Scene {
    poses: Vec<Se3Transform>,
    points: Vec<[f64; 3]>,
    graph: FactorGraph,
}

fn rig_scene(
    rng: &mut Rng,
    poses: usize,
    landmarks: usize,
    cameras: &[RigCamera],
    fixed_map: bool,
) -> Scene {
    // The rig moves 0.4 m per pose, so a landmark is seen from a stretch
    // of the path (tens of poses), not from all of it.
    let extent = (0.4 * poses as f64).max(4.0);
    let truth: Vec<Se3Transform> = (0..poses)
        .map(|i| {
            let s = i as f64 / (poses.max(2) - 1) as f64 - 0.5;
            se3_exp([
                extent * s,
                0.2 * (3.0 * s).sin(),
                0.5 * s * s,
                0.03 * rng.normal(),
                -0.3 * s + 0.03 * rng.normal(),
                0.03 * rng.normal(),
            ])
        })
        .collect();
    let width = extent + 6.0;
    let points: Vec<[f64; 3]> = (0..landmarks)
        .map(|_| {
            [
                rng.range(-width / 2.0, width / 2.0),
                rng.range(-2.5, 2.5),
                rng.range(5.0, 12.0),
            ]
        })
        .collect();
    let mut graph = FactorGraph::new();
    let ids: Vec<_> = cameras.iter().map(|c| graph.add_camera(*c)).collect();
    for (i, t) in truth.iter().enumerate() {
        let initial = if i == 0 && !fixed_map {
            *t
        } else {
            perturb(*t, rng.normal6(0.1, 0.03))
        };
        graph.add_pose(initial);
    }
    if !fixed_map {
        graph.set_pose_fixed(PoseId(0), true).unwrap();
    }
    for p in &points {
        let initial = if fixed_map {
            Point3 {
                x: p[0],
                y: p[1],
                z: p[2],
            }
        } else {
            Point3 {
                x: p[0] + 0.3 * rng.normal(),
                y: p[1] + 0.3 * rng.normal(),
                z: p[2] + 0.3 * rng.normal(),
            }
        };
        let l = graph.add_landmark(initial);
        if fixed_map {
            graph.set_landmark_fixed(l, true).unwrap();
        }
    }
    let sigma = 0.5;
    for (p, world_from_body) in truth.iter().enumerate() {
        for (c, camera) in cameras.iter().enumerate() {
            let camera_from_world =
                se3_inverse(se3_compose(*world_from_body, camera.body_from_camera));
            for (l, point) in points.iter().enumerate() {
                let q = se3_act(&camera_from_world, *point);
                if q[2] <= 0.2 || (q[0] * q[0] + q[1] * q[1]).sqrt() > 3.7 * q[2] {
                    continue;
                }
                let Some(pixel) = project_camera_point_checked(
                    Point3 {
                        x: q[0],
                        y: q[1],
                        z: q[2],
                    },
                    &camera.calibration,
                ) else {
                    continue;
                };
                if !(0.0..1280.0).contains(&pixel.u) || !(0.0..800.0).contains(&pixel.v) {
                    continue;
                }
                let noisy = PixelCoordinate {
                    u: pixel.u + sigma * rng.normal(),
                    v: pixel.v + sigma * rng.normal(),
                };
                graph
                    .add_reprojection(
                        PoseId(p),
                        ids[c],
                        LandmarkId(l),
                        PixelObservation::isotropic(Timestamp(p as i64), noisy, sigma),
                        RobustLoss::L2,
                    )
                    .unwrap();
            }
        }
    }
    Scene {
        poses: truth,
        points,
        graph,
    }
}

fn stereo_rig() -> Vec<RigCamera> {
    vec![
        RigCamera::at_body_origin(pinhole()),
        RigCamera {
            calibration: pinhole(),
            body_from_camera: se3_exp([0.3, 0.0, 0.0, 0.0, 0.02, 0.0]),
        },
    ]
}

fn bundle_case(poses: usize, landmarks: usize, eliminate: bool, repeats: usize) {
    let mut rng = Rng(1000 + poses as u64);
    let scene = rig_scene(&mut rng, poses, landmarks, &stereo_rig(), false);
    let config = SolverConfig {
        eliminate_landmarks: eliminate,
        ..SolverConfig::default()
    };
    let (timing, solved) = time_solves(&scene.graph, &config, repeats);
    let points = rms((0..scene.points.len()).map(|l| {
        let p = solved.landmark(LandmarkId(l)).unwrap();
        let t = scene.points[l];
        ((p.x - t[0]).powi(2) + (p.y - t[1]).powi(2) + (p.z - t[2]).powi(2)).sqrt()
    }));
    let worst = solved
        .poses()
        .iter()
        .zip(&scene.poses)
        .map(|(a, b)| translation_error(a, b))
        .fold(0.0, f64::max);
    let name = format!(
        "BA {poses} x {landmarks}{}",
        if eliminate { "" } else { " (no Schur)" }
    );
    print_row(
        &name,
        &timing,
        &format!(
            "{} obs, landmark rms {:.4} m, worst pose {:.4} m",
            scene.graph.factor_count(),
            points,
            worst
        ),
    );
}

fn localize_case(repeats: usize) {
    let mut rng = Rng(7);
    let cameras = vec![
        RigCamera::at_body_origin(pinhole()),
        RigCamera {
            calibration: fisheye(),
            body_from_camera: se3_exp([0.1, 0.0, 0.05, 0.0, 0.7, 0.0]),
        },
    ];
    let scene = rig_scene(&mut rng, 1, 100, &cameras, true);
    let (timing, solved) = time_solves(&scene.graph, &SolverConfig::default(), repeats.max(20));
    let p = solved.pose(PoseId(0)).unwrap();
    print_row(
        "localize (1 pose, map)",
        &timing,
        &format!(
            "{} obs, error {:.4} m {:.5} rad",
            scene.graph.factor_count(),
            translation_error(&p, &scene.poses[0]),
            rotation_error(&p, &scene.poses[0])
        ),
    );
}

fn main() {
    let repeats = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(5);
    println!(
        "{:<26} {:>9} {:>9} {:>9} {:>5} {:>8} {:>7} {:>7}  termination  accuracy",
        "case", "first ms", "median", "min", "steps", "ms/step", "unknown", "factord"
    );
    localize_case(repeats);
    for n in [100, 1000, 5000] {
        pose_graph_case(n, repeats);
    }
    for (poses, landmarks) in [(10, 200), (30, 1000), (100, 5000)] {
        bundle_case(poses, landmarks, true, repeats);
    }
    bundle_case(30, 1000, false, repeats);
}
