//! Pure-`f32`, zero-allocation, `#![no_std]` multi-tag rigid planar board 6-DOF
//! pose solver for hardware-FPU 32-bit MCUs (`riscv32imafc`, `xtensa`,
//! `thumbv7em-eabihf`).
//!
//! Pairs directly with [`super::f32_intrinsics`] and [`super::f32_undistort`]:
//! given `N >= 1` detected coplanar square fiducials on any known rigid planar
//! layout (`Z = 0`, arbitrary per-tag `(X, Y)` coordinates — regular grid,
//! asymmetric board, or custom layout) and [`CameraIntrinsicsF32`] (plus
//! optional [`CameraDistortionF32`]):
//!
//! 1. Initializes `(R, t)` (`camera_from_board`, `tz > 0`) via a hybrid
//!    multi-seed strategy:
//!    - Hartley-normalized multi-tag planar homography (`9x9` zero-trig Jacobi
//!      DLT over all `4 * N` corners) decomposed to `SO(3) × R^3` with `+Z`
//!      cheirality.
//!    - When `N == 1`, or when any corner exceeds the inlier threshold (e.g.
//!      corrupted/outlier tags or steep grazing noise), evaluates both IPPE
//!      branches of spatially strided individual tags mapped into the board
//!      frame and picks the globally lowest bounded-Huber seed across all
//!      `4 * N` corners.
//! 2. Refines `(R, t)` jointly across all `4 * N` corners simultaneously using
//!    two-stage Huber-weighted damped Levenberg-Marquardt:
//!    - Stage 1: globally convex Huber M-estimator IRLS (`6x6` diagonally
//!      equilibrated Cholesky via `rsqrt_positive_f32`, trig-free `so3_exp_f32`,
//!      4-way Montgomery `inv_z4_f32`).
//!    - Stage 2: `C^1`-smooth bounded redescending Huber polish driving gross
//!      outlier tag influence near zero.
//!
//! Eliminates single-tag perspective flip ambiguity even at steep grazing
//! angles (`65–70+ deg`) and tightens pose variance by `~sqrt(N)` across
//! multi-tag boards. Contains zero `unsafe`, zero heap allocation, zero `f64`,
//! zero `u64` division, and zero `libm` trig/exp/sqrt calls.

use super::f32_intrinsics::smallest_eigenvector_sym_f32;
use super::f32_multitag::{
    Se3F32, cholesky_solve_6x6_f32, huber_irls_weight_f32, huber_loss_f32, mat3_mul_f32,
    orthonormalize_rot_f32, so3_exp_f32,
};
use super::f32_square::{inv_z4_f32, ippe_square_f32, rsqrt_positive_f32, sqrt_nonneg_f32};
use super::f32_undistort::{
    CameraDistortionF32, PinholeIntrinsicsF32, undistort_point_brown_conrady_f32,
};

/// Single-precision pinhole camera intrinsics (`fx, fy, cx, cy`), identical to
/// [`PinholeIntrinsicsF32`].
pub type CameraIntrinsicsF32 = PinholeIntrinsicsF32;

/// Maximum individual tags evaluated as IPPE fallback seeds when outlier tags
/// or steep grazing initialization require consensus disambiguation.
const MAX_IPPE_SEED_TAGS: usize = 8;

/// One detected coplanar tag on a known rigid planar layout (`Z = 0`), pairing
/// its 4 known planar board-frame corner coordinates `(X, Y)` (in metres) with
/// its 4 detected 2D image pixel corners `(u, v)` in marker corner order
/// `(TL, TR, BR, BL)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigidBoardTagObsF32 {
    /// Known 3D planar board coordinates `(X, Y)` (`Z = 0`) of the 4 corners
    /// in marker order `(TL, TR, BR, BL)`, in metres.
    pub object_corners: [[f32; 2]; 4],
    /// Detected 2D image pixel corners `(u, v)` in marker order `(TL, TR, BR, BL)`.
    pub image_corners: [[f32; 2]; 4],
}

impl RigidBoardTagObsF32 {
    /// Constructs a rigid board tag observation from explicit planar corner
    /// coordinates `(X, Y)` and image pixel corners `(u, v)`.
    #[inline]
    pub const fn from_corners(object_corners: [[f32; 2]; 4], image_corners: [[f32; 2]; 4]) -> Self {
        Self {
            object_corners,
            image_corners,
        }
    }

    /// Constructs an axis-aligned planar tag observation from its board-frame
    /// center `(cx, cy)` and physical square edge length `tag_size_m` (metres)
    /// in standard marker corner order: TL `(-h, -h)`, TR `(+h, -h)`,
    /// BR `(+h, +h)`, BL `(-h, +h)`.
    #[inline]
    pub const fn from_center_and_size(
        center_xy: [f32; 2],
        tag_size_m: f32,
        image_corners: [[f32; 2]; 4],
    ) -> Self {
        let h = 0.5 * tag_size_m;
        let cx = center_xy[0];
        let cy = center_xy[1];
        Self {
            object_corners: [
                [cx - h, cy - h],
                [cx + h, cy - h],
                [cx + h, cy + h],
                [cx - h, cy + h],
            ],
            image_corners,
        }
    }
}

/// Configuration for [`solve_rigid_board_pose_f32`] and
/// [`solve_rigid_board_pose_distorted_f32`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoardPoseConfigF32 {
    /// Maximum damped Gauss-Newton / Levenberg-Marquardt iterations in Stage 1
    /// (default: `12`; `0` returns the initialized pose directly).
    pub max_iterations: u8,
    /// Huber robust-loss transition threshold in pixels (`<= 0.0` disables
    /// robust weighting and minimizes plain squared error; default: `1.5`).
    pub huber_delta_px: f32,
    /// Corner reprojection threshold in pixels used to count `inlier_corners`
    /// and compute inlier RMS/max error in [`BoardPoseResultF32`] (default: `3.0`).
    pub inlier_threshold_px: f32,
}

impl BoardPoseConfigF32 {
    /// Balanced default: 12 LM iterations, 1.5 px two-stage Huber M-estimator,
    /// 3.0 px inlier classification threshold.
    pub const DEFAULT: Self = Self {
        max_iterations: 12,
        huber_delta_px: 1.5,
        inlier_threshold_px: 3.0,
    };
}

impl Default for BoardPoseConfigF32 {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Result of [`solve_rigid_board_pose_f32`] and
/// [`solve_rigid_board_pose_distorted_f32`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoardPoseResultF32 {
    /// Canonical unit quaternion `[x, y, z, w]` (`w >= 0`) of `camera_from_board`.
    pub rotation_xyzw: [f32; 4],
    /// Board origin position `[tx, ty, tz]` in the camera optical frame, in
    /// metres (`tz > 0`).
    pub translation_m: [f32; 3],
    /// Root-mean-square corner reprojection error in pixels across all inlier
    /// corners (or all valid corners if `inlier_corners == 0`).
    pub reprojection_rms_px: f32,
    /// Maximum corner reprojection error in pixels across all inlier corners
    /// (or all valid corners if `inlier_corners == 0`).
    pub reprojection_max_px: f32,
    /// Number of valid planar tags contributing to the solve.
    pub tags_used: usize,
    /// Number of corners whose reprojection error is `<= config.inlier_threshold_px`.
    pub inlier_corners: usize,
    /// Whether damped Levenberg-Marquardt converged within `config.max_iterations`.
    pub converged: bool,
}

