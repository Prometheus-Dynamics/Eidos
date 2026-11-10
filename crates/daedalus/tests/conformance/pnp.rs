//! The `calibration.pnp` cases: `eidos_calibration`'s `pnp_normal_equations`
//! and `pnp_robust_cost` against `eidos_daedalus::gpu::GpuPnp`, bit for bit
//! (`None` when a point does not project included).
//!
//! Each input is one refinement problem (named by its seed in `others`):
//! pinhole cameras with every distortion coefficient and skew, and fisheye
//! cameras; pixels near the projections (the inlier bands of the losses) or
//! anywhere in the image (their outer branches); and the edge routes: a
//! point on the optical axis and one just off it (the fisheye's
//! pass-through and near-axis series), the rational model's zero
//! denominator, a point behind the camera, a zero weight, a single point and
//! none, and problems whose every point and pixel sits next to the axis (so
//! those routes decide the sums). Every problem runs every loss, with and
//! without weights. No job is one the GPU refuses: every input is finite
//! and normal.

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, PixelCoordinate,
    Point3, RobustLoss, RodriguesVector, RotationMatrix3, Se3Transform, Translation3,
    pnp_normal_equations, pnp_robust_cost, rodrigues_to_matrix,
};

use super::{Input, Output};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

const LOSSES: [RobustLoss; 4] = [
    RobustLoss::L2,
    RobustLoss::Huber { delta: 1.5 },
    RobustLoss::Cauchy { c: 2.0 },
    RobustLoss::Tukey { c: 4.0 },
];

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

struct Problem {
    calibration: CameraCalibration,
    pose: Se3Transform,
    object: Vec<Point3>,
    image: Vec<PixelCoordinate>,
    weights: Vec<f64>,
}

const IDENTITY: RotationMatrix3 = RotationMatrix3 {
    m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
};

