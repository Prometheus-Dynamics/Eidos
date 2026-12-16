//! Pure-`f32`, zero-allocation, `#![no_std]` on-device multi-view planar
//! camera intrinsics and radial distortion (`fx, fy, cx, cy, k1, k2`) solver
//! for hardware-FPU 32-bit MCUs (`riscv32imafc`, `xtensa`, `thumbv7em-eabihf`).
//!
//! Implements the complete Zhang planar calibration pipeline without `std`,
//! heap allocation, `f64`, or `libm` trig/exp/sqrt calls:
//! 1. Hartley-normalized DLT planar homographies (`H_v`) per view using a
//!    zero-trig pure-`f32` symmetric `9x9` Jacobi eigensolver.
//! 2. Closed-form Zhang intrinsic constraints on image-normalized homographies
//!    (`[-1, +1]` conditioning so `V^T V` stays well-conditioned in `f32`), with
//!    automatic centered square-pixel fallback when fewer views or strong
//!    distortion are present.
//! 3. Per-view `(R_v, t_v)` extrinsic extraction + `SO(3)` projection and quick
//!    per-view extrinsic polish.
//! 4. Joint Schur-complement block Levenberg-Marquardt bundle adjustment over
//!    `(fx, fy, cx, cy, k1, k2)` and all view poses `(R_v, t_v)` with diagonal
//!    equilibration (`O(M)` time and fixed stack memory independent of point
//!    count, zero heap allocations).
//!
//! Contains zero `unsafe`, zero heap allocation, zero `f64`, zero `u64`
//! division, and zero `libm` trig/exp/sqrt calls.

use super::f32_multitag::{
    huber_irls_weight_f32, mat3_mul_f32, orthonormalize_rot_f32, so3_exp_f32,
};
use super::f32_square::{CameraCalibrationF32, rsqrt_positive_f32, sqrt_nonneg_f32};
use super::f32_undistort::{CameraDistortionF32, PinholeIntrinsicsF32};

/// Maximum number of planar board views processed on the stack with zero heap
/// allocation.
pub const MAX_CALIB_VIEWS_F32: usize = 24;

/// One 2D-3D planar correspondence on a flat calibration target (`Z = 0`):
/// `object_xy` is `(X, Y)` in the board plane (in meters or any consistent
/// length unit — camera intrinsics are scale-invariant) and `image_uv` is the
/// detected sub-pixel corner `(u, v)` in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanarPointObsF32 {
    pub object_xy: [f32; 2],
    pub image_uv: [f32; 2],
}

impl PlanarPointObsF32 {
    /// Creates a planar correspondence from board `(X, Y)` and pixel `(u, v)`.
    #[inline]
    pub const fn new(object_xy: [f32; 2], image_uv: [f32; 2]) -> Self {
        Self {
            object_xy,
            image_uv,
        }
    }
}

/// One captured view of a planar calibration target (zero heap, borrows the
/// caller's stack/static slice of correspondences).
#[derive(Clone, Copy, Debug)]
pub struct BoardViewF32<'a> {
    pub points: &'a [PlanarPointObsF32],
}

impl<'a> BoardViewF32<'a> {
    /// Wraps a borrowed slice of planar correspondences for one target view.
    #[inline]
    pub const fn new(points: &'a [PlanarPointObsF32]) -> Self {
        Self { points }
    }
}

/// Configuration for [`calibrate_planar_intrinsics_f32`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CalibSolveConfigF32 {
    /// Image width in pixels.
    pub image_width: u32,
    /// Image height in pixels.
    pub image_height: u32,
    /// Lock `fx == fy` (recommended for square-pixel CMOS sensors and small
    /// view counts; default: `false`).
    pub square_pixels: bool,
    /// Fix principal point `(cx, cy)` at `(image_width * 0.5, image_height * 0.5)`
    /// (default: `false`).
    pub fix_principal_point: bool,
    /// Solve radial distortion `(k1, k2)` jointly with `(fx, fy, cx, cy)`
    /// (default: `true`; when `false`, returns `k1 = 0.0, k2 = 0.0`).
    pub estimate_distortion: bool,
    /// Maximum Schur-complement Levenberg-Marquardt iterations (default: `30`).
    pub max_iterations: u32,
    /// Huber robust loss threshold in pixels applied on a short final IRLS
    /// pass when outliers are present (`0.0` disables Huber weighting;
    /// default: `4.0`).
    pub huber_delta_px: f32,
}

impl CalibSolveConfigF32 {
    /// Default full 6-parameter `(fx, fy, cx, cy, k1, k2)` planar solver for an
    /// `image_width × image_height` sensor.
    pub const fn new(image_width: u32, image_height: u32) -> Self {
        Self {
            image_width,
            image_height,
            square_pixels: false,
            fix_principal_point: false,
            estimate_distortion: true,
            max_iterations: 30,
            huber_delta_px: 4.0,
        }
    }
}

/// Result of [`calibrate_planar_intrinsics_f32`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CalibSolveResultF32 {
    pub fx: f32,
    pub fy: f32,
    pub cx: f32,
    pub cy: f32,
    pub k1: f32,
    pub k2: f32,
    pub reprojection_rms_px: f32,
    pub reprojection_max_px: f32,
    pub views_used: usize,
    pub converged: bool,
}

impl CalibSolveResultF32 {
    /// Returns the solved pinhole intrinsics struct.
    #[inline]
    pub const fn intrinsics(&self) -> PinholeIntrinsicsF32 {
        PinholeIntrinsicsF32 {
            fx: self.fx,
            fy: self.fy,
            cx: self.cx,
            cy: self.cy,
        }
    }

    /// Returns the solved radial Brown-Conrady distortion struct (`p1 = p2 = k3 = 0`).
    #[inline]
    pub const fn distortion(&self) -> CameraDistortionF32 {
        CameraDistortionF32 {
            k1: self.k1,
            k2: self.k2,
            p1: 0.0,
            p2: 0.0,
            k3: 0.0,
        }
    }

    /// Returns a [`CameraCalibrationF32`] ready for [`super::f32_square::PreparedCameraF32`].
    #[inline]
    pub const fn camera_calibration_f32(&self) -> CameraCalibrationF32 {
        let mut cal = CameraCalibrationF32::pinhole(self.fx, self.fy, self.cx, self.cy);
        cal.k1 = self.k1;
        cal.k2 = self.k2;
        cal
    }
}

#[derive(Clone, Copy)]
struct ViewPoseF32 {
    rotation: [[f32; 3]; 3],
    translation: [f32; 3],
}

impl Default for ViewPoseF32 {
    fn default() -> Self {
        Self {
            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            translation: [0.0, 0.0, 1.0],
        }
    }
}

