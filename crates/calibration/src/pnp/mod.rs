//! Lens-model-aware perspective-n-point: the pose of a planar square from
//! its four corners (IPPE with both solutions), and Levenberg-Marquardt
//! refinement of any pose against pixels in the distorted image.
//!
//! [`solve_square_pnp`] unprojects the corners through the calibration's
//! lens model ([`crate::unproject_pixel`]: pinhole Brown-Conrady or
//! equidistant fisheye, each inverted by Newton's method), solves the
//! square's two IPPE poses on the undistorted normalized points (Collins and
//! Bartoli, "Infinitesimal Plane-Based Pose Estimation", 2014), refines
//! both by minimising the reprojection error in the distorted image through
//! the same lens model ([`refine_pose_lm`]), and reports the best fit with
//! the other closed-form branch and the [ambiguity](SquarePoseSolution::ambiguity).
//!
//! Poses are `camera_from_object` transforms: a camera-frame point is
//! `R * object + t`. The camera frame is the optical one: `x` right, `y`
//! down, `z` forward along the optical axis.
//!
//! The `general` submodule solves arbitrary, non-planar correspondences: P3P, EPnP,
//! SQPnP and RANSAC over them ([`solve_pnp`], [`solve_pnp_ransac`]).
//!
//! Nothing here allocates: the square solver works on arrays and the
//! refinement streams its normal equations over the caller's slices.

use crate::lie::transpose3;
use crate::types::mat3_mul;
use crate::{
    CameraCalibration, INTRINSIC_PARAMETERS, IntrinsicsSigma, LensModel, PixelCoordinate, Point2,
    Point3, RobustLoss, RodriguesVector, RotationMatrix3, Se3Transform, Translation3,
    homography::solve_linear_8x8, project_camera_point_checked, project_camera_point_with_jacobian,
    robust_loss_weight, rodrigues_to_matrix, unproject_pixel,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub mod f32_board;
pub mod f32_board_pose;
pub mod f32_filter;
pub mod f32_focal;
pub mod f32_intrinsics;
pub mod f32_multicam;
pub mod f32_multitag;
pub mod f32_ray;
mod f32_square;
pub mod f32_undistort;
mod general;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
mod square;
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
mod x86;

pub use f32_board::{
    BoardPoseTrackResultF32, BoardTagObservationF32, CoplanarDisambiguationConfigF32,
    CoplanarDisambiguationResultF32, GridBoardLayoutF32, MAX_BOARD_OBSERVATIONS_F32,
    TemporalBoardPoseConfigF32, TemporalGridBoardPoseTrackerF32, disambiguate_coplanar_poses_f32,
    disambiguate_coplanar_poses_with_prior_f32, estimate_grid_board_pose_f32,
    refine_coplanar_tag_orientations_f32,
};
pub use f32_board_pose::{
    BoardPoseConfigF32, BoardPoseResultF32, CameraIntrinsicsF32, RigidBoardTagObsF32,
    solve_rigid_board_pose_distorted_f32, solve_rigid_board_pose_f32,
};
pub use f32_filter::{
    OneEuroPoseConfigF32, Se3OneEuroFilterF32, TemporalTagPoseConfigF32, TemporalTagPoseTrackerF32,
};
pub use f32_focal::{
    FocalEstimateF32, FocalSanityCheckF32, MAX_FOCAL_SAMPLES_F32, OnlineFocalEstimatorF32,
    check_pinhole_focal_sanity_f32, estimate_pinhole_focal_from_distorted_squares_f32,
    estimate_pinhole_focal_from_squares_f32,
};
pub use f32_intrinsics::{
    BoardViewF32, CalibSolveConfigF32, CalibSolveResultF32, MAX_CALIB_VIEWS_F32, PlanarPointObsF32,
    calibrate_planar_intrinsics_f32,
};
pub use f32_multicam::{
    CameraExtrinsicF32, MultiCamConfigF32, MultiCamPoseSolutionF32, MultiCamTagObservationF32,
    estimate_multicam_field_pose_f32,
};
pub use f32_multitag::{
    MultiTagConfigF32, MultiTagPoseSolutionF32, Se3F32, TagFieldObservationF32, TagFieldPoseF32,
    estimate_multitag_pose_f32,
};
pub use f32_ray::{
    intersect_ray_plane_f32, project_pixel_to_plane_f32, try_unproject_pixel_ray_f32,
    unproject_pixel_ray_f32,
};
pub use f32_square::{
    CameraCalibrationF32, PoseCandidateF32, PreparedCameraF32, Se3TransformF32,
    SquarePoseSolutionF32, ippe_square_f32, project_camera_point_f32, project_se3_axes_f32,
    project_se3_axes_prepared_f32, project_se3_cube_f32, project_se3_cube_prepared_f32,
    solve_square_pnp_f32, solve_square_pnp_prepared_f32, unproject_pixel_f32,
};
pub use f32_undistort::{
    CameraDistortionF32, PinholeIntrinsicsF32, distort_point_brown_conrady_f32,
    distort_quad_corners_f32, undistort_point_brown_conrady_f32, undistort_quad_corners_f32,
};
pub use general::{
    P3pSolutions, PnpMethod, PnpRansacConfig, PnpRansacResult, PnpRansacSample, PnpSolver, epnp,
    p3p, solve_pnp, solve_pnp_ransac, sqpnp,
};

/// Assumed pixel noise per corner coordinate without a separate measurement.
pub(crate) const DEFAULT_CORNER_SIGMA_PX: f64 = 0.3;

/// Default floor added in quadrature to both errors of the ambiguity ratio, in
/// pixels: the RMS a correct fit of a square's four corners leaves with the
/// expected corner noise of 0.3 px per coordinate (`0.3 sqrt(2 / 4)`: eight
/// coordinates less six pose parameters leave two degrees of freedom, over
/// four corners). Below it the corners cannot tell two
/// errors apart, so noise-free corners, whose errors sit at rounding level,
/// read as the same corners would with that noise.
pub const AMBIGUITY_ERROR_FLOOR_PX: f64 =
    DEFAULT_CORNER_SIGMA_PX * core::f64::consts::FRAC_1_SQRT_2;

/// The squared chord `c0^2 = 4 sin^2(1.5 deg)` of two rotations 3 degrees
/// apart, at which a square's two branches count half as two poses: the
/// ambiguity's error ratio is scaled by `c^2 / (c^2 + c0^2)`, with `c` the
/// chord between the branches' rotations ([`rotation_chord2`]). A head-on
/// square's branches are nearly one pose and choosing between them changes
/// little (scale near 0); a real flip, tens of degrees away, keeps the ratio
/// whole. A smooth form of the old cut at 3 degrees, which made the
/// ambiguity jump there.
pub(crate) const SAME_POSE_CHORD2: f64 = 0.002_740_930_490_852_252_4;

/// Two branches whose rotations' squared chord is below this (0.057 degrees
/// apart) are one pose: the square faces the camera head-on and has no
/// second branch.
pub(crate) const ONE_BRANCH_CHORD2: f64 = 1e-6;

/// Damping past which a refinement stops: no step that small lowers the
/// cost, so the pose is at a minimum (to rounding).
const MAX_LAMBDA: f64 = 1e8;

/// Relative cost decrease below which a refinement has converged.
const CONVERGED_IMPROVEMENT: f64 = 1e-10;

/// Levenberg-Marquardt refinement of a pose against pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PnpRefineConfig {
    /// Most Gauss-Newton steps; 0 skips refinement.
    pub max_iterations: u32,
    /// Weighting of each point's pixel residual (its length).
    pub loss: RobustLoss,
}

impl PnpRefineConfig {
    /// Default high-accuracy refinement (up to 20 L2 Levenberg-Marquardt steps).
    pub const DEFAULT: Self = Self {
        max_iterations: 20,
        loss: RobustLoss::L2,
    };

    /// Bounded low-latency refinement (up to 4 L2 Levenberg-Marquardt steps),
    /// intended for real-time tracking loops and 32-bit MCU targets where the
    /// IPPE initialization is already close to the optimum.
    pub const FAST: Self = Self {
        max_iterations: 4,
        loss: RobustLoss::L2,
    };

    /// Skip Levenberg-Marquardt refinement and keep the closed-form IPPE
    /// solution directly (`max_iterations: 0`).
    pub const NONE: Self = Self {
        max_iterations: 0,
        loss: RobustLoss::L2,
    };
}

impl Default for PnpRefineConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// A refined pose and how well it explains the pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PnpRefineResult {
    pub camera_from_object: Se3Transform,
    /// Root mean square pixel residual (the length of each point's
    /// residual) after refinement.
    pub rms_px: f64,
    /// The same before refinement.
    pub initial_rms_px: f64,
    /// Accepted steps.
    pub iterations: u32,
}