impl BoardPoseResultF32 {
    /// Returns the `camera_from_board` rigid transform as [`Se3F32`].
    #[inline]
    pub fn se3(&self) -> Se3F32 {
        Se3F32::from_quaternion_xyzw(self.rotation_xyzw, self.translation_m).unwrap_or(Se3F32 {
            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            translation: self.translation_m,
        })
    }

    /// Returns the `camera_from_board` 3x3 rotation matrix.
    #[inline]
    pub fn rotation_matrix(&self) -> [[f32; 3]; 3] {
        self.se3().rotation
    }

    /// Returns the inverse rigid transform `board_from_camera`.
    #[inline]
    pub fn board_from_camera(&self) -> Se3F32 {
        self.se3().inverse()
    }
}

#[inline(always)]
fn dot3_f32(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline(always)]
fn cross3_f32(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn tag_is_valid(tag: &RigidBoardTagObsF32) -> bool {
    let mut sum = 0.0f32;
    for i in 0..4 {
        sum += tag.object_corners[i][0]
            + tag.object_corners[i][1]
            + tag.image_corners[i][0]
            + tag.image_corners[i][1];
    }
    if !sum.is_finite() {
        return false;
    }
    // Reject degenerate zero-area object quads.
    let e0x = tag.object_corners[1][0] - tag.object_corners[0][0];
    let e0y = tag.object_corners[1][1] - tag.object_corners[0][1];
    let e1x = tag.object_corners[3][0] - tag.object_corners[0][0];
    let e1y = tag.object_corners[3][1] - tag.object_corners[0][1];
    (e0x * e1y - e0y * e1x).abs() > 1e-10
}

#[inline]
fn pixel_to_normalized_ray_f32(
    uv: [f32; 2],
    intr: &CameraIntrinsicsF32,
    inv_fx: f32,
    inv_fy: f32,
    dist: Option<&CameraDistortionF32>,
) -> [f32; 2] {
    let [u_pin, v_pin] = match dist {
        Some(d) => undistort_point_brown_conrady_f32(uv[0], uv[1], intr, d),
        None => uv,
    };
    [(u_pin - intr.cx) * inv_fx, (v_pin - intr.cy) * inv_fy]
}

/// Estimates a multi-tag planar homography `H` (`[xn, yn, 1]^T ~ H * [X, Y, 1]^T`)
/// directly in normalized camera coordinates using Hartley isotropic
/// normalization + zero-trig `9x9` Jacobi DLT, and decomposes it to
/// `camera_from_board` `(R, t)` with `tz > 0`.
fn init_pose_from_homography_f32(
    tags: &[RigidBoardTagObsF32],
    intr: &CameraIntrinsicsF32,
    inv_fx: f32,
    inv_fy: f32,
    dist: Option<&CameraDistortionF32>,
) -> Option<Se3F32> {
    // Stack cache of undistorted normalized rays (`64` corners = `16` tags = `512 B`)
    // avoids running iterative Brown-Conrady undistortion 3x per corner.
    const RAY_CACHE_CAP: usize = 64;
    let mut ray_cache = [[0.0f32; 2]; RAY_CACHE_CAP];
    let mut cached_all = true;

    let (mut ox_mean, mut oy_mean, mut rx_mean, mut ry_mean) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut n_pts = 0usize;
    for tag in tags {
        if !tag_is_valid(tag) {
            continue;
        }
        for i in 0..4 {
            let ray = pixel_to_normalized_ray_f32(tag.image_corners[i], intr, inv_fx, inv_fy, dist);
            if !(ray[0] + ray[1]).is_finite() {
                return None;
            }
            if n_pts < RAY_CACHE_CAP {
                ray_cache[n_pts] = ray;
            } else {
                cached_all = false;
            }
            ox_mean += tag.object_corners[i][0];
            oy_mean += tag.object_corners[i][1];
            rx_mean += ray[0];
            ry_mean += ray[1];
            n_pts += 1;
        }
    }
    if n_pts < 4 {
        return None;
    }
    let inv_n = 1.0 / n_pts as f32;
    ox_mean *= inv_n;
    oy_mean *= inv_n;
    rx_mean *= inv_n;
    ry_mean *= inv_n;

    let (mut obj_dist, mut ray_dist) = (0.0f32, 0.0f32);
    let mut idx = 0usize;
    for tag in tags {
        if !tag_is_valid(tag) {
            continue;
        }
        for i in 0..4 {
            let dx = tag.object_corners[i][0] - ox_mean;
            let dy = tag.object_corners[i][1] - oy_mean;
            obj_dist += sqrt_nonneg_f32(dx * dx + dy * dy);
            let ray = if cached_all {
                ray_cache[idx]
            } else {
                pixel_to_normalized_ray_f32(tag.image_corners[i], intr, inv_fx, inv_fy, dist)
            };
            let ux = ray[0] - rx_mean;
            let uy = ray[1] - ry_mean;
            ray_dist += sqrt_nonneg_f32(ux * ux + uy * uy);
            idx += 1;
        }
    }
    obj_dist *= inv_n;
    ray_dist *= inv_n;
    if !obj_dist.is_finite() || !ray_dist.is_finite() || obj_dist <= 1e-6 || ray_dist <= 1e-6 {
        return None;
    }

    const SQRT2: f32 = core::f32::consts::SQRT_2;
    const INV_SQRT2: f32 = core::f32::consts::FRAC_1_SQRT_2;
    let dist_prod = obj_dist * ray_dist;
    let (s_obj, s_ray) = if dist_prod.is_finite() && dist_prod > 1e-24 && dist_prod < 1e24 {
        let inv_prod = SQRT2 / dist_prod;
        (ray_dist * inv_prod, obj_dist * inv_prod)
    } else {
        (SQRT2 / obj_dist, SQRT2 / ray_dist)
    };

    let mut ata = [[0.0f32; 9]; 9];
    let mut idx = 0usize;
    for tag in tags {
        if !tag_is_valid(tag) {
            continue;
        }
        for i in 0..4 {
            let x = (tag.object_corners[i][0] - ox_mean) * s_obj;
            let y = (tag.object_corners[i][1] - oy_mean) * s_obj;
            let ray = if cached_all {
                ray_cache[idx]
            } else {
                pixel_to_normalized_ray_f32(tag.image_corners[i], intr, inv_fx, inv_fy, dist)
            };
            idx += 1;
            let u = (ray[0] - rx_mean) * s_ray;
            let v = (ray[1] - ry_mean) * s_ray;

            let r1 = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, -u];
            let r2 = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, -v];
            for r in 0..9 {
                for c in r..9 {
                    ata[r][c] += r1[r] * r1[c] + r2[r] * r2[c];
                }
            }
        }
    }
    for r in 0..9 {
        for c in 0..r {
            ata[r][c] = ata[c][r];
        }
    }

    let (h_vec, _, second_ev) = smallest_eigenvector_sym_f32::<9>(ata)?;
    if !second_ev.is_finite() || second_ev <= 1e-7 {
        return None;
    }
    let h_norm = [
        [h_vec[0], h_vec[1], h_vec[2]],
        [h_vec[3], h_vec[4], h_vec[5]],
        [h_vec[6], h_vec[7], h_vec[8]],
    ];
    let t_obj = [
        [s_obj, 0.0, -s_obj * ox_mean],
        [0.0, s_obj, -s_obj * oy_mean],
        [0.0, 0.0, 1.0],
    ];
    let inv_s_ray = ray_dist * INV_SQRT2;
    let t_ray_inv = [
        [inv_s_ray, 0.0, rx_mean],
        [0.0, inv_s_ray, ry_mean],
        [0.0, 0.0, 1.0],
    ];
    let h = mat3_mul_f32(t_ray_inv, mat3_mul_f32(h_norm, t_obj));

    let h1 = [h[0][0], h[1][0], h[2][0]];
    let h2 = [h[0][1], h[1][1], h[2][1]];
    let h3 = [h[0][2], h[1][2], h[2][2]];
    let n1 = sqrt_nonneg_f32(dot3_f32(h1, h1));
    let n2 = sqrt_nonneg_f32(dot3_f32(h2, h2));
    let mean_n = 0.5 * (n1 + n2);
    if !mean_n.is_finite() || mean_n <= 1e-8 {
        return None;
    }
    let mut lambda = 1.0 / mean_n;
    // Enforce `+Z` cheirality on the centroid of the board so the board always
    // lies in front of the camera even when the board origin is off-center.
    let z_centroid = lambda * (h[2][0] * ox_mean + h[2][1] * oy_mean + h[2][2]);
    if z_centroid < 0.0 {
        lambda = -lambda;
    }
    let t = [lambda * h3[0], lambda * h3[1], lambda * h3[2]];
    if !(t[0] + t[1] + t[2]).is_finite() {
        return None;
    }
    let r1 = [lambda * h1[0], lambda * h1[1], lambda * h1[2]];
    let r2 = [lambda * h2[0], lambda * h2[1], lambda * h2[2]];
    let r3 = cross3_f32(r1, r2);
    let raw_r = [
        [r1[0], r2[0], r3[0]],
        [r1[1], r2[1], r3[1]],
        [r1[2], r2[2], r3[2]],
    ];
    let rotation = orthonormalize_rot_f32(raw_r);
    Some(Se3F32 {
        rotation,
        translation: t,
    })
}

