//! The `estimation.solver` case: one step's Schur elimination of the
//! landmarks (`eidos_estimation::Solver::schur_conformance`, the CPU's
//! `eliminate` over every landmark) against
//! `eidos_daedalus::gpu::GpuSchur`, bit for bit: the eliminated system, the
//! right-hand side and every landmark's damped inverse, or `None` when a
//! damped landmark block is not positive definite.
//!
//! Each input is a bundle-adjustment graph (named by its case in `others`):
//! a stereo rig and a pinhole-and-fisheye rig moving past landmarks, with
//! the L2, Huber and Cauchy losses, the sparse and dense pose solvers, some
//! poses and landmarks fixed, Levenberg-Marquardt damping from zero (no
//! damping) to large, a landmark seen once with no damping (its block is
//! singular: the CPU's pivot test refuses it), and landmark blocks whose
//! diagonal falls below and past the damping clamp. No job is one the GPU
//! refuses: every input is finite and normal or zero.

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, PixelCoordinate,
    Point3, RobustLoss, RodriguesVector, Se3Transform, Translation3, project_camera_point_checked,
    rodrigues_to_matrix,
};
use eidos_estimation::{
    FactorGraph, LandmarkId, LinearSolver, PixelObservation, PoseId, RigCamera, SchurOutput,
    SchurParts, Solver, SolverConfig, Timestamp, se3_act, se3_compose, se3_inverse,
};

use super::{Input, Output};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

struct Lcg(u64);

impl Lcg {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
}

fn pose(rng: &mut Lcg, t: [f64; 3], spread: f64) -> Se3Transform {
    Se3Transform {
        rotation: rodrigues_to_matrix(RodriguesVector {
            x: rng.range(-spread, spread),
            y: rng.range(-spread, spread) - 0.1 * t[0],
            z: rng.range(-spread, spread),
        }),
        translation: Translation3 {
            x: t[0],
            y: t[1],
            z: t[2],
        },
    }
}

fn camera(lens: LensModel) -> CameraCalibration {
    let fisheye = lens == LensModel::Fisheye;
    CameraCalibration {
        intrinsics: if fisheye {
            CameraIntrinsics::new(380.0, 380.0, 640.0, 400.0)
        } else {
            CameraIntrinsics::new(700.0, 702.0, 640.5, 399.0)
        },
        distortion: if fisheye {
            DistortionCoefficients {
                k1: 0.05,
                k2: -0.01,
                k3: 0.002,
                k4: -0.0004,
                ..DistortionCoefficients::default()
            }
        } else {
            DistortionCoefficients {
                k1: -0.12,
                k2: 0.03,
                p1: 0.0005,
                p2: -0.0003,
                ..DistortionCoefficients::default()
            }
        },
        undistort_iters: 10,
        lens_model: lens,
    }
}