/// One pose of a square and its root mean square reprojection error in the
/// distorted image, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoseCandidate {
    pub camera_from_object: Se3Transform,
    pub rms_px: f64,
}

/// The pose of a square from its four corners.
///
/// A planar square seen in perspective has two poses that explain its
/// corners (the "flip" ambiguity), the two branches of IPPE's closed form:
/// the plane's normal and its reflection about the line of sight to the
/// square, a rotation twice the angle between the two apart. Both are
/// refined and `best` is the better fit; `alternative` is the other branch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SquarePoseSolution {
    pub best: PoseCandidate,
    /// The other branch, as IPPE's closed form gives it (not refined), with
    /// its error in the distorted image. Refining it is not held to its
    /// branch: near head-on the error often has no second minimum and the
    /// refinement slides into `best`'s, and with few steps it stops partway;
    /// either way the result is neither branch. Never a copy of `best`:
    /// `None` when the two branches are one pose (the square faces the camera
    /// head-on) or the other branch has no reprojection.
    pub alternative: Option<PoseCandidate>,
    /// How well the corners fit the other branch, from near 0 (clearly worse:
    /// the pose is certain) to near 1 (they fit both: small or distant tags
    /// seen nearly head-on, and the choice is a guess). Scored on the
    /// closed-form pair, before any refinement, so it does not depend on the
    /// refinement setting and changes smoothly with the corners:
    /// `sqrt((e_best^2 + f^2) / (e_other^2 + f^2))`, the branches' errors raised
    /// by the corner noise floor `f` (default [`AMBIGUITY_ERROR_FLOOR_PX`]), at most 1,
    /// scaled by how far apart the branches are (near 0 for branches within a
    /// few degrees, half at 3 degrees). 0 when there is no `alternative`.
    pub ambiguity: f64,
}

/// Corners of a square of edge `side` centred on the origin of its plane,
/// in marker corner order: corner 0 top-left, then top-right, bottom-right,
/// bottom-left. The square's frame has `x` to the right and `y` down the
/// marker (as the image sees a marker facing the camera) and `z = x × y`
/// into the marker, away from a camera that sees its face.
pub fn square_object_corners(side: f64) -> [Point3; 4] {
    let h = side * 0.5;
    [
        Point3 {
            x: -h,
            y: -h,
            z: 0.0,
        },
        Point3 {
            x: h,
            y: -h,
            z: 0.0,
        },
        Point3 { x: h, y: h, z: 0.0 },
        Point3 {
            x: -h,
            y: h,
            z: 0.0,
        },
    ]
}

/// The pose of a square of edge `side` (in the units the pose's translation
/// comes out in) from its corners in pixels of the distorted image, in the
/// order of [`square_object_corners`]. `None` when the calibration is
/// [`crate::CalibrationStatus::Uncalibrated`], a corner has no ray in the
/// lens model, or the corners are degenerate.
pub fn solve_square_pnp(
    corners: &[PixelCoordinate; 4],
    side: f64,
    calibration: &CameraCalibration,
    refine: PnpRefineConfig,
) -> Option<SquarePoseSolution> {
    solve_square_pnp_with_corner_sigma(corners, side, calibration, refine, DEFAULT_CORNER_SIGMA_PX)
}

/// [`solve_square_pnp`] with an independently measured standard deviation
/// in pixels per corner coordinate. This changes only the ambiguity score.
/// A square leaves just two residual degrees of freedom. Even a flipped
/// pose can fit very closely, so estimating the noise from that same fit
/// can make the wrong branch look certain. Use the default solver when
/// the detector's noise is unknown.
///
/// Returns `None` for a nonpositive sigma or an unrepresentable variance.
pub fn solve_square_pnp_with_corner_sigma(
    corners: &[PixelCoordinate; 4],
    side: f64,
    calibration: &CameraCalibration,
    refine: PnpRefineConfig,
    corner_sigma_px: f64,
) -> Option<SquarePoseSolution> {
    let floor = corner_sigma_px * core::f64::consts::FRAC_1_SQRT_2;
    let floor2 = floor * floor;
    if !(corner_sigma_px > 0.0 && floor2.is_normal() && side.is_finite() && side > 0.0)
        || calibration.status() == crate::CalibrationStatus::Uncalibrated
    {
        return None;
    }
    let mut normalized = [Point2::default(); 4];
    for (out, corner) in normalized.iter_mut().zip(corners) {
        *out = unproject_pixel(*corner, calibration)?;
    }
    let object = square_object_corners(side);
    let closed_form = ippe_square(&normalized, side)?;
    // Both solvers retain the initial pixel error from their first pass.
    let refined = closed_form.map(|candidate| {
        if refine.loss == RobustLoss::L2 {
            square::refine_square(corners, side, calibration, candidate, refine.max_iterations)
        } else {
            refine_pose_lm(&object, corners, calibration, candidate, refine)
        }
    });
    let fit = match refined {
        [Some(a), Some(b)] if b.rms_px < a.rms_px => b,
        [Some(a), _] => a,
        [None, Some(b)] => b,
        [None, None] => return None,
    };
    let best = PoseCandidate {
        camera_from_object: fit.camera_from_object,
        rms_px: fit.rms_px,
    };
    // The branch the best pose lies in (the nearer closed-form start), and
    // the other one.
    let chord2 = |a: &Se3Transform, b: &Se3Transform| rotation_chord2(&a.rotation, &b.rotation);
    let pose = &best.camera_from_object;
    let branch = usize::from(chord2(pose, &closed_form[1]) < chord2(pose, &closed_form[0]));
    let other = 1 - branch;
    let apart = chord2(&closed_form[0], &closed_form[1]);
    // The other branch as its closed form: refined, it is not held to its
    // branch (see `SquarePoseSolution::alternative`).
    let alternative = refined[other]
        .filter(|_| apart >= ONE_BRANCH_CHORD2)
        .map(|other_fit| PoseCandidate {
            camera_from_object: closed_form[other],
            rms_px: other_fit.initial_rms_px,
        });
    let ambiguity = match (refined[branch], alternative) {
        (Some(best_branch), Some(other_branch)) => {
            let ratio = ((best_branch.initial_rms_px * best_branch.initial_rms_px + floor2)
                / (other_branch.rms_px * other_branch.rms_px + floor2))
                .sqrt()
                .min(1.0);
            ratio * apart / (apart + SAME_POSE_CHORD2)
        }
        _ => 0.0,
    };
    Some(SquarePoseSolution {
        best,
        alternative,
        ambiguity,
    })
}

/// `4 sin^2(angle / 2)`, the squared chord between two rotations
/// (`3 - trace(A^T B)`): monotone in their angle, without an `acos`.
pub(crate) fn rotation_chord2(a: &RotationMatrix3, b: &RotationMatrix3) -> f64 {
    let mut trace = 0.0;
    for r in 0..3 {
        for c in 0..3 {
            trace += a.m[r][c] * b.m[r][c];
        }
    }
    (3.0 - trace).max(0.0)
}

/// The two IPPE poses of a square of edge `side` whose corners (in the
/// order of [`square_object_corners`]) are at the undistorted normalized
/// image points `normalized`. Unordered and unrefined.
pub fn ippe_square(normalized: &[Point2; 4], side: f64) -> Option<[Se3Transform; 2]> {
    let object = square_object_corners(side);
    let h = homography_square(side * 0.5, normalized)
        .or_else(|| homography_4pt(&object, normalized))?;
    // Jacobian of the homography at the object origin, and the origin's
    // image (h[2][2] is 1).
    let j00 = h[0][0] - h[2][0] * h[0][2];
    let j01 = h[0][1] - h[2][1] * h[0][2];
    let j10 = h[1][0] - h[2][0] * h[1][2];
    let j11 = h[1][1] - h[2][1] * h[1][2];
    let (ra, rb) = ippe_rotations([[j00, j01], [j10, j11]], h[0][2], h[1][2])?;
    let ta = planar_translation(&object, normalized, &ra)?;
    let tb = planar_translation(&object, normalized, &rb)?;
    Some([
        Se3Transform {
            rotation: ra,
            translation: ta,
        },
        Se3Transform {
            rotation: rb,
            translation: tb,
        },
    ])
}