/// Extracts the two IPPE candidate board poses (`camera_from_board`) from a
/// single square planar tag observation by inferring its local orthonormal
/// `board_from_tag` frame directly from `tag.object_corners`.
fn single_tag_ippe_board_seeds_f32(
    tag: &RigidBoardTagObsF32,
    intr: &CameraIntrinsicsF32,
    inv_fx: f32,
    inv_fy: f32,
    dist: Option<&CameraDistortionF32>,
) -> Option<[Se3F32; 2]> {
    let c = &tag.object_corners;
    let cx = 0.25 * (c[0][0] + c[1][0] + c[2][0] + c[3][0]);
    let cy = 0.25 * (c[0][1] + c[1][1] + c[2][1] + c[3][1]);
    let vx = [
        0.5 * ((c[1][0] - c[0][0]) + (c[2][0] - c[3][0])),
        0.5 * ((c[1][1] - c[0][1]) + (c[2][1] - c[3][1])),
    ];
    let vy = [
        0.5 * ((c[3][0] - c[0][0]) + (c[2][0] - c[1][0])),
        0.5 * ((c[3][1] - c[0][1]) + (c[2][1] - c[1][1])),
    ];
    let nx2 = vx[0] * vx[0] + vx[1] * vx[1];
    let ny2 = vy[0] * vy[0] + vy[1] * vy[1];
    if nx2 <= 1e-10 || ny2 <= 1e-10 {
        return None;
    }
    let nx = sqrt_nonneg_f32(nx2);
    let ny = sqrt_nonneg_f32(ny2);
    let side = 0.5 * (nx + ny);
    let inv_nx = 1.0 / nx;
    let ax = [vx[0] * inv_nx, vx[1] * inv_nx];
    // Orthonormal in-plane y-axis (right-handed in board plane).
    let dot_xy = ax[0] * vy[0] + ax[1] * vy[1];
    let py = [vy[0] - dot_xy * ax[0], vy[1] - dot_xy * ax[1]];
    let py2 = py[0] * py[0] + py[1] * py[1];
    if py2 <= 1e-10 {
        return None;
    }
    let inv_py = rsqrt_positive_f32(py2);
    let ay = [py[0] * inv_py, py[1] * inv_py];
    let az_z = if ax[0] * ay[1] - ax[1] * ay[0] >= 0.0 {
        1.0
    } else {
        -1.0
    };

    let board_from_tag = Se3F32 {
        rotation: [[ax[0], ay[0], 0.0], [ax[1], ay[1], 0.0], [0.0, 0.0, az_z]],
        translation: [cx, cy, 0.0],
    };
    let tag_from_board = board_from_tag.inverse();

    let norm = [
        pixel_to_normalized_ray_f32(tag.image_corners[0], intr, inv_fx, inv_fy, dist),
        pixel_to_normalized_ray_f32(tag.image_corners[1], intr, inv_fx, inv_fy, dist),
        pixel_to_normalized_ray_f32(tag.image_corners[2], intr, inv_fx, inv_fy, dist),
        pixel_to_normalized_ray_f32(tag.image_corners[3], intr, inv_fx, inv_fy, dist),
    ];
    let [cam_from_tag_a, cam_from_tag_b] = ippe_square_f32(&norm, side)?;
    Some([
        cam_from_tag_a.compose(&tag_from_board),
        cam_from_tag_b.compose(&tag_from_board),
    ])
}

#[derive(Clone, Copy)]
struct EvalStatsF32 {
    cost: f32,
    visible_corners: usize,
    inlier_corners: usize,
    inlier_sse: f32,
    inlier_max_r2: f32,
    all_sse: f32,
    all_max_r2: f32,
}

