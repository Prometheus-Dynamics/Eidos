//! Pure-`f32`, zero-allocation, `#![no_std]` multi-tag field localization
//! solver for hardware-FPU 32-bit MCUs (`riscv32imafc`, `xtensa`,
//! `thumbv7em-eabihf`).
//!
//! Given `N >= 1` detected square fiducials whose poses in a fixed field frame
//! (`field_from_tag`) are known, [`estimate_multitag_pose_f32`]:
//! 1. Seeds `camera_from_field` from **both** IPPE ambiguity branches of every
//!    observed tag, scoring each seed across all `4 * N` observed corners so
//!    single-tag planar yaw-flip ambiguity is completely eliminated whenever
//!    `N >= 2`.
//! 2. Refines `camera_from_field` jointly with damped pure-`f32` 6x6
//!    Levenberg-Marquardt using division-free `L L^T` Cholesky (`rsqrt`),
//!    analytic lens-distortion Jacobians, and trig-free Horner-series `SO(3)`
//!    Rodrigues exponentiation.
//!
//! Contains zero heap allocations, zero `unsafe`, zero `f64`, zero `u64`
//! division, and zero `libm` trig/sqrt calls on the hot path.

use super::f32_square::{
    PreparedCameraF32, Se3TransformF32, inv_z4_f32, rsqrt_positive_f32,
    solve_square_pnp_prepared_f32, sqrt_nonneg_f32,
};

/// Single-precision rigid transform `SE(3)` alias for field localization APIs.
pub type Se3F32 = Se3TransformF32;

/// Known pose and physical edge length of one fiducial marker in the fixed
/// field (world/map) coordinate frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TagFieldPoseF32 {
    /// Fiducial marker ID.
    pub tag_id: u16,
    /// Physical square edge length in metres (must be positive and finite).
    pub tag_size_m: f32,
    /// Rigid transform mapping tag-frame points into the field frame
    /// (`p_field = R * p_tag + t`).
    pub field_from_tag: Se3F32,
}

/// One detected tag paired with its known field pose and 4 distorted image
/// corners in marker corner order (TL, TR, BR, BL).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TagFieldObservationF32 {
    pub field_pose: TagFieldPoseF32,
    pub corners: [[f32; 2]; 4],
}

/// Configuration for [`estimate_multitag_pose_f32`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MultiTagConfigF32 {
    /// Maximum damped Gauss-Newton / Levenberg-Marquardt refinement iterations
    /// (default: `6`; `0` returns the best disambiguated IPPE seed directly).
    pub max_iterations: u8,
    /// Huber robust-loss transition threshold in pixels (`<= 0.0` disables
    /// robust weighting and minimizes plain squared reprojection error).
    pub huber_delta_px: f32,
    /// Minimum number of valid observed tags required to solve (clamped to at
    /// least `1`).
    pub min_tags: u8,
}

impl MultiTagConfigF32 {
    /// Default configuration: 6 LM iterations, 1.5 px Huber M-estimator IRLS
    /// threshold (full L2 efficiency on clean sub-pixel corners while bounding
    /// outlier corner glitches and bumped mounts), 1+ tags.
    pub const DEFAULT: Self = Self {
        max_iterations: 6,
        huber_delta_px: 1.5,
        min_tags: 1,
    };
}

/// Huber M-estimator loss evaluated purely via `rsqrt_positive_f32` (zero
/// division, zero `libm`):
/// - Exact quadratic L2 core `0.5 * r^2` for `r <= delta` (full sub-pixel
///   efficiency on clean corners).
/// - Stage 1 (`redescend == false`): globally convex classic Huber
///   `delta * (r - 0.5 * delta)` for `r > delta` (wide convergence basin from
///   noisy IPPE seeds).
/// - Stage 2 (`redescend == true`): $C^1$-smooth bounded redescending Huber
///   `delta^2 * (1.0 - 0.5 * (delta / r)^2)` for `r > delta` (high breakdown
///   point against gross 8–12 px corner glitches and bumped tag mounts).
#[inline(always)]
pub(super) fn huber_loss_f32(r2: f32, delta: f32, delta2: f32, redescend: bool) -> f32 {
    if r2 <= delta2 {
        return 0.5 * r2;
    }
    if !redescend {
        delta * (sqrt_nonneg_f32(r2) - 0.5 * delta)
    } else {
        let u = (delta * rsqrt_positive_f32(r2)).min(1.0);
        delta2 * (1.0 - 0.5 * u * u)
    }
}