/// [`homography_4pt`] of the square `(±half, ±half)`, whose eight
/// equations reduce to two in the last row's unknowns. `None` for corners
/// that are not a convex quadrilateral seen from its front.
fn homography_square(half: f64, image: &[Point2; 4]) -> Option<[[f64; 3]; 3]> {
    let [p0, p1, p2, p3] = *image;
    let (dx20, dx13) = (p2.x - p0.x, p1.x - p3.x);
    let (dy20, dy13) = (p2.y - p0.y, p1.y - p3.y);
    let (a00, a01, b0) = (dx20 - dx13, dx20 + dx13, p1.x + p3.x - p0.x - p2.x);
    let (a10, a11, b1) = (dy20 - dy13, dy20 + dy13, p1.y + p3.y - p0.y - p2.y);
    let det = a00 * a11 - a01 * a10;
    if det.is_nan() || det.abs() <= 1e-24 {
        return None;
    }
    let inv = 1.0 / det;
    let h20 = (b0 * a11 - a01 * b1) * inv;
    let h21 = (a00 * b1 - b0 * a10) * inv;
    // The corners' depths (relative to the centre's).
    let w = [
        1.0 - h20 - h21,
        1.0 + h20 - h21,
        1.0 + h20 + h21,
        1.0 - h20 + h21,
    ];
    if !w.iter().all(|w| *w > 1e-6) {
        return None;
    }
    let row = |c: [f64; 4]| {
        let c = [w[0] * c[0], w[1] * c[1], w[2] * c[2], w[3] * c[3]];
        let scale = 0.25 / half;
        [
            (c[1] + c[2] - c[0] - c[3]) * scale,
            (c[2] + c[3] - c[0] - c[1]) * scale,
            (c[0] + c[1] + c[2] + c[3]) * 0.25,
        ]
    };
    let m = [
        row([p0.x, p1.x, p2.x, p3.x]),
        row([p0.y, p1.y, p2.y, p3.y]),
        [h20 / half, h21 / half, 1.0],
    ];
    m.iter().flatten().all(|v| v.is_finite()).then_some(m)
}

/// The homography `H` (`h[2][2] = 1`) taking the plane points `object`
/// (`z` ignored) to `image`, from exactly four correspondences.
fn homography_4pt(object: &[Point3; 4], image: &[Point2; 4]) -> Option<[[f64; 3]; 3]> {
    let mut a = [[0.0f64; 9]; 8];
    for (index, (o, i)) in object.iter().zip(image).enumerate() {
        a[2 * index] = [o.x, o.y, 1.0, 0.0, 0.0, 0.0, -i.x * o.x, -i.x * o.y, i.x];
        a[2 * index + 1] = [0.0, 0.0, 0.0, o.x, o.y, 1.0, -i.y * o.x, -i.y * o.y, i.y];
    }
    let h = solve_linear_8x8(a)?;
    let m = [[h[0], h[1], h[2]], [h[3], h[4], h[5]], [h[6], h[7], 1.0]];
    m.iter().flatten().all(|v| v.is_finite()).then_some(m)
}

/// IPPE's two rotations from the homography's Jacobian `j` at the plane's
/// origin and the origin's image `(p, q)`.
fn ippe_rotations(j: [[f64; 2]; 2], p: f64, q: f64) -> Option<(RotationMatrix3, RotationMatrix3)> {
    // Rv rotates the optical axis onto the ray through (p, q): the
    // transpose of the rotation taking that ray to the z axis.
    let norm = (p * p + q * q + 1.0).sqrt();
    let (ax, ay, az) = (p / norm, q / norm, 1.0 / norm);
    let d = 1.0 / (1.0 + az);
    let to_z = [
        [1.0 - ax * ax * d, -ax * ay * d, -ax],
        [-ax * ay * d, 1.0 - ay * ay * d, -ay],
        [ax, ay, 1.0 - (ax * ax + ay * ay) * d],
    ];
    let rv = transpose3(to_z);
    let b00 = rv[0][0] - p * rv[2][0];
    let b01 = rv[0][1] - p * rv[2][1];
    let b10 = rv[1][0] - q * rv[2][0];
    let b11 = rv[1][1] - q * rv[2][1];
    let det = b00 * b11 - b01 * b10;
    if det.is_nan() || det.abs() <= 1e-15 {
        return None;
    }
    let inv = 1.0 / det;
    let (bi00, bi01, bi10, bi11) = (b11 * inv, -b01 * inv, -b10 * inv, b00 * inv);
    let a00 = bi00 * j[0][0] + bi01 * j[1][0];
    let a01 = bi00 * j[0][1] + bi01 * j[1][1];
    let a10 = bi10 * j[0][0] + bi11 * j[1][0];
    let a11 = bi10 * j[0][1] + bi11 * j[1][1];
    // Largest singular value of A.
    let ata00 = a00 * a00 + a01 * a01;
    let ata01 = a00 * a10 + a01 * a11;
    let ata11 = a10 * a10 + a11 * a11;
    let gamma2 =
        0.5 * (ata00 + ata11 + ((ata00 - ata11) * (ata00 - ata11) + 4.0 * ata01 * ata01).sqrt());
    let gamma = gamma2.sqrt();
    if gamma.is_nan() || gamma <= f64::from(f32::EPSILON) {
        return None;
    }
    let r00 = a00 / gamma;
    let r01 = a01 / gamma;
    let r10 = a10 / gamma;
    let r11 = a11 / gamma;
    let b0 = (1.0 - r00 * r00 - r10 * r10).max(0.0).sqrt();
    let mut b1 = (1.0 - r01 * r01 - r11 * r11).max(0.0).sqrt();
    if -r00 * r01 - r10 * r11 < 0.0 {
        b1 = -b1;
    }
    let rotation = |sign: f64| {
        let c0 = [r00, r10, sign * b0];
        let c1 = [r01, r11, sign * b1];
        let c2 = cross(c0, c1);
        let local = [
            [c0[0], c1[0], c2[0]],
            [c0[1], c1[1], c2[1]],
            [c0[2], c1[2], c2[2]],
        ];
        RotationMatrix3 {
            m: mat3_mul(rv, local),
        }
    };
    Some((rotation(1.0), rotation(-1.0)))
}

/// The least-squares translation that, with `rotation`, maps the plane
/// points `object` onto the normalized image points `image`.
fn planar_translation(
    object: &[Point3; 4],
    image: &[Point2; 4],
    rotation: &RotationMatrix3,
) -> Option<Translation3> {
    // Each point gives t_x - u t_z = u (R X)_z - (R X)_x and
    // t_y - v t_z = v (R X)_z - (R X)_y.
    let mut ata = [[0.0f64; 3]; 3];
    let mut atb = [0.0f64; 3];
    for (o, i) in object.iter().zip(image) {
        let rx = mat_vec(rotation.m, [o.x, o.y, o.z]);
        for (row, rhs) in [
            ([1.0, 0.0, -i.x], i.x * rx[2] - rx[0]),
            ([0.0, 1.0, -i.y], i.y * rx[2] - rx[1]),
        ] {
            for r in 0..3 {
                for c in 0..3 {
                    ata[r][c] += row[r] * row[c];
                }
                atb[r] += row[r] * rhs;
            }
        }
    }
    let t = solve_3x3(ata, atb)?;
    Some(Translation3 {
        x: t[0],
        y: t[1],
        z: t[2],
    })
}

/// Root mean square pixel residual of `camera_from_object` against
/// `image`, through the lens model; `None` when a point is not in front of
/// the camera.
pub fn reprojection_rms(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    camera_from_object: &Se3Transform,
) -> Option<f64> {
    if object.is_empty() || object.len() != image.len() {
        return None;
    }
    let mut sum = 0.0;
    for (o, i) in object.iter().zip(image) {
        let projected =
            project_camera_point_checked(transform_point(camera_from_object, *o), calibration)?;
        let du = projected.u - i.u;
        let dv = projected.v - i.v;
        sum += du * du + dv * dv;
    }
    Some((sum / object.len() as f64).sqrt())
}

/// The translation that, with the given `rotation` (camera from object),
/// best maps `object` onto `image`: the linear least-squares solution on
/// the undistorted normalized points, so it needs no starting pose and has
/// no second solution. Each point gives `t_x - x t_z = x (R X)_z - (R X)_x`
/// and `t_y - y t_z = y (R X)_z - (R X)_y`, `(x, y)` its undistorted
/// normalized point. The start of [`refine_translation_lm`]. `None` with
/// fewer than two points, when a pixel has no unprojection, or when the
/// points do not fix the translation.
pub fn translation_for_rotation(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    rotation: &RotationMatrix3,
) -> Option<Translation3> {
    if object.len() < 2 || object.len() != image.len() {
        return None;
    }
    let mut ata = [[0.0f64; 3]; 3];
    let mut atb = [0.0f64; 3];
    for (o, pixel) in object.iter().zip(image) {
        let i = unproject_pixel(*pixel, calibration)?;
        let rx = mat_vec(rotation.m, [o.x, o.y, o.z]);
        for (row, rhs) in [
            ([1.0, 0.0, -i.x], i.x * rx[2] - rx[0]),
            ([0.0, 1.0, -i.y], i.y * rx[2] - rx[1]),
        ] {
            for r in 0..3 {
                for c in 0..3 {
                    ata[r][c] += row[r] * row[c];
                }
                atb[r] += row[r] * rhs;
            }
        }
    }
    let t = solve_3x3(ata, atb)?;
    let translation = Translation3 {
        x: t[0],
        y: t[1],
        z: t[2],
    };
    (translation.x.is_finite() && translation.y.is_finite() && translation.z.is_finite())
        .then_some(translation)
}