/// Evaluates Huber / L2 reprojection cost and inlier statistics across all
/// valid tags for `pose` (`camera_from_board`).
fn eval_board_pose_f32(
    tags: &[RigidBoardTagObsF32],
    pose: &Se3F32,
    intr: &CameraIntrinsicsF32,
    dist: Option<&CameraDistortionF32>,
    huber_delta: f32,
    redescend: bool,
    inlier_thresh2: f32,
) -> EvalStatsF32 {
    let use_huber = huber_delta > 0.0 && huber_delta.is_finite();
    let delta2 = huber_delta * huber_delta;
    let r = &pose.rotation;
    let t = &pose.translation;

    let mut cost = 0.0f32;
    let mut visible_corners = 0usize;
    let mut inlier_corners = 0usize;
    let mut inlier_sse = 0.0f32;
    let mut inlier_max_r2 = 0.0f32;
    let mut all_sse = 0.0f32;
    let mut all_max_r2 = 0.0f32;

    for tag in tags {
        if !tag_is_valid(tag) {
            continue;
        }
        let mut cam_pts = [[0.0f32; 3]; 4];
        let mut zs = [0.0f32; 4];
        for i in 0..4 {
            let ox = tag.object_corners[i][0];
            let oy = tag.object_corners[i][1];
            let xc = r[0][0] * ox + r[0][1] * oy + t[0];
            let yc = r[1][0] * ox + r[1][1] * oy + t[1];
            let zc = r[2][0] * ox + r[2][1] * oy + t[2];
            cam_pts[i] = [xc, yc, zc];
            zs[i] = zc;
        }
        let Some(inv_z) = inv_z4_f32(zs) else {
            continue;
        };
        for i in 0..4 {
            let xn = cam_pts[i][0] * inv_z[i];
            let yn = cam_pts[i][1] * inv_z[i];
            let (xd, yd) = match dist {
                Some(d) => {
                    let r2 = xn * xn + yn * yn;
                    let rad = 1.0 + r2 * (d.k1 + r2 * (d.k2 + r2 * d.k3));
                    let two_xy = 2.0 * xn * yn;
                    let xd = xn * rad + d.p1 * two_xy + d.p2 * (r2 + 2.0 * xn * xn);
                    let yd = yn * rad + d.p1 * (r2 + 2.0 * yn * yn) + d.p2 * two_xy;
                    (xd, yd)
                }
                None => (xn, yn),
            };
            let du = intr.fx * xd + intr.cx - tag.image_corners[i][0];
            let dv = intr.fy * yd + intr.cy - tag.image_corners[i][1];
            let err2 = du * du + dv * dv;
            if !err2.is_finite() {
                continue;
            }
            visible_corners += 1;
            all_sse += err2;
            if err2 > all_max_r2 {
                all_max_r2 = err2;
            }
            if err2 <= inlier_thresh2 {
                inlier_corners += 1;
                inlier_sse += err2;
                if err2 > inlier_max_r2 {
                    inlier_max_r2 = err2;
                }
            }
            cost += if use_huber {
                huber_loss_f32(err2, huber_delta, delta2, redescend)
            } else {
                0.5 * err2
            };
        }
    }

    EvalStatsF32 {
        cost,
        visible_corners,
        inlier_corners,
        inlier_sse,
        inlier_max_r2,
        all_sse,
        all_max_r2,
    }
}

/// Accumulates the lower-triangular `6x6` Gauss-Newton normal matrix
/// `H = sum w * J^T J` and negative gradient `g = -sum w * J^T r` over all
/// valid corners using left-multiplied `SO(3)` rotation increments
/// (`P_c' = exp([w]_x) (R X) + t + dt`).
fn build_board_normal_equations_f32(
    tags: &[RigidBoardTagObsF32],
    pose: &Se3F32,
    intr: &CameraIntrinsicsF32,
    dist: Option<&CameraDistortionF32>,
    huber_delta: f32,
    redescend: bool,
) -> ([[f32; 6]; 6], [f32; 6], usize) {
    let use_huber = huber_delta > 0.0 && huber_delta.is_finite();
    let delta2 = huber_delta * huber_delta;
    let r = &pose.rotation;
    let t = &pose.translation;

    let mut h = [[0.0f32; 6]; 6];
    let mut g = [0.0f32; 6];
    let mut count = 0usize;

    for tag in tags {
        if !tag_is_valid(tag) {
            continue;
        }
        let mut p_rot = [[0.0f32; 3]; 4];
        let mut cam_pts = [[0.0f32; 3]; 4];
        let mut zs = [0.0f32; 4];
        for i in 0..4 {
            let ox = tag.object_corners[i][0];
            let oy = tag.object_corners[i][1];
            let rx = r[0][0] * ox + r[0][1] * oy;
            let ry = r[1][0] * ox + r[1][1] * oy;
            let rz = r[2][0] * ox + r[2][1] * oy;
            p_rot[i] = [rx, ry, rz];
            let xc = rx + t[0];
            let yc = ry + t[1];
            let zc = rz + t[2];
            cam_pts[i] = [xc, yc, zc];
            zs[i] = zc;
        }
        let Some(inv_z) = inv_z4_f32(zs) else {
            continue;
        };

        for i in 0..4 {
            let iz = inv_z[i];
            let xn = cam_pts[i][0] * iz;
            let yn = cam_pts[i][1] * iz;

            let (du, dv, du_dpc, dv_dpc) = match dist {
                Some(d) => {
                    let r2 = xn * xn + yn * yn;
                    let rad = 1.0 + r2 * (d.k1 + r2 * (d.k2 + r2 * d.k3));
                    let drad_dr2 = d.k1 + r2 * (2.0 * d.k2 + 3.0 * r2 * d.k3);
                    let two_xy = 2.0 * xn * yn;
                    let xd = xn * rad + d.p1 * two_xy + d.p2 * (r2 + 2.0 * xn * xn);
                    let yd = yn * rad + d.p1 * (r2 + 2.0 * yn * yn) + d.p2 * two_xy;

                    let dxd_dxn =
                        rad + 2.0 * xn * xn * drad_dr2 + 2.0 * d.p1 * yn + 6.0 * d.p2 * xn;
                    let dxd_dyn = two_xy * drad_dr2 + 2.0 * d.p1 * xn + 2.0 * d.p2 * yn;
                    let dyd_dyn =
                        rad + 2.0 * yn * yn * drad_dr2 + 6.0 * d.p1 * yn + 2.0 * d.p2 * xn;

                    let pu_x = intr.fx * dxd_dxn;
                    let pu_y = intr.fx * dxd_dyn;
                    let pv_x = intr.fy * dxd_dyn;
                    let pv_y = intr.fy * dyd_dyn;

                    let du = intr.fx * xd + intr.cx - tag.image_corners[i][0];
                    let dv = intr.fy * yd + intr.cy - tag.image_corners[i][1];
                    (
                        du,
                        dv,
                        [pu_x * iz, pu_y * iz, -(pu_x * xn + pu_y * yn) * iz],
                        [pv_x * iz, pv_y * iz, -(pv_x * xn + pv_y * yn) * iz],
                    )
                }
                None => {
                    let fx_iz = intr.fx * iz;
                    let fy_iz = intr.fy * iz;
                    let du = intr.fx * xn + intr.cx - tag.image_corners[i][0];
                    let dv = intr.fy * yn + intr.cy - tag.image_corners[i][1];
                    (du, dv, [fx_iz, 0.0, -fx_iz * xn], [0.0, fy_iz, -fy_iz * yn])
                }
            };

            let err2 = du * du + dv * dv;
            if !err2.is_finite() {
                continue;
            }
            let w = if use_huber {
                huber_irls_weight_f32(err2, huber_delta, delta2, redescend)
            } else {
                1.0
            };
            if w <= 1e-12 {
                count += 1;
                continue;
            }

            let du_dw = cross3_f32(p_rot[i], du_dpc);
            let dv_dw = cross3_f32(p_rot[i], dv_dpc);
            let ju = [
                du_dw[0], du_dw[1], du_dw[2], du_dpc[0], du_dpc[1], du_dpc[2],
            ];
            let jv = [
                dv_dw[0], dv_dw[1], dv_dw[2], dv_dpc[0], dv_dpc[1], dv_dpc[2],
            ];

            let w_du = w * du;
            let w_dv = w * dv;
            for row in 0..6 {
                let w_ju = w * ju[row];
                let w_jv = w * jv[row];
                g[row] -= ju[row] * w_du + jv[row] * w_dv;
                for col in 0..=row {
                    h[row][col] += w_ju * ju[col] + w_jv * jv[col];
                }
            }
            count += 1;
        }
    }

    (h, g, count)
}

