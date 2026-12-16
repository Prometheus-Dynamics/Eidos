//! Square-tag and multi-tag pose accuracy and timing against synthetic ground
//! truth, and against OpenCV on the same inputs.
//!
//! ```text
//! pnp_opencv_compare cases <cases.csv>         # write the synthetic cases
//! pnp_opencv_compare report <cases.csv> [<opencv.csv>]
//! pnp_opencv_compare timing
//! ```
//!
//! `cases` renders tag corners through a pinhole (Brown-Conrady) and an
//! equidistant fisheye camera at random known poses, with and without
//! Gaussian pixel noise, and writes one line per case. The OpenCV tool
//! (`tools/opencv_pose_reference.cpp`) reads that file and writes its poses
//! (`solvePnP` with `SOLVEPNP_IPPE_SQUARE` on the distorted pixels for the
//! pinhole camera; `cv::fisheye::undistortPoints` then `solvePnP` with
//! `SOLVEPNP_IPPE_SQUARE` for the fisheye; each also with
//! `solvePnPRefineLM`). `report` solves the same cases with Eidos (and the
//! pre-change homography path) and prints rotation and translation errors
//! per method. `timing` prints the host time per call.
//!
//! OpenCV's IPPE_SQUARE object points have `y` up and `z` out of the
//! marker; Eidos's tag frame has `y` down and `z` into it, so the OpenCV
//! rotation is compared as `R_cv * diag(1, -1, -1)`.
#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::fmt::Write as _;
use std::time::Instant;

use eidos_calibration::{
    CalibrationPointPair, CameraCalibration, CameraIntrinsics, DistortionCoefficients, KnownTag,
    KnownTagPoses, LensModel, MultiTagPose, MultiTagPoseConfig, MultiTagPoseSolver,
    PixelCoordinate, PlanarPnpConfig, PnpRefineConfig, Point2, RodriguesVector, RotationMatrix3,
    Se3Transform, TagCorners, Translation3, estimate_planar_pnp, project_camera_point_checked,
    rodrigues_to_matrix, rotation_angle_between, se3_compose, se3_inverse, solve_square_pnp,
    square_object_corners, transform_point, undistort_iter, unproject_pixel,
};

const WIDTH: f64 = 1280.0;
const HEIGHT: f64 = 800.0;
const SIDE: f64 = 0.165;

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.uniform()
    }

    fn normal(&mut self) -> f64 {
        let u1 = self.uniform().max(1e-300);
        let u2 = self.uniform();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

fn fisheye_camera() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics::new(430.0, 431.0, 641.5, 398.25),
        distortion: DistortionCoefficients {
            k1: -0.035,
            k2: 0.006,
            k3: -0.0021,
            k4: 0.0003,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 5,
        lens_model: LensModel::Fisheye,
    }
}

fn pinhole_camera() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics::new(910.0, 908.0, 637.0, 402.0),
        distortion: DistortionCoefficients {
            k1: -0.29,
            k2: 0.11,
            k3: -0.02,
            p1: 0.0009,
            p2: -0.0006,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    }
}

fn rotation_about(axis: [f64; 3], angle: f64) -> RotationMatrix3 {
    let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    rodrigues_to_matrix(RodriguesVector {
        x: axis[0] / n * angle,
        y: axis[1] / n * angle,
        z: axis[2] / n * angle,
    })
}

fn rot(rotation: RotationMatrix3) -> Se3Transform {
    Se3Transform {
        rotation,
        translation: Translation3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    }
}

fn render(
    pose: &Se3Transform,
    side: f64,
    calibration: &CameraCalibration,
) -> Option<[PixelCoordinate; 4]> {
    let z = [
        pose.rotation.m[0][2],
        pose.rotation.m[1][2],
        pose.rotation.m[2][2],
    ];
    let t = pose.translation;
    if z[0] * t.x + z[1] * t.y + z[2] * t.z <= 0.0 {
        return None;
    }
    let mut out = [PixelCoordinate { u: 0.0, v: 0.0 }; 4];
    for (pixel, corner) in out.iter_mut().zip(square_object_corners(side)) {
        let camera = transform_point(pose, corner);
        *pixel = project_camera_point_checked(camera, calibration)?;
        if pixel.u < 2.0 || pixel.v < 2.0 || pixel.u > WIDTH - 3.0 || pixel.v > HEIGHT - 3.0 {
            return None;
        }
        let ray = unproject_pixel(*pixel, calibration)?;
        if (ray.x - camera.x / camera.z).abs() > 1e-6 || (ray.y - camera.y / camera.z).abs() > 1e-6
        {
            return None;
        }
    }
    Some(out)
}