/// [`refine_pose_lm`] with the rotation held: Levenberg-Marquardt over the
/// translation alone (three parameters), minimising the same pixel
/// residuals through the lens model with the same loss. For a rotation
/// known from outside the image (an inertial heading composed with the
/// camera's mounting), where the image only has to place the camera. The
/// result's rotation is `initial`'s, unchanged. `None` when the initial
/// pose puts a point behind the camera or there are fewer than two points.
pub fn refine_translation_lm(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    initial: Se3Transform,
    config: PnpRefineConfig,
) -> Option<PnpRefineResult> {
    if object.len() < 2 || object.len() != image.len() {
        return None;
    }
    let mut pose = initial;
    let (mut cost, mut sum_sq) = robust_cost(object, image, calibration, &pose, config.loss, None)?;
    let initial_rms_px = (sum_sq / object.len() as f64).sqrt();
    let mut lambda = 1e-3;
    let mut iterations = 0u32;
    'outer: for _ in 0..config.max_iterations {
        // The translation block of the pose's normal equations: a
        // left-multiplied increment with no rotation moves every camera
        // point by the translation step, so its rows are the translation
        // columns of the full Jacobian.
        let (normal, gradient) =
            normal_equations(object, image, calibration, &pose, config.loss, None)?;
        loop {
            let mut damped = [[0.0f64; 3]; 3];
            let mut rhs = [0.0f64; 3];
            for r in 0..3 {
                for c in 0..3 {
                    damped[r][c] = normal[r + 3][c + 3];
                }
                damped[r][r] += lambda * normal[r + 3][r + 3].max(1e-12);
                rhs[r] = gradient[r + 3];
            }
            let Some(step) = solve_3x3(damped, rhs) else {
                lambda *= 10.0;
                if lambda > MAX_LAMBDA {
                    break 'outer;
                }
                continue;
            };
            let candidate = Se3Transform {
                rotation: pose.rotation,
                translation: Translation3 {
                    x: pose.translation.x + step[0],
                    y: pose.translation.y + step[1],
                    z: pose.translation.z + step[2],
                },
            };
            match robust_cost(object, image, calibration, &candidate, config.loss, None) {
                Some((candidate_cost, candidate_sq)) if candidate_cost < cost => {
                    let improvement = cost - candidate_cost;
                    pose = candidate;
                    cost = candidate_cost;
                    sum_sq = candidate_sq;
                    iterations += 1;
                    lambda = (lambda * 0.1).max(1e-12);
                    let t = &pose.translation;
                    let scale = 1.0 + (t.x * t.x + t.y * t.y + t.z * t.z).sqrt();
                    let step_sq = step[0] * step[0] + step[1] * step[1] + step[2] * step[2];
                    if step_sq < (1e-10 * scale) * (1e-10 * scale)
                        || improvement <= CONVERGED_IMPROVEMENT * cost
                        || cost <= 1e-20 * object.len() as f64
                    {
                        break 'outer;
                    }
                    break;
                }
                _ => {
                    lambda *= 10.0;
                    if lambda > MAX_LAMBDA {
                        break 'outer;
                    }
                }
            }
        }
    }
    let rms_px = if iterations == 0 {
        initial_rms_px
    } else {
        (sum_sq / object.len() as f64).sqrt()
    };
    Some(PnpRefineResult {
        camera_from_object: pose,
        rms_px,
        initial_rms_px,
        iterations,
    })
}

/// Refines `initial` by Levenberg-Marquardt, minimising the pixel
/// residuals of `object` (in the object frame) against `image` (pixels of
/// the distorted image) through the calibration's lens model, weighted by
/// `config.loss`. Rotation steps are left-multiplied axis-angle
/// increments. `None` when the initial pose puts a point behind the camera
/// or there are fewer than three points.
pub fn refine_pose_lm(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    initial: Se3Transform,
    config: PnpRefineConfig,
) -> Option<PnpRefineResult> {
    refine_pose_lm_impl(object, image, calibration, initial, config, None)
}

/// [`refine_pose_lm`] with each point's residual weighted by `weights[i]`
/// (its cost and its normal equations scale by it; the rms reported stays
/// unweighted). Weights are relative: `1` for every point is the plain
/// refinement. `None` when `weights` does not match `object`, or as
/// [`refine_pose_lm`].
pub fn refine_pose_lm_weighted(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    initial: Se3Transform,
    config: PnpRefineConfig,
    weights: &[f64],
) -> Option<PnpRefineResult> {
    if weights.len() != object.len() {
        return None;
    }
    refine_pose_lm_impl(object, image, calibration, initial, config, Some(weights))
}

fn refine_pose_lm_impl(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    initial: Se3Transform,
    config: PnpRefineConfig,
    weights: Option<&[f64]>,
) -> Option<PnpRefineResult> {
    if object.len() < 3 || object.len() != image.len() {
        return None;
    }
    let mut pose = initial;
    // The cost and the plain sum of squared pixel errors of the current
    // pose: the rms of the result is the root of the latter, so the rms is
    // not a pass of its own.
    let (mut cost, mut sum_sq) =
        robust_cost(object, image, calibration, &pose, config.loss, weights)?;
    let initial_rms_px = (sum_sq / object.len() as f64).sqrt();
    let mut lambda = 1e-3;
    let mut iterations = 0u32;
    'outer: for _ in 0..config.max_iterations {
        let (normal, gradient) =
            normal_equations(object, image, calibration, &pose, config.loss, weights)?;
        loop {
            let mut damped = [[0.0f64; 7]; 6];
            for r in 0..6 {
                for c in 0..6 {
                    damped[r][c] = normal[r][c];
                }
                damped[r][r] += lambda * normal[r][r].max(1e-12);
                damped[r][6] = gradient[r];
            }
            let Some(step) = solve_6x6(damped) else {
                lambda *= 10.0;
                if lambda > MAX_LAMBDA {
                    break 'outer;
                }
                continue;
            };
            let candidate = apply_step(&pose, &step);
            let candidate_cost =
                robust_cost(object, image, calibration, &candidate, config.loss, weights);
            match candidate_cost {
                Some((candidate_cost, candidate_sq)) if candidate_cost < cost => {
                    let improvement = cost - candidate_cost;
                    pose = candidate;
                    cost = candidate_cost;
                    sum_sq = candidate_sq;
                    iterations += 1;
                    lambda = (lambda * 0.1).max(1e-12);
                    // Converged: the step no longer moves the pose, the
                    // cost no longer falls, or the points fit exactly.
                    let rot_sq = step[0] * step[0] + step[1] * step[1] + step[2] * step[2];
                    let small_step = rot_sq < 1e-20 && {
                        let t = &pose.translation;
                        let scale = 1.0 + (t.x * t.x + t.y * t.y + t.z * t.z).sqrt();
                        let trans_sq = step[3] * step[3] + step[4] * step[4] + step[5] * step[5];
                        trans_sq < (1e-10 * scale) * (1e-10 * scale)
                    };
                    if small_step
                        || improvement <= CONVERGED_IMPROVEMENT * cost
                        || cost <= 1e-20 * object.len() as f64
                    {
                        break 'outer;
                    }
                    break;
                }
                _ => {
                    lambda *= 10.0;
                    if lambda > MAX_LAMBDA {
                        break 'outer;
                    }
                }
            }
        }
    }
    let rms_px = if iterations == 0 {
        initial_rms_px
    } else {
        (sum_sq / object.len() as f64).sqrt()
    };
    Some(PnpRefineResult {
        camera_from_object: pose,
        rms_px,
        initial_rms_px,
        iterations,
    })
}

/// How well a refined pose is known: the covariance of its six increments
/// (rotation first, then translation, as [`refine_pose_lm`] steps them) at
/// the solution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoseCovariance {
    /// `sigma^2 (J^T W J)^-1`: the normal matrix inverted and scaled by the
    /// robust residual variance.
    pub covariance: [[f64; 6]; 6],
    /// The residual variance per pixel the scale is taken from.
    pub residual_variance_px2: f64,
}

/// The point error the pose covariance assumes by default, 1 sigma per
/// coordinate, metres: a triangulated map point, or a placed tag corner.
pub const DEFAULT_POINT_SIGMA_M: f64 = 0.03;