/// Runs one damped Levenberg-Marquardt stage (convex or redescending Huber)
/// using diagonally equilibrated `6x6` Cholesky (`rsqrt_positive_f32`).
#[allow(clippy::too_many_arguments)]
fn run_board_lm_stage_f32(
    tags: &[RigidBoardTagObsF32],
    pose: &mut Se3F32,
    intr: &CameraIntrinsicsF32,
    dist: Option<&CameraDistortionF32>,
    max_iters: u8,
    huber_delta: f32,
    redescend: bool,
    inlier_thresh2: f32,
) -> bool {
    if max_iters == 0 {
        return true;
    }
    let mut cur = eval_board_pose_f32(
        tags,
        pose,
        intr,
        dist,
        huber_delta,
        redescend,
        inlier_thresh2,
    );
    if cur.visible_corners < 3 {
        return false;
    }

    let mut lambda = 1e-3f32;
    let mut accepted = 0u8;
    let mut converged = false;

    for _ in 0..max_iters {
        let (h, g, count) =
            build_board_normal_equations_f32(tags, pose, intr, dist, huber_delta, redescend);
        if count < 3 {
            break;
        }

        // Diagonal equilibration scale `D_i = 1 / sqrt(max(H_ii, 1e-12))`.
        let mut d = [1.0f32; 6];
        for i in 0..6 {
            d[i] = rsqrt_positive_f32(h[i][i].max(1e-12));
        }

        let mut step_accepted = false;
        let mut tiny_step = false;
        for _ in 0..10 {
            let mut h_eq = [[0.0f32; 6]; 6];
            let mut g_eq = [0.0f32; 6];
            for row in 0..6 {
                g_eq[row] = g[row] * d[row];
                for col in 0..row {
                    h_eq[row][col] = h[row][col] * d[row] * d[col];
                }
                h_eq[row][row] = 1.0 + lambda;
            }
            let Some(step_eq) = cholesky_solve_6x6_f32(&h_eq, &g_eq) else {
                lambda = (lambda * 10.0).min(1e7);
                continue;
            };
            let step = [
                step_eq[0] * d[0],
                step_eq[1] * d[1],
                step_eq[2] * d[2],
                step_eq[3] * d[3],
                step_eq[4] * d[4],
                step_eq[5] * d[5],
            ];
            let step_norm = step[0].abs()
                + step[1].abs()
                + step[2].abs()
                + step[3].abs()
                + step[4].abs()
                + step[5].abs();
            if step_norm < 1e-6 {
                tiny_step = true;
                break;
            }

            let cand = Se3F32 {
                rotation: orthonormalize_rot_f32(mat3_mul_f32(
                    so3_exp_f32([step[0], step[1], step[2]]),
                    pose.rotation,
                )),
                translation: [
                    pose.translation[0] + step[3],
                    pose.translation[1] + step[4],
                    pose.translation[2] + step[5],
                ],
            };
            let cand_eval = eval_board_pose_f32(
                tags,
                &cand,
                intr,
                dist,
                huber_delta,
                redescend,
                inlier_thresh2,
            );
            if cand_eval.visible_corners >= cur.visible_corners && cand_eval.cost <= cur.cost {
                let rel_improv = (cur.cost - cand_eval.cost) / cur.cost.max(1e-12);
                *pose = cand;
                cur = cand_eval;
                accepted = accepted.saturating_add(1);
                lambda = (lambda * 0.25).max(1e-6);
                step_accepted = true;
                let near_exact = cur.cost <= 1e-7 * cur.visible_corners as f32;
                if near_exact || (rel_improv < 1e-5 && step_norm < 2e-4) || step_norm < 1e-5 {
                    converged = true;
                }
                break;
            }
            lambda = (lambda * 10.0).min(1e7);
            if lambda >= 1e7 {
                tiny_step = true;
                break;
            }
        }

        if converged || tiny_step {
            converged = true;
            break;
        }
        if !step_accepted {
            if accepted > 0 && lambda >= 1e5 {
                converged = true;
            }
            break;
        }
    }

    converged
}