/// Exact $C^1$-matched branchless IRLS weight `rho'(r) / r` for
/// [`huber_loss_f32`] via `rsqrt_positive_f32` (zero division, zero `libm`):
/// - Stage 1 (`redescend == false`): exact Huber IRLS weight
///   `u = min(1.0, delta / r)`.
/// - Stage 2 (`redescend == true`): redescending polish `u^4` (`1.0` inside
///   `delta`, `(delta / r)^4` outside `delta`).
#[inline(always)]
pub(super) fn huber_irls_weight_f32(r2: f32, delta: f32, delta2: f32, redescend: bool) -> f32 {
    let u = (delta * rsqrt_positive_f32(r2.max(delta2))).min(1.0);
    if !redescend {
        u
    } else {
        let u2 = u * u;
        u2 * u2
    }
}

impl Default for MultiTagConfigF32 {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Pure-`f32` multi-tag field localization result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MultiTagPoseSolutionF32 {
    /// Camera pose in the fixed field frame (`p_field = R * p_cam + t`).
    pub field_from_camera: Se3F32,
    /// Field pose in the camera optical frame (`p_cam = R * p_field + t`).
    pub camera_from_field: Se3F32,
    /// Root-mean-square corner reprojection error in pixels over all visible
    /// observed tags.
    pub rms_px: f32,
    /// Number of observed tags projecting cleanly in front of the camera.
    pub inlier_tags: u16,
    /// Number of accepted LM refinement iterations executed.
    pub iterations: u8,
}

/// Computes the 4 tag corners in the field frame from `field_pose` with 6 muls.
#[inline]
pub(super) fn tag_field_corners(pose: &TagFieldPoseF32) -> [[f32; 3]; 4] {
    let half = pose.tag_size_m * 0.5;
    let r = pose.field_from_tag.rotation;
    let t = pose.field_from_tag.translation;
    let hx = [r[0][0] * half, r[1][0] * half, r[2][0] * half];
    let hy = [r[0][1] * half, r[1][1] * half, r[2][1] * half];
    [
        [
            t[0] - hx[0] - hy[0],
            t[1] - hx[1] - hy[1],
            t[2] - hx[2] - hy[2],
        ],
        [
            t[0] + hx[0] - hy[0],
            t[1] + hx[1] - hy[1],
            t[2] + hx[2] - hy[2],
        ],
        [
            t[0] + hx[0] + hy[0],
            t[1] + hx[1] + hy[1],
            t[2] + hx[2] + hy[2],
        ],
        [
            t[0] - hx[0] + hy[0],
            t[1] - hx[1] + hy[1],
            t[2] - hx[2] + hy[2],
        ],
    ]
}

/// Transforms a tag's 4 corners directly into camera coordinates using
/// `cam_from_tag = cam_from_field * field_from_tag` (6 muls instead of 36).
#[inline]
fn tag_camera_corners(cam_from_field: &Se3F32, pose: &TagFieldPoseF32) -> [[f32; 3]; 4] {
    let half = pose.tag_size_m * 0.5;
    let rf = cam_from_field.rotation;
    let rt = pose.field_from_tag.rotation;
    let center = cam_from_field.transform_point(pose.field_from_tag.translation);
    // First two columns of `rf * rt` scaled by `half`.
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

/// Evaluates Huber loss and raw squared-residual sum across all valid
/// observations for `cam_from_field`, returning `(visible_tags, huber_cost, sse)`.
fn eval_multitag_cost(
    observations: &[TagFieldObservationF32],
    camera: &PreparedCameraF32,
    cam_from_field: &Se3F32,
    huber_delta: f32,
    redescend: bool,
) -> (usize, f32, f32) {
    let use_huber = huber_delta > 0.0 && huber_delta.is_finite();
    let delta2 = huber_delta * huber_delta;
    let mut visible = 0usize;
    let mut cost = 0.0f32;
    let mut sse = 0.0f32;

    for obs in observations {
        if !(obs.field_pose.tag_size_m.is_finite() && obs.field_pose.tag_size_m > 0.0) {
            continue;
        }
        let cam_pts = tag_camera_corners(cam_from_field, &obs.field_pose);
        let Some(proj) = camera.project_four(cam_pts) else {
            continue;
        };
        visible += 1;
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
    (visible, cost, sse)
}

/// Pure-`f32` trig-free `SO(3)` exponential map `exp([omega]_x)` via degree-9
/// Horner polynomials for `sin(theta)/theta` and `(1 - cos(theta))/theta^2`,
/// using range halving + matrix squaring for large rotations (`|omega| > 1 rad`).
/// Accurate to `< 1 ULP` in `f32` with zero `libm` trig or `sqrt` calls.
#[inline]
pub(super) fn so3_exp_f32(omega: [f32; 3]) -> [[f32; 3]; 3] {
    let [wx, wy, wz] = omega;
    let theta2 = wx * wx + wy * wy + wz * wz;
    if theta2 > 1.0 {
        let half = so3_exp_f32([wx * 0.5, wy * 0.5, wz * 0.5]);
        return mat3_mul_f32(half, half);
    }
    // sin(t)/t = 1 - t^2/6 + t^4/120 - t^6/5040 + t^8/362880
    let a = 1.0
        + theta2
            * (-1.666_666_7e-1
                + theta2 * (8.333_334e-3 + theta2 * (-1.984_127e-4 + theta2 * 2.755_732e-6)));
    // (1 - cos(t))/t^2 = 1/2 - t^2/24 + t^4/720 - t^6/40320 + t^8/3628800
    let b = 0.5
        + theta2
            * (-4.166_666_8e-2
                + theta2 * (1.388_888_9e-3 + theta2 * (-2.480_158_8e-5 + theta2 * 2.755_732e-7)));

    let xx = wx * wx;
    let yy = wy * wy;
    let zz = wz * wz;
    let xy = wx * wy;
    let xz = wx * wz;
    let yz = wy * wz;
    [
        [1.0 - b * (yy + zz), b * xy - a * wz, b * xz + a * wy],
        [b * xy + a * wz, 1.0 - b * (xx + zz), b * yz - a * wx],
        [b * xz - a * wy, b * yz + a * wx, 1.0 - b * (xx + yy)],
    ]
}

#[inline]
pub(super) fn mat3_mul_f32(a: [[f32; 3]; 3], b: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut out = [[0.0f32; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    out
}

/// Gram-Schmidt re-orthonormalization of a 3x3 rotation matrix in pure `f32`
/// (`det(R) == +1`), preventing numerical drift after iterative updates.
#[inline]
pub(super) fn orthonormalize_rot_f32(r: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let c0_sq = r[0][0] * r[0][0] + r[1][0] * r[1][0] + r[2][0] * r[2][0];
    if !c0_sq.is_finite() || c0_sq <= 1e-12 {
        return r;
    }
    let inv0 = rsqrt_positive_f32(c0_sq);
    let c0 = [r[0][0] * inv0, r[1][0] * inv0, r[2][0] * inv0];

    let dot01 = c0[0] * r[0][1] + c0[1] * r[1][1] + c0[2] * r[2][1];
    let u1 = [
        r[0][1] - dot01 * c0[0],
        r[1][1] - dot01 * c0[1],
        r[2][1] - dot01 * c0[2],
    ];
    let c1_sq = u1[0] * u1[0] + u1[1] * u1[1] + u1[2] * u1[2];
    if !c1_sq.is_finite() || c1_sq <= 1e-12 {
        return r;
    }
    let inv1 = rsqrt_positive_f32(c1_sq);
    let c1 = [u1[0] * inv1, u1[1] * inv1, u1[2] * inv1];

    let c2 = [
        c0[1] * c1[2] - c0[2] * c1[1],
        c0[2] * c1[0] - c0[0] * c1[2],
        c0[0] * c1[1] - c0[1] * c1[0],
    ];
    [
        [c0[0], c1[0], c2[0]],
        [c0[1], c1[1], c2[1]],
        [c0[2], c1[2], c2[2]],
    ]
}

/// Solves symmetric positive-definite `6x6` system `A x = b` via pure-`f32`
/// Cholesky `L L^T` using `rsqrt_positive_f32` (zero `fdiv.s`, zero `libm`).
/// Only reads the lower triangle (`i >= j`) of `a`.
pub(super) fn cholesky_solve_6x6_f32(a: &[[f32; 6]; 6], b: &[f32; 6]) -> Option<[f32; 6]> {
    let mut l = [[0.0f32; 6]; 6];
    let mut inv_diag = [0.0f32; 6];
    for i in 0..6 {
        for j in 0..i {
            let mut sum = a[i][j];
            for k in 0..j {
                sum -= l[i][k] * l[j][k];
            }
            l[i][j] = sum * inv_diag[j];
        }
        let mut diag = a[i][i];
        for k in 0..i {
            diag -= l[i][k] * l[i][k];
        }
        if !diag.is_finite() || diag <= 1e-18 {
            return None;
        }
        let inv = rsqrt_positive_f32(diag);
        l[i][i] = diag * inv;
        inv_diag[i] = inv;
    }

    // Forward substitution: L y = b.
    let mut y = [0.0f32; 6];
    for i in 0..6 {
        let mut sum = b[i];
        for k in 0..i {
            sum -= l[i][k] * y[k];
        }
        y[i] = sum * inv_diag[i];
    }

    // Backward substitution: L^T x = y.
    let mut x = [0.0f32; 6];
    for i in (0..6).rev() {
        let mut sum = y[i];
        for k in (i + 1)..6 {
            sum -= l[k][i] * x[k];
        }
        x[i] = sum * inv_diag[i];
    }
    let finite_sum = x[0] + x[1] + x[2] + x[3] + x[4] + x[5];
    finite_sum.is_finite().then_some(x)
}

/// Accumulates damped-LM normal equations `H = sum w J^T J` (lower triangle)
/// and `g = sum w J^T r` across all valid observed corners in pure `f32`.
fn build_normal_equations_f32(
    observations: &[TagFieldObservationF32],
    camera: &PreparedCameraF32,
    cam_from_field: &Se3F32,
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
        let field_pts = tag_field_corners(&obs.field_pose);
        let cam_pts = [
            cam_from_field.transform_point(field_pts[0]),
            cam_from_field.transform_point(field_pts[1]),
            cam_from_field.transform_point(field_pts[2]),
            cam_from_field.transform_point(field_pts[3]),
        ];
        let Some(inv_z) = inv_z4_f32([cam_pts[0][2], cam_pts[1][2], cam_pts[2][2], cam_pts[3][2]])
        else {
            continue;
        };

        for k in 0..4 {
            let p = cam_pts[k];
            let Some((proj, j_cam)) = camera.project_with_jacobian(p, inv_z[k]) else {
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

            let [px, py, pz] = p;
            let [jux, juy, juz] = j_cam[0];
            let [jvx, jvy, jvz] = j_cam[1];

            // Left-perturbation `d(p_cam) = omega x p_cam + dt`:
            // d(p)/d(wx,wy,wz) = [[0, Z, -Y], [-Z, 0, X], [Y, -X, 0]].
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

/// Estimates the camera pose in a fixed multi-tag field coordinate frame from
/// `observations` in pure single precision with zero heap allocations.
///
/// Seeds `camera_from_field` by testing **both** IPPE ambiguity branches of
/// every observed tag against all `4 * N` observed corners (eliminating planar
/// yaw-flip ambiguity on `N >= 2` tags), then jointly refines with damped 6x6
/// Levenberg-Marquardt.
///
/// Returns `None` if fewer than `config.min_tags` valid tags are provided or
/// no finite in-front-of-camera pose can be found.
pub fn estimate_multitag_pose_f32(
    observations: &[TagFieldObservationF32],
    camera: &PreparedCameraF32,
    config: &MultiTagConfigF32,
) -> Option<MultiTagPoseSolutionF32> {
    let min_tags = usize::from(config.min_tags.max(1));
    let valid_count = observations
        .iter()
        .filter(|o| o.field_pose.tag_size_m.is_finite() && o.field_pose.tag_size_m > 0.0)
        .count();
    if valid_count < min_tags {
        return None;
    }

    // 1. Disambiguated multi-tag seeding: score both IPPE branches of every
    //    observed tag against all `4 * N` corners.
    let mut best_pose: Option<Se3F32> = None;
    let mut best_visible = 0usize;
    let mut best_cost = f32::INFINITY;

    for obs in observations {
        if !(obs.field_pose.tag_size_m.is_finite() && obs.field_pose.tag_size_m > 0.0) {
            continue;
        }
        let Some(sol) =
            solve_square_pnp_prepared_f32(&obs.corners, obs.field_pose.tag_size_m, camera)
        else {
            continue;
        };
        let tag_from_field = obs.field_pose.field_from_tag.inverse();
        let branches = [
            Some(sol.best.camera_from_object),
            sol.alternative.map(|alt| alt.camera_from_object),
        ];
        for branch in branches.into_iter().flatten() {
            let cand = branch.compose(&tag_from_field);
            let (vis, cost, _) =
                eval_multitag_cost(observations, camera, &cand, config.huber_delta_px, false);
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

    // 2. Two-stage graduated damped 6x6 LM over all `4 * N` corners:
    //    Stage 1 uses globally convex Huber IRLS (`min(1, delta / r)`) to pull
    //    all clean tags together from any noisy IPPE seed; when `N >= 3`,
    //    Stage 2 compares the Stage 1 pose against the winning IPPE seed under
    //    the bounded $C^1$ redescending Huber loss and polishes with `u^4`
    //    weights to eliminate bias from high-leverage mount bumps and glitches.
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
            let (v, c, _) =
                eval_multitag_cost(observations, camera, &pose, config.huber_delta_px, true);
            let (sv, sc, _) = eval_multitag_cost(
                observations,
                camera,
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
            let (h, g, corner_count) = build_normal_equations_f32(
                observations,
                camera,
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
                let (cand_vis, cand_cost, _) = eval_multitag_cost(
                    observations,
                    camera,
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
    let (inlier_tags, _, final_sse) =
        eval_multitag_cost(observations, camera, &pose, config.huber_delta_px, false);
    if inlier_tags < min_tags {
        return None;
    }
    let rms_px = sqrt_nonneg_f32(final_sse / (inlier_tags * 4) as f32);
    let field_from_camera = pose.inverse();

    Some(MultiTagPoseSolutionF32 {
        field_from_camera,
        camera_from_field: pose,
        rms_px,
        inlier_tags: inlier_tags.min(u16::MAX as usize) as u16,
        iterations: accepted_iters,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        CameraCalibration, CameraCalibrationF32, CameraIntrinsics, DistortionCoefficients,
        LensModel, Point3, RodriguesVector, RotationMatrix3, Se3Transform, Translation3,
        project_camera_point_checked, rodrigues_to_matrix, rotation_angle_between,
        square_object_corners,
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

    fn project_tag_corners_f64(
        cam_from_field: &Se3Transform,
        field_from_tag: &Se3Transform,
        side: f64,
        cal: &CameraCalibration,
    ) -> [[f32; 2]; 4] {
        let obj = square_object_corners(side);
        let rf = cam_from_field.rotation.m;
        let tf = cam_from_field.translation;
        let rt = field_from_tag.rotation.m;
        let tt = field_from_tag.translation;
        let mut out = [[0.0f32; 2]; 4];
        for (dst, o) in out.iter_mut().zip(&obj) {
            let pf = [
                rt[0][0] * o.x + rt[0][1] * o.y + rt[0][2] * o.z + tt.x,
                rt[1][0] * o.x + rt[1][1] * o.y + rt[1][2] * o.z + tt.y,
                rt[2][0] * o.x + rt[2][1] * o.y + rt[2][2] * o.z + tt.z,
            ];
            let pc = Point3 {
                x: rf[0][0] * pf[0] + rf[0][1] * pf[1] + rf[0][2] * pf[2] + tf.x,
                y: rf[1][0] * pf[0] + rf[1][1] * pf[1] + rf[1][2] * pf[2] + tf.y,
                z: rf[2][0] * pf[0] + rf[2][1] * pf[1] + rf[2][2] * pf[2] + tf.z,
            };
            let px = project_camera_point_checked(pc, cal).expect("visible corner");
            *dst = [px.u as f32, px.v as f32];
        }
        out
    }

    #[test]
    fn so3_exp_f32_matches_f64_rodrigues_across_small_and_large_angles() {
        let axes = [
            [0.0f64, 0.0, 0.0],
            [1e-4, -2e-4, 1.5e-4],
            [0.25, -0.31, 0.19],
            [0.9, -0.7, 0.6],
            [-1.4, 1.1, 0.9],
        ];
        for [wx, wy, wz] in axes {
            let want = rodrigues_to_matrix(RodriguesVector {
                x: wx,
                y: wy,
                z: wz,
            });
            let got = so3_exp_f32([wx as f32, wy as f32, wz as f32]);
            let mut max_entry_err = 0.0f64;
            for r in 0..3 {
                for c in 0..3 {
                    max_entry_err = max_entry_err.max((f64::from(got[r][c]) - want.m[r][c]).abs());
                }
            }
            assert!(
                max_entry_err < 1e-6,
                "so3_exp entry mismatch: {max_entry_err}"
            );
            let err_deg = rotation_angle_between(&rot_f32_to_f64(got), &want).to_degrees();
            assert!(err_deg < 0.02, "so3_exp angle mismatch: {err_deg} deg");
        }
    }

    #[test]
    fn multitag_f32_recovers_submillimeter_pose_and_rejects_yaw_flip_across_cameras() {
        let cameras = [
            (
                "pinhole_undist",
                CameraCalibration {
                    intrinsics: CameraIntrinsics::new(910.0, 908.0, 640.0, 360.0),
                    distortion: DistortionCoefficients::default(),
                    undistort_iters: 5,
                    lens_model: LensModel::Pinhole,
                },
            ),
            (
                "pinhole_dist",
                CameraCalibration {
                    intrinsics: CameraIntrinsics::new(910.0, 908.0, 640.0, 360.0),
                    distortion: DistortionCoefficients {
                        k1: -0.24,
                        k2: 0.08,
                        p1: 0.0007,
                        p2: -0.0005,
                        ..DistortionCoefficients::default()
                    },
                    undistort_iters: 5,
                    lens_model: LensModel::Pinhole,
                },
            ),
            (
                "fisheye",
                CameraCalibration {
                    intrinsics: CameraIntrinsics::new(430.0, 431.0, 640.0, 360.0),
                    distortion: DistortionCoefficients {
                        k1: -0.035,
                        k2: 0.006,
                        k3: -0.0021,
                        k4: 0.0003,
                        ..DistortionCoefficients::default()
                    },
                    undistort_iters: 5,
                    lens_model: LensModel::Fisheye,
                },
            ),
        ];

        // 5 tags placed around a 3D wall/corner field layout.
        let side = 0.16f64;
        let field_tags = [
            Se3Transform {
                rotation: rodrigues_to_matrix(RodriguesVector {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                }),
                translation: Translation3 {
                    x: -0.45,
                    y: -0.20,
                    z: 0.0,
                },
            },
            Se3Transform {
                rotation: rodrigues_to_matrix(RodriguesVector {
                    x: 0.0,
                    y: 0.25,
                    z: 0.0,
                }),
                translation: Translation3 {
                    x: 0.42,
                    y: -0.18,
                    z: 0.08,
                },
            },
            Se3Transform {
                rotation: rodrigues_to_matrix(RodriguesVector {
                    x: 0.12,
                    y: -0.22,
                    z: 0.05,
                }),
                translation: Translation3 {
                    x: 0.0,
                    y: 0.24,
                    z: -0.06,
                },
            },
            Se3Transform {
                rotation: rodrigues_to_matrix(RodriguesVector {
                    x: -0.10,
                    y: 0.18,
                    z: -0.08,
                }),
                translation: Translation3 {
                    x: -0.38,
                    y: 0.26,
                    z: 0.12,
                },
            },
            Se3Transform {
                rotation: rodrigues_to_matrix(RodriguesVector {
                    x: 0.08,
                    y: -0.30,
                    z: 0.04,
                }),
                translation: Translation3 {
                    x: 0.46,
                    y: 0.22,
                    z: 0.15,
                },
            },
        ];

        // Test both oblique and near-head-on camera views across 2..=5 tags.
        let views = [
            Se3Transform {
                rotation: rodrigues_to_matrix(RodriguesVector {
                    x: 0.14,
                    y: -0.22,
                    z: 0.09,
                }),
                translation: Translation3 {
                    x: 0.18,
                    y: -0.06,
                    z: 1.85,
                },
            },
            // Near-head-on view where individual planar tags have high yaw ambiguity.
            Se3Transform {
                rotation: rodrigues_to_matrix(RodriguesVector {
                    x: 0.02,
                    y: 0.03,
                    z: -0.01,
                }),
                translation: Translation3 {
                    x: -0.05,
                    y: 0.02,
                    z: 2.10,
                },
            },
        ];

        for (cam_name, cal64) in cameras {
            let cal32 = CameraCalibrationF32::from_calibration(&cal64);
            let prep = PreparedCameraF32::new(&cal32).expect("prep");
            for (vi, cam_from_field) in views.iter().enumerate() {
                let mut all_obs = [TagFieldObservationF32 {
                    field_pose: TagFieldPoseF32 {
                        tag_id: 0,
                        tag_size_m: side as f32,
                        field_from_tag: Se3F32 {
                            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                            translation: [0.0; 3],
                        },
                    },
                    corners: [[0.0; 2]; 4],
                }; 5];
                for (i, tag) in field_tags.iter().enumerate() {
                    all_obs[i] = TagFieldObservationF32 {
                        field_pose: TagFieldPoseF32 {
                            tag_id: i as u16,
                            tag_size_m: side as f32,
                            field_from_tag: se3_to_f32(tag),
                        },
                        corners: project_tag_corners_f64(cam_from_field, tag, side, &cal64),
                    };
                }
                for n in 2..=5 {
                    let sol = estimate_multitag_pose_f32(
                        &all_obs[..n],
                        &prep,
                        &MultiTagConfigF32::DEFAULT,
                    )
                    .expect("multitag solution");
                    assert_eq!(sol.inlier_tags as usize, n);
                    let dt_mm = ((f64::from(sol.camera_from_field.translation[0])
                        - cam_from_field.translation.x)
                        .powi(2)
                        + (f64::from(sol.camera_from_field.translation[1])
                            - cam_from_field.translation.y)
                            .powi(2)
                        + (f64::from(sol.camera_from_field.translation[2])
                            - cam_from_field.translation.z)
                            .powi(2))
                    .sqrt()
                        * 1000.0;
                    let dr_deg = rotation_angle_between(
                        &rot_f32_to_f64(sol.camera_from_field.rotation),
                        &cam_from_field.rotation,
                    )
                    .to_degrees();
                    assert!(
                        dt_mm < 0.5 && dr_deg < 0.1 && sol.rms_px < 0.05,
                        "{cam_name} view={vi} n={n}: dt={dt_mm:.4}mm dr={dr_deg:.4}deg rms={:.4}px",
                        sol.rms_px
                    );
                    // Verify `field_from_camera * camera_from_field == I`.
                    let id = sol.field_from_camera.compose(&sol.camera_from_field);
                    assert!(
                        (id.translation[0].abs()
                            + id.translation[1].abs()
                            + id.translation[2].abs())
                            < 1e-4
                    );
                }
            }
        }
    }

    #[test]
    fn multitag_f32_eliminates_single_tag_yaw_flip_under_corner_noise() {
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
        let side = 0.16f64;

        // Near head-on pair of coplanar tags at 2.2m: single-tag IPPE has high
        // ambiguity and corner noise regularly flips single-tag yaw by ~12 deg.
        let tag0 = Se3Transform {
            rotation: rodrigues_to_matrix(RodriguesVector {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            }),
            translation: Translation3 {
                x: -0.35,
                y: 0.0,
                z: 0.0,
            },
        };
        let tag1 = Se3Transform {
            rotation: rodrigues_to_matrix(RodriguesVector {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            }),
            translation: Translation3 {
                x: 0.35,
                y: 0.0,
                z: 0.0,
            },
        };
        let truth = Se3Transform {
            rotation: rodrigues_to_matrix(RodriguesVector {
                x: 0.04,
                y: -0.09,
                z: 0.02,
            }),
            translation: Translation3 {
                x: 0.08,
                y: -0.03,
                z: 2.20,
            },
        };

        let mut rng = 0x1234_5678u32;
        let mut next_noise = || {
            rng = rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let u = ((rng >> 8) as f32) * (1.0 / 16_777_216.0);
            (u - 0.5) * 0.24 // +/-0.12 px uniform noise
        };
        let base0 = project_tag_corners_f64(&truth, &tag0, side, &cal64);
        let base1 = project_tag_corners_f64(&truth, &tag1, side, &cal64);

        for trial in 0..40 {
            let mut c0 = base0;
            let mut c1 = base1;
            for c in &mut c0 {
                c[0] += next_noise();
                c[1] += next_noise();
            }
            for c in &mut c1 {
                c[0] += next_noise();
                c[1] += next_noise();
            }
            let obs = [
                TagFieldObservationF32 {
                    field_pose: TagFieldPoseF32 {
                        tag_id: 0,
                        tag_size_m: side as f32,
                        field_from_tag: se3_to_f32(&tag0),
                    },
                    corners: c0,
                },
                TagFieldObservationF32 {
                    field_pose: TagFieldPoseF32 {
                        tag_id: 1,
                        tag_size_m: side as f32,
                        field_from_tag: se3_to_f32(&tag1),
                    },
                    corners: c1,
                },
            ];
            let sol = estimate_multitag_pose_f32(&obs, &prep, &MultiTagConfigF32::DEFAULT)
                .expect("multitag noisy");
            let dr_deg = rotation_angle_between(
                &rot_f32_to_f64(sol.camera_from_field.rotation),
                &truth.rotation,
            )
            .to_degrees();
            // Zero yaw flips (flips would be ~10-20 deg; joint solve stays < 0.6 deg even under noise).
            assert!(
                dr_deg < 0.8,
                "trial {trial}: yaw flip / large rotation error {dr_deg:.3} deg"
            );
        }
    }

    #[test]
    fn multitag_f32_huber_irls_rejects_corner_glitch_and_mount_bump_vs_pure_l2() {
        let cal64 = CameraCalibration {
            intrinsics: CameraIntrinsics::new(910.0, 908.0, 640.0, 360.0),
            distortion: DistortionCoefficients {
                k1: -0.20,
                k2: 0.06,
                ..DistortionCoefficients::default()
            },
            undistort_iters: 5,
            lens_model: LensModel::Pinhole,
        };
        let cal32 = CameraCalibrationF32::from_calibration(&cal64);
        let prep = PreparedCameraF32::new(&cal32).expect("prep");
        let side = 0.16f64;

        let field_tags = [
            Se3Transform {
                rotation: rodrigues_to_matrix(RodriguesVector {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                }),
                translation: Translation3 {
                    x: -0.45,
                    y: -0.20,
                    z: 0.0,
                },
            },
            Se3Transform {
                rotation: rodrigues_to_matrix(RodriguesVector {
                    x: 0.0,
                    y: 0.22,
                    z: 0.0,
                }),
                translation: Translation3 {
                    x: 0.42,
                    y: -0.18,
                    z: 0.08,
                },
            },
            Se3Transform {
                rotation: rodrigues_to_matrix(RodriguesVector {
                    x: 0.10,
                    y: -0.20,
                    z: 0.04,
                }),
                translation: Translation3 {
                    x: -0.36,
                    y: 0.25,
                    z: -0.05,
                },
            },
            Se3Transform {
                rotation: rodrigues_to_matrix(RodriguesVector {
                    x: -0.08,
                    y: 0.16,
                    z: -0.06,
                }),
                translation: Translation3 {
                    x: 0.40,
                    y: 0.24,
                    z: 0.10,
                },
            },
        ];

        let truth = Se3Transform {
            rotation: rodrigues_to_matrix(RodriguesVector {
                x: 0.12,
                y: -0.18,
                z: 0.07,
            }),
            translation: Translation3 {
                x: 0.12,
                y: -0.04,
                z: 1.85,
            },
        };

        let make_clean = || -> [TagFieldObservationF32; 4] {
            core::array::from_fn(|i| TagFieldObservationF32 {
                field_pose: TagFieldPoseF32 {
                    tag_id: i as u16,
                    tag_size_m: side as f32,
                    field_from_tag: se3_to_f32(&field_tags[i]),
                },
                corners: project_tag_corners_f64(&truth, &field_tags[i], side, &cal64),
            })
        };

        let pose_err = |sol: &MultiTagPoseSolutionF32| -> (f64, f64) {
            let dt_mm = ((f64::from(sol.camera_from_field.translation[0]) - truth.translation.x)
                .powi(2)
                + (f64::from(sol.camera_from_field.translation[1]) - truth.translation.y).powi(2)
                + (f64::from(sol.camera_from_field.translation[2]) - truth.translation.z).powi(2))
            .sqrt()
                * 1000.0;
            let dr_deg = rotation_angle_between(
                &rot_f32_to_f64(sol.camera_from_field.rotation),
                &truth.rotation,
            )
            .to_degrees();
            (dt_mm, dr_deg)
        };

        let l2_cfg = MultiTagConfigF32 {
            max_iterations: 6,
            huber_delta_px: 0.0,
            min_tags: 1,
        };
        let huber_cfg = MultiTagConfigF32::DEFAULT;

        // 1. Clean tags: pure L2 (`huber_delta_px = 0.0`) still recovers sub-mm accuracy.
        let clean = make_clean();
        let sol_clean_l2 = estimate_multitag_pose_f32(&clean, &prep, &l2_cfg).expect("clean l2");
        let (dt_clean, dr_clean) = pose_err(&sol_clean_l2);
        assert!(
            dt_clean < 0.5 && dr_clean < 0.1,
            "clean L2: dt={dt_clean:.4}mm dr={dr_clean:.4}deg"
        );

        // 2. Single-corner 12 px glitch on tag 3 (1 of 4 tags): Huber IRLS stays < 1 mm / < 0.15 deg.
        let mut glitch = make_clean();
        glitch[3].corners[1][0] += 9.6;
        glitch[3].corners[1][1] -= 7.2; // 12.0 px corner glitch
        let sol_glitch_huber =
            estimate_multitag_pose_f32(&glitch, &prep, &huber_cfg).expect("glitch huber");
        let sol_glitch_l2 = estimate_multitag_pose_f32(&glitch, &prep, &l2_cfg).expect("glitch l2");
        let (dt_gh, dr_gh) = pose_err(&sol_glitch_huber);
        let (dt_gl, _) = pose_err(&sol_glitch_l2);
        assert!(
            dt_gh < 1.0 && dr_gh < 0.15 && dt_gh < dt_gl * 0.5,
            "corner glitch: huber=({dt_gh:.3}mm, {dr_gh:.4}deg) vs l2={dt_gl:.3}mm"
        );

        // 3. Whole-tag 10 px mount bump on tag 3 (all 4 corners shifted):
        //    Huber IRLS stays < 1.0 mm / < 0.15 deg while pure L2 degrades sharply.
        let mut bumped = make_clean();
        for c in &mut bumped[3].corners {
            c[0] += 8.0;
            c[1] -= 6.0; // 10.0 px mount bump
        }
        let sol_bump_huber =
            estimate_multitag_pose_f32(&bumped, &prep, &huber_cfg).expect("bump huber");
        let sol_bump_l2 = estimate_multitag_pose_f32(&bumped, &prep, &l2_cfg).expect("bump l2");
        let (dt_bh, dr_bh) = pose_err(&sol_bump_huber);
        let (dt_bl, _) = pose_err(&sol_bump_l2);
        assert!(
            dt_bh < 1.0 && dr_bh < 0.15 && dt_bh < dt_bl * 0.4,
            "mount bump: huber=({dt_bh:.3}mm, {dr_bh:.4}deg) vs l2={dt_bl:.3}mm"
        );
    }
}