#[derive(Clone, Copy)]
struct IntrinsicsParamsF32 {
    fx: f32,
    fy: f32,
    cx: f32,
    cy: f32,
    k1: f32,
    k2: f32,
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

/// Computes the unit eigenvector corresponding to the smallest eigenvalue of a
/// symmetric `N×N` positive-semidefinite matrix `a` using zero-trig cyclic
/// Jacobi rotations (`N <= 9`). Returns `(eigenvector, smallest_eval, second_smallest_eval)`.
pub(super) fn smallest_eigenvector_sym_f32<const N: usize>(
    mut a: [[f32; N]; N],
) -> Option<([f32; N], f32, f32)> {
    let mut v = [[0.0f32; N]; N];
    for (i, row) in v.iter_mut().enumerate() {
        row[i] = 1.0;
    }

    // Scale matrix to O(1) so off-diagonal thresholds are scale-invariant.
    let mut max_abs = 0.0f32;
    for row in &a {
        for &val in row {
            if !val.is_finite() {
                return None;
            }
            let av = val.abs();
            if av > max_abs {
                max_abs = av;
            }
        }
    }
    if max_abs <= 1e-20 {
        return None;
    }
    let inv_scale = 1.0 / max_abs;
    for row in &mut a {
        for val in row.iter_mut() {
            *val *= inv_scale;
        }
    }

    const MAX_SWEEPS: usize = 10;
    for _ in 0..MAX_SWEEPS {
        let mut max_off = 0.0f32;
        for p in 0..N {
            for q in (p + 1)..N {
                let apq = a[p][q];
                let av = apq.abs();
                if av > max_off {
                    max_off = av;
                }
                if av <= 1e-8 {
                    continue;
                }
                let app = a[p][p];
                let aqq = a[q][q];
                let tau = (aqq - app) / (2.0 * apq);
                let t = if tau >= 0.0 {
                    1.0 / (tau + sqrt_nonneg_f32(1.0 + tau * tau))
                } else {
                    -1.0 / (-tau + sqrt_nonneg_f32(1.0 + tau * tau))
                };
                let c = rsqrt_positive_f32(1.0 + t * t);
                let s = t * c;

                a[p][p] = app - t * apq;
                a[q][q] = aqq + t * apq;
                a[p][q] = 0.0;
                a[q][p] = 0.0;

                for k in 0..N {
                    if k != p && k != q {
                        let akp = a[k][p];
                        let akq = a[k][q];
                        let np = c * akp - s * akq;
                        let nq = s * akp + c * akq;
                        a[k][p] = np;
                        a[p][k] = np;
                        a[k][q] = nq;
                        a[q][k] = nq;
                    }
                    let vkp = v[k][p];
                    let vkq = v[k][q];
                    v[k][p] = c * vkp - s * vkq;
                    v[k][q] = s * vkp + c * vkq;
                }
            }
        }
        if max_off <= 1e-7 {
            break;
        }
    }

    let mut min_idx = 0usize;
    let mut min_eval = a[0][0];
    let mut second_eval = f32::MAX;
    for (i, row) in a.iter().enumerate() {
        let ev = row[i];
        if i == 0 {
            continue;
        }
        if ev < min_eval {
            second_eval = min_eval;
            min_eval = ev;
            min_idx = i;
        } else if ev < second_eval {
            second_eval = ev;
        }
    }

    let mut vec = [0.0f32; N];
    let mut norm2 = 0.0f32;
    for i in 0..N {
        vec[i] = v[i][min_idx];
        norm2 += vec[i] * vec[i];
    }
    if !norm2.is_finite() || norm2 <= 1e-12 {
        return None;
    }
    let inv_n = rsqrt_positive_f32(norm2);
    for x in &mut vec {
        *x *= inv_n;
    }
    Some((vec, min_eval * max_abs, second_eval * max_abs))
}

/// Estimates a planar homography `H` (`image ~ H * [X, Y, 1]^T`) for one view
/// using Hartley isotropic normalization + normalized DLT (`9x9` Jacobi SVD).
fn estimate_planar_homography_dlt_f32(points: &[PlanarPointObsF32]) -> Option<[[f32; 3]; 3]> {
    if points.len() < 4 {
        return None;
    }
    let n = points.len() as f32;
    let (mut ox_mean, mut oy_mean, mut ux_mean, mut uy_mean) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for pt in points {
        if !pt.object_xy[0].is_finite()
            || !pt.object_xy[1].is_finite()
            || !pt.image_uv[0].is_finite()
            || !pt.image_uv[1].is_finite()
        {
            return None;
        }
        ox_mean += pt.object_xy[0];
        oy_mean += pt.object_xy[1];
        ux_mean += pt.image_uv[0];
        uy_mean += pt.image_uv[1];
    }
    let inv_n = 1.0 / n;
    ox_mean *= inv_n;
    oy_mean *= inv_n;
    ux_mean *= inv_n;
    uy_mean *= inv_n;

    let (mut obj_dist, mut img_dist) = (0.0f32, 0.0f32);
    for pt in points {
        let dx = pt.object_xy[0] - ox_mean;
        let dy = pt.object_xy[1] - oy_mean;
        obj_dist += sqrt_nonneg_f32(dx * dx + dy * dy);
        let du = pt.image_uv[0] - ux_mean;
        let dv = pt.image_uv[1] - uy_mean;
        img_dist += sqrt_nonneg_f32(du * du + dv * dv);
    }
    obj_dist *= inv_n;
    img_dist *= inv_n;
    if !obj_dist.is_finite() || !img_dist.is_finite() || obj_dist <= 1e-6 || img_dist <= 1.0 {
        return None;
    }

    const SQRT2: f32 = core::f32::consts::SQRT_2;
    let s_obj = SQRT2 / obj_dist;
    let s_img = SQRT2 / img_dist;

    let mut ata = [[0.0f32; 9]; 9];
    for pt in points {
        let x = (pt.object_xy[0] - ox_mean) * s_obj;
        let y = (pt.object_xy[1] - oy_mean) * s_obj;
        let u = (pt.image_uv[0] - ux_mean) * s_img;
        let v = (pt.image_uv[1] - uy_mean) * s_img;

        let r1 = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, -u];
        let r2 = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, -v];
        for i in 0..9 {
            for j in i..9 {
                ata[i][j] += r1[i] * r1[j] + r2[i] * r2[j];
            }
        }
    }
    for i in 0..9 {
        for j in 0..i {
            ata[i][j] = ata[j][i];
        }
    }

    let (h_vec, _min_ev, second_ev) = smallest_eigenvector_sym_f32::<9>(ata)?;
    if !second_ev.is_finite() || second_ev <= 1e-6 {
        return None;
    }

    let h_norm = [
        [h_vec[0], h_vec[1], h_vec[2]],
        [h_vec[3], h_vec[4], h_vec[5]],
        [h_vec[6], h_vec[7], h_vec[8]],
    ];

    // Denormalize: `H = T_img^-1 * H_norm * T_obj`.
    let t_obj = [
        [s_obj, 0.0, -s_obj * ox_mean],
        [0.0, s_obj, -s_obj * oy_mean],
        [0.0, 0.0, 1.0],
    ];
    let inv_s_img = 1.0 / s_img;
    let t_img_inv = [
        [inv_s_img, 0.0, ux_mean],
        [0.0, inv_s_img, uy_mean],
        [0.0, 0.0, 1.0],
    ];
    let mut h = mat3_mul_f32(t_img_inv, mat3_mul_f32(h_norm, t_obj));

    // Normalize so `||H||_F == 1` (or `h[2][2] == 1` if well away from 0).
    let scale = if h[2][2].abs() > 1e-6 {
        1.0 / h[2][2]
    } else {
        let mut f2 = 0.0f32;
        for row in &h {
            for &val in row {
                f2 += val * val;
            }
        }
        if f2 <= 1e-12 {
            return None;
        }
        rsqrt_positive_f32(f2)
    };
    for row in &mut h {
        for val in row.iter_mut() {
            *val *= scale;
        }
    }
    Some(h)
}