fn solve_rigid_board_pose_core_f32(
    tags: &[RigidBoardTagObsF32],
    intr: &CameraIntrinsicsF32,
    dist: Option<&CameraDistortionF32>,
    config: &BoardPoseConfigF32,
) -> Option<BoardPoseResultF32> {
    if !intr.fx.is_normal()
        || !intr.fy.is_normal()
        || intr.fx <= 0.0
        || intr.fy <= 0.0
        || !(intr.fx + intr.fy + intr.cx + intr.cy).is_finite()
    {
        return None;
    }
    let inv_fx = 1.0 / intr.fx;
    let inv_fy = 1.0 / intr.fy;
    if !(inv_fx + inv_fy).is_finite() {
        return None;
    }
    if let Some(d) = dist
        && !(d.k1 + d.k2 + d.p1 + d.p2 + d.k3).is_finite()
    {
        return None;
    }

    let mut valid_tags = 0usize;
    for tag in tags {
        if tag_is_valid(tag) {
            valid_tags += 1;
        }
    }
    if valid_tags == 0 {
        return None;
    }

    let huber_delta = if config.huber_delta_px.is_finite() && config.huber_delta_px > 0.0 {
        config.huber_delta_px
    } else {
        0.0
    };
    let inlier_thresh =
        if config.inlier_threshold_px.is_finite() && config.inlier_threshold_px > 0.0 {
            config.inlier_threshold_px
        } else {
            3.0
        };
    let inlier_thresh2 = inlier_thresh * inlier_thresh;
    // Robust seed-scoring delta: bounded redescending Huber so 1–3 gross outlier
    // tags cannot drag seed selection away from the clean majority.
    let score_delta = if huber_delta > 0.0 {
        (huber_delta * 1.5).max(2.0)
    } else {
        3.0
    };

    let mut best_pose: Option<Se3F32> = None;
    let mut best_score = f32::MAX;
    let mut best_visible = 0usize;
    let mut homography_clean = false;

    // 1. Seed A: multi-tag normalized planar homography when >= 2 tags visible.
    if valid_tags >= 2
        && let Some(h_pose) = init_pose_from_homography_f32(tags, intr, inv_fx, inv_fy, dist)
    {
        let st = eval_board_pose_f32(tags, &h_pose, intr, dist, score_delta, true, inlier_thresh2);
        if st.visible_corners >= 4 {
            best_pose = Some(h_pose);
            best_score = st.cost;
            best_visible = st.visible_corners;
            // If every single corner of all >= 2 tags already projects within
            // `inlier_thresh` with sub-2px RMS, the unique multi-tag homography
            // is provably in the global optimum basin with zero outlier tags.
            if st.inlier_corners == valid_tags * 4 && st.all_sse <= 4.0 * st.visible_corners as f32
            {
                homography_clean = true;
            }
        }
    }

    // 2. Seed B: both IPPE branches of spatially strided tags scored under
    //    bounded redescending Huber loss (handles N == 1, grazing angles, and
    //    outlier-corrupted boards where plain DLT homography gets biased).
    if !homography_clean {
        let stride = (valid_tags / MAX_IPPE_SEED_TAGS).max(1);
        let mut valid_idx = 0usize;
        let mut seeds_checked = 0usize;
        for tag in tags {
            if !tag_is_valid(tag) {
                continue;
            }
            let pick = valid_idx.is_multiple_of(stride) && seeds_checked < MAX_IPPE_SEED_TAGS;
            valid_idx += 1;
            if !pick {
                continue;
            }
            seeds_checked += 1;
            let Some(branches) = single_tag_ippe_board_seeds_f32(tag, intr, inv_fx, inv_fy, dist)
            else {
                continue;
            };
            for cand in branches {
                let st =
                    eval_board_pose_f32(tags, &cand, intr, dist, score_delta, true, inlier_thresh2);
                if st.visible_corners > best_visible
                    || (st.visible_corners == best_visible && st.cost < best_score)
                {
                    best_pose = Some(cand);
                    best_score = st.cost;
                    best_visible = st.visible_corners;
                }
            }
        }
    }

    let mut pose = best_pose?;

    // 3. Stage 1: globally convex Huber-weighted damped Levenberg-Marquardt.
    let mut converged = run_board_lm_stage_f32(
        tags,
        &mut pose,
        intr,
        dist,
        config.max_iterations,
        huber_delta,
        false,
        inlier_thresh2,
    );

    // 4. Stage 2: bounded redescending Huber polish when any corner exceeds
    //    `huber_delta`, crushing gross outlier tag influence to near zero.
    if huber_delta > 0.0 && config.max_iterations > 0 {
        let mid = eval_board_pose_f32(tags, &pose, intr, dist, huber_delta, true, inlier_thresh2);
        if mid.all_max_r2 > huber_delta * huber_delta {
            converged = run_board_lm_stage_f32(
                tags,
                &mut pose,
                intr,
                dist,
                4,
                huber_delta,
                true,
                inlier_thresh2,
            ) || converged;
        }
    }

    let final_stats =
        eval_board_pose_f32(tags, &pose, intr, dist, huber_delta, false, inlier_thresh2);
    if final_stats.visible_corners == 0 {
        return None;
    }

    let (rms_px, max_px) = if final_stats.inlier_corners > 0 {
        (
            sqrt_nonneg_f32(final_stats.inlier_sse / final_stats.inlier_corners as f32),
            sqrt_nonneg_f32(final_stats.inlier_max_r2),
        )
    } else {
        (
            sqrt_nonneg_f32(final_stats.all_sse / final_stats.visible_corners as f32),
            sqrt_nonneg_f32(final_stats.all_max_r2),
        )
    };

    let mut q = pose.to_quaternion_xyzw();
    if q[3] < 0.0 {
        q = [-q[0], -q[1], -q[2], -q[3]];
    }

    Some(BoardPoseResultF32 {
        rotation_xyzw: q,
        translation_m: pose.translation,
        reprojection_rms_px: rms_px,
        reprojection_max_px: max_px,
        tags_used: valid_tags,
        inlier_corners: final_stats.inlier_corners,
        converged,
    })
}

/// Estimates the 6-DOF rigid pose (`camera_from_board`) of a coplanar multi-tag
/// board from undistorted 2D pixel corners and pinhole [`CameraIntrinsicsF32`]
/// in pure `f32` with zero heap allocation.
pub fn solve_rigid_board_pose_f32(
    tags: &[RigidBoardTagObsF32],
    intrinsics: &CameraIntrinsicsF32,
    config: &BoardPoseConfigF32,
) -> Option<BoardPoseResultF32> {
    solve_rigid_board_pose_core_f32(tags, intrinsics, None, config)
}