/// Problem `case`: even cases pinhole, odd fisheye; `case / 2 % 2` puts
/// the pixels near the projections; the special cases from 16.
fn problem(case: u64) -> Problem {
    let mut rng = Lcg(0x5eed_0000 + case);
    let fisheye = case % 2 == 1;
    let near = (case / 2) % 2 == 1;
    let count =
        [23, 40, 7, 31, 1, 0, 12, 17][(case % 8) as usize].max(if case >= 16 { 5 } else { 0 });
    let mut intrinsics = CameraIntrinsics::new(
        rng.range(300.0, 900.0),
        rng.range(300.0, 900.0),
        rng.range(300.0, 700.0),
        rng.range(200.0, 500.0),
    );
    intrinsics.skew = if case.is_multiple_of(3) {
        rng.range(-2.0, 2.0)
    } else {
        0.0
    };
    let pinhole = !fisheye;
    let mut calibration = CameraCalibration {
        intrinsics,
        distortion: DistortionCoefficients {
            k1: rng.range(-0.1, 0.1),
            k2: rng.range(-0.1, 0.1),
            k3: rng.range(-0.02, 0.02),
            k4: rng.range(-0.01, 0.01),
            k5: if pinhole { rng.range(-0.01, 0.01) } else { 0.0 },
            k6: if pinhole { rng.range(-0.01, 0.01) } else { 0.0 },
            p1: if pinhole {
                rng.range(-0.001, 0.001)
            } else {
                0.0
            },
            p2: if pinhole {
                rng.range(-0.001, 0.001)
            } else {
                0.0
            },
        },
        undistort_iters: 5,
        lens_model: if fisheye {
            LensModel::Fisheye
        } else {
            LensModel::Pinhole
        },
    };
    let mut pose = Se3Transform {
        rotation: rodrigues_to_matrix(RodriguesVector {
            x: rng.range(-0.4, 0.4),
            y: rng.range(-0.4, 0.4),
            z: rng.range(-0.4, 0.4),
        }),
        translation: Translation3 {
            x: rng.range(-0.2, 0.2),
            y: rng.range(-0.2, 0.2),
            z: rng.range(0.5, 3.0),
        },
    };
    let mut object: Vec<Point3> = (0..count)
        .map(|_| Point3 {
            x: rng.range(-0.3, 0.3),
            y: rng.range(-0.3, 0.3),
            z: rng.range(-0.05, 0.05),
        })
        .collect();
    let mut weights: Vec<f64> = (0..count).map(|_| rng.range(0.0, 2.0)).collect();
    if case >= 16 {
        // Identity rotation, the camera 1.5 in front: a point on the axis,
        // one 1e-10 off it, one at normalized radius 1 (with k4 = -1 and k5
        // = k6 = 0 the rational denominator is zero there), the others
        // random, and for cases 18 to 21 one behind the camera or barely in
        // front.
        pose = Se3Transform {
            rotation: IDENTITY,
            translation: Translation3 {
                x: 0.0,
                y: 0.0,
                z: 1.5,
            },
        };
        object[0] = Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        object[1] = Point3 {
            x: 1.5e-10,
            y: 0.0,
            z: 0.0,
        };
        object[2] = Point3 {
            x: 1.5,
            y: 0.0,
            z: 0.0,
        };
        weights[3] = 0.0;
        if pinhole {
            calibration.distortion.k4 = -1.0;
            calibration.distortion.k5 = 0.0;
            calibration.distortion.k6 = 0.0;
        }
        if fisheye {
            // A strong k1, and a point 4e-9 off the axis (both coordinates
            // non-zero): inside the Jacobian's near-axis series, and the
            // distortion past its pass-through.
            calibration.distortion.k1 = 400.0;
            object[4] = Point3 {
                x: 6e-9,
                y: -4.5e-9,
                z: 0.0,
            };
        }
        if case == 18 || case == 19 {
            object[count / 2].z = -100.0;
        }
        if case >= 20 {
            // In front of the camera by 5e-10: not in front enough.
            object[count / 2].z = -1.5 + 5e-10;
        }
    }
    let mut image: Vec<PixelCoordinate> = object
        .iter()
        .map(|o| {
            if near {
                // Within a few pixels of the projection.
                let c = eidos_calibration::transform_point(&pose, *o);
                let p = eidos_calibration::project_camera_point_checked(c, &calibration)
                    .unwrap_or(PixelCoordinate { u: 640.0, v: 400.0 });
                PixelCoordinate {
                    u: p.u + rng.range(-3.0, 3.0),
                    v: p.v + rng.range(-3.0, 3.0),
                }
            } else {
                PixelCoordinate {
                    u: rng.range(0.0, 1280.0),
                    v: rng.range(0.0, 800.0),
                }
            }
        })
        .collect();
    if case >= 22 {
        near_axis(&mut rng, case, &mut calibration, &mut object, &mut image);
    }
    Problem {
        calibration,
        pose,
        object,
        image,
        weights,
    }
}

/// Cases 22 and 23: a fisheye camera with a strong `k1`, its principal
/// point at the origin (and skew in case 23), the identity pose 1.5 in
/// front, every point within normalized radius 1e-8 of the axis (some
/// within 1e-12) and every pixel within 1e-5 of the origin, so the
/// near-axis series and the pass-through decide every term of the sums.
fn near_axis(
    rng: &mut Lcg,
    case: u64,
    calibration: &mut CameraCalibration,
    object: &mut [Point3],
    image: &mut [PixelCoordinate],
) {
    calibration.lens_model = LensModel::Fisheye;
    calibration.intrinsics.cx = 0.0;
    calibration.intrinsics.cy = 0.0;
    calibration.intrinsics.skew = if case == 23 { 1.5 } else { 0.0 };
    calibration.distortion = DistortionCoefficients {
        k1: if case == 23 { -300.0 } else { 400.0 },
        k2: rng.range(-0.1, 0.1),
        k3: rng.range(-0.02, 0.02),
        k4: rng.range(-0.01, 0.01),
        ..DistortionCoefficients::default()
    };
    for (n, (o, i)) in object.iter_mut().zip(image.iter_mut()).enumerate() {
        let reach = if n % 4 == 3 { 1.4e-12 } else { 1.4e-8 };
        *o = Point3 {
            x: rng.range(-reach, reach),
            y: rng.range(-reach, reach),
            z: rng.range(-0.05, 0.05),
        };
        *i = PixelCoordinate {
            u: rng.range(-1e-5, 1e-5),
            v: rng.range(-1e-5, 1e-5),
        };
    }
}