/// The error sources of a refined pose's covariance beyond the pixel
/// residuals, for [`refine_pose_covariance_with`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoseCovarianceOptions {
    /// A systematic pixel error per coordinate, 1 sigma (the corner
    /// detector's bias, which the residuals do not show), in quadrature with
    /// the residual variance.
    pub corner_floor_px: f64,
    /// Each object point's 3D error, 1 sigma per coordinate, metres: the
    /// position of a triangulated point or of a placed tag corner.
    pub point_sigma_m: f64,
    /// The calibration's parameter sigmas; `None` for an estimated
    /// calibration ([`IntrinsicsSigma::estimated`]).
    pub intrinsics: Option<IntrinsicsSigma>,
}

impl Default for PoseCovarianceOptions {
    /// Covers the residuals' noise with a 0.3 px floor, the points' 3 cm and
    /// an estimated calibration's intrinsics.
    fn default() -> Self {
        Self {
            corner_floor_px: 0.3,
            point_sigma_m: DEFAULT_POINT_SIGMA_M,
            intrinsics: None,
        }
    }
}

/// The covariance of the pose `pose` (camera from object) that
/// [`refine_pose_lm`] would return for these correspondences, with the default
/// [`PoseCovarianceOptions`]: the pixel residuals, a corner floor, the object
/// points' 3D error and the calibration's uncertainty. See
/// [`refine_pose_covariance_with`]. `None` below four points or when the
/// normal matrix is singular.
pub fn refine_pose_covariance(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    pose: Se3Transform,
    loss: RobustLoss,
) -> Option<PoseCovariance> {
    refine_pose_covariance_with(
        object,
        image,
        calibration,
        pose,
        loss,
        &PoseCovarianceOptions::default(),
    )
}

/// The covariance of the pose `pose` (camera from object), with the error
/// sources given.
///
/// The pose is the least-squares (robust, IRLS) solution of
/// `h(pose, K, X_i) + e_i = x_i`, where `X_i` are the object points, `K` the
/// intrinsics. The errors `e_i` have covariance `R_i`: the residual variance
/// and the corner floor on the diagonal, plus the point's 3D error carried
/// through the projection, `(dh/dX)(sigma_X^2 I)(dh/dX)^T`, and the
/// calibration's error `(dh/dK) Sigma_K (dh/dK)^T`, which is shared by every
/// point. With the pose's Jacobian `J_i` (2 x 6 in the increments
/// [`refine_pose_lm`] steps) and the robust weights `w_i`, the normal matrix
/// is `N = sum w_i J_i^T J_i` and the covariance is
/// `N^-1 (sum w_i^2 J_i^T R_i J_i + sum_p sigma_p^2 a_p a_p^T) N^-1`, with
/// `a_p = sum_i w_i J_i^T dh_i/dK_p`. Pixel noise alone (no floor, no point
/// or calibration error, and `R_i` the residual variance) gives the
/// familiar `s^2 N^-1`. The covariance is in the increment order of
/// [`refine_pose_lm`] (rotation, then translation), and
/// `residual_variance_px2` is the weighted residual variance it is based on.
pub fn refine_pose_covariance_with(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    pose: Se3Transform,
    loss: RobustLoss,
    options: &PoseCovarianceOptions,
) -> Option<PoseCovariance> {
    refine_pose_covariance_into(
        object,
        image,
        calibration,
        pose,
        loss,
        options,
        &mut PoseCovarianceScratch::default(),
    )
}

/// Working storage of [`refine_pose_covariance_into`], kept by a caller that
/// computes covariances repeatedly so that they allocate nothing.
#[derive(Clone, Debug, Default)]
pub struct PoseCovarianceScratch {
    _unused: (),
}

/// A projected pixel, its 2x3 Jacobian with respect to the camera point and
/// its 2x12 Jacobian with respect to the intrinsic parameters.
type CovarianceProjection = (
    PixelCoordinate,
    [[f64; 3]; 2],
    [[f64; 2]; INTRINSIC_PARAMETERS],
);

/// Projects `camera` through `calibration`, returning the pixel, its 2x3
/// Jacobian with respect to `camera`, and (when `need_intrinsics` is true)
/// its analytical 2x12 Jacobian with respect to the 12 intrinsic parameters
/// (`fx, fy, cx, cy, k1..k6, p1, p2`).
#[inline]
fn project_for_covariance(
    camera: Point3,
    calibration: &CameraCalibration,
    need_intrinsics: bool,
) -> Option<CovarianceProjection> {
    if camera.z.is_nan() || camera.z <= 1e-9 || !camera.x.is_finite() || !camera.y.is_finite() {
        return None;
    }
    let inv_z = 1.0 / camera.z;
    let x = camera.x * inv_z;
    let y = camera.y * inv_z;
    let r2 = x * x + y * y;
    let dist = calibration.distortion;
    let k = calibration.intrinsics;
    let mut g = [[0.0f64; 2]; INTRINSIC_PARAMETERS];
    let (distorted, d) = match calibration.lens_model {
        LensModel::Pinhole => {
            let r4 = r2 * r2;
            let r6 = r4 * r2;
            let num = 1.0 + dist.k1 * r2 + dist.k2 * r4 + dist.k3 * r6;
            let d_num = dist.k1 + 2.0 * dist.k2 * r2 + 3.0 * dist.k3 * r4;
            let den = 1.0 + dist.k4 * r2 + dist.k5 * r4 + dist.k6 * r6;
            let d_den = dist.k4 + 2.0 * dist.k5 * r2 + 3.0 * dist.k6 * r4;
            let (radial, d_radial, inv_den, neg_rad_inv_den) = if den.abs() <= 1e-12 {
                (num, d_num, 1.0, 0.0)
            } else {
                let id = 1.0 / den;
                let r = num * id;
                (r, (d_num * den - num * d_den) * (id * id), id, -r * id)
            };
            let xy2 = 2.0 * x * y;
            let distorted = Point2 {
                x: x * radial + dist.p1 * xy2 + dist.p2 * (r2 + 2.0 * x * x),
                y: y * radial + dist.p1 * (r2 + 2.0 * y * y) + dist.p2 * xy2,
            };
            let cross = 2.0 * x * y * d_radial + 2.0 * dist.p1 * x + 2.0 * dist.p2 * y;
            let d = [
                [
                    radial + 2.0 * x * x * d_radial + 2.0 * dist.p1 * y + 6.0 * dist.p2 * x,
                    cross,
                ],
                [
                    cross,
                    radial + 2.0 * y * y * d_radial + 6.0 * dist.p1 * y + 2.0 * dist.p2 * x,
                ],
            ];
            if need_intrinsics {
                let push_d = |g_slot: &mut [f64; 2], dxd: f64, dyd: f64| {
                    g_slot[0] = k.fx * dxd + k.skew * dyd;
                    g_slot[1] = k.fy * dyd;
                };
                let (ux, uy) = (k.fx * x + k.skew * y, k.fy * y);
                let c1 = r2 * inv_den;
                let c2 = r4 * inv_den;
                let c3 = r6 * inv_den;
                g[4] = [ux * c1, uy * c1];
                g[5] = [ux * c2, uy * c2];
                g[6] = [ux * c3, uy * c3];
                let c4 = r2 * neg_rad_inv_den;
                let c5 = r4 * neg_rad_inv_den;
                let c6 = r6 * neg_rad_inv_den;
                g[7] = [ux * c4, uy * c4];
                g[8] = [ux * c5, uy * c5];
                g[9] = [ux * c6, uy * c6];
                push_d(&mut g[10], xy2, r2 + 2.0 * y * y);
                push_d(&mut g[11], r2 + 2.0 * x * x, xy2);
            }
            (distorted, d)
        }
        LensModel::Fisheye => {
            let r = r2.sqrt();
            if !r.is_finite() || r <= 1e-8 {
                let s = 2.0 * (dist.k1 - 1.0 / 3.0);
                (
                    Point2 { x, y },
                    [[1.0 + s * x * x, s * x * y], [s * x * y, 1.0 + s * y * y]],
                )
            } else {
                let theta = r.atan();
                let t2 = theta * theta;
                let t4 = t2 * t2;
                let t6 = t4 * t2;
                let t8 = t4 * t4;
                let theta_d =
                    theta * (1.0 + dist.k1 * t2 + dist.k2 * t4 + dist.k3 * t6 + dist.k4 * t8);
                let d_theta_d = 1.0
                    + 3.0 * dist.k1 * t2
                    + 5.0 * dist.k2 * t4
                    + 7.0 * dist.k3 * t6
                    + 9.0 * dist.k4 * t8;
                let inv_r = 1.0 / r;
                let scale = theta_d * inv_r;
                let d_scale = (d_theta_d / (1.0 + r2) * r - theta_d) / r2;
                let s = d_scale * inv_r;
                let distorted = Point2 {
                    x: x * scale,
                    y: y * scale,
                };
                let d = [
                    [scale + s * x * x, s * x * y],
                    [s * x * y, scale + s * y * y],
                ];
                if need_intrinsics {
                    let tr = theta * inv_r;
                    let (ux, uy) = ((k.fx * x + k.skew * y) * tr, k.fy * y * tr);
                    g[4] = [ux * t2, uy * t2];
                    g[5] = [ux * t4, uy * t4];
                    g[6] = [ux * t6, uy * t6];
                    g[7] = [ux * t8, uy * t8];
                }
                (distorted, d)
            }
        }
    };
    let pixel = k.project_normalized(distorted);
    if !(pixel.u.is_finite() && pixel.v.is_finite()) {
        return None;
    }
    if need_intrinsics {
        g[0] = [distorted.x, 0.0];
        g[1] = [0.0, distorted.y];
        g[2] = [1.0, 0.0];
        g[3] = [0.0, 1.0];
    }
    let kd = [
        [
            k.fx * d[0][0] + k.skew * d[1][0],
            k.fx * d[0][1] + k.skew * d[1][1],
        ],
        [k.fy * d[1][0], k.fy * d[1][1]],
    ];
    let jp = [
        [
            kd[0][0] * inv_z,
            kd[0][1] * inv_z,
            -(kd[0][0] * x + kd[0][1] * y) * inv_z,
        ],
        [
            kd[1][0] * inv_z,
            kd[1][1] * inv_z,
            -(kd[1][0] * x + kd[1][1] * y) * inv_z,
        ],
    ];
    Some((pixel, jp, g))
}