fn random_tag_pose(rng: &mut Rng, distance: (f64, f64), max_off_axis: f64) -> Se3Transform {
    let off = rng.range(0.0, max_off_axis);
    let azimuth = rng.range(0.0, 2.0 * std::f64::consts::PI);
    let d = rng.range(distance.0, distance.1);
    let direction = [
        off.sin() * azimuth.cos(),
        off.sin() * azimuth.sin(),
        off.cos(),
    ];
    let axis = [-direction[1], direction[0], 0.0];
    let s = (axis[0] * axis[0] + axis[1] * axis[1]).sqrt();
    let facing = if s < 1e-12 {
        rotation_about([0.0, 0.0, 1.0], 0.0)
    } else {
        rotation_about(axis, s.atan2(direction[2]))
    };
    let tilt_axis = rng.range(0.0, 2.0 * std::f64::consts::PI);
    let tilt = rotation_about([tilt_axis.cos(), tilt_axis.sin(), 0.0], rng.range(0.0, 1.1));
    let roll = rotation_about([0.0, 0.0, 1.0], rng.range(-3.1, 3.1));
    let rotation = se3_compose(rot(facing), se3_compose(rot(tilt), rot(roll))).rotation;
    Se3Transform {
        rotation,
        translation: Translation3 {
            x: direction[0] * d,
            y: direction[1] * d,
            z: direction[2] * d,
        },
    }
}

struct Case {
    lens: LensModel,
    sigma: f64,
    truth: Se3Transform,
    corners: [PixelCoordinate; 4],
}

fn calibration_of(lens: LensModel) -> CameraCalibration {
    match lens {
        LensModel::Pinhole => pinhole_camera(),
        LensModel::Fisheye => fisheye_camera(),
    }
}

fn generate_cases() -> Vec<Case> {
    let mut rng = Rng(0x0dd5_eed5);
    let mut cases = Vec::new();
    for lens in [LensModel::Pinhole, LensModel::Fisheye] {
        let calibration = calibration_of(lens);
        let max_off_axis = match lens {
            LensModel::Pinhole => 0.55,
            LensModel::Fisheye => 1.3,
        };
        for sigma in [0.0, 0.5, 1.0] {
            let mut made = 0;
            while made < 1000 {
                let truth = random_tag_pose(&mut rng, (0.4, 4.0), max_off_axis);
                let Some(mut corners) = render(&truth, SIDE, &calibration) else {
                    continue;
                };
                for corner in &mut corners {
                    corner.u += sigma * rng.normal();
                    corner.v += sigma * rng.normal();
                }
                cases.push(Case {
                    lens,
                    sigma,
                    truth,
                    corners,
                });
                made += 1;
            }
        }
    }
    cases
}

fn lens_name(lens: LensModel) -> &'static str {
    match lens {
        LensModel::Pinhole => "pinhole",
        LensModel::Fisheye => "fisheye",
    }
}

fn write_cases(path: &str) -> std::io::Result<()> {
    let mut out = String::from(
        "case,lens,sigma,fx,fy,cx,cy,k1,k2,k3,k4,k5,k6,p1,p2,side,u0,v0,u1,v1,u2,v2,u3,v3\n",
    );
    for (index, case) in generate_cases().iter().enumerate() {
        let c = calibration_of(case.lens);
        let d = c.distortion;
        let k = c.intrinsics;
        let _ = write!(
            out,
            "{index},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            lens_name(case.lens),
            case.sigma,
            k.fx,
            k.fy,
            k.cx,
            k.cy,
            d.k1,
            d.k2,
            d.k3,
            d.k4,
            d.k5,
            d.k6,
            d.p1,
            d.p2,
            SIDE
        );
        for corner in case.corners {
            let _ = write!(out, ",{:.17e},{:.17e}", corner.u, corner.v);
        }
        out.push('\n');
    }
    std::fs::write(path, out)
}