/// Solves closed-form Zhang intrinsic constraints on image-normalized
/// homographies (`u_s = (u - cx0) / S`, `v_s = (v - cy0) / S`) so all entries
/// of `B = K_s^{-T} K_s^{-1}` stay O(1) in `f32`.
fn solve_zhang_initial_intrinsics_f32(
    homographies: &[[[f32; 3]; 3]],
    config: &CalibSolveConfigF32,
) -> IntrinsicsParamsF32 {
    let w = config.image_width as f32;
    let h = config.image_height as f32;
    let cx0 = 0.5 * w;
    let cy0 = 0.5 * h;
    let s = 0.5 * w.max(h);
    let inv_s = 1.0 / s.max(1.0);
    let n_mat = [
        [inv_s, 0.0, -cx0 * inv_s],
        [0.0, inv_s, -cy0 * inv_s],
        [0.0, 0.0, 1.0],
    ];

    let f_min = 0.20 * w.max(h);
    let f_max = 5.0 * w.max(h);
    let default_f = 0.90 * w.max(h);

    // Helper: 2-parameter centered square-pixel Zhang estimate (`B = diag(a, a, c)`).
    let estimate_centered_square = || -> Option<f32> {
        let mut ata = [[0.0f32; 2]; 2];
        for h_raw in homographies {
            let hs = mat3_mul_f32(n_mat, *h_raw);
            let h1 = [hs[0][0], hs[1][0], hs[2][0]];
            let h2 = [hs[0][1], hs[1][1], hs[2][1]];
            let r1 = [h1[0] * h2[0] + h1[1] * h2[1], h1[2] * h2[2]];
            let r2 = [
                h1[0] * h1[0] + h1[1] * h1[1] - h2[0] * h2[0] - h2[1] * h2[1],
                h1[2] * h1[2] - h2[2] * h2[2],
            ];
            for r in [r1, r2] {
                ata[0][0] += r[0] * r[0];
                ata[0][1] += r[0] * r[1];
                ata[1][1] += r[1] * r[1];
            }
        }
        ata[1][0] = ata[0][1];
        let (b, _, _) = smallest_eigenvector_sym_f32::<2>(ata)?;
        let (a_val, c_val) = if b[0] < 0.0 {
            (-b[0], -b[1])
        } else {
            (b[0], b[1])
        };
        if a_val <= 1e-6 || c_val <= 1e-6 {
            return None;
        }
        let f = s * sqrt_nonneg_f32(c_val / a_val);
        if f.is_finite() && f >= f_min && f <= f_max {
            Some(f)
        } else {
            None
        }
    };

    // 5-parameter zero-skew Zhang estimate (`b = [B11, B22, B13, B23, B33]`)
    // when unconstrained and >= 3 views are present.
    if !config.fix_principal_point && !config.square_pixels && homographies.len() >= 3 {
        let mut ata = [[0.0f32; 5]; 5];
        for h_raw in homographies {
            let hs = mat3_mul_f32(n_mat, *h_raw);
            let h1 = [hs[0][0], hs[1][0], hs[2][0]];
            let h2 = [hs[0][1], hs[1][1], hs[2][1]];
            let vij = |a: [f32; 3], b: [f32; 3]| -> [f32; 5] {
                [
                    a[0] * b[0],
                    a[1] * b[1],
                    a[0] * b[2] + a[2] * b[0],
                    a[1] * b[2] + a[2] * b[1],
                    a[2] * b[2],
                ]
            };
            let v12 = vij(h1, h2);
            let v11 = vij(h1, h1);
            let v22 = vij(h2, h2);
            let vdiff = [
                v11[0] - v22[0],
                v11[1] - v22[1],
                v11[2] - v22[2],
                v11[3] - v22[3],
                v11[4] - v22[4],
            ];
            for r in [v12, vdiff] {
                for i in 0..5 {
                    for j in i..5 {
                        ata[i][j] += r[i] * r[j];
                    }
                }
            }
        }
        for i in 0..5 {
            for j in 0..i {
                ata[i][j] = ata[j][i];
            }
        }
        if let Some((mut b, _, _)) = smallest_eigenvector_sym_f32::<5>(ata) {
            if b[0] < 0.0 {
                for x in &mut b {
                    *x = -*x;
                }
            }
            let (b11, b22, b13, b23, b33) = (b[0], b[1], b[2], b[3], b[4]);
            if b11 > 1e-6 && b22 > 1e-6 {
                let prod = b11 * b22;
                let (inv_b11, inv_b22) = if prod.is_finite() && prod > 1e-24 && prod < 1e24 {
                    let inv_prod = 1.0 / prod;
                    (b22 * inv_prod, b11 * inv_prod)
                } else {
                    (1.0 / b11, 1.0 / b22)
                };
                let cx_s = -b13 * inv_b11;
                let cy_s = -b23 * inv_b22;
                let lambda = b33 - (b13 * b13) * inv_b11 - (b23 * b23) * inv_b22;
                if lambda > 1e-6 {
                    let fx = s * sqrt_nonneg_f32(lambda * inv_b11);
                    let fy = s * sqrt_nonneg_f32(lambda * inv_b22);
                    let cx = cx0 + s * cx_s;
                    let cy = cy0 + s * cy_s;
                    let aspect_ok = fx > 0.0 && fy > 0.0 && 0.5 * fy <= fx && fx <= 2.0 * fy;
                    if fx.is_finite()
                        && fy.is_finite()
                        && cx.is_finite()
                        && cy.is_finite()
                        && fx >= f_min
                        && fx <= f_max
                        && fy >= f_min
                        && fy <= f_max
                        && aspect_ok
                        && cx >= 0.15 * w
                        && cx <= 0.85 * w
                        && cy >= 0.15 * h
                        && cy <= 0.85 * h
                    {
                        return IntrinsicsParamsF32 {
                            fx,
                            fy,
                            cx,
                            cy,
                            k1: 0.0,
                            k2: 0.0,
                        };
                    }
                }
            }
        }
    }

    let f_init = estimate_centered_square().unwrap_or(default_f);
    IntrinsicsParamsF32 {
        fx: f_init,
        fy: f_init,
        cx: cx0,
        cy: cy0,
        k1: 0.0,
        k2: 0.0,
    }
}

/// Extracts initial `(R, t)` from homography `H` and pinhole intrinsics `K`,
/// projecting `R` onto `SO(3)` and enforcing `+Z` chirality.
fn decompose_homography_extrinsics_f32(
    h: &[[f32; 3]; 3],
    intr: &IntrinsicsParamsF32,
) -> Option<ViewPoseF32> {
    let inv_fx = 1.0 / intr.fx;
    let inv_fy = 1.0 / intr.fy;
    let k_inv_col = |c: usize| -> [f32; 3] {
        let h2 = h[2][c];
        [
            (h[0][c] - intr.cx * h2) * inv_fx,
            (h[1][c] - intr.cy * h2) * inv_fy,
            h2,
        ]
    };
    let kh1 = k_inv_col(0);
    let kh2 = k_inv_col(1);
    let kh3 = k_inv_col(2);

    let n1 = sqrt_nonneg_f32(dot3_f32(kh1, kh1));
    let n2 = sqrt_nonneg_f32(dot3_f32(kh2, kh2));
    let mean_n = 0.5 * (n1 + n2);
    if !mean_n.is_finite() || mean_n <= 1e-8 {
        return None;
    }
    let mut lambda = 1.0 / mean_n;
    if lambda * kh3[2] < 0.0 {
        lambda = -lambda;
    }
    let t = [lambda * kh3[0], lambda * kh3[1], lambda * kh3[2]];
    if !t[2].is_finite() || t[2] <= 1e-4 {
        return None;
    }
    let r1 = [lambda * kh1[0], lambda * kh1[1], lambda * kh1[2]];
    let r2 = [lambda * kh2[0], lambda * kh2[1], lambda * kh2[2]];
    let r3 = cross3_f32(r1, r2);
    let raw_r = [
        [r1[0], r2[0], r3[0]],
        [r1[1], r2[1], r3[1]],
        [r1[2], r2[2], r3[2]],
    ];
    let rotation = orthonormalize_rot_f32(raw_r);
    Some(ViewPoseF32 {
        rotation,
        translation: t,
    })
}

/// Solves a `6×6` linear system `A * x = b` with partial pivoting in pure `f32`
/// (handles multiple right-hand sides `M` columns simultaneously for Schur
/// complement elimination `V_v * [Y_v | z_v] = [W_v^T | g_v]`).
fn solve_6x6_multi_rhs_f32<const M: usize>(
    mut a: [[f32; 6]; 6],
    mut b: [[f32; M]; 6],
) -> Option<[[f32; M]; 6]> {
    let mut inv_diag = [0.0f32; 6];
    for col in 0..6 {
        let mut pivot_row = col;
        let mut pivot_abs = a[col][col].abs();
        for (r, row) in a.iter().enumerate().skip(col + 1) {
            let av = row[col].abs();
            if av > pivot_abs {
                pivot_abs = av;
                pivot_row = r;
            }
        }
        if !pivot_abs.is_finite() || pivot_abs <= 1e-12 {
            return None;
        }
        if pivot_row != col {
            a.swap(col, pivot_row);
            b.swap(col, pivot_row);
        }
        let inv_piv = 1.0 / a[col][col];
        inv_diag[col] = inv_piv;
        for r in (col + 1)..6 {
            let factor = a[r][col] * inv_piv;
            if factor == 0.0 {
                continue;
            }
            a[r][col] = 0.0;
            for c in (col + 1)..6 {
                a[r][c] -= factor * a[col][c];
            }
            for k in 0..M {
                b[r][k] -= factor * b[col][k];
            }
        }
    }
    let mut x = [[0.0f32; M]; 6];
    for r in (0..6).rev() {
        let inv_d = inv_diag[r];
        for k in 0..M {
            let mut sum = b[r][k];
            for c in (r + 1)..6 {
                sum -= a[r][c] * x[c][k];
            }
            let val = sum * inv_d;
            if !val.is_finite() {
                return None;
            }
            x[r][k] = val;
        }
    }
    Some(x)
}