/// Estimates the 6-DOF rigid pose (`camera_from_board`) of a coplanar multi-tag
/// board directly from raw distorted 2D pixel corners using Brown-Conrady
/// [`CameraDistortionF32`] and [`CameraIntrinsicsF32`] in pure `f32` with zero
/// heap allocation.
pub fn solve_rigid_board_pose_distorted_f32(
    tags: &[RigidBoardTagObsF32],
    intrinsics: &CameraIntrinsicsF32,
    distortion: &CameraDistortionF32,
    config: &BoardPoseConfigF32,
) -> Option<BoardPoseResultF32> {
    let has_dist = distortion.k1 != 0.0
        || distortion.k2 != 0.0
        || distortion.p1 != 0.0
        || distortion.p2 != 0.0
        || distortion.k3 != 0.0;
    let dist_opt = has_dist.then_some(distortion);
    solve_rigid_board_pose_core_f32(tags, intrinsics, dist_opt, config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pnp::f32_undistort::distort_point_brown_conrady_f32;

    fn rot_error_deg(r_a: &[[f32; 3]; 3], r_b: &[[f32; 3]; 3]) -> f32 {
        let mut tr = 0.0f32;
        for i in 0..3 {
            for j in 0..3 {
                tr += r_a[i][j] * r_b[i][j];
            }
        }
        let cos_theta = (0.5 * (tr - 1.0)).clamp(-1.0, 1.0);
        cos_theta.acos().to_degrees()
    }

    fn trans_error_mm(a: [f32; 3], b: [f32; 3]) -> f32 {
        let dx = a[0] - b[0];
        let dy = a[1] - b[1];
        let dz = a[2] - b[2];
        (dx * dx + dy * dy + dz * dz).sqrt() * 1000.0
    }

    fn make_board_tags(
        cols: usize,
        rows: usize,
        tag_size_m: f32,
        spacing_m: f32,
        pose: &Se3F32,
        intr: &CameraIntrinsicsF32,
        dist: Option<&CameraDistortionF32>,
        noise_amp_px: f32,
        seed: u32,
    ) -> alloc::vec::Vec<RigidBoardTagObsF32> {
        let pitch = tag_size_m + spacing_m;
        let mut rng = seed.max(1);
        let mut next_noise = || -> f32 {
            if noise_amp_px <= 0.0 {
                return 0.0;
            }
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            let u = ((rng >> 8) as f32) * (1.0 / 16_777_216.0) * 2.0 - 1.0;
            u * noise_amp_px
        };

        let mut out = alloc::vec::Vec::with_capacity(cols * rows);
        for row in 0..rows {
            for col in 0..cols {
                let cx = (col as f32 - 0.5 * (cols - 1) as f32) * pitch;
                let cy = (row as f32 - 0.5 * (rows - 1) as f32) * pitch;
                let template =
                    RigidBoardTagObsF32::from_center_and_size([cx, cy], tag_size_m, [[0.0; 2]; 4]);
                let mut img = [[0.0f32; 2]; 4];
                for i in 0..4 {
                    let p = pose.transform_point([
                        template.object_corners[i][0],
                        template.object_corners[i][1],
                        0.0,
                    ]);
                    let u_pin = intr.fx * (p[0] / p[2]) + intr.cx;
                    let v_pin = intr.fy * (p[1] / p[2]) + intr.cy;
                    let [u, v] = match dist {
                        Some(d) => distort_point_brown_conrady_f32(u_pin, v_pin, intr, d),
                        None => [u_pin, v_pin],
                    };
                    img[i] = [u + next_noise(), v + next_noise()];
                }
                out.push(RigidBoardTagObsF32::from_corners(
                    template.object_corners,
                    img,
                ));
            }
        }
        out
    }

    #[test]
    fn steep_grazing_0_to_70_deg_zero_flips_and_sqrt_n_jitter_reduction_on_25_tag_board() {
        let intr = CameraIntrinsicsF32::new(915.0, 912.0, 640.0, 480.0);
        let dist = CameraDistortionF32::new(-0.25, 0.08, 0.001, -0.001, 0.0);
        let cfg = BoardPoseConfigF32::DEFAULT;

        // 1. Tilt sweep from 0 deg to 70 deg grazing angle on 16-tag (4x4) board
        //    under ±0.5 px corner noise (both undistorted & Brown-Conrady distorted).
        for (idx, tilt_deg) in [0.0f32, 20.0, 45.0, 60.0, 65.0, 70.0]
            .into_iter()
            .enumerate()
        {
            let rad = tilt_deg.to_radians();
            let true_pose = Se3F32 {
                rotation: so3_exp_f32([rad * 0.7, -rad * 0.714, 0.25]),
                translation: [0.04, -0.03, 0.85],
            };
            let tags_pin = make_board_tags(
                4,
                4,
                0.045,
                0.015,
                &true_pose,
                &intr,
                None,
                0.5,
                100 + idx as u32,
            );
            let res_pin =
                solve_rigid_board_pose_f32(&tags_pin, &intr, &cfg).expect("pinhole board pose");
            assert_eq!(res_pin.tags_used, 16);
            assert_eq!(res_pin.inlier_corners, 64);
            assert!(res_pin.converged, "tilt={tilt_deg} deg should converge");
            let r_err = rot_error_deg(&res_pin.rotation_matrix(), &true_pose.rotation);
            let t_err = trans_error_mm(res_pin.translation_m, true_pose.translation);
            assert!(
                r_err < 1.2 && t_err < 4.0 && res_pin.reprojection_rms_px < 0.5,
                "pinhole tilt={tilt_deg} deg: rot_err={r_err:.3} deg, trans_err={t_err:.2} mm, rms={:.3} px",
                res_pin.reprojection_rms_px
            );

            // Also verify direct Brown-Conrady distorted solve at the same steep angles.
            let tags_dist = make_board_tags(
                4,
                4,
                0.045,
                0.015,
                &true_pose,
                &intr,
                Some(&dist),
                0.5,
                200 + idx as u32,
            );
            let res_dist = solve_rigid_board_pose_distorted_f32(&tags_dist, &intr, &dist, &cfg)
                .expect("distorted board pose");
            let r_err_d = rot_error_deg(&res_dist.rotation_matrix(), &true_pose.rotation);
            let t_err_d = trans_error_mm(res_dist.translation_m, true_pose.translation);
            assert!(
                r_err_d < 1.5 && t_err_d < 5.0 && res_dist.reprojection_rms_px < 0.5,
                "distorted tilt={tilt_deg} deg: rot_err={r_err_d:.3} deg, trans_err={t_err_d:.2} mm, rms={:.3} px",
                res_dist.reprojection_rms_px
            );
        }

        // 2. Single-tag vs 25-tag (5x5) jitter comparison across 30 noisy trials
        //    at 45 deg oblique tilt: 25-tag board crushes both rotation and
        //    translation jitter by well over 5x (full board baseline + sqrt(25)).
        let oblique = Se3F32 {
            rotation: so3_exp_f32([0.55, -0.55, 0.15]),
            translation: [0.02, -0.02, 0.90],
        };
        let mut single_rot_sum = 0.0f32;
        let mut single_trans_sum = 0.0f32;
        let mut board25_rot_sum = 0.0f32;
        let mut board25_trans_sum = 0.0f32;
        const TRIALS: u32 = 30;
        for trial in 0..TRIALS {
            let tags25 = make_board_tags(
                5,
                5,
                0.04,
                0.012,
                &oblique,
                &intr,
                None,
                0.5,
                1000 + trial * 17,
            );
            let single = solve_rigid_board_pose_f32(&tags25[12..13], &intr, &cfg)
                .expect("single center tag");
            let multi = solve_rigid_board_pose_f32(&tags25, &intr, &cfg).expect("25-tag board");
            assert_eq!(multi.tags_used, 25);
            assert_eq!(multi.inlier_corners, 100);
            single_rot_sum += rot_error_deg(&single.rotation_matrix(), &oblique.rotation);
            single_trans_sum += trans_error_mm(single.translation_m, oblique.translation);
            board25_rot_sum += rot_error_deg(&multi.rotation_matrix(), &oblique.rotation);
            board25_trans_sum += trans_error_mm(multi.translation_m, oblique.translation);
        }
        let single_rot_avg = single_rot_sum / TRIALS as f32;
        let single_trans_avg = single_trans_sum / TRIALS as f32;
        let board25_rot_avg = board25_rot_sum / TRIALS as f32;
        let board25_trans_avg = board25_trans_sum / TRIALS as f32;
        assert!(
            board25_rot_avg * 5.0 < single_rot_avg && board25_trans_avg * 5.0 < single_trans_avg,
            "expected >=5x tighter jitter on 25-tag board: single=({single_rot_avg:.3} deg, {single_trans_avg:.2} mm) vs 25-tag=({board25_rot_avg:.3} deg, {board25_trans_avg:.2} mm)"
        );
    }

    #[test]
    fn huber_rejects_corrupted_outlier_tag_on_16_and_25_tag_boards_and_handles_edge_cases() {
        let intr = CameraIntrinsicsF32::new(915.0, 912.0, 640.0, 480.0);
        let cfg = BoardPoseConfigF32::DEFAULT;
        let true_pose = Se3F32 {
            rotation: so3_exp_f32([0.65, -0.45, 0.30]),
            translation: [-0.05, 0.04, 0.80],
        };

        // 25-tag board with ±0.5 px jitter + 1 grossly corrupted tag (+28 px, -22 px).
        let mut tags = make_board_tags(5, 5, 0.04, 0.012, &true_pose, &intr, None, 0.5, 4242);
        for c in &mut tags[7].image_corners {
            c[0] += 28.0;
            c[1] -= 22.0;
        }

        let res_huber =
            solve_rigid_board_pose_f32(&tags, &intr, &cfg).expect("huber outlier solve");
        let cfg_l2 = BoardPoseConfigF32 {
            huber_delta_px: 0.0,
            ..cfg
        };
        let res_l2 = solve_rigid_board_pose_f32(&tags, &intr, &cfg_l2).expect("l2 outlier solve");

        let r_err_huber = rot_error_deg(&res_huber.rotation_matrix(), &true_pose.rotation);
        let t_err_huber = trans_error_mm(res_huber.translation_m, true_pose.translation);
        let r_err_l2 = rot_error_deg(&res_l2.rotation_matrix(), &true_pose.rotation);
        let t_err_l2 = trans_error_mm(res_l2.translation_m, true_pose.translation);

        assert_eq!(res_huber.tags_used, 25);
        assert_eq!(res_huber.inlier_corners, 96);
        assert!(
            r_err_huber < 0.35 && t_err_huber < 1.5 && res_huber.reprojection_rms_px < 0.5,
            "Huber should reject corrupted tag: rot={r_err_huber:.3} deg, trans={t_err_huber:.2} mm, rms={:.3} px",
            res_huber.reprojection_rms_px
        );
        assert!(
            r_err_huber < r_err_l2 * 0.25 && t_err_huber < t_err_l2 * 0.25,
            "Huber ({r_err_huber:.3} deg, {t_err_huber:.2} mm) should crush L2 ({r_err_l2:.3} deg, {t_err_l2:.2} mm)"
        );

        // Edge cases: empty tags, bad intrinsics, NaN tag skipped cleanly.
        assert!(solve_rigid_board_pose_f32(&[], &intr, &cfg).is_none());
        assert!(
            solve_rigid_board_pose_f32(
                &tags,
                &CameraIntrinsicsF32::new(0.0, 912.0, 640.0, 480.0),
                &cfg
            )
            .is_none()
        );
        let mut with_nan = tags.clone();
        with_nan[0].image_corners[0][0] = f32::NAN;
        let res_nan = solve_rigid_board_pose_f32(&with_nan, &intr, &cfg).expect("skips NaN tag");
        assert_eq!(res_nan.tags_used, 24);
        assert_eq!(res_nan.inlier_corners, 92);
        assert!(res_nan.rotation_xyzw[3] >= 0.0);
        let inv = res_nan.board_from_camera();
        let round_trip = res_nan.se3().compose(&inv);
        assert!((round_trip.translation[0]).abs() < 1e-4);
        assert!((round_trip.translation[2]).abs() < 1e-4);
    }

    #[test]
    #[ignore = "timing benchmark for solve_rigid_board_pose_f32 on 25-tag board (AVG/P50/P90/P99/MAX)"]
    #[allow(clippy::print_stderr)]
    fn bench_solve_rigid_board_pose_25_tags_f32() {
        let intr = CameraIntrinsicsF32::new(915.0, 912.0, 640.0, 480.0);
        let cfg = BoardPoseConfigF32::DEFAULT;
        let true_pose = Se3F32 {
            rotation: so3_exp_f32([0.80, -0.55, 0.20]), // ~56 deg oblique tilt
            translation: [0.03, -0.02, 0.85],
        };
        let tags_6 = make_board_tags(2, 3, 0.04, 0.012, &true_pose, &intr, None, 0.5, 606);
        let clean_tags = make_board_tags(5, 5, 0.04, 0.012, &true_pose, &intr, None, 0.5, 999);
        let mut outlier_tags = clean_tags.clone();
        for c in &mut outlier_tags[7].image_corners {
            c[0] += 25.0;
            c[1] -= 20.0;
        }
        let tags_30 = make_board_tags(5, 6, 0.04, 0.012, &true_pose, &intr, None, 0.5, 3030);
        let mut tags_30_outlier = tags_30.clone();
        for c in &mut tags_30_outlier[11].image_corners {
            c[0] += 25.0;
            c[1] -= 20.0;
        }

        const RUNS: usize = 200;
        for (label, tags) in [
            (" 6-tag clean (±0.5 px, 56 deg tilt)", &tags_6),
            ("25-tag clean (±0.5 px, 56 deg tilt)", &clean_tags),
            ("25-tag + 1 outlier (+25,-20 px)", &outlier_tags),
            ("30-tag clean (±0.5 px, 56 deg tilt)", &tags_30),
            ("30-tag + 1 outlier (+25,-20 px)", &tags_30_outlier),
        ] {
            let mut samples_us = [0.0f64; RUNS];
            let mut last = None;
            for sample in &mut samples_us {
                let t0 = std::time::Instant::now();
                let res = solve_rigid_board_pose_f32(
                    core::hint::black_box(tags),
                    core::hint::black_box(&intr),
                    core::hint::black_box(&cfg),
                )
                .expect("solve");
                *sample = t0.elapsed().as_secs_f64() * 1e6;
                last = Some(res);
            }
            let res = core::hint::black_box(last.expect("result"));
            let avg = samples_us.iter().sum::<f64>() / RUNS as f64;
            samples_us.sort_by(|a, b| a.total_cmp(b));
            let p50 = samples_us[RUNS / 2];
            let p90 = samples_us[(RUNS * 90) / 100];
            let p99 = samples_us[(RUNS * 99) / 100];
            let max = samples_us[RUNS - 1];
            let r_err = rot_error_deg(&res.rotation_matrix(), &true_pose.rotation);
            let t_err = trans_error_mm(res.translation_m, true_pose.translation);
            eprintln!(
                "solve_rigid_board_pose_f32 [{label}] | rot_err={r_err:.3} deg, trans_err={t_err:.2} mm, rms={:.3} px, inliers={}/{} | AVG={avg:.2} us | P50={p50:.2} us | P90={p90:.2} us | P99={p99:.2} us | MAX={max:.2} us",
                res.reprojection_rms_px,
                res.inlier_corners,
                tags.len() * 4
            );
        }
    }
}