/// Pre-change path: fixed-point undistortion (`undistort_iters` steps)
/// and homography decomposition.
fn old_homography_pose(
    corners: &[PixelCoordinate; 4],
    calibration: &CameraCalibration,
) -> Option<Se3Transform> {
    let mut pairs = [CalibrationPointPair {
        object: Point2::default(),
        image: Point2::default(),
    }; 4];
    for (pair, (object, corner)) in pairs
        .iter_mut()
        .zip(square_object_corners(SIDE).into_iter().zip(corners))
    {
        *pair = CalibrationPointPair {
            object: Point2 {
                x: object.x,
                y: object.y,
            },
            image: undistort_iter(
                calibration.intrinsics.normalize(*corner),
                calibration.distortion,
                calibration.lens_model,
                calibration.undistort_iters,
            ),
        };
    }
    let result = estimate_planar_pnp(
        &pairs,
        PlanarPnpConfig {
            refinement_iterations: 0,
        },
    )?;
    let r = result.pose.rotation;
    let rotation = se3_compose(
        rot(rotation_about([0.0, 0.0, 1.0], r.yaw)),
        se3_compose(
            rot(rotation_about([0.0, 1.0, 0.0], r.pitch)),
            rot(rotation_about([1.0, 0.0, 0.0], r.roll)),
        ),
    )
    .rotation;
    Some(Se3Transform {
        rotation,
        translation: result.pose.translation,
    })
}

#[derive(Default)]
struct Errors {
    rotation_deg: Vec<f64>,
    translation_rel: Vec<f64>,
    failures: usize,
    flips: usize,
}

impl Errors {
    fn push(&mut self, pose: Option<&Se3Transform>, truth: &Se3Transform) {
        let Some(pose) = pose else {
            self.failures += 1;
            return;
        };
        let rotation = rotation_angle_between(&pose.rotation, &truth.rotation).to_degrees();
        if rotation > 10.0 {
            self.flips += 1;
        }
        self.rotation_deg.push(rotation);
        let dx = pose.translation.x - truth.translation.x;
        let dy = pose.translation.y - truth.translation.y;
        let dz = pose.translation.z - truth.translation.z;
        let norm = (truth.translation.x.powi(2)
            + truth.translation.y.powi(2)
            + truth.translation.z.powi(2))
        .sqrt();
        self.translation_rel
            .push((dx * dx + dy * dy + dz * dz).sqrt() / norm);
    }

    fn line(&mut self, name: &str) -> String {
        let pct = |v: &mut Vec<f64>, q: f64| {
            if v.is_empty() {
                return f64::NAN;
            }
            v.sort_by(f64::total_cmp);
            v[((v.len() - 1) as f64 * q).round() as usize]
        };
        // Without flips: the accuracy of the right branch.
        let mut kept_rotation: Vec<f64> = self
            .rotation_deg
            .iter()
            .copied()
            .filter(|r| *r <= 10.0)
            .collect();
        format!(
            "  {name:<34} rot med {:>9.4} p90 {:>9.4} deg (no flips: med {:>8.4} p90 {:>8.4})  trans med {:>8.4}% p90 {:>8.4}%  flips {:>3}  fails {:>3}",
            pct(&mut self.rotation_deg, 0.5),
            pct(&mut self.rotation_deg, 0.9),
            pct(&mut kept_rotation, 0.5),
            pct(&mut kept_rotation, 0.9),
            100.0 * pct(&mut self.translation_rel, 0.5),
            100.0 * pct(&mut self.translation_rel, 0.9),
            self.flips,
            self.failures
        )
    }
}

struct OpenCvPose {
    method: String,
    pose: Option<Se3Transform>,
    ns: f64,
}

/// Per-case agreement of Eidos with one OpenCV method.
#[derive(Default)]
struct Agreement {
    rotation_deg: Vec<f64>,
    translation_rel: Vec<f64>,
    ns: Vec<f64>,
    /// Cases where one picked the other IPPE branch.
    branch_disagreements: usize,
}

