//! Pure-`f32`, zero-allocation, `#![no_std]` multi-camera rig field
//! localization solver for hardware-FPU 32-bit MCUs (`riscv32imafc`, `xtensa`,
//! `thumbv7em-eabihf`).
//!
//! Given `N >= 1` rigidly mounted calibrated cameras (`robot_from_camera`) and
//! `M >= 1` fiducial detections across those cameras whose poses in a fixed
//! field frame (`field_from_tag`) are known, [`estimate_multicam_field_pose_f32`]:
//! 1. Seeds `robot_from_field` by evaluating **both** IPPE ambiguity branches
//!    of every observed tag across all cameras against all `4 * M` observed
//!    corners simultaneously, eliminating single-tag planar yaw-flip ambiguity
//!    even when each camera observes only a single tag.
//! 2. Jointly refines the single 6-DOF `robot_from_field` pose (and its exact
//!    inverse `field_from_robot`) with damped pure-`f32` 6x6 Levenberg-Marquardt
//!    using division-free `L L^T` Cholesky (`rsqrt`), analytic per-camera lens
//!    Jacobians composed through `camera_from_robot`, and trig-free Horner
//!    `SO(3)` Rodrigues exponentiation.
//!
//! Contains zero heap allocations, zero `unsafe`, zero `f64`, zero `u64`
//! division, and zero `libm` trig/sqrt calls on the hot path.

use super::f32_multitag::{
    Se3F32, TagFieldPoseF32, cholesky_solve_6x6_f32, huber_irls_weight_f32, huber_loss_f32,
    mat3_mul_f32, orthonormalize_rot_f32, so3_exp_f32, tag_field_corners,
};
use super::f32_square::{
    PreparedCameraF32, inv_z4_f32, solve_square_pnp_prepared_f32, sqrt_nonneg_f32,
};

/// Calibrated intrinsics and rigid mounting pose of one camera on a multi-camera
/// rig/robot frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraExtrinsicF32 {
    /// Caller-assigned camera identifier matching [`MultiCamTagObservationF32::camera_id`].
    pub camera_id: u8,
    /// Rigid transform mapping camera-optical points into the robot/rig frame
    /// (`p_robot = R * p_cam + t`).
    pub robot_from_camera: Se3F32,
    /// Precomputed pure-`f32` camera intrinsics and lens distortion model.
    pub camera: PreparedCameraF32,
}

impl CameraExtrinsicF32 {
    /// Rigid inverse mapping robot-frame points into this camera's optical frame
    /// (`p_cam = R * p_robot + t`).
    #[inline]
    pub fn camera_from_robot(&self) -> Se3F32 {
        self.robot_from_camera.inverse()
    }
}

/// One detected fiducial observed by a specific rig camera, paired with its
/// known pose in the fixed field frame and 4 distorted image corners in marker
/// order (TL, TR, BR, BL).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MultiCamTagObservationF32 {
    /// Camera identifier matching one entry in the `cameras` slice.
    pub camera_id: u8,
    /// Known tag pose and edge length in the fixed field frame.
    pub field_pose: TagFieldPoseF32,
    /// Detected distorted pixel corners `[TL, TR, BR, BL]`.
    pub corners: [[f32; 2]; 4],
}

/// Configuration for [`estimate_multicam_field_pose_f32`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MultiCamConfigF32 {
    /// Maximum damped Gauss-Newton / Levenberg-Marquardt iterations
    /// (default: `6`; `0` returns the best disambiguated IPPE seed directly).
    pub max_iterations: u8,
    /// Huber robust-loss transition threshold in pixels (`<= 0.0` disables
    /// robust weighting and minimizes plain squared reprojection error).
    pub huber_delta_px: f32,
    /// Minimum number of valid observed tags required to solve (clamped to at
    /// least `1`).
    pub min_tags: u8,
}

impl MultiCamConfigF32 {
    /// Default configuration: 6 LM iterations, 1.5 px Huber M-estimator IRLS
    /// threshold (full L2 efficiency on clean sub-pixel corners while bounding
    /// outlier corner glitches and bumped mounts), 1+ tags.
    pub const DEFAULT: Self = Self {
        max_iterations: 6,
        huber_delta_px: 1.5,
        min_tags: 1,
    };
}