struct PointJacobiansF32 {
    res: [f32; 2],
    j_intr: [[f32; 6]; 2],
    j_ext: [[f32; 6]; 2],
}

/// Evaluates projection `(u_pred, v_pred)` and both analytic Jacobians
/// `(j_intr, j_ext)` given pre-rotated `p_rot`, camera coordinates `(xc, yc)`,
/// and precomputed `inv_z = 1 / zc`.
#[inline]
fn project_and_jacobians_with_inv_z_f32(
    pt: &PlanarPointObsF32,
    p_rot: [f32; 3],
    xc: f32,
    yc: f32,
    inv_z: f32,
    intr: &IntrinsicsParamsF32,
) -> PointJacobiansF32 {
    let xn = xc * inv_z;
    let yn = yc * inv_z;
    let r2 = xn * xn + yn * yn;
    let r4 = r2 * r2;
    let rad = 1.0 + intr.k1 * r2 + intr.k2 * r4;
    let xd = xn * rad;
    let yd = yn * rad;

    let ru = intr.fx * xd + intr.cx - pt.image_uv[0];
    let rv = intr.fy * yd + intr.cy - pt.image_uv[1];

    // Intrinsic Jacobian wrt `[fx, fy, cx, cy, k1, k2]`.
    let j_intr = [
        [xd, 0.0, 1.0, 0.0, intr.fx * xn * r2, intr.fx * xn * r4],
        [0.0, yd, 0.0, 1.0, intr.fy * yn * r2, intr.fy * yn * r4],
    ];

    // Extrinsic Jacobian wrt `[wx, wy, wz, tx, ty, tz]` where
    // `P_c' = exp([w]_x) P_rot + t + dt`.
    let drad_dr2 = intr.k1 + 2.0 * intr.k2 * r2;
    let dxd_dxn = rad + 2.0 * xn * xn * drad_dr2;
    let dxd_dyn = 2.0 * xn * yn * drad_dr2;
    let dyd_dyn = rad + 2.0 * yn * yn * drad_dr2;

    let pu_x = intr.fx * dxd_dxn;
    let pu_y = intr.fx * dxd_dyn;
    let pv_x = intr.fy * dxd_dyn;
    let pv_y = intr.fy * dyd_dyn;

    let du_dpc = [pu_x * inv_z, pu_y * inv_z, -(pu_x * xn + pu_y * yn) * inv_z];
    let dv_dpc = [pv_x * inv_z, pv_y * inv_z, -(pv_x * xn + pv_y * yn) * inv_z];
    let du_dw = cross3_f32(p_rot, du_dpc);
    let dv_dw = cross3_f32(p_rot, dv_dpc);

    let j_ext = [
        [
            du_dw[0], du_dw[1], du_dw[2], du_dpc[0], du_dpc[1], du_dpc[2],
        ],
        [
            dv_dw[0], dv_dw[1], dv_dw[2], dv_dpc[0], dv_dpc[1], dv_dpc[2],
        ],
    ];

    PointJacobiansF32 {
        res: [ru, rv],
        j_intr,
        j_ext,
    }
}