fn read_opencv(path: &str) -> Vec<Vec<OpenCvPose>> {
    let text = std::fs::read_to_string(path).expect("opencv csv");
    let mut by_case: Vec<Vec<OpenCvPose>> = Vec::new();
    for line in text.lines().skip(1) {
        let fields: Vec<&str> = line.split(',').collect();
        let case: usize = fields[0].parse().expect("case");
        let method = fields[1].to_owned();
        let ok = fields[2] == "1";
        let values: Vec<f64> = fields[3..15]
            .iter()
            .map(|v| v.parse().unwrap_or(f64::NAN))
            .collect();
        // OpenCV's object frame to Eidos's: R * diag(1, -1, -1).
        let pose = ok.then(|| Se3Transform {
            rotation: RotationMatrix3 {
                m: [
                    [values[0], -values[1], -values[2]],
                    [values[3], -values[4], -values[5]],
                    [values[6], -values[7], -values[8]],
                ],
            },
            translation: Translation3 {
                x: values[9],
                y: values[10],
                z: values[11],
            },
        });
        while by_case.len() <= case {
            by_case.push(Vec::new());
        }
        let ns = fields[15].parse().unwrap_or(f64::NAN);
        by_case[case].push(OpenCvPose { method, pose, ns });
    }
    by_case
}

fn report(cases_path: &str, opencv_path: Option<&str>) {
    let cases = generate_cases();
    let _ = cases_path;
    let opencv = opencv_path.map(read_opencv);
    for lens in [LensModel::Pinhole, LensModel::Fisheye] {
        for sigma in [0.0, 0.5, 1.0] {
            println!("{} camera, corner noise sigma {sigma} px:", lens_name(lens));
            let mut eidos = Errors::default();
            let mut eidos_unrefined = Errors::default();
            let mut old = Errors::default();
            let mut cv: Vec<(String, Errors, Agreement)> = Vec::new();
            for (index, case) in cases.iter().enumerate() {
                if case.lens != lens || case.sigma != sigma {
                    continue;
                }
                let calibration = calibration_of(lens);
                let solution = solve_square_pnp(
                    &case.corners,
                    SIDE,
                    &calibration,
                    PnpRefineConfig::default(),
                );
                eidos.push(
                    solution.as_ref().map(|s| &s.best.camera_from_object),
                    &case.truth,
                );
                let unrefined = solve_square_pnp(
                    &case.corners,
                    SIDE,
                    &calibration,
                    PnpRefineConfig {
                        max_iterations: 0,
                        ..PnpRefineConfig::default()
                    },
                );
                eidos_unrefined.push(
                    unrefined.as_ref().map(|s| &s.best.camera_from_object),
                    &case.truth,
                );
                old.push(
                    old_homography_pose(&case.corners, &calibration).as_ref(),
                    &case.truth,
                );
                if let Some(opencv) = &opencv {
                    for result in opencv.get(index).into_iter().flatten() {
                        let slot = match cv.iter().position(|(m, _, _)| *m == result.method) {
                            Some(slot) => slot,
                            None => {
                                cv.push((
                                    result.method.clone(),
                                    Errors::default(),
                                    Agreement::default(),
                                ));
                                cv.len() - 1
                            }
                        };
                        cv[slot].1.push(result.pose.as_ref(), &case.truth);
                        let agreement = &mut cv[slot].2;
                        agreement.ns.push(result.ns);
                        if let (Some(ours), Some(theirs)) = (&solution, &result.pose) {
                            let ours = &ours.best.camera_from_object;
                            let angle = rotation_angle_between(&ours.rotation, &theirs.rotation)
                                .to_degrees();
                            if angle > 10.0 {
                                agreement.branch_disagreements += 1;
                            } else {
                                agreement.rotation_deg.push(angle);
                                let d = (ours.translation.x - theirs.translation.x).powi(2)
                                    + (ours.translation.y - theirs.translation.y).powi(2)
                                    + (ours.translation.z - theirs.translation.z).powi(2);
                                let n = theirs.translation.x.powi(2)
                                    + theirs.translation.y.powi(2)
                                    + theirs.translation.z.powi(2);
                                agreement.translation_rel.push((d / n).sqrt());
                            }
                        }
                    }
                }
            }
            println!("{}", eidos.line("eidos solve_square_pnp (IPPE+LM)"));
            println!("{}", eidos_unrefined.line("eidos IPPE, no refine"));
            println!("{}", old.line("pre-change homography path"));
            for (method, errors, _) in &mut cv {
                println!("{}", errors.line(&format!("opencv {method}")));
            }
            for (method, _, agreement) in &mut cv {
                let pct = |v: &mut Vec<f64>, q: f64| {
                    if v.is_empty() {
                        return f64::NAN;
                    }
                    v.sort_by(f64::total_cmp);
                    v[((v.len() - 1) as f64 * q).round() as usize]
                };
                let mean_ns = agreement.ns.iter().sum::<f64>() / agreement.ns.len().max(1) as f64;
                println!(
                    "  eidos vs opencv {method}: same branch rot diff med {:.2e} p90 {:.2e} deg, trans diff med {:.2e} p90 {:.2e} (relative), other branch in {} cases; opencv {:.2} us/call",
                    pct(&mut agreement.rotation_deg, 0.5),
                    pct(&mut agreement.rotation_deg, 0.9),
                    pct(&mut agreement.translation_rel, 0.5),
                    pct(&mut agreement.translation_rel, 0.9),
                    agreement.branch_disagreements,
                    mean_ns / 1000.0
                );
            }
        }
    }
}