/// [`refine_pose_covariance_with`] in `scratch`'s storage.
pub fn refine_pose_covariance_into(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    pose: Se3Transform,
    loss: RobustLoss,
    options: &PoseCovarianceOptions,
    _scratch: &mut PoseCovarianceScratch,
) -> Option<PoseCovariance> {
    let n = object.len();
    if n < 4 || n != image.len() {
        return None;
    }
    let point_variance = options.point_sigma_m * options.point_sigma_m;
    let intrinsics = options
        .intrinsics
        .unwrap_or_else(|| IntrinsicsSigma::estimated(calibration));
    let sigma = intrinsics.covariance_matrix();
    let mut active_params = [0usize; INTRINSIC_PARAMETERS];
    let mut active_count = 0usize;
    for p in 0..INTRINSIC_PARAMETERS {
        if sigma[p].iter().any(|&v| v != 0.0) || sigma.iter().any(|row| row[p] != 0.0) {
            active_params[active_count] = p;
            active_count += 1;
        }
    }
    let active = &active_params[..active_count];
    let need_intrinsics = !active.is_empty();

    let mut normal = [[0.0f64; 6]; 6];
    let mut meat_pixel = [[0.0f64; 6]; 6];
    let mut meat_point = [[0.0f64; 6]; 6];
    let mut sensitivities = [[0.0f64; 6]; INTRINSIC_PARAMETERS];
    let mut weighted_sq = 0.0;
    let rm = pose.rotation.m;
    let tr = pose.translation;
    for (o, i) in object.iter().zip(image) {
        let q = [
            rm[0][0] * o.x + rm[0][1] * o.y + rm[0][2] * o.z,
            rm[1][0] * o.x + rm[1][1] * o.y + rm[1][2] * o.z,
            rm[2][0] * o.x + rm[2][1] * o.y + rm[2][2] * o.z,
        ];
        let camera = Point3 {
            x: q[0] + tr.x,
            y: q[1] + tr.y,
            z: q[2] + tr.z,
        };
        let (pixel, jp, g) = project_for_covariance(camera, calibration, need_intrinsics)?;
        let r0 = i.u - pixel.u;
        let r1 = i.v - pixel.v;
        let squared = r0 * r0 + r1 * r1;
        let weight = robust_loss_weight(squared.sqrt(), loss);
        weighted_sq += weight * squared;
        let w2 = weight * weight;

        // d(camera)/d(rot) = -[q]_x = [[0, qz, -qy], [-qz, 0, qx], [qy, -qx, 0]].
        let j0 = [
            -jp[0][1] * q[2] + jp[0][2] * q[1],
            jp[0][0] * q[2] - jp[0][2] * q[0],
            -jp[0][0] * q[1] + jp[0][1] * q[0],
            jp[0][0],
            jp[0][1],
            jp[0][2],
        ];
        let j1 = [
            -jp[1][1] * q[2] + jp[1][2] * q[1],
            jp[1][0] * q[2] - jp[1][2] * q[0],
            -jp[1][0] * q[1] + jp[1][1] * q[0],
            jp[1][0],
            jp[1][1],
            jp[1][2],
        ];

        for a in 0..6 {
            let (j0a, j1a) = (j0[a], j1[a]);
            for b in a..6 {
                let jj = j0a * j0[b] + j1a * j1[b];
                normal[a][b] += weight * jj;
                meat_pixel[a][b] += w2 * jj;
            }
        }
        if point_variance > 0.0 {
            // (jp * R) * (jp * R)^T = jp * jp^T because R is orthogonal.
            let p00 = jp[0][0] * jp[0][0] + jp[0][1] * jp[0][1] + jp[0][2] * jp[0][2];
            let p01 = jp[0][0] * jp[1][0] + jp[0][1] * jp[1][1] + jp[0][2] * jp[1][2];
            let p11 = jp[1][0] * jp[1][0] + jp[1][1] * jp[1][1] + jp[1][2] * jp[1][2];
            for a in 0..6 {
                let t0 = j0[a] * p00 + j1[a] * p01;
                let t1 = j0[a] * p01 + j1[a] * p11;
                for b in a..6 {
                    meat_point[a][b] += w2 * (t0 * j0[b] + t1 * j1[b]);
                }
            }
        }
        for &p in active {
            let (gu, gv) = (g[p][0], g[p][1]);
            if gu == 0.0 && gv == 0.0 {
                continue;
            }
            let wgu = weight * gu;
            let wgv = weight * gv;
            let a = &mut sensitivities[p];
            for c in 0..6 {
                a[c] += wgu * j0[c] + wgv * j1[c];
            }
        }
    }
    let residual_variance_px2 = weighted_sq / (2 * n - 6).max(1) as f64;
    let corner_variance = residual_variance_px2 + options.corner_floor_px * options.corner_floor_px;

    let mut meat = [[0.0f64; 6]; 6];
    for a in 0..6 {
        for b in a..6 {
            let v = corner_variance * meat_pixel[a][b] + point_variance * meat_point[a][b];
            meat[a][b] = v;
            meat[b][a] = v;
            normal[b][a] = normal[a][b];
        }
    }
    for &p in active {
        for &q in active {
            let spq = sigma[p][q];
            if spq == 0.0 {
                continue;
            }
            let ap = &sensitivities[p];
            let aq = &sensitivities[q];
            for a in 0..6 {
                let s_apa = spq * ap[a];
                for b in 0..6 {
                    meat[a][b] += s_apa * aq[b];
                }
            }
        }
    }

    // N^-1 meat N^-1, the inverse one unit right-hand side at a time.
    let mut inverse = [[0.0f64; 6]; 6];
    for k in 0..6 {
        let mut m = [[0.0f64; 7]; 6];
        for r in 0..6 {
            m[r][..6].copy_from_slice(&normal[r]);
            m[r][6] = f64::from(u8::from(r == k));
        }
        let column = solve_6x6(m)?;
        for r in 0..6 {
            inverse[r][k] = column[r];
        }
    }
    let mut covariance = [[0.0f64; 6]; 6];
    let mut left = [[0.0f64; 6]; 6];
    for a in 0..6 {
        for b in 0..6 {
            left[a][b] = (0..6).map(|k| inverse[a][k] * meat[k][b]).sum();
        }
    }
    for a in 0..6 {
        for b in 0..6 {
            covariance[a][b] = (0..6).map(|k| left[a][k] * inverse[k][b]).sum();
        }
    }
    Some(PoseCovariance {
        covariance,
        residual_variance_px2,
    })
}