pub(super) fn pnp_inputs() -> Vec<Input> {
    (0..24u64)
        .map(|case| {
            let mut input = Input::grey(format!("problem {case}"), 1, 1, vec![0]);
            input.others = vec![case.to_le_bytes().to_vec()];
            input
        })
        .collect()
}

fn problem_of(input: &Input) -> Problem {
    let mut seed = [0u8; 8];
    seed.copy_from_slice(&input.others[0]);
    problem(u64::from_le_bytes(seed))
}

/// Every (loss, weights) job of `input`'s problem: `run(problem, loss,
/// weights)` appends its result.
fn jobs(
    input: &Input,
    mut run: impl FnMut(&Problem, RobustLoss, Option<&[f64]>, &mut Vec<u8>),
) -> Output {
    let p = problem_of(input);
    let mut out = Vec::new();
    for loss in LOSSES {
        for weights in [None, Some(&p.weights[..])] {
            run(&p, loss, weights, &mut out);
        }
    }
    Output::Bytes(out)
}

fn push_normal(out: &mut Vec<u8>, result: Option<([[f64; 6]; 6], [f64; 6])>) {
    match result {
        None => out.push(0),
        Some((normal, gradient)) => {
            out.push(1);
            for v in normal.iter().flatten().chain(&gradient) {
                out.extend(v.to_bits().to_le_bytes());
            }
        }
    }
}

fn push_cost(out: &mut Vec<u8>, result: Option<(f64, f64)>) {
    match result {
        None => out.push(0),
        Some((cost, squares)) => {
            out.push(1);
            out.extend(cost.to_bits().to_le_bytes());
            out.extend(squares.to_bits().to_le_bytes());
        }
    }
}

pub(super) fn normal_cpu(input: &Input) -> Output {
    jobs(input, |p, loss, weights, out| {
        let r = pnp_normal_equations(&p.object, &p.image, &p.calibration, &p.pose, loss, weights);
        push_normal(out, r);
    })
}

#[cfg(feature = "gpu")]
pub(super) fn normal_gpu(device: &Device, input: &Input) -> Output {
    let mut kernel = eidos_daedalus::gpu::GpuPnp::new(device).expect("kernel");
    jobs(input, |p, loss, weights, out| {
        let r = kernel
            .normal_equations(
                device,
                &p.object,
                &p.image,
                &p.calibration,
                &p.pose,
                loss,
                weights,
            )
            .expect("normal equations");
        push_normal(out, r);
    })
}

pub(super) fn cost_cpu(input: &Input) -> Output {
    jobs(input, |p, loss, weights, out| {
        let r = pnp_robust_cost(&p.object, &p.image, &p.calibration, &p.pose, loss, weights);
        push_cost(out, r);
    })
}

#[cfg(feature = "gpu")]
pub(super) fn cost_gpu(device: &Device, input: &Input) -> Output {
    let mut kernel = eidos_daedalus::gpu::GpuPnp::new(device).expect("kernel");
    jobs(input, |p, loss, weights, out| {
        let r = kernel
            .robust_cost(
                device,
                &p.object,
                &p.image,
                &p.calibration,
                &p.pose,
                loss,
                weights,
            )
            .expect("robust cost");
        push_cost(out, r);
    })
}