fn time_per_call(mut call: impl FnMut() -> bool, reps: usize) -> f64 {
    for _ in 0..reps / 10 {
        std::hint::black_box(call());
    }
    let start = Instant::now();
    for _ in 0..reps {
        std::hint::black_box(call());
    }
    start.elapsed().as_nanos() as f64 / reps as f64
}

fn timing() {
    let cases = generate_cases();
    for lens in [LensModel::Pinhole, LensModel::Fisheye] {
        let calibration = calibration_of(lens);
        let set: Vec<&Case> = cases
            .iter()
            .filter(|c| c.lens == lens && c.sigma == 0.5)
            .take(200)
            .collect();
        for (name, refine) in [
            ("IPPE + LM (default)", PnpRefineConfig::default()),
            (
                "IPPE only",
                PnpRefineConfig {
                    max_iterations: 0,
                    ..PnpRefineConfig::default()
                },
            ),
        ] {
            let mut index = 0;
            let ns = time_per_call(
                || {
                    let case = set[index % set.len()];
                    index += 1;
                    solve_square_pnp(&case.corners, SIDE, &calibration, refine).is_some()
                },
                200_000,
            );
            println!(
                "{} solve_square_pnp {name}: {:.2} us/call",
                lens_name(lens),
                ns / 1000.0
            );
        }
    }
    // Multi-tag: known tags on a ring around the camera, 1 to 8 visible.
    for count in [1usize, 2, 4, 8] {
        let calibration = fisheye_camera();
        let mut tags = Vec::new();
        for i in 0..count {
            let angle = -0.9 + 1.8 * i as f64 / (count.max(2) - 1) as f64;
            tags.push(KnownTag {
                id: i as u32,
                side: SIDE,
                reference_from_tag: Se3Transform {
                    rotation: rotation_about([0.0, 1.0, 0.0], angle),
                    translation: Translation3 {
                        x: 3.0 * angle.sin(),
                        y: 0.2 * (i % 3) as f64 - 0.2,
                        z: 3.0 * angle.cos(),
                    },
                },
                placement: None,
            });
        }
        let known_tags = KnownTagPoses::new(tags);
        let reference_from_camera = Se3Transform {
            rotation: rotation_about([0.1, 1.0, 0.0], 0.05),
            translation: Translation3 {
                x: 0.1,
                y: 0.0,
                z: 0.3,
            },
        };
        let camera_from_reference = se3_inverse(reference_from_camera);
        let mut rng = Rng(7);
        let observations: Vec<TagCorners> = known_tags
            .tags
            .iter()
            .filter_map(|tag| {
                let mut corners = render(
                    &se3_compose(camera_from_reference, tag.reference_from_tag),
                    tag.side,
                    &calibration,
                )?;
                for corner in &mut corners {
                    corner.u += 0.5 * rng.normal();
                    corner.v += 0.5 * rng.normal();
                }
                Some(TagCorners {
                    id: tag.id,
                    corners,
                })
            })
            .collect();
        let mut solver = MultiTagPoseSolver::new(known_tags, MultiTagPoseConfig::default());
        let mut out = MultiTagPose::default();
        let ns = time_per_call(
            || solver.solve_into(&observations, &calibration, None, &mut out),
            20_000,
        );
        println!(
            "fisheye MultiTagPoseSolver::solve_into, {} tags seen: {:.2} us/call (valid {}, rms {:.3} px)",
            observations.len(),
            ns / 1000.0,
            out.valid,
            out.rms_px
        );
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("cases") => write_cases(args.get(2).expect("cases path")).expect("write cases"),
        Some("report") => report(
            args.get(2).expect("cases path"),
            args.get(3).map(String::as_str),
        ),
        Some("timing") => timing(),
        _ => eprintln!("usage: pnp_opencv_compare cases|report|timing ..."),
    }
}