/// `rho(|r|)` summed over the points (`|r|^2` inside the loss's inlier
/// band, its robust growth outside), and the plain sum of `|r|^2`, both
/// from one pass through the lens model.
fn robust_cost(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    pose: &Se3Transform,
    loss: RobustLoss,
    weights: Option<&[f64]>,
) -> Option<(f64, f64)> {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if rvv::available() {
        return robust_cost_rvv(object, image, calibration, pose, loss, weights);
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    return robust_cost_neon(object, image, calibration, pose, loss, weights);
    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    robust_cost_scalar(object, image, calibration, pose, loss, weights)
}

/// [`robust_cost`] with the points projected two at a time in NEON lanes
/// ([`neon::project_pair`]); the loss and the sums run point by point in
/// the scalar order, so the result is the scalar one bit for bit.
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
fn robust_cost_neon(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    pose: &Se3Transform,
    loss: RobustLoss,
    weights: Option<&[f64]>,
) -> Option<(f64, f64)> {
    let mut sum = 0.0;
    let mut sum_sq = 0.0;
    let count = object.len().min(image.len());
    let mut n = 0;
    while n + 2 <= count {
        let pair = neon::project_pair(&object[n..n + 2], &image[n..n + 2], calibration, pose);
        for k in 0..2 {
            let squared = pair.squared(k)?;
            let w = weights.map_or(1.0, |w| w[n + k]);
            sum += w * robust_rho(squared, loss);
            sum_sq += squared;
        }
        n += 2;
    }
    if n < count {
        let projected =
            project_camera_point_checked(transform_point(pose, object[n]), calibration)?;
        let du = projected.u - image[n].u;
        let dv = projected.v - image[n].v;
        let squared = du * du + dv * dv;
        let w = weights.map_or(1.0, |w| w[n]);
        sum += w * robust_rho(squared, loss);
        sum_sq += squared;
    }
    Some((sum, sum_sq))
}

/// [`robust_cost`] point by point in scalar code.
#[cfg_attr(
    all(feature = "neon", target_arch = "aarch64", not(test)),
    allow(dead_code)
)]
fn robust_cost_scalar(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    pose: &Se3Transform,
    loss: RobustLoss,
    weights: Option<&[f64]>,
) -> Option<(f64, f64)> {
    let mut sum = 0.0;
    let mut sum_sq = 0.0;
    for (n, (o, i)) in object.iter().zip(image).enumerate() {
        let projected = project_camera_point_checked(transform_point(pose, *o), calibration)?;
        let du = projected.u - i.u;
        let dv = projected.v - i.v;
        let squared = du * du + dv * dv;
        let w = weights.map_or(1.0, |w| w[n]);
        sum += w * robust_rho(squared, loss);
        sum_sq += squared;
    }
    Some((sum, sum_sq))
}

/// [`robust_cost`] with the points projected in RVV lanes
/// (`rvv::CostChunk`), [`rvv::CHUNK`] at a time; the loss and the sums run
/// point by point in the scalar order, so the result is the scalar one bit
/// for bit.
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
fn robust_cost_rvv(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    pose: &Se3Transform,
    loss: RobustLoss,
    weights: Option<&[f64]>,
) -> Option<(f64, f64)> {
    let mut chunk = rvv::CostChunk::new();
    let mut sum = 0.0;
    let mut sum_sq = 0.0;
    let count = object.len().min(image.len());
    let mut start = 0;
    while start < count {
        let end = (start + rvv::CHUNK).min(count);
        let projected = chunk.project(&object[start..end], &image[start..end], calibration, pose);
        for k in 0..projected {
            let squared = chunk.squared(k)?;
            let w = weights.map_or(1.0, |w| w[start + k]);
            sum += w * robust_rho(squared, loss);
            sum_sq += squared;
        }
        start = end;
    }
    Some((sum, sum_sq))
}

/// One pass of [`refine_pose_lm`] at `pose`: `J^T W J` and `J^T W r` of the
/// pixel residuals over the rotation increment (first three) and the
/// translation (last three), or `None` when a point does not project. The
/// `calibration.pnp` op the backends are held to (the GPU kernel's
/// conformance case calls it); the refinement runs it every iteration.
pub fn pnp_normal_equations(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    pose: &Se3Transform,
    loss: RobustLoss,
    weights: Option<&[f64]>,
) -> Option<([[f64; 6]; 6], [f64; 6])> {
    normal_equations(object, image, calibration, pose, loss, weights)
}

/// The other pass of [`refine_pose_lm`] at `pose`: the robust cost summed
/// over the points and the plain sum of squared pixel errors, or `None`
/// when a point does not project (see [`pnp_normal_equations`]).
pub fn pnp_robust_cost(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    pose: &Se3Transform,
    loss: RobustLoss,
    weights: Option<&[f64]>,
) -> Option<(f64, f64)> {
    robust_cost(object, image, calibration, pose, loss, weights)
}

fn robust_rho(squared: f64, loss: RobustLoss) -> f64 {
    loss.evaluate(squared)[0]
}

/// `J^T W J` and `J^T W r` of the pixel residuals at `pose`, over the
/// rotation increment (first three) and translation (last three).
fn normal_equations(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    pose: &Se3Transform,
    loss: RobustLoss,
    weights: Option<&[f64]>,
) -> Option<([[f64; 6]; 6], [f64; 6])> {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if rvv::available() {
        return normal_equations_rvv(object, image, calibration, pose, loss, weights);
    }
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if x86::available() {
        return normal_equations_x86(object, image, calibration, pose, loss, weights);
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    return normal_equations_neon(object, image, calibration, pose, loss, weights);
    #[allow(unreachable_code)]
    normal_equations_scalar(object, image, calibration, pose, loss, weights)
}

/// [`normal_equations`] point by point in scalar code.
#[cfg_attr(
    all(feature = "neon", target_arch = "aarch64", not(test)),
    allow(dead_code)
)]
fn normal_equations_scalar(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    pose: &Se3Transform,
    loss: RobustLoss,
    weights: Option<&[f64]>,
) -> Option<([[f64; 6]; 6], [f64; 6])> {
    let mut normal = [[0.0f64; 6]; 6];
    let mut gradient = [0.0f64; 6];
    for (n, (o, i)) in object.iter().zip(image).enumerate() {
        let (jac, weight) = point_rows(o, i, calibration, pose, loss, weights, n)?;
        for a in 0..6 {
            for b in a..6 {
                normal[a][b] += weight * (jac[0][a] * jac[0][b] + jac[1][a] * jac[1][b]);
            }
            gradient[a] += weight * (jac[0][a] * jac[0][6] + jac[1][a] * jac[1][6]);
        }
    }
    for a in 0..6 {
        for b in 0..a {
            normal[a][b] = normal[b][a];
        }
    }
    Some((normal, gradient))
}

/// [`normal_equations`] with the 27 sums in RVV lanes (`rvv::accumulate`):
/// each entry takes the scalar entry's operations in the scalar order, so
/// the result is the scalar one bit for bit.
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
fn normal_equations_rvv(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    pose: &Se3Transform,
    loss: RobustLoss,
    weights: Option<&[f64]>,
) -> Option<([[f64; 6]; 6], [f64; 6])> {
    let mut sums = [0.0f64; rvv::ENTRIES];
    for (n, (o, i)) in object.iter().zip(image).enumerate() {
        let (jac, weight) = point_rows(o, i, calibration, pose, loss, weights, n)?;
        rvv::accumulate(&mut sums, &jac[0], &jac[1], weight);
    }
    let mut normal = [[0.0f64; 6]; 6];
    let mut gradient = [0.0f64; 6];
    let mut entry = 0;
    for a in 0..6 {
        for b in a..6 {
            normal[a][b] = sums[entry];
            normal[b][a] = sums[entry];
            entry += 1;
        }
    }
    for g in &mut gradient {
        *g = sums[entry];
        entry += 1;
    }
    Some((normal, gradient))
}

/// [`normal_equations`] with each row of the sums two entries a NEON
/// register (`neon::accumulate`), bit for bit the scalar sums.
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
fn normal_equations_neon(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    pose: &Se3Transform,
    loss: RobustLoss,
    weights: Option<&[f64]>,
) -> Option<([[f64; 6]; 6], [f64; 6])> {
    let mut sums: neon::Sums = [[0.0; 8]; 6];
    for (n, (o, i)) in object.iter().zip(image).enumerate() {
        let (jac, weight) = point_rows(o, i, calibration, pose, loss, weights, n)?;
        neon::accumulate(&mut sums, &jac, weight);
    }
    let mut normal = [[0.0f64; 6]; 6];
    let mut gradient = [0.0f64; 6];
    for a in 0..6 {
        for b in a..6 {
            normal[a][b] = sums[a][b];
            normal[b][a] = sums[a][b];
        }
        gradient[a] = sums[a][6];
    }
    Some((normal, gradient))
}

