//! Monte Carlo checks of the pose nodes' covariances, through the graph.
//!
//! Each trial projects the tags at a known pose, adds Gaussian pixel noise
//! to their corners, runs the node and records the error of the output pose
//! as the left perturbation `xi = log(T_est T_true^-1)` in `[w, v]` (rotation
//! radians, then translation metres, in the output's frame). Over the trials
//! the sample covariance of `xi` must match the exported covariance,
//! element-wise (the standard deviations and the correlations), and per
//! trial through NEES, whose mean is the dimension and whose 95% quantile
//! covers 95% of the trials.

#![allow(clippy::print_stderr)] // the per-check report is the output

mod common;

use std::sync::Arc;

use common::{TestGraph, compile, registry};
use daedalus::layers::graph::{GraphBody, Lit};
use eidos_aruco::{
    ArucoDetection2d, ArucoDetections, ArucoQuad, PointF, PointI,
    RefinedCorners as ArucoRefinedCorners, RefinedQuad,
};
use eidos_calibration::{Point3, Se3Transform, square_object_corners};
use eidos_daedalus::aruco::{CalibrationUncertainty, MultiTagPoseConfig, PoseConfig, ids};
use eidos_daedalus::templates::ports;
use eidos_daedalus::types::{
    CameraCalibration, Detections, KnownTagPoses, KnownTagValue, MultiTagPose, Pose3,
    RefinedCorners, TagPoseSolutions, TagPoses,
};

/// Monte Carlo trials per check.
const TRIALS: usize = 2000;
/// The corner noise, pixels per coordinate (1 sigma).
const CORNER_SIGMA_PX: f64 = 1.0;
/// The tags' edge length, metres.
const SIDE: f64 = 1.0;
/// The 95% quantile of chi-square with 6 degrees of freedom.
const CHI2_6_95: f64 = 12.592;

type Mat3 = [[f64; 3]; 3];
type Vec3 = [f64; 3];

/// A rigid transform `A_from_B` as rotation and translation, for the
/// test's own arithmetic (the expected values are computed here, not by the
/// library under test).
#[derive(Clone, Copy, Debug)]
struct Pose {
    r: Mat3,
    t: Vec3,
}

impl Pose {
    fn from_se3(pose: &Se3Transform) -> Self {
        Self {
            r: pose.rotation.m,
            t: [pose.translation.x, pose.translation.y, pose.translation.z],
        }
    }

    fn to_se3(self) -> Se3Transform {
        Se3Transform {
            rotation: eidos_calibration::RotationMatrix3 { m: self.r },
            translation: eidos_calibration::Translation3 {
                x: self.t[0],
                y: self.t[1],
                z: self.t[2],
            },
        }
    }

    fn inverse(self) -> Self {
        let r = transpose(self.r);
        Self {
            r,
            t: scale(-1.0, mat_vec(r, self.t)),
        }
    }

    fn compose(self, other: Self) -> Self {
        Self {
            r: mat_mul(self.r, other.r),
            t: add(mat_vec(self.r, other.t), self.t),
        }
    }
}

fn mat_mul(a: Mat3, b: Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, value) in row.iter_mut().enumerate() {
            *value = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

fn transpose(a: Mat3) -> Mat3 {
    std::array::from_fn(|i| std::array::from_fn(|j| a[j][i]))
}

fn mat_vec(a: Mat3, v: Vec3) -> Vec3 {
    std::array::from_fn(|i| (0..3).map(|k| a[i][k] * v[k]).sum())
}

fn add(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] + b[i])
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] - b[i])
}

fn scale(s: f64, a: Vec3) -> Vec3 {
    a.map(|x| s * x)
}

fn norm(a: Vec3) -> f64 {
    a.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// The cross-product matrix `[v]x`.
fn skew(v: Vec3) -> Mat3 {
    [[0.0, -v[2], v[1]], [v[2], 0.0, -v[0]], [-v[1], v[0], 0.0]]
}

/// Rodrigues: the rotation of the rotation vector `w`.
fn exp_so3(w: Vec3) -> Mat3 {
    let theta = norm(w);
    let k = skew(w);
    let k2 = mat_mul(k, k);
    let (a, b) = if theta < 1e-12 {
        (1.0, 0.5)
    } else {
        (theta.sin() / theta, (1.0 - theta.cos()) / (theta * theta))
    };
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let identity = if i == j { 1.0 } else { 0.0 };
            identity + a * k[i][j] + b * k2[i][j]
        })
    })
}