/// Case `case`'s graph, solver config and damping.
fn job(case: u64) -> (FactorGraph, SolverConfig, f64) {
    let mut rng = Lcg(0xb0d1_e500 + case);
    let mixed = case % 2 == 1;
    let loss = [
        RobustLoss::L2,
        RobustLoss::Huber { delta: 1.0 },
        RobustLoss::Cauchy { c: 2.0 },
    ][(case % 3) as usize];
    let (poses, landmarks) =
        [(4, 30), (6, 45), (3, 12), (5, 25), (2, 6), (7, 40)][(case % 6) as usize];
    let lambda = [1e-3, 0.0, 10.0, 1e-7, 3.5, 1e4][(case % 6) as usize];
    let mut rig = vec![RigCamera::at_body_origin(camera(LensModel::Pinhole))];
    let second = pose(&mut rng, [0.3, 0.0, 0.0], 0.0);
    rig.push(RigCamera {
        calibration: camera(if mixed {
            LensModel::Fisheye
        } else {
            LensModel::Pinhole
        }),
        body_from_camera: second,
    });
    let truth: Vec<Se3Transform> = (0..poses)
        .map(|i| {
            let s = i as f64 / (poses.max(2) - 1) as f64 - 0.5;
            pose(&mut rng, [3.0 * s, 0.2 * s, 0.4 * s * s], 0.03)
        })
        .collect();
    let points: Vec<[f64; 3]> = (0..landmarks)
        .map(|_| {
            [
                rng.range(-4.0, 4.0),
                rng.range(-2.0, 2.0),
                rng.range(5.0, 10.0),
            ]
        })
        .collect();
    let mut points = points;
    if case == 9 {
        // A landmark 3e6 away: its block's diagonal falls below the damping
        // clamp's 1e-6.
        points[2] = [1.0e6, -0.5e6, 3.0e6];
    }
    let mut graph = FactorGraph::new();
    let cameras: Vec<_> = rig.iter().map(|c| graph.add_camera(*c)).collect();
    for (i, t) in truth.iter().enumerate() {
        let mut initial = *t;
        if i > 0 {
            initial.translation.x += rng.range(-0.05, 0.05);
            initial.translation.z += rng.range(-0.05, 0.05);
        }
        graph.add_pose(initial);
    }
    graph.set_pose_fixed(PoseId(0), true).expect("pose");
    if case % 4 == 3 {
        graph.set_pose_fixed(PoseId(poses - 1), true).expect("pose");
    }
    for p in &points {
        graph.add_landmark(Point3 {
            x: p[0] + rng.range(-0.2, 0.2),
            y: p[1] + rng.range(-0.2, 0.2),
            z: p[2] + rng.range(-0.2, 0.2),
        });
    }
    if case % 5 == 2 {
        graph
            .set_landmark_fixed(LandmarkId(1), true)
            .expect("landmark");
    }
    for (p, body) in truth.iter().enumerate() {
        for (c, rig_camera) in rig.iter().enumerate() {
            let camera_from_world = se3_inverse(se3_compose(*body, rig_camera.body_from_camera));
            for (l, point) in points.iter().enumerate() {
                // Case 7: landmark 0 is seen once, by pose 1's first camera.
                if case == 7 && l == 0 && (p, c) != (1, 0) {
                    continue;
                }
                let q = se3_act(&camera_from_world, *point);
                if q[2] <= 0.2 || (q[0] * q[0] + q[1] * q[1]).sqrt() > 3.0 * q[2] {
                    continue;
                }
                let Some(pixel) = project_camera_point_checked(
                    Point3 {
                        x: q[0],
                        y: q[1],
                        z: q[2],
                    },
                    &rig_camera.calibration,
                ) else {
                    continue;
                };
                let noisy = PixelCoordinate {
                    u: pixel.u + rng.range(-1.5, 1.5),
                    v: pixel.v + rng.range(-1.5, 1.5),
                };
                // Case 9 (L2): landmark 3 seen with sigma 1e-14, its block's
                // diagonal past the damping clamp's 1e32.
                let sigma = if case == 9 && l == 3 { 1e-14 } else { 0.5 };
                let observation = PixelObservation::isotropic(Timestamp(p as i64), noisy, sigma);
                graph
                    .add_reprojection(PoseId(p), cameras[c], LandmarkId(l), observation, loss)
                    .expect("factor");
            }
        }
    }
    let config = SolverConfig {
        linear_solver: if case % 4 == 1 {
            LinearSolver::Dense
        } else {
            LinearSolver::Sparse
        },
        ..SolverConfig::default()
    };
    // Case 7 runs undamped, so its once-seen landmark's block is singular.
    let lambda = if case == 7 { 0.0 } else { lambda };
    (graph, config, lambda)
}

pub(super) fn schur_inputs() -> Vec<Input> {
    (0..12u64)
        .map(|case| {
            let mut input = Input::grey(format!("graph {case}"), 1, 1, vec![0]);
            input.others = vec![case.to_le_bytes().to_vec()];
            input
        })
        .collect()
}

/// The CPU's parts of `input`'s step, and what its elimination leaves.
fn cpu_step(input: &Input) -> (SchurParts, Option<SchurOutput>) {
    let mut seed = [0u8; 8];
    seed.copy_from_slice(&input.others[0]);
    let (graph, config, lambda) = job(u64::from_le_bytes(seed));
    Solver::new()
        .schur_conformance(&graph, &config, lambda)
        .expect("the step eliminates landmarks")
}

fn output(result: Option<SchurOutput>) -> Output {
    let mut out = Vec::new();
    match result {
        None => out.push(0),
        Some(r) => {
            out.push(1);
            for v in r
                .values
                .iter()
                .chain(&r.rhs)
                .chain(r.landmark_inverse.iter().flatten())
            {
                out.extend(v.to_bits().to_le_bytes());
            }
        }
    }
    Output::Bytes(out)
}

pub(super) fn schur_cpu(input: &Input) -> Output {
    output(cpu_step(input).1)
}

#[cfg(feature = "gpu")]
pub(super) fn schur_gpu(device: &Device, input: &Input) -> Output {
    let mut kernel = eidos_daedalus::gpu::GpuSchur::new(device).expect("kernel");
    let (parts, _) = cpu_step(input);
    output(kernel.eliminate(device, &parts).expect("eliminate"))
}