impl Default for MultiCamConfigF32 {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Pure-`f32` multi-camera rig field localization result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MultiCamPoseSolutionF32 {
    /// Robot/rig pose in the fixed field frame (`p_field = R * p_robot + t`).
    pub field_from_robot: Se3F32,
    /// Field pose in the robot/rig frame (`p_robot = R * p_field + t`).
    pub robot_from_field: Se3F32,
    /// Root-mean-square corner reprojection error in pixels over all visible
    /// observed tags across all contributing cameras.
    pub rms_px: f32,
    /// Total number of observed tags projecting cleanly in front of their camera.
    pub inlier_tags: u16,
    /// Number of distinct cameras that contributed at least one visible tag.
    pub cameras_used: u8,
    /// Number of accepted LM refinement iterations executed.
    pub iterations: u8,
}

#[inline]
fn find_camera(cameras: &[CameraExtrinsicF32], camera_id: u8) -> Option<&CameraExtrinsicF32> {
    cameras.iter().find(|c| c.camera_id == camera_id)
}

#[inline]
fn tag_camera_corners_from_robot(
    cam_from_robot: &Se3F32,
    robot_from_field: &Se3F32,
    pose: &TagFieldPoseF32,
) -> [[f32; 3]; 4] {
    let cam_from_field = cam_from_robot.compose(robot_from_field);
    let half = pose.tag_size_m * 0.5;
    let rf = cam_from_field.rotation;
    let rt = pose.field_pose_rotation();
    let center = cam_from_field.transform_point(pose.field_from_tag.translation);
    let hx = [
        (rf[0][0] * rt[0][0] + rf[0][1] * rt[1][0] + rf[0][2] * rt[2][0]) * half,
        (rf[1][0] * rt[0][0] + rf[1][1] * rt[1][0] + rf[1][2] * rt[2][0]) * half,
        (rf[2][0] * rt[0][0] + rf[2][1] * rt[1][0] + rf[2][2] * rt[2][0]) * half,
    ];
    let hy = [
        (rf[0][0] * rt[0][1] + rf[0][1] * rt[1][1] + rf[0][2] * rt[2][1]) * half,
        (rf[1][0] * rt[0][1] + rf[1][1] * rt[1][1] + rf[1][2] * rt[2][1]) * half,
        (rf[2][0] * rt[0][1] + rf[2][1] * rt[1][1] + rf[2][2] * rt[2][1]) * half,
    ];
    [
        [
            center[0] - hx[0] - hy[0],
            center[1] - hx[1] - hy[1],
            center[2] - hx[2] - hy[2],
        ],
        [
            center[0] + hx[0] - hy[0],
            center[1] + hx[1] - hy[1],
            center[2] + hx[2] - hy[2],
        ],
        [
            center[0] + hx[0] + hy[0],
            center[1] + hx[1] + hy[1],
            center[2] + hx[2] + hy[2],
        ],
        [
            center[0] - hx[0] + hy[0],
            center[1] - hx[1] + hy[1],
            center[2] - hx[2] + hy[2],
        ],
    ]
}

trait FieldPoseExt {
    fn field_pose_rotation(&self) -> [[f32; 3]; 3];
}

impl FieldPoseExt for TagFieldPoseF32 {
    #[inline(always)]
    fn field_pose_rotation(&self) -> [[f32; 3]; 3] {
        self.field_from_tag.rotation
    }
}

/// Evaluates Huber loss, raw squared-residual sum, visible tag count, and
/// distinct contributing camera count across all observations for
/// `robot_from_field`.
fn eval_multicam_cost(
    cameras: &[CameraExtrinsicF32],
    observations: &[MultiCamTagObservationF32],
    robot_from_field: &Se3F32,
    huber_delta: f32,
    redescend: bool,
) -> (usize, u8, f32, f32) {
    let use_huber = huber_delta > 0.0 && huber_delta.is_finite();
    let delta2 = huber_delta * huber_delta;
    let mut visible = 0usize;
    let mut cam_mask = [0u64; 4];
    let mut cost = 0.0f32;
    let mut sse = 0.0f32;

    for obs in observations {
        if !(obs.field_pose.tag_size_m.is_finite() && obs.field_pose.tag_size_m > 0.0) {
            continue;
        }
        let Some(cam) = find_camera(cameras, obs.camera_id) else {
            continue;
        };
        let cam_from_robot = cam.camera_from_robot();
        let cam_pts =
            tag_camera_corners_from_robot(&cam_from_robot, robot_from_field, &obs.field_pose);
        let Some(proj) = cam.camera.project_four(cam_pts) else {
            continue;
        };
        visible += 1;
        let id = usize::from(obs.camera_id);
        cam_mask[id >> 6] |= 1u64 << (id & 63);
        for (p, &c) in proj.iter().zip(&obs.corners) {
            let du = c[0] - p.0;
            let dv = c[1] - p.1;
            let r2 = du * du + dv * dv;
            sse += r2;
            if use_huber {
                cost += huber_loss_f32(r2, huber_delta, delta2, redescend);
            } else {
                cost += 0.5 * r2;
            }
        }
    }
    let cams_used = (cam_mask[0].count_ones()
        + cam_mask[1].count_ones()
        + cam_mask[2].count_ones()
        + cam_mask[3].count_ones())
    .min(u8::MAX as u32) as u8;
    (visible, cams_used, cost, sse)
}

/// Accumulates damped-LM normal equations `H = sum w J^T J` (lower triangle)
/// and `g = sum w J^T r` over all cameras' observed corners with respect to
/// a left-perturbation `d(p_robot) = omega x p_robot + dt` in the robot frame.
fn build_multicam_normal_equations_f32(
    cameras: &[CameraExtrinsicF32],
    observations: &[MultiCamTagObservationF32],
    robot_from_field: &Se3F32,
    huber_delta: f32,
    redescend: bool,
) -> ([[f32; 6]; 6], [f32; 6], usize) {
    let use_huber = huber_delta > 0.0 && huber_delta.is_finite();
    let delta2 = huber_delta * huber_delta;
    let mut h = [[0.0f32; 6]; 6];
    let mut g = [0.0f32; 6];
    let mut corner_count = 0usize;

    for obs in observations {
        if !(obs.field_pose.tag_size_m.is_finite() && obs.field_pose.tag_size_m > 0.0) {
            continue;
        }
        let Some(cam) = find_camera(cameras, obs.camera_id) else {
            continue;
        };
        let cam_from_robot = cam.camera_from_robot();
        let r_cr = cam_from_robot.rotation;
        let field_pts = tag_field_corners(&obs.field_pose);
        let robot_pts = [
            robot_from_field.transform_point(field_pts[0]),
            robot_from_field.transform_point(field_pts[1]),
            robot_from_field.transform_point(field_pts[2]),
            robot_from_field.transform_point(field_pts[3]),
        ];
        let cam_pts = [
            cam_from_robot.transform_point(robot_pts[0]),
            cam_from_robot.transform_point(robot_pts[1]),
            cam_from_robot.transform_point(robot_pts[2]),
            cam_from_robot.transform_point(robot_pts[3]),
        ];
        let Some(inv_z) = inv_z4_f32([cam_pts[0][2], cam_pts[1][2], cam_pts[2][2], cam_pts[3][2]])
        else {
            continue;
        };

        for k in 0..4 {
            let Some((proj, j_cam)) = cam.camera.project_with_jacobian(cam_pts[k], inv_z[k]) else {
                continue;
            };
            let ru = obs.corners[k][0] - proj[0];
            let rv = obs.corners[k][1] - proj[1];
            let r2 = ru * ru + rv * rv;
            let w = if use_huber {
                huber_irls_weight_f32(r2, huber_delta, delta2, redescend)
            } else {
                1.0
            };

            // Chain rule through rigid camera mount: `d(u, v) / d(p_robot) = J_cam * R_cr`.
            let jux =
                j_cam[0][0] * r_cr[0][0] + j_cam[0][1] * r_cr[1][0] + j_cam[0][2] * r_cr[2][0];
            let juy =
                j_cam[0][0] * r_cr[0][1] + j_cam[0][1] * r_cr[1][1] + j_cam[0][2] * r_cr[2][1];
            let juz =
                j_cam[0][0] * r_cr[0][2] + j_cam[0][1] * r_cr[1][2] + j_cam[0][2] * r_cr[2][2];

            let jvx =
                j_cam[1][0] * r_cr[0][0] + j_cam[1][1] * r_cr[1][0] + j_cam[1][2] * r_cr[2][0];
            let jvy =
                j_cam[1][0] * r_cr[0][1] + j_cam[1][1] * r_cr[1][1] + j_cam[1][2] * r_cr[2][1];
            let jvz =
                j_cam[1][0] * r_cr[0][2] + j_cam[1][1] * r_cr[1][2] + j_cam[1][2] * r_cr[2][2];

            let [px, py, pz] = robot_pts[k];
            // Left-perturbation `d(p_robot) = omega x p_robot + dt`.
            let ju = [
                -juy * pz + juz * py,
                jux * pz - juz * px,
                -jux * py + juy * px,
                jux,
                juy,
                juz,
            ];
            let jv = [
                -jvy * pz + jvz * py,
                jvx * pz - jvz * px,
                -jvx * py + jvy * px,
                jvx,
                jvy,
                jvz,
            ];

            let w_ru = w * ru;
            let w_rv = w * rv;
            for i in 0..6 {
                let w_jui = w * ju[i];
                let w_jvi = w * jv[i];
                g[i] += ju[i] * w_ru + jv[i] * w_rv;
                for j in 0..=i {
                    h[i][j] += w_jui * ju[j] + w_jvi * jv[j];
                }
            }
            corner_count += 1;
        }
    }

    (h, g, corner_count)
}

/// Estimates the 6-DOF robot/rig pose (`field_from_robot` and its inverse
/// `robot_from_field`) jointly across `cameras` and `observations` in pure
/// single precision with zero heap allocations.
///
/// Seeds `robot_from_field` by testing **both** IPPE ambiguity branches of
/// every observed tag across all cameras against all `4 * M` observed corners
/// simultaneously (eliminating single-tag planar yaw-flip ambiguity across
/// multi-camera views), then jointly refines with damped 6x6 Levenberg-Marquardt.
///
/// Returns `None` if fewer than `config.min_tags` valid matched observations
/// exist or no finite in-front-of-camera pose can be found.
pub fn estimate_multicam_field_pose_f32(
    cameras: &[CameraExtrinsicF32],
    observations: &[MultiCamTagObservationF32],
    config: &MultiCamConfigF32,
) -> Option<MultiCamPoseSolutionF32> {
    if cameras.is_empty() {
        return None;
    }
    let min_tags = usize::from(config.min_tags.max(1));
    let valid_count = observations
        .iter()
        .filter(|o| {
            o.field_pose.tag_size_m.is_finite()
                && o.field_pose.tag_size_m > 0.0
                && find_camera(cameras, o.camera_id).is_some()
        })
        .count();
    if valid_count < min_tags {
        return None;
    }

    // 1. Disambiguated multi-camera seeding: score both IPPE branches of every
    //    observed tag mapped into the robot frame against all `4 * M` corners.
    let mut best_pose: Option<Se3F32> = None;
    let mut best_visible = 0usize;
    let mut best_cost = f32::INFINITY;

    for obs in observations {
        if !(obs.field_pose.tag_size_m.is_finite() && obs.field_pose.tag_size_m > 0.0) {
            continue;
        }
        let Some(cam) = find_camera(cameras, obs.camera_id) else {
            continue;
        };
        let Some(sol) =
            solve_square_pnp_prepared_f32(&obs.corners, obs.field_pose.tag_size_m, &cam.camera)
        else {
            continue;
        };
        let tag_from_field = obs.field_pose.field_from_tag.inverse();
        let branches = [
            Some(sol.best.camera_from_object),
            sol.alternative.map(|alt| alt.camera_from_object),
        ];
        for cam_from_tag in branches.into_iter().flatten() {
            let robot_from_tag = cam.robot_from_camera.compose(&cam_from_tag);
            let cand = robot_from_tag.compose(&tag_from_field);
            let (vis, _, cost, _) =
                eval_multicam_cost(cameras, observations, &cand, config.huber_delta_px, false);
            if vis == 0 || !cost.is_finite() {
                continue;
            }
            if vis > best_visible || (vis == best_visible && cost < best_cost) {
                best_visible = vis;
                best_cost = cost;
                best_pose = Some(cand);
            }
        }
    }

    let seed_pose = best_pose?;
    let mut pose = seed_pose;
    let mut cur_visible = best_visible;
    let mut cur_cost = best_cost;

    // 2. Two-stage graduated damped 6x6 LM over all cameras' corners:
    //    Stage 1 uses globally convex Huber IRLS (`min(1, delta / r)`) to pull
    //    all clean cameras together from any noisy IPPE seed; when `M >= 3`,
    //    Stage 2 compares the Stage 1 pose against the winning IPPE seed under
    //    the bounded $C^1$ redescending Huber loss and polishes with `u^4`
    //    weights to eliminate bias from high-leverage bumped mounts/glitches.
    let use_huber = config.huber_delta_px > 0.0 && config.huber_delta_px.is_finite();
    let (stage1_iters, stage2_iters) =
        if use_huber && valid_count >= 3 && config.max_iterations >= 4 {
            let s2 = (config.max_iterations / 2).clamp(2, 3);
            (config.max_iterations - s2, s2)
        } else {
            (config.max_iterations, 0)
        };
    let mut accepted_iters = 0u8;
    for (stage_iters, redescend) in [(stage1_iters, false), (stage2_iters, true)] {
        if stage_iters == 0 {
            continue;
        }
        if redescend {
            let (v, _, c, _) =
                eval_multicam_cost(cameras, observations, &pose, config.huber_delta_px, true);
            let (sv, _, sc, _) = eval_multicam_cost(
                cameras,
                observations,
                &seed_pose,
                config.huber_delta_px,
                true,
            );
            if sv >= v && sc.is_finite() && (!c.is_finite() || sc < c) {
                pose = seed_pose;
                cur_visible = sv;
                cur_cost = sc;
            } else {
                cur_visible = v;
                cur_cost = c;
            }
        }
        let mut lambda = 1e-3f32;
        for _ in 0..stage_iters {
            let (h, g, corner_count) = build_multicam_normal_equations_f32(
                cameras,
                observations,
                &pose,
                config.huber_delta_px,
                redescend,
            );
            if corner_count < 3 {
                break;
            }
            let mut accepted = false;
            let mut tiny_step = false;
            for _ in 0..4 {
                let mut damped = h;
                for (i, row) in damped.iter_mut().enumerate() {
                    row[i] += lambda * row[i].max(1e-6);
                }
                let Some(step) = cholesky_solve_6x6_f32(&damped, &g) else {
                    lambda *= 10.0;
                    if lambda > 1e6 {
                        break;
                    }
                    continue;
                };
                let step_sq = step[0] * step[0]
                    + step[1] * step[1]
                    + step[2] * step[2]
                    + step[3] * step[3]
                    + step[4] * step[4]
                    + step[5] * step[5];
                let rot_sq = step[0] * step[0] + step[1] * step[1] + step[2] * step[2];
                if rot_sq > 1.0 {
                    lambda *= 10.0;
                    if lambda > 1e6 {
                        break;
                    }
                    continue;
                }
                let dr = so3_exp_f32([step[0], step[1], step[2]]);
                let rt = [
                    dr[0][0] * pose.translation[0]
                        + dr[0][1] * pose.translation[1]
                        + dr[0][2] * pose.translation[2]
                        + step[3],
                    dr[1][0] * pose.translation[0]
                        + dr[1][1] * pose.translation[1]
                        + dr[1][2] * pose.translation[2]
                        + step[4],
                    dr[2][0] * pose.translation[0]
                        + dr[2][1] * pose.translation[1]
                        + dr[2][2] * pose.translation[2]
                        + step[5],
                ];
                let cand = Se3F32 {
                    rotation: mat3_mul_f32(dr, pose.rotation),
                    translation: rt,
                };
                let (cand_vis, _, cand_cost, _) = eval_multicam_cost(
                    cameras,
                    observations,
                    &cand,
                    config.huber_delta_px,
                    redescend,
                );
                if cand_vis >= cur_visible && cand_cost.is_finite() && cand_cost <= cur_cost {
                    pose = cand;
                    cur_visible = cand_vis;
                    cur_cost = cand_cost;
                    lambda = (lambda * 0.3).max(1e-7);
                    accepted_iters = accepted_iters.saturating_add(1);
                    accepted = true;
                    tiny_step = step_sq < 1e-12;
                    break;
                }
                lambda *= 10.0;
                if lambda > 1e6 {
                    break;
                }
            }
            if !accepted || tiny_step {
                break;
            }
        }
    }

    pose.rotation = orthonormalize_rot_f32(pose.rotation);
    let (inlier_tags, cameras_used, _, final_sse) =
        eval_multicam_cost(cameras, observations, &pose, config.huber_delta_px, false);
    if inlier_tags < min_tags {
        return None;
    }
    let rms_px = sqrt_nonneg_f32(final_sse / (inlier_tags * 4) as f32);
    let field_from_robot = pose.inverse();

    Some(MultiCamPoseSolutionF32 {
        field_from_robot,
        robot_from_field: pose,
        rms_px,
        inlier_tags: inlier_tags.min(u16::MAX as usize) as u16,
        cameras_used,
        iterations: accepted_iters,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        CameraCalibration, CameraCalibrationF32, CameraIntrinsics, DistortionCoefficients,
        LensModel, Point3, RodriguesVector, RotationMatrix3, Se3Transform, Translation3,
        project_camera_point_checked, rodrigues_to_matrix, rotation_angle_between, se3_compose,
        se3_inverse, square_object_corners,
    };

    fn se3_to_f32(t: &Se3Transform) -> Se3F32 {
        Se3F32 {
            rotation: [
                [
                    t.rotation.m[0][0] as f32,
                    t.rotation.m[0][1] as f32,
                    t.rotation.m[0][2] as f32,
                ],
                [
                    t.rotation.m[1][0] as f32,
                    t.rotation.m[1][1] as f32,
                    t.rotation.m[1][2] as f32,
                ],
                [
                    t.rotation.m[2][0] as f32,
                    t.rotation.m[2][1] as f32,
                    t.rotation.m[2][2] as f32,
                ],
            ],
            translation: [
                t.translation.x as f32,
                t.translation.y as f32,
                t.translation.z as f32,
            ],
        }
    }

    fn rot_f32_to_f64(r: [[f32; 3]; 3]) -> RotationMatrix3 {
        RotationMatrix3 {
            m: [
                [f64::from(r[0][0]), f64::from(r[0][1]), f64::from(r[0][2])],
                [f64::from(r[1][0]), f64::from(r[1][1]), f64::from(r[1][2])],
                [f64::from(r[2][0]), f64::from(r[2][1]), f64::from(r[2][2])],
            ],
        }
    }

    fn make_se3(rx: f64, ry: f64, rz: f64, tx: f64, ty: f64, tz: f64) -> Se3Transform {
        Se3Transform {
            rotation: rodrigues_to_matrix(RodriguesVector {
                x: rx,
                y: ry,
                z: rz,
            }),
            translation: Translation3 {
                x: tx,
                y: ty,
                z: tz,
            },
        }
    }

    fn project_tag_corners_in_cam(
        field_from_robot: &Se3Transform,
        robot_from_cam: &Se3Transform,
        field_from_tag: &Se3Transform,
        side: f64,
        cal: &CameraCalibration,
    ) -> [[f32; 2]; 4] {
        let field_from_cam = se3_compose(*field_from_robot, *robot_from_cam);
        let cam_from_field = se3_inverse(field_from_cam);
        let cam_from_tag = se3_compose(cam_from_field, *field_from_tag);
        let obj = square_object_corners(side);
        let r = cam_from_tag.rotation.m;
        let t = cam_from_tag.translation;
        let mut out = [[0.0f32; 2]; 4];
        for (dst, o) in out.iter_mut().zip(&obj) {
            let pc = Point3 {
                x: r[0][0] * o.x + r[0][1] * o.y + r[0][2] * o.z + t.x,
                y: r[1][0] * o.x + r[1][1] * o.y + r[1][2] * o.z + t.y,
                z: r[2][0] * o.x + r[2][1] * o.y + r[2][2] * o.z + t.z,
            };
            let px = project_camera_point_checked(pc, cal).expect("visible corner");
            *dst = [px.u as f32, px.v as f32];
        }
        out
    }

    #[test]
    fn multicam_f32_recovers_submillimeter_robot_pose_across_2_to_4_cameras() {
        let side = 0.1651f64;
        // 4 heterogeneous cameras mounted around a robot chassis (front-left,
        // front-right, left-angled, right-angled) with pinhole, radial, and
        // fisheye optics.
        let cam_specs = [
            (
                0u8,
                make_se3(0.05, -0.35, 0.02, -0.22, -0.10, 0.25),
                CameraCalibration {
                    intrinsics: CameraIntrinsics::new(900.0, 902.0, 640.0, 360.0),
                    distortion: DistortionCoefficients::default(),
                    undistort_iters: 5,
                    lens_model: LensModel::Pinhole,
                },
            ),
            (
                1u8,
                make_se3(-0.04, 0.38, -0.02, 0.24, -0.08, 0.22),
                CameraCalibration {
                    intrinsics: CameraIntrinsics::new(880.0, 882.0, 640.0, 360.0),
                    distortion: DistortionCoefficients {
                        k1: -0.21,
                        k2: 0.07,
                        p1: 0.0005,
                        p2: -0.0004,
                        ..DistortionCoefficients::default()
                    },
                    undistort_iters: 5,
                    lens_model: LensModel::Pinhole,
                },
            ),
            (
                2u8,
                make_se3(0.08, -1.15, 0.03, -0.28, 0.05, -0.05),
                CameraCalibration {
                    intrinsics: CameraIntrinsics::new(440.0, 441.0, 640.0, 360.0),
                    distortion: DistortionCoefficients {
                        k1: -0.032,
                        k2: 0.005,
                        k3: -0.0018,
                        k4: 0.0002,
                        ..DistortionCoefficients::default()
                    },
                    undistort_iters: 5,
                    lens_model: LensModel::Fisheye,
                },
            ),
            (
                3u8,
                make_se3(-0.06, 1.12, -0.04, 0.27, 0.06, -0.04),
                CameraCalibration {
                    intrinsics: CameraIntrinsics::new(895.0, 895.0, 640.0, 360.0),
                    distortion: DistortionCoefficients {
                        k1: -0.16,
                        k2: 0.04,
                        ..DistortionCoefficients::default()
                    },
                    undistort_iters: 5,
                    lens_model: LensModel::Pinhole,
                },
            ),
        ];

        // True robot pose in field frame.
        let true_field_from_robot = make_se3(0.06, 0.18, -0.05, 1.25, -0.42, 0.35);

        // Place one field tag cleanly in front of each camera (each camera sees
        // only ONE tag, so multi-camera geometry alone disambiguates the pose).
        let tag_in_cam = [
            make_se3(0.10, -0.18, 0.04, -0.12, 0.05, 2.15),
            make_se3(-0.08, 0.15, -0.03, 0.14, -0.06, 1.95),
            make_se3(0.12, 0.10, 0.05, 0.08, 0.04, 1.80),
            make_se3(-0.09, -0.14, 0.02, -0.10, -0.05, 2.25),
        ];

        let mut extrinsics = Vec::new();
        let mut all_obs = Vec::new();
        for (idx, (cam_id, robot_from_cam, cal64)) in cam_specs.iter().enumerate() {
            let cal32 = CameraCalibrationF32::from_calibration(cal64);
            let prep = PreparedCameraF32::new(&cal32).expect("prep");
            extrinsics.push(CameraExtrinsicF32 {
                camera_id: *cam_id,
                robot_from_camera: se3_to_f32(robot_from_cam),
                camera: prep,
            });
            let field_from_cam = se3_compose(true_field_from_robot, *robot_from_cam);
            let field_from_tag = se3_compose(field_from_cam, tag_in_cam[idx]);
            let corners = project_tag_corners_in_cam(
                &true_field_from_robot,
                robot_from_cam,
                &field_from_tag,
                side,
                cal64,
            );
            all_obs.push(MultiCamTagObservationF32 {
                camera_id: *cam_id,
                field_pose: TagFieldPoseF32 {
                    tag_id: (idx + 1) as u16,
                    tag_size_m: side as f32,
                    field_from_tag: se3_to_f32(&field_from_tag),
                },
                corners,
            });
        }

        for num_cams in 2..=4 {
            let sol = estimate_multicam_field_pose_f32(
                &extrinsics[..num_cams],
                &all_obs[..num_cams],
                &MultiCamConfigF32::DEFAULT,
            )
            .expect("multicam solution");
            assert_eq!(sol.inlier_tags as usize, num_cams);
            assert_eq!(sol.cameras_used as usize, num_cams);

            let dt_mm = ((f64::from(sol.field_from_robot.translation[0])
                - true_field_from_robot.translation.x)
                .powi(2)
                + (f64::from(sol.field_from_robot.translation[1])
                    - true_field_from_robot.translation.y)
                    .powi(2)
                + (f64::from(sol.field_from_robot.translation[2])
                    - true_field_from_robot.translation.z)
                    .powi(2))
            .sqrt()
                * 1000.0;
            let dr_deg = rotation_angle_between(
                &rot_f32_to_f64(sol.field_from_robot.rotation),
                &true_field_from_robot.rotation,
            )
            .to_degrees();
            assert!(
                dt_mm < 0.5 && dr_deg < 0.1 && sol.rms_px < 0.05,
                "num_cams={num_cams}: dt={dt_mm:.4}mm dr={dr_deg:.4}deg rms={:.4}px",
                sol.rms_px
            );
            let id = sol.field_from_robot.compose(&sol.robot_from_field);
            assert!(
                (id.translation[0].abs() + id.translation[1].abs() + id.translation[2].abs())
                    < 1e-4
            );
        }
    }

    #[test]
    fn multicam_f32_eliminates_single_tag_yaw_flip_across_two_cameras_under_noise() {
        let cal64 = CameraCalibration {
            intrinsics: CameraIntrinsics::new(900.0, 900.0, 640.0, 360.0),
            distortion: DistortionCoefficients {
                k1: -0.15,
                k2: 0.04,
                ..DistortionCoefficients::default()
            },
            undistort_iters: 5,
            lens_model: LensModel::Pinhole,
        };
        let cal32 = CameraCalibrationF32::from_calibration(&cal64);
        let prep = PreparedCameraF32::new(&cal32).expect("prep");
        let side = 0.16f64;

        let cam0_mount = make_se3(0.0, -0.55, 0.0, -0.25, 0.0, 0.20);
        let cam1_mount = make_se3(0.0, 0.55, 0.0, 0.25, 0.0, 0.20);
        let extrinsics = [
            CameraExtrinsicF32 {
                camera_id: 0,
                robot_from_camera: se3_to_f32(&cam0_mount),
                camera: prep,
            },
            CameraExtrinsicF32 {
                camera_id: 1,
                robot_from_camera: se3_to_f32(&cam1_mount),
                camera: prep,
            },
        ];

        let true_field_from_robot = make_se3(0.02, -0.10, 0.01, 0.60, 0.15, 0.10);
        // Near-head-on tag in each camera (high single-tag yaw-flip ambiguity!).
        let f_tag0 = se3_compose(
            se3_compose(true_field_from_robot, cam0_mount),
            make_se3(0.03, 0.11, 0.0, 0.0, 0.0, 2.30),
        );
        let f_tag1 = se3_compose(
            se3_compose(true_field_from_robot, cam1_mount),
            make_se3(-0.02, -0.10, 0.0, 0.0, 0.0, 2.35),
        );
        let clean0 =
            project_tag_corners_in_cam(&true_field_from_robot, &cam0_mount, &f_tag0, side, &cal64);
        let clean1 =
            project_tag_corners_in_cam(&true_field_from_robot, &cam1_mount, &f_tag1, side, &cal64);

        let mut seed = 0x1357_9bdf_2468_ace0u64;
        let mut next_noise = || -> f32 {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let u = ((seed >> 40) as f32) * (1.0 / 16_777_216.0);
            (u - 0.5) * 0.7
        };

        for trial in 0..40 {
            let mut c0 = clean0;
            let mut c1 = clean1;
            for k in 0..4 {
                c0[k][0] += next_noise();
                c0[k][1] += next_noise();
                c1[k][0] += next_noise();
                c1[k][1] += next_noise();
            }
            let obs = [
                MultiCamTagObservationF32 {
                    camera_id: 0,
                    field_pose: TagFieldPoseF32 {
                        tag_id: 10,
                        tag_size_m: side as f32,
                        field_from_tag: se3_to_f32(&f_tag0),
                    },
                    corners: c0,
                },
                MultiCamTagObservationF32 {
                    camera_id: 1,
                    field_pose: TagFieldPoseF32 {
                        tag_id: 11,
                        tag_size_m: side as f32,
                        field_from_tag: se3_to_f32(&f_tag1),
                    },
                    corners: c1,
                },
            ];
            let sol =
                estimate_multicam_field_pose_f32(&extrinsics, &obs, &MultiCamConfigF32::DEFAULT)
                    .expect("multicam noisy solve");
            let dr_deg = rotation_angle_between(
                &rot_f32_to_f64(sol.field_from_robot.rotation),
                &true_field_from_robot.rotation,
            )
            .to_degrees();
            // A planar yaw flip would be ~12-25 deg; multi-camera fusion must stay < 1.0 deg.
            assert!(
                dr_deg < 1.0,
                "trial {trial}: multi-camera yaw flip detected (dr={dr_deg:.2} deg)"
            );
        }
    }

    #[test]
    fn multicam_f32_huber_irls_rejects_outlier_tag_vs_pure_l2() {
        let side = 0.1651f64;
        let cal64 = CameraCalibration {
            intrinsics: CameraIntrinsics::new(900.0, 900.0, 640.0, 360.0),
            distortion: DistortionCoefficients {
                k1: -0.18,
                k2: 0.05,
                ..DistortionCoefficients::default()
            },
            undistort_iters: 5,
            lens_model: LensModel::Pinhole,
        };
        let cal32 = CameraCalibrationF32::from_calibration(&cal64);
        let prep = PreparedCameraF32::new(&cal32).expect("prep");

        let mounts = [
            make_se3(0.05, -0.35, 0.02, -0.22, -0.10, 0.25),
            make_se3(-0.04, 0.38, -0.02, 0.24, -0.08, 0.22),
            make_se3(0.08, -1.10, 0.03, -0.28, 0.05, -0.05),
            make_se3(-0.06, 1.08, -0.04, 0.27, 0.06, -0.04),
        ];
        let extrinsics: [CameraExtrinsicF32; 4] = core::array::from_fn(|i| CameraExtrinsicF32 {
            camera_id: i as u8,
            robot_from_camera: se3_to_f32(&mounts[i]),
            camera: prep,
        });

        let truth = make_se3(0.05, 0.16, -0.04, 1.10, -0.35, 0.30);
        let tag_in_cam = [
            make_se3(0.10, -0.18, 0.04, -0.12, 0.05, 2.05),
            make_se3(-0.08, 0.15, -0.03, 0.14, -0.06, 1.90),
            make_se3(0.12, 0.10, 0.05, 0.08, 0.04, 1.85),
            make_se3(-0.09, -0.14, 0.02, -0.10, -0.05, 2.10),
        ];

        let make_clean = || -> [MultiCamTagObservationF32; 4] {
            core::array::from_fn(|i| {
                let field_from_cam = se3_compose(truth, mounts[i]);
                let field_from_tag = se3_compose(field_from_cam, tag_in_cam[i]);
                let corners =
                    project_tag_corners_in_cam(&truth, &mounts[i], &field_from_tag, side, &cal64);
                MultiCamTagObservationF32 {
                    camera_id: i as u8,
                    field_pose: TagFieldPoseF32 {
                        tag_id: (i + 1) as u16,
                        tag_size_m: side as f32,
                        field_from_tag: se3_to_f32(&field_from_tag),
                    },
                    corners,
                }
            })
        };

        let pose_err = |sol: &MultiCamPoseSolutionF32| -> (f64, f64) {
            let dt_mm = ((f64::from(sol.field_from_robot.translation[0]) - truth.translation.x)
                .powi(2)
                + (f64::from(sol.field_from_robot.translation[1]) - truth.translation.y).powi(2)
                + (f64::from(sol.field_from_robot.translation[2]) - truth.translation.z).powi(2))
            .sqrt()
                * 1000.0;
            let dr_deg = rotation_angle_between(
                &rot_f32_to_f64(sol.field_from_robot.rotation),
                &truth.rotation,
            )
            .to_degrees();
            (dt_mm, dr_deg)
        };

        let l2_cfg = MultiCamConfigF32 {
            max_iterations: 6,
            huber_delta_px: 0.0,
            min_tags: 1,
        };
        let huber_cfg = MultiCamConfigF32::DEFAULT;

        // 1. 12 px single-corner glitch on camera 3's tag.
        let mut glitch = make_clean();
        glitch[3].corners[2][0] -= 9.6;
        glitch[3].corners[2][1] += 7.2;
        let (dt_gh, dr_gh) = pose_err(
            &estimate_multicam_field_pose_f32(&extrinsics, &glitch, &huber_cfg)
                .expect("glitch huber"),
        );
        let (dt_gl, _) = pose_err(
            &estimate_multicam_field_pose_f32(&extrinsics, &glitch, &l2_cfg).expect("glitch l2"),
        );
        assert!(
            dt_gh < 1.0 && dr_gh < 0.15 && dt_gh < dt_gl * 0.5,
            "multicam corner glitch: huber=({dt_gh:.3}mm, {dr_gh:.4}deg) vs l2={dt_gl:.3}mm"
        );

        // 2. 10 px whole-tag mount bump on camera 3's tag (all 4 corners shifted).
        let mut bumped = make_clean();
        for c in &mut bumped[3].corners {
            c[0] += 8.0;
            c[1] -= 6.0;
        }
        let (dt_bh, dr_bh) = pose_err(
            &estimate_multicam_field_pose_f32(&extrinsics, &bumped, &huber_cfg)
                .expect("bump huber"),
        );
        let (dt_bl, _) = pose_err(
            &estimate_multicam_field_pose_f32(&extrinsics, &bumped, &l2_cfg).expect("bump l2"),
        );
        assert!(
            dt_bh < 1.0 && dr_bh < 0.15 && dt_bh < dt_bl * 0.4,
            "multicam mount bump: huber=({dt_bh:.3}mm, {dr_bh:.4}deg) vs l2={dt_bl:.3}mm"
        );

        // 3. Realistic sub-pixel corner noise (+-0.25 px) on all 4 cameras PLUS
        //    a 10 px whole-tag mount bump on camera 3: Huber IRLS stays < 1 mm / < 0.15 deg.
        let mut noisy_bumped = bumped;
        let mut rng = 0x51a7_cafe_u64;
        for obs in &mut noisy_bumped {
            for c in &mut obs.corners {
                rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
                let du = (((rng >> 33) as f32) / (u32::MAX as f32) - 0.5) * 0.5;
                rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
                let dv = (((rng >> 33) as f32) / (u32::MAX as f32) - 0.5) * 0.5;
                c[0] += du;
                c[1] += dv;
            }
        }
        let (dt_nbh, dr_nbh) = pose_err(
            &estimate_multicam_field_pose_f32(&extrinsics, &noisy_bumped, &huber_cfg)
                .expect("noisy bump huber"),
        );
        let (dt_nbl, _) = pose_err(
            &estimate_multicam_field_pose_f32(&extrinsics, &noisy_bumped, &l2_cfg)
                .expect("noisy bump l2"),
        );
        assert!(
            dt_nbh < 1.0 && dr_nbh < 0.15 && dt_nbh < dt_nbl * 0.4,
            "noisy multicam mount bump: huber=({dt_nbh:.3}mm, {dr_nbh:.4}deg) vs l2={dt_nbl:.3}mm"
        );
    }
}