/// The rotation vector of `r` (valid away from a half turn).
fn log_so3(r: Mat3) -> Vec3 {
    let cos = ((r[0][0] + r[1][1] + r[2][2] - 1.0) / 2.0).clamp(-1.0, 1.0);
    let theta = cos.acos();
    let anti = [r[2][1] - r[1][2], r[0][2] - r[2][0], r[1][0] - r[0][1]];
    if theta < 1e-9 {
        return scale(0.5, anti);
    }
    scale(theta / (2.0 * theta.sin()), anti)
}

/// `V(w)^-1`, with `t = V(w) v` for the left exponential of `[w, v]`.
fn inverse_left_jacobian(w: Vec3) -> Mat3 {
    let theta = norm(w);
    let k = skew(w);
    let k2 = mat_mul(k, k);
    let c = if theta < 1e-3 {
        1.0 / 12.0
    } else {
        1.0 / (theta * theta) - (1.0 + theta.cos()) / (2.0 * theta * theta.sin())
    };
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let identity = if i == j { 1.0 } else { 0.0 };
            identity - 0.5 * k[i][j] + c * k2[i][j]
        })
    })
}

/// The left perturbation `xi = log(est * truth^-1)` as `[w, v]`: the
/// rotation vector of the error, then its translation in the output frame.
fn left_error(est: Pose, truth: Pose) -> [f64; 6] {
    let r_err = mat_mul(est.r, transpose(truth.r));
    let t_err = sub(est.t, mat_vec(r_err, truth.t));
    let w = log_so3(r_err);
    let v = mat_vec(inverse_left_jacobian(w), t_err);
    [w[0], w[1], w[2], v[0], v[1], v[2]]
}

/// Gauss-Jordan inverse of a 6 x 6 matrix.
fn invert6(m: [[f64; 6]; 6]) -> [[f64; 6]; 6] {
    let mut a = m;
    let mut inv = [[0.0; 6]; 6];
    for (i, row) in inv.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    for col in 0..6 {
        let pivot = (col..6)
            .max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs()))
            .expect("rows");
        a.swap(col, pivot);
        inv.swap(col, pivot);
        let p = a[col][col];
        for k in 0..6 {
            a[col][k] /= p;
            inv[col][k] /= p;
        }
        for row in 0..6 {
            if row != col {
                let f = a[row][col];
                for k in 0..6 {
                    a[row][k] -= f * a[col][k];
                    inv[row][k] -= f * inv[col][k];
                }
            }
        }
    }
    inv
}