/// [`normal_equations`] with each row of the sums four entries an AVX2
/// register (`x86::accumulate`), bit for bit the scalar sums.
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
fn normal_equations_x86(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    pose: &Se3Transform,
    loss: RobustLoss,
    weights: Option<&[f64]>,
) -> Option<([[f64; 6]; 6], [f64; 6])> {
    let mut sums: x86::Sums = [[0.0; 8]; 6];
    for (n, (o, i)) in object.iter().zip(image).enumerate() {
        let (jac, weight) = point_rows(o, i, calibration, pose, loss, weights, n)?;
        x86::accumulate(&mut sums, &jac, weight);
    }
    let mut normal = [[0.0f64; 6]; 6];
    let mut gradient = [0.0f64; 6];
    for a in 0..6 {
        for b in a..6 {
            normal[a][b] = sums[a][b];
            normal[b][a] = sums[a][b];
        }
        gradient[a] = sums[a][6];
    }
    Some((normal, gradient))
}

/// Point `n`'s two pixel-residual Jacobian rows over the rotation increment
/// and translation, each with its residual in column 6 (column 7 is zero),
/// and its robust weight; `None` when the point does not project.
#[inline(always)]
fn point_rows(
    o: &Point3,
    i: &PixelCoordinate,
    calibration: &CameraCalibration,
    pose: &Se3Transform,
    loss: RobustLoss,
    weights: Option<&[f64]>,
    n: usize,
) -> Option<([[f64; 8]; 2], f64)> {
    let rotated = mat_vec(pose.rotation.m, [o.x, o.y, o.z]);
    let camera = Point3 {
        x: rotated[0] + pose.translation.x,
        y: rotated[1] + pose.translation.y,
        z: rotated[2] + pose.translation.z,
    };
    let (pixel, jp) = project_camera_point_with_jacobian(camera, calibration)?;
    let r = [i.u - pixel.u, i.v - pixel.v];
    let loss_weight = match loss {
        RobustLoss::L2 => 1.0,
        _ => robust_loss_weight((r[0] * r[0] + r[1] * r[1]).sqrt(), loss),
    };
    let weight = weights.map_or(1.0, |w| w[n]) * loss_weight;
    // d camera / d omega = -[R X]x, so column k is e_k x (R X).
    let q = rotated;
    let d_rot = [[0.0, q[2], -q[1]], [-q[2], 0.0, q[0]], [q[1], -q[0], 0.0]];
    let mut jac = [[0.0f64; 8]; 2];
    for row in 0..2 {
        for k in 0..3 {
            // Column k of d camera / d omega is (d_rot[0][k], d_rot[1][k], d_rot[2][k]).
            jac[row][k] =
                jp[row][0] * d_rot[0][k] + jp[row][1] * d_rot[1][k] + jp[row][2] * d_rot[2][k];
            jac[row][3 + k] = jp[row][k];
        }
        jac[row][6] = r[row];
    }
    Some((jac, weight))
}

fn apply_step(pose: &Se3Transform, step: &[f64; 6]) -> Se3Transform {
    let delta = rodrigues_to_matrix(RodriguesVector {
        x: step[0],
        y: step[1],
        z: step[2],
    });
    Se3Transform {
        rotation: RotationMatrix3 {
            m: mat3_mul(delta.m, pose.rotation.m),
        },
        translation: Translation3 {
            x: pose.translation.x + step[3],
            y: pose.translation.y + step[4],
            z: pose.translation.z + step[5],
        },
    }
}

/// `pose * point`.
pub fn transform_point(pose: &Se3Transform, point: Point3) -> Point3 {
    let v = mat_vec(pose.rotation.m, [point.x, point.y, point.z]);
    Point3 {
        x: v[0] + pose.translation.x,
        y: v[1] + pose.translation.y,
        z: v[2] + pose.translation.z,
    }
}

/// The angle of the rotation taking `a` to `b`, in radians.
pub fn rotation_angle_between(a: &RotationMatrix3, b: &RotationMatrix3) -> f64 {
    // trace(A^T B) = 1 + 2 cos(angle).
    let mut trace = 0.0;
    for r in 0..3 {
        for c in 0..3 {
            trace += a.m[r][c] * b.m[r][c];
        }
    }
    ((trace - 1.0) * 0.5).clamp(-1.0, 1.0).acos()
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn mat_vec(m: [[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

fn solve_3x3(a: [[f64; 3]; 3], b: [f64; 3]) -> Option<[f64; 3]> {
    let mut m = [[0.0f64; 4]; 3];
    for r in 0..3 {
        m[r][..3].copy_from_slice(&a[r]);
        m[r][3] = b[r];
    }
    gauss_solve(&mut m)
}

fn solve_6x6(mut m: [[f64; 7]; 6]) -> Option<[f64; 6]> {
    gauss_solve(&mut m)
}

/// Gaussian elimination with partial pivoting on an augmented `N x (N+1)`
/// matrix.
fn gauss_solve<const N: usize, const M: usize>(m: &mut [[f64; M]; N]) -> Option<[f64; N]> {
    debug_assert_eq!(M, N + 1);
    for col in 0..N {
        let mut pivot = col;
        for row in col + 1..N {
            if m[row][col].abs() > m[pivot][col].abs() {
                pivot = row;
            }
        }
        let pivot_value = m[pivot][col];
        if pivot_value.is_nan() || pivot_value.abs() <= 1e-300 {
            return None;
        }
        m.swap(pivot, col);
        for row in col + 1..N {
            let factor = m[row][col] / m[col][col];
            if factor != 0.0 {
                for k in col..M {
                    m[row][k] -= factor * m[col][k];
                }
            }
        }
    }
    let mut x = [0.0f64; N];
    for row in (0..N).rev() {
        let mut sum = m[row][N];
        for k in row + 1..N {
            sum -= m[row][k] * x[k];
        }
        x[row] = sum / m[row][row];
        if !x[row].is_finite() {
            return None;
        }
    }
    Some(x)
}

#[cfg(test)]
mod covariance_tests {
    use super::*;
    use crate::types::{
        CameraIntrinsics, DistortionCoefficients, intrinsic_step, shift_intrinsic_parameter,
    };

    #[test]
    fn analytical_intrinsic_jacobian_matches_finite_differences() {
        let pinhole = CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: 620.0,
                fy: 615.0,
                cx: 642.0,
                cy: 398.0,
                skew: 1.5,
            },
            distortion: DistortionCoefficients {
                k1: -0.12,
                k2: 0.04,
                k3: -0.008,
                k4: 0.02,
                k5: -0.01,
                k6: 0.003,
                p1: 0.0015,
                p2: -0.002,
            },
            undistort_iters: 5,
            lens_model: LensModel::Pinhole,
        };
        let fisheye = CameraCalibration {
            intrinsics: pinhole.intrinsics,
            distortion: DistortionCoefficients {
                k1: -0.03,
                k2: 0.012,
                k3: -0.004,
                k4: 0.001,
                ..DistortionCoefficients::default()
            },
            undistort_iters: 5,
            lens_model: LensModel::Fisheye,
        };
        let points = [
            Point3 {
                x: 0.35,
                y: -0.22,
                z: 1.4,
            },
            Point3 {
                x: -0.9,
                y: 0.7,
                z: 1.1,
            },
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 2.0,
            },
        ];
        for cal in [pinhole, fisheye] {
            for pt in points {
                let (px, jp, g) = project_for_covariance(pt, &cal, true).expect("project");
                let (px_ref, jp_ref) =
                    project_camera_point_with_jacobian(pt, &cal).expect("ref project");
                assert!((px.u - px_ref.u).abs() < 1e-12);
                assert!((px.v - px_ref.v).abs() < 1e-12);
                for r in 0..2 {
                    for c in 0..3 {
                        assert!((jp[r][c] - jp_ref[r][c]).abs() < 1e-10);
                    }
                }
                for (p, &gp) in g.iter().enumerate() {
                    let step = intrinsic_step(p);
                    let hi =
                        project_camera_point_checked(pt, &shift_intrinsic_parameter(&cal, p, step))
                            .expect("hi");
                    let lo = project_camera_point_checked(
                        pt,
                        &shift_intrinsic_parameter(&cal, p, -step),
                    )
                    .expect("lo");
                    let fd_u = (hi.u - lo.u) / (2.0 * step);
                    let fd_v = (hi.v - lo.v) / (2.0 * step);
                    assert!(
                        (gp[0] - fd_u).abs() < 1e-5 * (1.0 + fd_u.abs()),
                        "lens {:?} param {p} u: ana={} fd={}",
                        cal.lens_model,
                        gp[0],
                        fd_u
                    );
                    assert!(
                        (gp[1] - fd_v).abs() < 1e-5 * (1.0 + fd_v.abs()),
                        "lens {:?} param {p} v: ana={} fd={}",
                        cal.lens_model,
                        gp[1],
                        fd_v
                    );
                }
            }
        }
    }
}