/// Evaluates total weighted cost, raw L2 squared error, max pixel residual,
/// and total point count across all views, batching `1 / z` 4 points at a time
/// via Montgomery inversion (single padded loop — zero remainder bloat).
fn evaluate_cost_f32(
    views: &[BoardViewF32<'_>],
    poses: &[ViewPoseF32],
    intr: &IntrinsicsParamsF32,
    huber_delta: f32,
) -> Option<(f32, f32, f32, usize)> {
    let delta2 = huber_delta * huber_delta;
    let use_huber = huber_delta > 0.0;
    let mut weighted_cost = 0.0f32;
    let mut l2_sum = 0.0f32;
    let mut max_r2 = 0.0f32;
    let mut total_pts = 0usize;

    for (view, pose) in views.iter().zip(poses.iter()) {
        let r = &pose.rotation;
        let t = &pose.translation;
        for chunk in view.points.chunks(4) {
            let n = chunk.len();
            let mut xs = [0.0f32; 4];
            let mut ys = [0.0f32; 4];
            let mut zs = [1.0f32; 4];
            for i in 0..n {
                let ox = chunk[i].object_xy[0];
                let oy = chunk[i].object_xy[1];
                xs[i] = r[0][0] * ox + r[0][1] * oy + t[0];
                ys[i] = r[1][0] * ox + r[1][1] * oy + t[1];
                let zc = r[2][0] * ox + r[2][1] * oy + t[2];
                if !zc.is_finite() || zc <= 1e-4 {
                    return None;
                }
                zs[i] = zc;
            }
            let inv_z = super::f32_square::inv_z4_f32(zs)?;
            for i in 0..n {
                let xn = xs[i] * inv_z[i];
                let yn = ys[i] * inv_z[i];
                let r2 = xn * xn + yn * yn;
                let rad = 1.0 + intr.k1 * r2 + intr.k2 * r2 * r2;
                let ru = intr.fx * (xn * rad) + intr.cx - chunk[i].image_uv[0];
                let rv = intr.fy * (yn * rad) + intr.cy - chunk[i].image_uv[1];
                let err2 = ru * ru + rv * rv;
                if !err2.is_finite() {
                    return None;
                }
                l2_sum += err2;
                if err2 > max_r2 {
                    max_r2 = err2;
                }
                weighted_cost += if use_huber {
                    super::f32_multitag::huber_loss_f32(err2, huber_delta, delta2, false)
                } else {
                    0.5 * err2
                };
                total_pts += 1;
            }
        }
    }
    Some((weighted_cost, l2_sum, max_r2, total_pts))
}

/// Runs a short extrinsic-only LM polish per view so initial homography poses
/// sit cleanly in the reprojection basin before joint bundle adjustment.
fn polish_view_extrinsic_f32(
    view: &BoardViewF32<'_>,
    pose: &mut ViewPoseF32,
    intr: &IntrinsicsParamsF32,
) {
    let mut lambda = 1e-2f32;
    let Some((mut cur_cost, _, _, _)) = evaluate_cost_f32(&[*view], &[*pose], intr, 0.0) else {
        return;
    };
    for _ in 0..4 {
        let mut h = [[0.0f32; 6]; 6];
        let mut g = [[0.0f32; 1]; 6];
        let r = &pose.rotation;
        let t = &pose.translation;
        for chunk in view.points.chunks(4) {
            let n = chunk.len();
            let mut p_rots = [[0.0f32; 3]; 4];
            let mut xs = [0.0f32; 4];
            let mut ys = [0.0f32; 4];
            let mut zs = [1.0f32; 4];
            for i in 0..n {
                let ox = chunk[i].object_xy[0];
                let oy = chunk[i].object_xy[1];
                let pr = [
                    r[0][0] * ox + r[0][1] * oy,
                    r[1][0] * ox + r[1][1] * oy,
                    r[2][0] * ox + r[2][1] * oy,
                ];
                let zc = pr[2] + t[2];
                if !zc.is_finite() || zc <= 1e-4 {
                    return;
                }
                p_rots[i] = pr;
                xs[i] = pr[0] + t[0];
                ys[i] = pr[1] + t[1];
                zs[i] = zc;
            }
            let Some(inv_z) = super::f32_square::inv_z4_f32(zs) else {
                return;
            };
            for i in 0..n {
                let PointJacobiansF32 {
                    res, j_ext: j_e, ..
                } = project_and_jacobians_with_inv_z_f32(
                    &chunk[i], p_rots[i], xs[i], ys[i], inv_z[i], intr,
                );
                for k in 0..2 {
                    for row in 0..6 {
                        g[row][0] -= j_e[k][row] * res[k];
                        for col in row..6 {
                            h[row][col] += j_e[k][row] * j_e[k][col];
                        }
                    }
                }
            }
        }
        for i in 0..6 {
            for j in 0..i {
                h[i][j] = h[j][i];
            }
            h[i][i] = h[i][i] * (1.0 + lambda) + 1e-6 * lambda;
        }
        let Some(step) = solve_6x6_multi_rhs_f32(h, g) else {
            lambda *= 4.0;
            continue;
        };
        let dw = [step[0][0], step[1][0], step[2][0]];
        let dt = [step[3][0], step[4][0], step[5][0]];
        let cand = ViewPoseF32 {
            rotation: orthonormalize_rot_f32(mat3_mul_f32(so3_exp_f32(dw), pose.rotation)),
            translation: [
                pose.translation[0] + dt[0],
                pose.translation[1] + dt[1],
                pose.translation[2] + dt[2],
            ],
        };
        if let Some((new_cost, _, _, _)) = evaluate_cost_f32(&[*view], &[cand], intr, 0.0)
            && new_cost < cur_cost
        {
            *pose = cand;
            let improved = cur_cost - new_cost;
            let stop = improved < 1e-5 * cur_cost.max(1e-12);
            cur_cost = new_cost;
            lambda = (lambda * 0.3).max(1e-5);
            if stop {
                break;
            }
        } else {
            lambda = (lambda * 4.0).min(1e4);
        }
    }
}

/// Runs joint Schur-complement block Levenberg-Marquardt over `(fx, fy, cx, cy,
/// k1, k2)` and all view poses `poses[..n_views]`.
fn run_schur_lm_f32(
    views: &[BoardViewF32<'_>],
    poses: &mut [ViewPoseF32],
    intr: &mut IntrinsicsParamsF32,
    config: &CalibSolveConfigF32,
    max_iters: u32,
    huber_delta: f32,
) -> bool {
    let n_views = views.len();
    let delta2 = huber_delta * huber_delta;
    let use_huber = huber_delta > 0.0;
    let Some((mut cur_cost, _, _, _)) = evaluate_cost_f32(views, poses, intr, huber_delta) else {
        return false;
    };

    let w_img = config.image_width as f32;
    let h_img = config.image_height as f32;
    let f_min = 0.15 * w_img.max(h_img);
    let f_max = 6.0 * w_img.max(h_img);

    // Active intrinsic parameter mask:
    // idx 0: fx (or shared f if square_pixels)
    // idx 1: fy (inactive if square_pixels)
    // idx 2: cx (inactive if fix_principal_point)
    // idx 3: cy (inactive if fix_principal_point)
    // idx 4: k1 (inactive if !estimate_distortion)
    // idx 5: k2 (inactive if !estimate_distortion)
    let active = [
        true,
        !config.square_pixels,
        !config.fix_principal_point,
        !config.fix_principal_point,
        config.estimate_distortion,
        config.estimate_distortion,
    ];

    let mut lambda = 1e-2f32;
    let mut converged = false;
    let mut accepted_iters = 0u32;

    // Fixed stack workspace for per-view Schur back-substitution (`24 * 168 B = 4 KiB`).
    let mut y_blocks = [[[0.0f32; 6]; 6]; MAX_CALIB_VIEWS_F32];
    let mut z_vecs = [[0.0f32; 6]; MAX_CALIB_VIEWS_F32];
    let mut cand_poses = [ViewPoseF32::default(); MAX_CALIB_VIEWS_F32];

    let max_attempts = max_iters.saturating_mul(2).max(max_iters);
    for _ in 0..max_attempts {
        if accepted_iters >= max_iters {
            break;
        }
        let mut u_total = [[0.0f32; 6]; 6];
        let mut s_mat = [[0.0f32; 6]; 6];
        let mut s_rhs = [0.0f32; 6];
        let mut ok_views = true;

        for v in 0..n_views {
            let mut u_v = [[0.0f32; 6]; 6];
            let mut w_v = [[0.0f32; 6]; 6];
            let mut v_v = [[0.0f32; 6]; 6];
            let mut ga_v = [0.0f32; 6];
            let mut ge_v = [0.0f32; 6];

            let r = &poses[v].rotation;
            let t = &poses[v].translation;
            for chunk in views[v].points.chunks(4) {
                let n = chunk.len();
                let mut p_rots = [[0.0f32; 3]; 4];
                let mut xs = [0.0f32; 4];
                let mut ys = [0.0f32; 4];
                let mut zs = [1.0f32; 4];
                for i in 0..n {
                    let ox = chunk[i].object_xy[0];
                    let oy = chunk[i].object_xy[1];
                    let pr = [
                        r[0][0] * ox + r[0][1] * oy,
                        r[1][0] * ox + r[1][1] * oy,
                        r[2][0] * ox + r[2][1] * oy,
                    ];
                    let zc = pr[2] + t[2];
                    if !zc.is_finite() || zc <= 1e-4 {
                        ok_views = false;
                        break;
                    }
                    p_rots[i] = pr;
                    xs[i] = pr[0] + t[0];
                    ys[i] = pr[1] + t[1];
                    zs[i] = zc;
                }
                if !ok_views {
                    break;
                }
                let Some(inv_z) = super::f32_square::inv_z4_f32(zs) else {
                    ok_views = false;
                    break;
                };
                for i in 0..n {
                    let PointJacobiansF32 {
                        res,
                        j_intr: mut j_a,
                        j_ext: j_e,
                    } = project_and_jacobians_with_inv_z_f32(
                        &chunk[i], p_rots[i], xs[i], ys[i], inv_z[i], intr,
                    );
                    if config.square_pixels {
                        j_a[1][0] = j_a[1][1];
                        j_a[1][1] = 0.0;
                    }
                    let weight = if use_huber {
                        let err2 = res[0] * res[0] + res[1] * res[1];
                        huber_irls_weight_f32(err2, huber_delta, delta2, false)
                    } else {
                        1.0
                    };
                    for k in 0..2 {
                        let wr = weight * res[k];
                        for row in 0..6 {
                            let wja = weight * j_a[k][row];
                            ga_v[row] -= j_a[k][row] * wr;
                            ge_v[row] -= j_e[k][row] * wr;
                            for col in row..6 {
                                u_v[row][col] += wja * j_a[k][col];
                                v_v[row][col] += weight * j_e[k][row] * j_e[k][col];
                            }
                            for col in 0..6 {
                                w_v[row][col] += wja * j_e[k][col];
                            }
                        }
                    }
                }
            }
            if !ok_views {
                break;
            }
            for i in 0..6 {
                for j in 0..i {
                    u_v[i][j] = u_v[j][i];
                    v_v[i][j] = v_v[j][i];
                }
            }

            // Diagonal equilibration + Marquardt damping on `V_v` (`6×6`).
            let mut d_v = [1.0f32; 6];
            for i in 0..6 {
                let diag = v_v[i][i].max(1e-12);
                d_v[i] = rsqrt_positive_f32(diag);
            }
            let mut v_norm = [[0.0f32; 6]; 6];
            let mut rhs_v = [[0.0f32; 7]; 6];
            for i in 0..6 {
                for j in 0..6 {
                    v_norm[i][j] = v_v[i][j] * d_v[i] * d_v[j];
                }
                v_norm[i][i] = 1.0 + lambda;
                for c in 0..6 {
                    rhs_v[i][c] = w_v[c][i] * d_v[i];
                }
                rhs_v[i][6] = ge_v[i] * d_v[i];
            }

            let Some(sol_v) = solve_6x6_multi_rhs_f32::<7>(v_norm, rhs_v) else {
                ok_views = false;
                break;
            };
            // Unscale `Y_v = V_v^{-1} W_v^T` and `z_v = V_v^{-1} g_{e,v}`.
            for i in 0..6 {
                for c in 0..6 {
                    y_blocks[v][i][c] = sol_v[i][c] * d_v[i];
                }
                z_vecs[v][i] = sol_v[i][6] * d_v[i];
            }

            // Accumulate into Schur complement `S += U_v - W_v * Y_v`, `b += g_a - W_v * z_v`.
            for i in 0..6 {
                let mut wz = 0.0f32;
                for k in 0..6 {
                    wz += w_v[i][k] * z_vecs[v][k];
                }
                s_rhs[i] += ga_v[i] - wz;
                for j in 0..6 {
                    u_total[i][j] += u_v[i][j];
                    let mut wy = 0.0f32;
                    for k in 0..6 {
                        wy += w_v[i][k] * y_blocks[v][k][j];
                    }
                    s_mat[i][j] += u_v[i][j] - wy;
                }
            }
        }

        if !ok_views {
            lambda = (lambda * 4.0).min(1e6);
            continue;
        }

        // Apply Marquardt damping to the intrinsic Hessian block `U` before
        // forming the equilibrated Schur complement:
        // `S = (U + lambda * diag(U)) - sum_v W_v (V_v + lambda * diag(V_v))^{-1} W_v^T`.
        for i in 0..6 {
            s_mat[i][i] += lambda * u_total[i][i].max(1e-12);
        }

        // Symmetrize, mask inactive parameters, and diagonally equilibrate `S`.
        let mut d_s = [1.0f32; 6];
        for i in 0..6 {
            for j in (i + 1)..6 {
                let avg = 0.5 * (s_mat[i][j] + s_mat[j][i]);
                s_mat[i][j] = avg;
                s_mat[j][i] = avg;
            }
        }
        for i in 0..6 {
            if active[i] {
                let diag = s_mat[i][i].max(1e-12);
                d_s[i] = rsqrt_positive_f32(diag);
            } else {
                d_s[i] = 0.0;
                s_rhs[i] = 0.0;
            }
        }
        let mut s_norm = [[0.0f32; 6]; 6];
        let mut b_norm = [[0.0f32; 1]; 6];
        for i in 0..6 {
            if !active[i] {
                s_norm[i][i] = 1.0;
                b_norm[i][0] = 0.0;
                continue;
            }
            for j in 0..6 {
                if active[j] {
                    s_norm[i][j] = s_mat[i][j] * d_s[i] * d_s[j];
                }
            }
            s_norm[i][i] = 1.0 + 1e-6;
            b_norm[i][0] = s_rhs[i] * d_s[i];
        }

        let Some(da_norm) = solve_6x6_multi_rhs_f32::<1>(s_norm, b_norm) else {
            lambda = (lambda * 4.0).min(1e6);
            continue;
        };

        let mut da = [0.0f32; 6];
        for i in 0..6 {
            da[i] = if active[i] {
                da_norm[i][0] * d_s[i]
            } else {
                0.0
            };
        }

        let cand_fx = intr.fx + da[0];
        let cand_fy = if config.square_pixels {
            cand_fx
        } else {
            intr.fy + da[1]
        };
        let cand_cx = intr.cx + da[2];
        let cand_cy = intr.cy + da[3];
        let cand_k1 = (intr.k1 + da[4]).clamp(-2.0, 2.0);
        let cand_k2 = (intr.k2 + da[5]).clamp(-2.0, 2.0);

        if !cand_fx.is_finite()
            || !cand_fy.is_finite()
            || cand_fx < f_min
            || cand_fx > f_max
            || cand_fy < f_min
            || cand_fy > f_max
            || !cand_cx.is_finite()
            || !cand_cy.is_finite()
            || cand_cx < -0.5 * w_img
            || cand_cx > 1.5 * w_img
            || cand_cy < -0.5 * h_img
            || cand_cy > 1.5 * h_img
        {
            lambda = (lambda * 4.0).min(1e6);
            continue;
        }

        let cand_intr = IntrinsicsParamsF32 {
            fx: cand_fx,
            fy: cand_fy,
            cx: cand_cx,
            cy: cand_cy,
            k1: cand_k1,
            k2: cand_k2,
        };

        // Back-substitute per-view pose increments `de_v = z_v - Y_v * da`.
        let mut max_step_norm = da[0].abs() / intr.fx.max(1.0)
            + da[1].abs() / intr.fy.max(1.0)
            + da[4].abs()
            + da[5].abs();
        for v in 0..n_views {
            let mut de = [0.0f32; 6];
            for i in 0..6 {
                let mut ya = 0.0f32;
                for c in 0..6 {
                    ya += y_blocks[v][i][c] * da[c];
                }
                de[i] = z_vecs[v][i] - ya;
            }
            let dw = [de[0], de[1], de[2]];
            let dt = [de[3], de[4], de[5]];
            max_step_norm = max_step_norm.max(
                dw[0].abs() + dw[1].abs() + dw[2].abs() + dt[0].abs() + dt[1].abs() + dt[2].abs(),
            );
            cand_poses[v] = ViewPoseF32 {
                rotation: orthonormalize_rot_f32(mat3_mul_f32(so3_exp_f32(dw), poses[v].rotation)),
                translation: [
                    poses[v].translation[0] + dt[0],
                    poses[v].translation[1] + dt[1],
                    poses[v].translation[2] + dt[2],
                ],
            };
        }

        if let Some((new_cost, _, _, total_pts)) =
            evaluate_cost_f32(views, &cand_poses[..n_views], &cand_intr, huber_delta)
            && new_cost <= cur_cost
        {
            let rel_improv = (cur_cost - new_cost) / cur_cost.max(1e-12);
            *intr = cand_intr;
            poses.copy_from_slice(&cand_poses[..n_views]);
            cur_cost = new_cost;
            accepted_iters += 1;
            lambda = (lambda * 0.3).max(1e-6);
            let near_exact = cur_cost <= 1e-6 * total_pts.max(1) as f32;
            if near_exact || (rel_improv < 1e-5 && max_step_norm < 5e-4) || max_step_norm < 1e-5 {
                converged = true;
                break;
            }
        } else {
            if accepted_iters > 0 && max_step_norm < 1e-5 {
                converged = true;
                break;
            }
            lambda = (lambda * 4.0).min(1e6);
            if lambda >= 1e6 {
                if accepted_iters > 0 {
                    converged = true;
                }
                break;
            }
        }
    }

    converged
}

/// Estimates pinhole intrinsics `(fx, fy, cx, cy)` and radial Brown-Conrady
/// distortion `(k1, k2)` from `views` (2..=[`MAX_CALIB_VIEWS_F32`] captured
/// planar calibration target views) in pure `f32` with zero heap allocation.
///
/// Returns `None` if fewer than 2 valid non-degenerate views are supplied or if
/// `image_width`/`image_height` is zero.
pub fn calibrate_planar_intrinsics_f32(
    views: &[BoardViewF32<'_>],
    config: &CalibSolveConfigF32,
) -> Option<CalibSolveResultF32> {
    if config.image_width == 0 || config.image_height == 0 || views.len() < 2 {
        return None;
    }

    // 1. Estimate normalized DLT homography for each non-degenerate view.
    let mut valid_views = [BoardViewF32 { points: &[] }; MAX_CALIB_VIEWS_F32];
    let mut homographies = [[[0.0f32; 3]; 3]; MAX_CALIB_VIEWS_F32];
    let mut n_valid = 0usize;
    for &view in views {
        if n_valid >= MAX_CALIB_VIEWS_F32 {
            break;
        }
        if let Some(h) = estimate_planar_homography_dlt_f32(view.points) {
            valid_views[n_valid] = view;
            homographies[n_valid] = h;
            n_valid += 1;
        }
    }
    if n_valid < 2 {
        return None;
    }

    // 2. Closed-form Zhang initial intrinsics on image-normalized homographies.
    let mut intr = solve_zhang_initial_intrinsics_f32(&homographies[..n_valid], config);

    // 3. Extract initial per-view extrinsics `(R_v, t_v)` + quick extrinsic polish.
    let mut poses = [ViewPoseF32::default(); MAX_CALIB_VIEWS_F32];
    let mut kept = 0usize;
    for i in 0..n_valid {
        if let Some(mut pose) = decompose_homography_extrinsics_f32(&homographies[i], &intr) {
            polish_view_extrinsic_f32(&valid_views[i], &mut pose, &intr);
            valid_views[kept] = valid_views[i];
            poses[kept] = pose;
            kept += 1;
        }
    }
    if kept < 2 {
        return None;
    }

    // 4. Joint Schur-complement Levenberg-Marquardt over intrinsics + all poses.
    let max_iters = config.max_iterations.max(1);
    let mut converged = run_schur_lm_f32(
        &valid_views[..kept],
        &mut poses[..kept],
        &mut intr,
        config,
        max_iters,
        0.0,
    );

    // Optional Huber IRLS refinement pass when configured and residuals exceed delta.
    if config.huber_delta_px.is_finite()
        && config.huber_delta_px > 0.0
        && let Some((_, _, max_r2, _)) =
            evaluate_cost_f32(&valid_views[..kept], &poses[..kept], &intr, 0.0)
        && max_r2 > config.huber_delta_px * config.huber_delta_px
    {
        converged = run_schur_lm_f32(
            &valid_views[..kept],
            &mut poses[..kept],
            &mut intr,
            config,
            8,
            config.huber_delta_px,
        ) || converged;
    }

    let (_, l2_sum, max_r2, total_pts) =
        evaluate_cost_f32(&valid_views[..kept], &poses[..kept], &intr, 0.0)?;
    if total_pts == 0 {
        return None;
    }
    let rms = sqrt_nonneg_f32(l2_sum / total_pts as f32);
    let max_px = sqrt_nonneg_f32(max_r2);

    Some(CalibSolveResultF32 {
        fx: intr.fx,
        fy: intr.fy,
        cx: intr.cx,
        cy: intr.cy,
        k1: intr.k1,
        k2: intr.k2,
        reprojection_rms_px: rms,
        reprojection_max_px: max_px,
        views_used: kept,
        converged,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pnp::f32_undistort::distort_point_brown_conrady_f32;

    fn make_synthetic_views(
        intr_true: PinholeIntrinsicsF32,
        dist_true: CameraDistortionF32,
        noise_amp_px: f32,
    ) -> alloc::vec::Vec<alloc::vec::Vec<PlanarPointObsF32>> {
        // 5×4 planar board grid (20 corners, 0.06 m pitch, centered at origin).
        let mut board_pts = alloc::vec::Vec::with_capacity(20);
        for iy in 0..4 {
            for ix in 0..5 {
                board_pts.push([(ix as f32 - 2.0) * 0.06, (iy as f32 - 1.5) * 0.06]);
            }
        }
        // 10 diverse 3D board views covering pitch, yaw, roll, depth, and image corners.
        let deg = core::f32::consts::PI / 180.0;
        let view_poses: [([f32; 3], [f32; 3]); 10] = [
            ([24.0 * deg, -18.0 * deg, 8.0 * deg], [-0.08, -0.05, 0.55]),
            ([-22.0 * deg, 20.0 * deg, -12.0 * deg], [0.09, 0.06, 0.58]),
            ([28.0 * deg, 16.0 * deg, 22.0 * deg], [-0.10, 0.08, 0.62]),
            ([-26.0 * deg, -22.0 * deg, -18.0 * deg], [0.11, -0.07, 0.60]),
            ([12.0 * deg, 30.0 * deg, 40.0 * deg], [-0.04, 0.09, 0.52]),
            ([-14.0 * deg, -28.0 * deg, -35.0 * deg], [0.06, -0.09, 0.54]),
            ([32.0 * deg, -8.0 * deg, 15.0 * deg], [0.12, 0.04, 0.68]),
            ([-30.0 * deg, 10.0 * deg, -25.0 * deg], [-0.12, -0.04, 0.65]),
            ([18.0 * deg, 24.0 * deg, -50.0 * deg], [0.02, 0.02, 0.50]),
            ([-16.0 * deg, -20.0 * deg, 55.0 * deg], [-0.03, -0.02, 0.72]),
        ];

        let mut rng = 0x1234_5678u32;
        let mut next_noise = || -> f32 {
            if noise_amp_px <= 0.0 {
                return 0.0;
            }
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            let u = ((rng >> 8) as f32) * (1.0 / 16_777_216.0) * 2.0 - 1.0;
            u * noise_amp_px
        };

        let mut all_views = alloc::vec::Vec::with_capacity(view_poses.len());
        for &(omega, t) in &view_poses {
            let r = so3_exp_f32(omega);
            let mut pts = alloc::vec::Vec::with_capacity(board_pts.len());
            for &[ox, oy] in &board_pts {
                let xc = r[0][0] * ox + r[0][1] * oy + t[0];
                let yc = r[1][0] * ox + r[1][1] * oy + t[1];
                let zc = r[2][0] * ox + r[2][1] * oy + t[2];
                let u_pin = intr_true.fx * (xc / zc) + intr_true.cx;
                let v_pin = intr_true.fy * (yc / zc) + intr_true.cy;
                let [ud, vd] =
                    distort_point_brown_conrady_f32(u_pin, v_pin, &intr_true, &dist_true);
                pts.push(PlanarPointObsF32 {
                    object_xy: [ox, oy],
                    image_uv: [ud + next_noise(), vd + next_noise()],
                });
            }
            all_views.push(pts);
        }
        all_views
    }

    #[test]
    fn clean_and_noisy_brown_conrady_lens_calibration_under_0_5_percent_focal_and_0_5_px_rms() {
        let intr_true = PinholeIntrinsicsF32::new(915.0, 912.0, 648.0, 471.0);
        let dist_true = CameraDistortionF32::new(-0.25, 0.08, 0.0, 0.0, 0.0);
        let cfg = CalibSolveConfigF32::new(1280, 960);

        // 1. Clean wide-angle Brown-Conrady capture: recovers exact parameters.
        let clean_data = make_synthetic_views(intr_true, dist_true, 0.0);
        let clean_views: alloc::vec::Vec<BoardViewF32<'_>> = clean_data
            .iter()
            .map(|pts| BoardViewF32 { points: pts })
            .collect();
        let res_clean =
            calibrate_planar_intrinsics_f32(&clean_views, &cfg).expect("clean solve succeeds");
        assert_eq!(res_clean.views_used, 10);
        assert!(res_clean.converged, "clean solve should converge");
        assert!(
            res_clean.reprojection_rms_px < 0.02,
            "clean RMS={} px",
            res_clean.reprojection_rms_px
        );
        assert!(((res_clean.fx - intr_true.fx) / intr_true.fx).abs() < 0.001);
        assert!(((res_clean.fy - intr_true.fy) / intr_true.fy).abs() < 0.001);
        assert!((res_clean.cx - intr_true.cx).abs() < 0.5);
        assert!((res_clean.cy - intr_true.cy).abs() < 0.5);
        assert!((res_clean.k1 - dist_true.k1).abs() < 0.005);
        assert!((res_clean.k2 - dist_true.k2).abs() < 0.01);

        // 2. Noisy ±0.5 px corner jitter capture: recovers < 0.5% focal & < 0.5 px RMS!
        let noisy_data = make_synthetic_views(intr_true, dist_true, 0.5);
        let noisy_views: alloc::vec::Vec<BoardViewF32<'_>> = noisy_data
            .iter()
            .map(|pts| BoardViewF32 { points: pts })
            .collect();
        let res_noisy =
            calibrate_planar_intrinsics_f32(&noisy_views, &cfg).expect("noisy solve succeeds");
        assert_eq!(res_noisy.views_used, 10);
        let fx_rel = ((res_noisy.fx - intr_true.fx) / intr_true.fx).abs();
        let fy_rel = ((res_noisy.fy - intr_true.fy) / intr_true.fy).abs();
        assert!(
            fx_rel < 0.005 && fy_rel < 0.005,
            "noisy focal rel err ({:.3}%, {:.3}%) >= 0.5% (got fx={}, fy={})",
            fx_rel * 100.0,
            fy_rel * 100.0,
            res_noisy.fx,
            res_noisy.fy
        );
        assert!(
            res_noisy.reprojection_rms_px < 0.5,
            "noisy RMS={} px >= 0.5",
            res_noisy.reprojection_rms_px
        );
        assert!(
            (res_noisy.k1 - dist_true.k1).abs() < 0.02,
            "noisy k1={} vs {}",
            res_noisy.k1,
            dist_true.k1
        );
        assert!(
            (res_noisy.k2 - dist_true.k2).abs() < 0.05,
            "noisy k2={} vs {}",
            res_noisy.k2,
            dist_true.k2
        );

        // 3. Constrained mode (square_pixels + fix_principal_point) locks fx == fy & (cx, cy).
        let cfg_sq = CalibSolveConfigF32 {
            square_pixels: true,
            fix_principal_point: true,
            ..cfg
        };
        let res_sq =
            calibrate_planar_intrinsics_f32(&noisy_views, &cfg_sq).expect("square solve succeeds");
        assert_eq!(res_sq.fx, res_sq.fy);
        assert_eq!(res_sq.cx, 640.0);
        assert_eq!(res_sq.cy, 480.0);
        assert!(res_sq.reprojection_rms_px < 1.5);

        // 4. Degenerate / insufficient views return None cleanly.
        assert!(calibrate_planar_intrinsics_f32(&clean_views[..1], &cfg).is_none());
        assert!(
            calibrate_planar_intrinsics_f32(&clean_views, &CalibSolveConfigF32::new(0, 960))
                .is_none()
        );
    }

    #[test]
    fn strong_wide_angle_distortion_huber_outliers_and_edge_cases() {
        // 1. Strong wide-angle barrel lens (k1 = -0.35, k2 = 0.12) with ±0.5 px noise.
        let intr_wide = PinholeIntrinsicsF32::new(680.0, 685.0, 625.0, 492.0);
        let dist_wide = CameraDistortionF32::new(-0.35, 0.12, 0.0, 0.0, 0.0);
        let cfg = CalibSolveConfigF32::new(1280, 960);
        let wide_data = make_synthetic_views(intr_wide, dist_wide, 0.5);
        let wide_views: alloc::vec::Vec<BoardViewF32<'_>> =
            wide_data.iter().map(|pts| BoardViewF32::new(pts)).collect();
        let res_wide =
            calibrate_planar_intrinsics_f32(&wide_views, &cfg).expect("wide solve succeeds");
        assert!(res_wide.converged, "wide lens should converge");
        let fx_err = ((res_wide.fx - intr_wide.fx) / intr_wide.fx).abs();
        let fy_err = ((res_wide.fy - intr_wide.fy) / intr_wide.fy).abs();
        assert!(
            fx_err < 0.005 && fy_err < 0.005,
            "wide focal err ({:.3}%, {:.3}%) >= 0.5%",
            fx_err * 100.0,
            fy_err * 100.0
        );
        assert!(
            res_wide.reprojection_rms_px < 0.5,
            "wide RMS={} px",
            res_wide.reprojection_rms_px
        );
        assert!((res_wide.k1 - dist_wide.k1).abs() < 0.02);
        assert!((res_wide.k2 - dist_wide.k2).abs() < 0.04);

        // 2. Outlier resilience: corrupt 3 corners by ±15 px; Huber IRLS recovers < 0.5% focal.
        let mut outlier_data = wide_data.clone();
        outlier_data[1][3].image_uv[0] += 15.0;
        outlier_data[4][12].image_uv[1] -= 14.0;
        outlier_data[7][18].image_uv[0] -= 16.0;
        let outlier_views: alloc::vec::Vec<BoardViewF32<'_>> = outlier_data
            .iter()
            .map(|pts| BoardViewF32::new(pts))
            .collect();
        let cfg_huber = CalibSolveConfigF32 {
            huber_delta_px: 2.0,
            ..cfg
        };
        let res_out = calibrate_planar_intrinsics_f32(&outlier_views, &cfg_huber)
            .expect("huber solve succeeds");
        let fx_out_err = ((res_out.fx - intr_wide.fx) / intr_wide.fx).abs();
        let fy_out_err = ((res_out.fy - intr_wide.fy) / intr_wide.fy).abs();
        assert!(
            fx_out_err < 0.005 && fy_out_err < 0.005,
            "outlier focal err ({:.3}%, {:.3}%) >= 0.5% (got fx={}, fy={})",
            fx_out_err * 100.0,
            fy_out_err * 100.0,
            res_out.fx,
            res_out.fy
        );
        assert!((res_out.k1 - dist_wide.k1).abs() < 0.02);

        // 3. Pinhole-only mode keeps k1 == 0, k2 == 0 and recovers clean undistorted lens.
        let intr_pin = PinholeIntrinsicsF32::new(915.0, 912.0, 648.0, 471.0);
        let dist_zero = CameraDistortionF32::ZERO;
        let pin_data = make_synthetic_views(intr_pin, dist_zero, 0.25);
        let pin_views: alloc::vec::Vec<BoardViewF32<'_>> =
            pin_data.iter().map(|pts| BoardViewF32::new(pts)).collect();
        let cfg_pin = CalibSolveConfigF32 {
            estimate_distortion: false,
            ..cfg
        };
        let res_pin =
            calibrate_planar_intrinsics_f32(&pin_views, &cfg_pin).expect("pinhole solve succeeds");
        assert_eq!(res_pin.k1, 0.0);
        assert_eq!(res_pin.k2, 0.0);
        assert!(res_pin.reprojection_rms_px < 0.3);
        assert!(((res_pin.fx - intr_pin.fx) / intr_pin.fx).abs() < 0.005);

        // 4. NaN / collinear views are skipped gracefully without panicking.
        let bad_nan = [
            PlanarPointObsF32::new([0.0, 0.0], [f32::NAN, 100.0]),
            PlanarPointObsF32::new([0.1, 0.0], [200.0, 100.0]),
            PlanarPointObsF32::new([0.1, 0.1], [200.0, 200.0]),
            PlanarPointObsF32::new([0.0, 0.1], [100.0, 200.0]),
        ];
        let bad_collinear = [
            PlanarPointObsF32::new([0.0, 0.0], [100.0, 100.0]),
            PlanarPointObsF32::new([0.1, 0.0], [150.0, 100.0]),
            PlanarPointObsF32::new([0.2, 0.0], [200.0, 100.0]),
            PlanarPointObsF32::new([0.3, 0.0], [250.0, 100.0]),
        ];
        let mut mixed_views = alloc::vec::Vec::new();
        mixed_views.push(BoardViewF32::new(&bad_nan));
        mixed_views.push(BoardViewF32::new(&bad_collinear));
        mixed_views.extend_from_slice(&pin_views[..4]);
        let res_mixed = calibrate_planar_intrinsics_f32(&mixed_views, &cfg_pin)
            .expect("mixed valid+invalid views succeed");
        assert_eq!(res_mixed.views_used, 4);
        assert!(res_mixed.reprojection_rms_px < 0.35);

        // 5. Convenience conversions match solved parameters.
        let cal_f32 = res_wide.camera_calibration_f32();
        assert_eq!(cal_f32.fx, res_wide.fx);
        assert_eq!(cal_f32.k1, res_wide.k1);
        assert_eq!(cal_f32.k2, res_wide.k2);
        assert_eq!(res_wide.intrinsics().cx, res_wide.cx);
        assert_eq!(res_wide.distortion().k2, res_wide.k2);
    }

    #[test]
    #[ignore = "timing benchmark for calibrate_planar_intrinsics_f32 (10 views x 20 pts, AVG/P50/P90/P99/MAX)"]
    #[allow(clippy::print_stderr)]
    fn bench_calibrate_planar_intrinsics_f32() {
        let intr_true = PinholeIntrinsicsF32::new(915.0, 912.0, 648.0, 471.0);
        let dist_true = CameraDistortionF32::new(-0.25, 0.08, 0.0, 0.0, 0.0);
        let cfg = CalibSolveConfigF32::new(1280, 960);
        let data = make_synthetic_views(intr_true, dist_true, 0.5);
        let views: alloc::vec::Vec<BoardViewF32<'_>> =
            data.iter().map(|pts| BoardViewF32::new(pts)).collect();

        const RUNS: usize = 60;
        let mut samples_us = [0.0f64; RUNS];
        let mut last = None;
        for sample in &mut samples_us {
            let t0 = std::time::Instant::now();
            let res = calibrate_planar_intrinsics_f32(
                core::hint::black_box(&views),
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
        let fx_err_pct = ((res.fx - intr_true.fx) / intr_true.fx).abs() * 100.0;
        let fy_err_pct = ((res.fy - intr_true.fy) / intr_true.fy).abs() * 100.0;
        eprintln!(
            "calibrate_planar_intrinsics_f32 (10 views x 20 pts, ±0.5px noise, k1=-0.25, k2=0.08)\n  solved: fx={:.2} ({:.3}% err), fy={:.2} ({:.3}% err), cx={:.2}, cy={:.2}, k1={:.4}, k2={:.4}, rms={:.4} px, max={:.4} px, conv={}\n  timing: AVG={avg:.1} us | P50={p50:.1} us | P90={p90:.1} us | P99={p99:.1} us | MAX={max:.1} us",
            res.fx,
            fx_err_pct,
            res.fy,
            fy_err_pct,
            res.cx,
            res.cy,
            res.k1,
            res.k2,
            res.reprojection_rms_px,
            res.reprojection_max_px,
            res.converged
        );
    }
}