/// A small deterministic generator: xorshift for uniforms, Box-Muller for
/// normals.
struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }

    fn normal(&mut self) -> f64 {
        let u1 = self.uniform();
        let u2 = self.uniform();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

/// The 1280 x 800 pinhole camera of the scenes, with a narrow lens so that
/// three of the twelve tags are in view.
fn camera() -> CameraCalibration {
    CameraCalibration {
        fx: 1400.0,
        fy: 1400.0,
        cx: 640.0,
        cy: 400.0,
        width: 1280,
        height: 800,
        ..CameraCalibration::default()
    }
}

/// Rendered corners in marker order, pixels, or `None` when a corner is
/// behind the camera or out of the image.
fn render(camera_from_tag: Pose, calibration: &CameraCalibration) -> Option<[[f64; 2]; 4]> {
    let objects = square_object_corners(SIDE);
    let mut out = [[0.0; 2]; 4];
    for (dst, object) in out.iter_mut().zip(objects) {
        let p = transform(camera_from_tag, object);
        if p.z <= 0.0 {
            return None;
        }
        let u = calibration.fx * p.x / p.z + calibration.cx;
        let v = calibration.fy * p.y / p.z + calibration.cy;
        if !(10.0..calibration.width as f64 - 10.0).contains(&u)
            || !(10.0..calibration.height as f64 - 10.0).contains(&v)
        {
            return None;
        }
        *dst = [u, v];
    }
    Some(out)
}

fn transform(pose: Pose, point: Point3) -> Point3 {
    let p = mat_vec(pose.r, [point.x, point.y, point.z]);
    Point3 {
        x: p[0] + pose.t[0],
        y: p[1] + pose.t[1],
        z: p[2] + pose.t[2],
    }
}

/// The tag's tilt from facing the camera, radians (about 34 degrees).
const TILT: f64 = 0.6;

/// The tag layout: id and `reference_from_tag`, spread over 14 m. Tags lie
/// flat on the floor (the reference frame's z = 0), turned by their yaw.
fn layout() -> Vec<(u32, Pose)> {
    let tags: [(f64, f64, f64); 12] = [
        (-6.0, -1.5, 0.4),
        (-2.5, 2.5, 1.0),
        (1.0, -3.0, 0.2),
        (4.5, 1.5, 0.7),
        (-1.0, 5.5, 0.1),
        (6.0, -4.5, 1.3),
        (-4.0, -5.0, 0.0),
        (3.0, 6.0, 0.5),
        (-7.0, 3.0, 0.9),
        (7.0, 2.5, 0.3),
        (-5.0, -6.0, 0.2),
        (5.5, -5.5, 0.8),
    ];
    tags.iter()
        .enumerate()
        .map(|(id, &(x, y, yaw))| {
            (
                id as u32,
                Pose {
                    r: exp_so3([0.0, 0.0, yaw]),
                    t: [x, y, 0.0],
                },
            )
        })
        .collect()
}

/// The camera about 8 m from the layout origin, looking at it.
fn camera_pose() -> Pose {
    let center: Vec3 = [0.0, -7.2, 3.4];
    let forward = scale(1.0 / norm(sub([0.0; 3], center)), sub([0.0; 3], center));
    let cross = |a: Vec3, b: Vec3| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let right = {
        let c = cross(forward, [0.0, 0.0, 1.0]);
        scale(1.0 / norm(c), c)
    };
    let down = cross(forward, right);
    Pose {
        r: transpose([right, down, forward]),
        t: center,
    }
}

/// Draws each tag's placement error: a 1 sigma rotation `placement_sigma_rad`
/// and translation `placement_sigma_m` in the tag's own axes, applied on the
/// right (`T exp(xi^)` with `xi` in the tag frame).
fn perturb_tag(tag: Pose, sigma_m: f64, sigma_rad: f64, rng: &mut Rng) -> Pose {
    let rotation: Vec3 = std::array::from_fn(|_| sigma_rad * rng.normal());
    let translation: Vec3 = std::array::from_fn(|_| sigma_m * rng.normal());
    Pose {
        r: mat_mul(tag.r, exp_so3(rotation)),
        t: add(tag.t, mat_vec(tag.r, translation)),
    }
}

/// The node's known tags for the layout, with the placement sigmas (or
/// exact tags).
fn known_tags(placement: Option<(f64, f64)>) -> KnownTagPoses {
    KnownTagPoses {
        tags: layout()
            .into_iter()
            .map(|(id, tag)| KnownTagValue {
                id,
                side: SIDE,
                reference_from_tag: Pose3::from_se3(&tag.to_se3()),
                placement_covariance: None,
                placement_sigma_m: placement.map(|(metres, _)| metres),
                placement_sigma_rad: placement.map(|(_, radians)| radians),
            })
            .collect(),
    }
}

fn uncertainty_lit(value: CalibrationUncertainty) -> Lit {
    let name = match value {
        CalibrationUncertainty::FromCalibration => "from_calibration",
        CalibrationUncertainty::Estimated => "estimated",
        CalibrationUncertainty::Known => "known",
        CalibrationUncertainty::Custom => "custom",
    };
    Lit::Str(name.to_owned())
}

/// The multi-tag pose node with the layout as a constant, its detections,
/// refined corners and camera as host inputs.
fn multi_tag_graph(known: &KnownTagPoses, config: MultiTagPoseConfig) -> GraphBody {
    let mut b = TestGraph::new();
    b.host_input_typed::<Detections>("detections", false);
    b.host_input_typed::<RefinedCorners>("refined_corners", false);
    b.host_input_typed::<CameraCalibration>(ports::CAMERA, false);
    b.add_node(ids::MULTI_TAG_POSE, "multi_tag_pose");
    b.from_host("detections", "multi_tag_pose", "detections");
    b.from_host("refined_corners", "multi_tag_pose", "refined_corners");
    b.from_host(ports::CAMERA, "multi_tag_pose", "camera");
    b.to_host("multi_tag_pose", "camera_pose", ports::MULTI_TAG_POSE);
    b.set_const_host("multi_tag_pose", "known_tags", known.to_host_value());
    b.set_const(
        "multi_tag_pose",
        "calibration_uncertainty",
        uncertainty_lit(config.calibration_uncertainty),
    );
    b.set_const(
        "multi_tag_pose",
        "focal_sigma_px",
        Lit::Float(config.focal_sigma_px),
    );
    b.set_const(
        "multi_tag_pose",
        "principal_sigma_px",
        Lit::Float(config.principal_sigma_px),
    );
    b.set_const(
        "multi_tag_pose",
        "distortion_sigma",
        Lit::Float(config.distortion_sigma),
    );
    b.build()
}

/// The tag pose node, detections, refined corners and camera as host inputs.
fn tag_pose_graph(config: PoseConfig) -> GraphBody {
    let mut b = TestGraph::new();
    b.host_input_typed::<Detections>("detections", false);
    b.host_input_typed::<RefinedCorners>("refined_corners", false);
    b.host_input_typed::<CameraCalibration>(ports::CAMERA, false);
    b.add_node(ids::POSE, "pose");
    b.from_host("detections", "pose", "detections");
    b.from_host("refined_corners", "pose", "refined_corners");
    b.from_host(ports::CAMERA, "pose", "camera");
    b.to_host("pose", "poses", ports::POSES);
    b.to_host("pose", "solutions", ports::POSE_SOLUTIONS);
    b.set_const("pose", "tag_size_m", Lit::Float(config.tag_size_m));
    b.set_const(
        "pose",
        "refine_iterations",
        Lit::Int(i64::from(config.refine_iterations)),
    );
    b.set_const(
        "pose",
        "calibration_uncertainty",
        uncertainty_lit(config.calibration_uncertainty),
    );
    b.set_const("pose", "focal_sigma_px", Lit::Float(config.focal_sigma_px));
    b.set_const(
        "pose",
        "principal_sigma_px",
        Lit::Float(config.principal_sigma_px),
    );
    b.set_const(
        "pose",
        "distortion_sigma",
        Lit::Float(config.distortion_sigma),
    );
    b.build()
}

/// Detections and refined corners of the tags in `view`, each corner with
/// Gaussian noise of `sigma` pixels per coordinate.
fn frame_inputs(
    view: &[(u32, [[f64; 2]; 4])],
    sigma: f64,
    rng: &mut Rng,
) -> (Detections, RefinedCorners) {
    let camera = camera();
    let mut items = Vec::new();
    let mut refined = Vec::new();
    for (id, corners) in view {
        items.push(ArucoDetection2d {
            id: *id,
            rotation: 0,
            hamming_distance: 0,
            quad: ArucoQuad {
                corners: [PointI { x: 0, y: 0 }; 4],
            },
        });
        refined.push(RefinedQuad {
            corners: corners.map(|[u, v]| PointF {
                x: (u + sigma * rng.normal()) as f32,
                y: (v + sigma * rng.normal()) as f32,
            }),
            refined: true,
        });
    }
    (
        Detections {
            detections: ArucoDetections { items },
            subpixel: Default::default(),
            refined: Default::default(),
            frame_width: camera.width,
            frame_height: camera.height,
            marker_cells: 0,
            family: String::new(),
            decision_margins: Vec::new(),
            stamp: Default::default(),
        },
        RefinedCorners {
            corners: ArucoRefinedCorners { items: refined },
            stamp: Default::default(),
        },
    )
}

/// One trial's error and covariance: the errors `xi` and each covariance.
type Trials = (Vec<[f64; 6]>, Vec<[[f64; 6]; 6]>);

/// Runs the multi-tag node `TRIALS` times on the camera's view of the
/// layout. With `placement` the layout's tags are drawn with their placement
/// errors each trial (the node is given the nominal layout and the sigmas).
fn multi_tag_trials(placement: Option<(f64, f64)>, seed: u64) -> Trials {
    let camera_from_reference = camera_pose().inverse();
    let calibration = camera();
    let tags = layout();
    let visible: Vec<usize> = (0..tags.len())
        .filter(|&k| render(camera_from_reference.compose(tags[k].1), &calibration).is_some())
        .collect();
    assert!(
        (3..=4).contains(&visible.len()),
        "the camera should see 3 to 4 tags, sees {}",
        visible.len()
    );

    let config = MultiTagPoseConfig {
        calibration_uncertainty: CalibrationUncertainty::Known,
        ..MultiTagPoseConfig::default()
    };
    let registry = registry();
    let known = known_tags(placement);
    let graph = multi_tag_graph(&known, config);
    let mut host = compile(&registry, graph);
    let mut rng = Rng(seed);
    let mut errors = Vec::with_capacity(TRIALS);
    let mut covariances = Vec::with_capacity(TRIALS);
    let camera_input = camera();
    let mut ambiguous = 0;
    for _ in 0..TRIALS {
        // The truth: the layout's tags as they are this trial.
        let view: Vec<(u32, [[f64; 2]; 4])> = visible
            .iter()
            .map(|&k| {
                let tag = match placement {
                    Some((metres, radians)) => perturb_tag(tags[k].1, metres, radians, &mut rng),
                    None => tags[k].1,
                };
                let corners =
                    render(camera_from_reference.compose(tag), &calibration).expect("visible tag");
                (tags[k].0, corners)
            })
            .collect();
        let (detections, refined) = frame_inputs(&view, CORNER_SIGMA_PX, &mut rng);
        host.host()
            .feed_typed("detections", Arc::new(detections))
            .expect("feed detections");
        host.host()
            .feed_typed("refined_corners", Arc::new(refined))
            .expect("feed refined_corners");
        host.host()
            .feed_typed(ports::CAMERA, Arc::new(camera_input))
            .expect("feed camera");
        let report = host.step().expect("tick");
        assert_eq!(report.faults, 0, "step faulted: {report:?}");
        let output = host
            .host()
            .take::<MultiTagPose>(ports::MULTI_TAG_POSE)
            .expect("take multi-tag pose")
            .expect("multi-tag pose");
        if !output.pose.valid {
            // A trial whose placement errors leave one inlier tag can be
            // ambiguous with its mirror: refused, and rare.
            assert_eq!(
                output.pose.mirror,
                eidos_calibration::MirrorStatus::Ambiguous,
                "every other frame should be posed"
            );
            ambiguous += 1;
            continue;
        }
        let estimate = Pose::from_se3(&output.pose.reference_from_camera);
        errors.push(left_error(estimate, camera_pose()));
        covariances.push(output.covariance.expect("a covariance"));
    }
    assert!(
        ambiguous * 100 <= TRIALS,
        "{ambiguous} ambiguous of {TRIALS}"
    );
    (errors, covariances)
}

/// The tag pose node on one tag `camera_from_tag`, `TRIALS` times. Returns
/// the errors of the best pose, their covariances, and the alternative pose
/// covariances' errors when the solution has the other IPPE pose.
fn tag_pose_trials(seed: u64) -> (Trials, Trials) {
    let calibration = camera();
    // A tag 8 m out, 1.6 m to the right and 0.9 m up, turned to face the
    // camera and tilted by about 34 degrees.
    let camera_from_tag = Pose {
        r: mat_mul(
            exp_so3([0.0, 0.0, 0.3]),
            exp_so3([std::f64::consts::PI - TILT, 0.0, 0.0]),
        ),
        t: [1.6, -0.9, 8.0],
    };
    let corners = render(camera_from_tag, &calibration).expect("the tag is in view");
    let config = PoseConfig {
        tag_size_m: SIDE,
        calibration_uncertainty: CalibrationUncertainty::Known,
        ..PoseConfig::default()
    };
    let registry = registry();
    let graph = tag_pose_graph(config);
    let mut host = compile(&registry, graph);
    let mut rng = Rng(seed);
    let (mut best, mut alternative) = ((Vec::new(), Vec::new()), (Vec::new(), Vec::new()));
    // The other IPPE pose of the noise-free view: the reference that each
    // trial's alternative is compared with.
    let truth_alternative = {
        let (detections, refined) = frame_inputs(&[(7, corners)], 0.0, &mut rng);
        host.host()
            .feed_typed("detections", Arc::new(detections))
            .expect("feed detections");
        host.host()
            .feed_typed("refined_corners", Arc::new(refined))
            .expect("feed refined_corners");
        host.host()
            .feed_typed(ports::CAMERA, Arc::new(calibration))
            .expect("feed camera");
        let report = host.step().expect("tick");
        assert_eq!(report.faults, 0, "step faulted: {report:?}");
        let _ = host.host().take_value(ports::POSES);
        let solutions = host
            .host()
            .take::<TagPoseSolutions>(ports::POSE_SOLUTIONS)
            .expect("take solutions")
            .expect("solutions");
        solutions
            .solutions
            .items
            .first()
            .and_then(|item| item.camera_from_tag_alternative())
            .map(|pose| Pose::from_se3(&pose))
    };
    for _ in 0..TRIALS {
        let noisy = render(camera_from_tag, &calibration).expect("in view");
        let (detections, refined) = frame_inputs(&[(7, noisy)], CORNER_SIGMA_PX, &mut rng);
        host.host()
            .feed_typed("detections", Arc::new(detections))
            .expect("feed detections");
        host.host()
            .feed_typed("refined_corners", Arc::new(refined))
            .expect("feed refined_corners");
        host.host()
            .feed_typed(ports::CAMERA, Arc::new(calibration))
            .expect("feed camera");
        let report = host.step().expect("tick");
        assert_eq!(report.faults, 0, "step faulted: {report:?}");
        let poses = host
            .host()
            .take::<TagPoses>(ports::POSES)
            .expect("take poses")
            .expect("poses");
        let solutions = host
            .host()
            .take::<TagPoseSolutions>(ports::POSE_SOLUTIONS)
            .expect("take solutions")
            .expect("solutions");
        let item = solutions.solutions.items.first().expect("one solution");
        // The node's `poses` entry is the same covariance as the solution's.
        assert_eq!(poses.covariances.first(), solutions.covariances.first());
        best.0.push(left_error(
            Pose::from_se3(&item.camera_from_tag_best()),
            camera_from_tag,
        ));
        best.1
            .push(solutions.covariances[0].expect("a best covariance"));
        if let (Some(truth), Some(estimate)) = (
            truth_alternative,
            item.camera_from_tag_alternative()
                .map(|pose| Pose::from_se3(&pose)),
        ) {
            alternative.0.push(left_error(estimate, truth));
            alternative
                .1
                .push(solutions.alternative_covariances[0].expect("an alternative covariance"));
        }
    }
    (best, alternative)
}

/// The comparison of the errors with the covariances: the mean covariance
/// element-wise and each trial's NEES. Prints the table; the caller asserts.
struct Comparison {
    std_ratio: [f64; 6],
    max_corr_diff: f64,
    mean_nees: f64,
    coverage: f64,
}

fn compare(label: &str, errors: &[[f64; 6]], covariances: &[[[f64; 6]; 6]]) -> Comparison {
    let n = errors.len() as f64;
    let mut mean = [0.0; 6];
    for xi in errors {
        for i in 0..6 {
            mean[i] += xi[i] / n;
        }
    }
    let mut sample = [[0.0; 6]; 6];
    for xi in errors {
        for i in 0..6 {
            for j in 0..6 {
                sample[i][j] += (xi[i] - mean[i]) * (xi[j] - mean[j]) / (n - 1.0);
            }
        }
    }
    let mut predicted = [[0.0; 6]; 6];
    for c in covariances {
        for i in 0..6 {
            for j in 0..6 {
                predicted[i][j] += c[i][j] / n;
            }
        }
    }
    let sd = |m: &[[f64; 6]; 6], i: usize| m[i][i].sqrt();
    let corr = |m: &[[f64; 6]; 6], i: usize, j: usize| m[i][j] / (sd(m, i) * sd(m, j));
    let std_ratio: [f64; 6] = std::array::from_fn(|i| sd(&sample, i) / sd(&predicted, i));
    let mut max_corr_diff: f64 = 0.0;
    for i in 0..6 {
        for j in 0..6 {
            max_corr_diff = max_corr_diff.max((corr(&sample, i, j) - corr(&predicted, i, j)).abs());
        }
    }
    // NEES against the mean covariance: each trial's own covariance is built
    // from its residuals (for one tag, two degrees of freedom), so its
    // inverse is heavy-tailed and the per-trial NEES is not chi-square.
    let inverse = invert6(predicted);
    let nees: Vec<f64> = errors
        .iter()
        .map(|xi| {
            let mut value = 0.0;
            for i in 0..6 {
                for j in 0..6 {
                    value += xi[i] * inverse[i][j] * xi[j];
                }
            }
            value
        })
        .collect();
    let mean_nees = nees.iter().sum::<f64>() / n;
    let coverage = nees.iter().filter(|&&d| d <= CHI2_6_95).count() as f64 / n;
    eprintln!("{label}: {} trials", errors.len());
    eprintln!("  sigma sample/predicted: {std_ratio:.3?}");
    eprintln!("  max correlation difference: {max_corr_diff:.3}");
    eprintln!("  mean NEES {mean_nees:.2} (6), coverage of the 95% region {coverage:.3}");
    Comparison {
        std_ratio,
        max_corr_diff,
        mean_nees,
        coverage,
    }
}

fn assert_consistent(label: &str, comparison: &Comparison) {
    for (i, ratio) in comparison.std_ratio.iter().enumerate() {
        assert!(
            (0.85..1.15).contains(ratio),
            "{label}: component {i} sigma ratio {ratio:.3}"
        );
    }
    assert!(
        comparison.max_corr_diff < 0.1,
        "{label}: correlations differ by {:.3}",
        comparison.max_corr_diff
    );
    assert!(
        (5.0..7.0).contains(&comparison.mean_nees),
        "{label}: mean NEES {:.2}",
        comparison.mean_nees
    );
    assert!(
        (0.91..0.98).contains(&comparison.coverage),
        "{label}: coverage {:.3}",
        comparison.coverage
    );
}

#[test]
fn multi_tag_covariance_matches_the_spread_of_node_outputs() {
    let (errors, covariances) = multi_tag_trials(None, 0x5eed_0001);
    let comparison = compare("multi_tag_pose", &errors, &covariances);
    assert_consistent("multi_tag_pose", &comparison);
}

#[test]
fn multi_tag_covariance_matches_the_spread_with_layout_placement_error() {
    let (errors, covariances) = multi_tag_trials(Some((0.02, 0.01)), 0x5eed_0002);
    let comparison = compare("multi_tag_pose, placement", &errors, &covariances);
    assert_consistent("multi_tag_pose, placement", &comparison);
}

#[test]
fn tag_pose_covariance_matches_the_spread_of_node_outputs() {
    let (best, alternative) = tag_pose_trials(0x5eed_0003);
    let comparison = compare("aruco.pose best", &best.0, &best.1);
    assert_consistent("aruco.pose best", &comparison);
    let comparison = compare("aruco.pose alternative", &alternative.0, &alternative.1);
    assert_consistent("aruco.pose alternative", &comparison);
}
