//! Pure-`f32`, zero-allocation, `#![no_std]` on-chip pinhole focal-length
//! estimation and lens-mismatch sanity checking from detected planar squares
//! for hardware-FPU 32-bit MCUs (`riscv32imafc`, `xtensa`, `thumbv7em-eabihf`).
//!
//! Uses Zhang's planar-square orthogonality and equal-norm constraints on the
//! absolute conic `omega = K^{-T} K^{-1}` with fixed principal point `(cx, cy)`
//! and `fx = fy = f`:
//! - `h1^T omega h2 = 0` -> `(2 * h20 * h21) * g^2 = -2 * (h00*h01 + h10*h11)`
//! - `h1^T omega h1 = h2^T omega h2` -> `(h20^2 - h21^2) * g^2 = (h01^2 + h11^2) - (h00^2 + h10^2)`
//!
//! Combining both equations with the exact rotation-invariant identity
//! `(2 * h20 * h21)^2 + (h20^2 - h21^2)^2 = (h20^2 + h21^2)^2` gives a
//! singularity-free closed-form `f^2` estimate for every oblique square at any
//! yaw, pitch, or in-plane roll angle, plus a free perpendicular squareness
//! consistency check, followed by MAD-trimmed robust consensus.
//!
//! Contains zero heap allocations, zero `unsafe`, zero `f64`, zero `u64`
//! division, and zero `libm` trig/exp/sqrt calls.

use super::f32_square::{homography_unit_square_f32, sqrt_nonneg_f32};
use super::f32_undistort::{CameraDistortionF32, PinholeIntrinsicsF32, undistort_quad_corners_f32};

/// Maximum per-quad focal samples accumulated on the stack for one-shot
/// estimation ([`estimate_pinhole_focal_from_squares_f32`]).
pub const MAX_FOCAL_SAMPLES_F32: usize = 64;

/// Minimum scale-invariant perspective obliquity ratio `p / m` required to
/// accept a square as sufficiently tilted for focal-length observability.
const MIN_OBLIQUITY_RATIO_F32: f32 = 0.04;

/// Maximum perpendicular residual ratio `|r_perp| / g^2` allowed by the
/// squareness consistency check before rejecting a distorted/corrupted quad.
const MAX_SQUARENESS_RESIDUAL_RATIO_F32: f32 = 0.75;

/// Result of zero-allocation pure-`f32` pinhole focal-length estimation from
/// detected planar squares ([`estimate_pinhole_focal_from_squares_f32`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocalEstimateF32 {
    /// Perspective-weighted MAD-trimmed pinhole focal length in pixels
    /// (`fx = fy`).
    pub focal_px: f32,
    /// Unweighted median of valid per-square focal-length estimates in pixels.
    pub median_focal_px: f32,
    /// Relative MAD spread (`MAD / median_focal_px`) across valid squares;
    /// smaller values indicate tighter cross-tag / cross-view agreement.
    pub relative_spread: f32,
    /// Number of sufficiently oblique squares that produced a valid positive
    /// `f^2` estimate.
    pub valid_quads: u16,
    /// Number of inlier squares retained after robust MAD trimming.
    pub inlier_quads: u16,
    /// `true` when `inlier_quads >= 2` and `relative_spread <= 0.20` (reliable
    /// enough for on-chip focal self-calibration or lens-mismatch alerts).
    pub confident: bool,
}

/// Result of checking a configured camera focal length against detected planar
/// squares ([`check_pinhole_focal_sanity_f32`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocalSanityCheckF32 {
    /// Underlying focal-length consensus estimate.
    pub estimate: FocalEstimateF32,
    /// Caller's currently configured pinhole focal length in pixels.
    pub configured_focal_px: f32,
    /// Ratio `estimate.focal_px / configured_focal_px`.
    pub ratio: f32,
    /// `true` when `estimate.confident` and
    /// `|estimate.focal_px - configured_focal_px| / configured_focal_px > max_relative_error`.
    pub mismatch_detected: bool,
}

/// One valid per-square focal-length sample `(focal_px, weight)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct FocalSampleF32 {
    focal_px: f32,
    weight: f32,
}

/// Extracts a single closed-form pinhole focal-length sample `(focal_px, weight)`
/// from one detected square's 4 image corners `(TL, TR, BR, BL)` given known
/// principal point `(cx, cy)`.
///
/// Returns `None` for fronto-parallel (insufficiently oblique), degenerate, or
/// strongly non-square / corrupted quads.
#[inline]
fn focal_sample_from_square_f32(
    corners: &[[f32; 2]; 4],
    cx: f32,
    cy: f32,
) -> Option<FocalSampleF32> {
    if !(cx.is_finite() && cy.is_finite()) {
        return None;
    }
    let scale = cx.abs().max(cy.abs()).max(1.0);
    let inv_scale = 1.0 / scale;

    let mut norm = [[0.0f32; 2]; 4];
    for i in 0..4 {
        let u = corners[i][0];
        let v = corners[i][1];
        if !(u.is_finite() && v.is_finite()) {
            return None;
        }
        norm[i] = [(u - cx) * inv_scale, (v - cy) * inv_scale];
    }

    let h = homography_unit_square_f32(&norm)?;
    let (h00, h01) = (h[0][0], h[0][1]);
    let (h10, h11) = (h[1][0], h[1][1]);
    let (h20, h21) = (h[2][0], h[2][1]);

    // Scale-invariant obliquity check: `p = sqrt(h20^2 + h21^2)` is the
    // perspective foreshortening; `m = sqrt(0.5*(||h1_xy||^2 + ||h2_xy||^2))`.
    let p2 = h20 * h20 + h21 * h21;
    let m2 = 0.5 * (h00 * h00 + h10 * h10 + h01 * h01 + h11 * h11);
    if !p2.is_finite()
        || !m2.is_finite()
        || p2 < 1e-6
        || m2 < 1e-8
        || p2 < (MIN_OBLIQUITY_RATIO_F32 * MIN_OBLIQUITY_RATIO_F32) * m2
    {
        return None;
    }

    // Exact rotation-invariant unit direction `(a1_u, a2_u)` with
    // `a1_u^2 + a2_u^2 == 1.0` identically (no `p2^2` underflow in `f32`).
    let inv_p2 = 1.0 / p2;
    let a1_u = (2.0 * h20 * h21) * inv_p2;
    let a2_u = (h20 * h20 - h21 * h21) * inv_p2;
    let b1_u = (-2.0 * (h00 * h01 + h10 * h11)) * inv_p2;
    let b2_u = ((h01 * h01 + h11 * h11) - (h00 * h00 + h10 * h10)) * inv_p2;

    let g2 = a1_u * b1_u + a2_u * b2_u;
    if !g2.is_finite() || !(0.02..=100.0).contains(&g2) {
        return None;
    }

    // Perpendicular residual consistency check: exact pinhole squares satisfy
    // `(b1_u, b2_u) == g^2 * (a1_u, a2_u)`, so `|a1_u*b2_u - a2_u*b1_u| == 0`.
    let r_perp = (a1_u * b2_u - a2_u * b1_u).abs();
    if !r_perp.is_finite() || r_perp > MAX_SQUARENESS_RESIDUAL_RATIO_F32 * g2 {
        return None;
    }

    let focal_px = scale * sqrt_nonneg_f32(g2);
    if !focal_px.is_finite() || focal_px <= 1.0 {
        return None;
    }
    // Weight linearly by perspective pixel foreshortening `sqrt(p2 * m2)`.
    let weight = sqrt_nonneg_f32(p2 * m2).max(1e-6);
    Some(FocalSampleF32 { focal_px, weight })
}

#[inline]
fn median_sorted(vals: &[f32]) -> f32 {
    let n = vals.len();
    if n == 0 {
        return 0.0;
    }
    if n & 1 == 1 {
        vals[n / 2]
    } else {
        0.5 * (vals[n / 2 - 1] + vals[n / 2])
    }
}

/// Computes robust MAD-trimmed consensus over `samples[..n]` (`1 <= n <= 64`)
/// with zero heap allocation.
fn consensus_from_samples(samples: &mut [FocalSampleF32]) -> Option<FocalEstimateF32> {
    let n = samples.len();
    if n == 0 {
        return None;
    }
    for i in 1..n {
        let key = samples[i];
        let mut j = i;
        while j > 0 && samples[j - 1].focal_px.total_cmp(&key.focal_px).is_gt() {
            samples[j] = samples[j - 1];
            j -= 1;
        }
        samples[j] = key;
    }

    let median_focal_px = if n & 1 == 1 {
        samples[n / 2].focal_px
    } else {
        0.5 * (samples[n / 2 - 1].focal_px + samples[n / 2].focal_px)
    };
    if !median_focal_px.is_finite() || median_focal_px <= 0.0 {
        return None;
    }

    let mut devs = [0.0f32; MAX_FOCAL_SAMPLES_F32];
    let m = n.min(MAX_FOCAL_SAMPLES_F32);
    for i in 0..m {
        devs[i] = (samples[i].focal_px - median_focal_px).abs();
    }
    for i in 1..m {
        let key = devs[i];
        let mut j = i;
        while j > 0 && devs[j - 1].total_cmp(&key).is_gt() {
            devs[j] = devs[j - 1];
            j -= 1;
        }
        devs[j] = key;
    }
    let mad = median_sorted(&devs[..m]);
    let relative_spread = mad / median_focal_px;

    // Trim gross outliers while retaining clean sub-pixel oblique views.
    let tol = (2.5 * mad).max(0.15 * median_focal_px);
    let mut w_sum = 0.0f32;
    let mut wf_sum = 0.0f32;
    let mut inliers = 0u16;
    for s in samples.iter() {
        if (s.focal_px - median_focal_px).abs() <= tol {
            w_sum += s.weight;
            wf_sum += s.weight * s.focal_px;
            inliers = inliers.saturating_add(1);
        }
    }
    let focal_px = if w_sum > 0.0 && (wf_sum / w_sum).is_finite() {
        wf_sum / w_sum
    } else {
        median_focal_px
    };
    let confident = inliers >= 2 && relative_spread.is_finite() && relative_spread <= 0.20;

    Some(FocalEstimateF32 {
        focal_px,
        median_focal_px,
        relative_spread,
        valid_quads: n as u16,
        inlier_quads: inliers,
        confident,
    })
}

/// Zero-allocation pure-`f32` pinhole focal-length estimator from one or more
/// detected planar square quads (`quads`, each 4 distorted/undistorted pixel
/// corners in marker order TL, TR, BR, BL) with fixed principal point
/// `(cx, cy)` and `fx = fy`.
///
/// Requires at least 1 oblique square to return `Some`, and reports
/// `confident == true` once `>= 2` oblique squares agree within `20%` relative
/// MAD spread. Processes up to [`MAX_FOCAL_SAMPLES_F32`] (64) valid quads on
/// the stack with zero heap allocations.
pub fn estimate_pinhole_focal_from_squares_f32(
    quads: &[[[f32; 2]; 4]],
    cx: f32,
    cy: f32,
) -> Option<FocalEstimateF32> {
    let mut samples = [FocalSampleF32::default(); MAX_FOCAL_SAMPLES_F32];
    let mut count = 0usize;
    for quad in quads {
        if count >= MAX_FOCAL_SAMPLES_F32 {
            break;
        }
        if let Some(sample) = focal_sample_from_square_f32(quad, cx, cy) {
            samples[count] = sample;
            count += 1;
        }
    }
    consensus_from_samples(&mut samples[..count])
}

/// Distortion-aware [`estimate_pinhole_focal_from_squares_f32`]: undistorts
/// only the 4 corners of each detected square under Brown-Conrady `dist` on the
/// stack (zero heap allocations) before solving Zhang's planar-square focal
/// constraints.
pub fn estimate_pinhole_focal_from_distorted_squares_f32(
    quads: &[[[f32; 2]; 4]],
    intrinsics: &PinholeIntrinsicsF32,
    dist: &CameraDistortionF32,
) -> Option<FocalEstimateF32> {
    if dist.is_zero() {
        return estimate_pinhole_focal_from_squares_f32(quads, intrinsics.cx, intrinsics.cy);
    }
    let mut samples = [FocalSampleF32::default(); MAX_FOCAL_SAMPLES_F32];
    let mut count = 0usize;
    for quad in quads {
        if count >= MAX_FOCAL_SAMPLES_F32 {
            break;
        }
        let rectified = undistort_quad_corners_f32(quad, intrinsics, dist);
        if let Some(sample) = focal_sample_from_square_f32(&rectified, intrinsics.cx, intrinsics.cy)
        {
            samples[count] = sample;
            count += 1;
        }
    }
    consensus_from_samples(&mut samples[..count])
}

/// Checks whether a camera's configured pinhole focal length
/// `configured_focal_px` matches the focal length implied by detected oblique
/// squares `quads` around principal point `(cx, cy)`.
///
/// Sets [`FocalSanityCheckF32::mismatch_detected`] to `true` when the estimate
/// is confident (`>= 2` agreeing oblique squares) and differs from
/// `configured_focal_px` by more than `max_relative_error` (e.g. `0.20` = 20%,
/// catching a wide-angle lens accidentally configured with a narrow default).
pub fn check_pinhole_focal_sanity_f32(
    quads: &[[[f32; 2]; 4]],
    cx: f32,
    cy: f32,
    configured_focal_px: f32,
    max_relative_error: f32,
) -> Option<FocalSanityCheckF32> {
    if !(configured_focal_px.is_finite() && configured_focal_px > 0.0) {
        return None;
    }
    let estimate = estimate_pinhole_focal_from_squares_f32(quads, cx, cy)?;
    let ratio = estimate.focal_px / configured_focal_px;
    let rel_err = (ratio - 1.0).abs();
    let gate = if max_relative_error.is_finite() && max_relative_error > 0.0 {
        max_relative_error
    } else {
        0.20
    };
    Some(FocalSanityCheckF32 {
        estimate,
        configured_focal_px,
        ratio,
        mismatch_detected: estimate.confident && rel_err > gate,
    })
}

/// Zero-allocation, pure-`f32` multi-frame sliding-window pinhole focal-length
/// self-calibrator (`N` samples on the stack, clamped internally to
/// [`MAX_FOCAL_SAMPLES_F32`] during consensus).
///
/// Feed detected marker quads from live frames via [`Self::push_square`]; even
/// a single tag tilted across several frames accumulates enough oblique views
/// to self-calibrate `fx = fy` or flag a mismatched lens on-chip without a PC.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OnlineFocalEstimatorF32<const N: usize> {
    cx: f32,
    cy: f32,
    samples: [FocalSampleF32; N],
    len: usize,
    cursor: usize,
}

impl<const N: usize> OnlineFocalEstimatorF32<N> {
    /// Creates an empty online focal estimator with principal point `(cx, cy)`.
    #[inline]
    pub const fn new(cx: f32, cy: f32) -> Self {
        Self {
            cx,
            cy,
            samples: [FocalSampleF32 {
                focal_px: 0.0,
                weight: 0.0,
            }; N],
            len: 0,
            cursor: 0,
        }
    }

    /// Clears all accumulated oblique square samples.
    #[inline]
    pub fn reset(&mut self) {
        self.len = 0;
        self.cursor = 0;
    }

    /// Number of valid oblique square samples currently stored.
    #[inline]
    pub const fn sample_count(&self) -> usize {
        self.len
    }

    /// Attempts to extract a focal-length sample from one detected square's 4
    /// image corners `(TL, TR, BR, BL)`. Returns `true` if the square was
    /// sufficiently oblique and consistent to be recorded.
    #[inline]
    pub fn push_square(&mut self, corners: &[[f32; 2]; 4]) -> bool {
        if N == 0 {
            return false;
        }
        let Some(sample) = focal_sample_from_square_f32(corners, self.cx, self.cy) else {
            return false;
        };
        self.samples[self.cursor] = sample;
        self.cursor = (self.cursor + 1) % N;
        if self.len < N {
            self.len += 1;
        }
        true
    }

    /// Computes the current MAD-trimmed focal-length consensus over all
    /// accumulated oblique samples.
    pub fn estimate(&self) -> Option<FocalEstimateF32> {
        let count = self.len.min(MAX_FOCAL_SAMPLES_F32);
        if count == 0 {
            return None;
        }
        let mut buf = [FocalSampleF32::default(); MAX_FOCAL_SAMPLES_F32];
        buf[..count].copy_from_slice(&self.samples[..count]);
        consensus_from_samples(&mut buf[..count])
    }

    /// Checks a configured focal length against the accumulated online
    /// consensus.
    pub fn check_sanity(
        &self,
        configured_focal_px: f32,
        max_relative_error: f32,
    ) -> Option<FocalSanityCheckF32> {
        if !(configured_focal_px.is_finite() && configured_focal_px > 0.0) {
            return None;
        }
        let estimate = self.estimate()?;
        let ratio = estimate.focal_px / configured_focal_px;
        let rel_err = (ratio - 1.0).abs();
        let gate = if max_relative_error.is_finite() && max_relative_error > 0.0 {
            max_relative_error
        } else {
            0.20
        };
        Some(FocalSanityCheckF32 {
            estimate,
            configured_focal_px,
            ratio,
            mismatch_detected: estimate.confident && rel_err > gate,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pnp::f32_multitag::{Se3F32, mat3_mul_f32, so3_exp_f32};
    use crate::pnp::f32_square::{CameraCalibrationF32, project_camera_point_f32};

    fn project_oblique_square(
        cal: &CameraCalibrationF32,
        yaw_deg: f32,
        pitch_deg: f32,
        roll_deg: f32,
        t: [f32; 3],
        side: f32,
    ) -> [[f32; 2]; 4] {
        let r = mat3_mul_f32(
            mat3_mul_f32(
                so3_exp_f32([0.0, yaw_deg.to_radians(), 0.0]),
                so3_exp_f32([pitch_deg.to_radians(), 0.0, 0.0]),
            ),
            so3_exp_f32([0.0, 0.0, roll_deg.to_radians()]),
        );
        let se3 = Se3F32 {
            rotation: r,
            translation: t,
        };
        let half = 0.5 * side;
        let local = [
            [-half, -half, 0.0],
            [half, -half, 0.0],
            [half, half, 0.0],
            [-half, half, 0.0],
        ];
        core::array::from_fn(|i| {
            let pc = se3.transform_point(local[i]);
            project_camera_point_f32(pc, cal).expect("visible")
        })
    }

    fn add_corner_noise(quad: [[f32; 2]; 4], seed: &mut u32, amp_px: f32) -> [[f32; 2]; 4] {
        let mut out = quad;
        for c in &mut out {
            for v in c.iter_mut() {
                *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let u = ((*seed >> 8) as f32) * (1.0 / 16_777_216.0) * 2.0 - 1.0;
                *v += u * amp_px;
            }
        }
        out
    }

    #[test]
    fn recovers_pinhole_focal_length_within_5_percent_across_600_900_1256_lenses() {
        let (cx, cy) = (640.0f32, 480.0f32);
        // Diverse oblique views covering pure yaw, pure pitch, combined yaw/pitch,
        // and 45-degree roll (exercising both Zhang constraints without singularity).
        let views: [(f32, f32, f32, [f32; 3]); 8] = [
            (32.0, 0.0, 0.0, [-0.18, -0.10, 0.95]),
            (0.0, 30.0, 0.0, [0.16, -0.12, 0.90]),
            (-28.0, 22.0, 45.0, [0.14, 0.14, 1.00]),
            (26.0, -24.0, -35.0, [-0.15, 0.12, 0.92]),
            (35.0, 15.0, 20.0, [0.02, -0.05, 0.85]),
            (-33.0, -18.0, 60.0, [-0.08, 0.06, 0.96]),
            (22.0, 28.0, 15.0, [0.20, 0.02, 1.05]),
            (-25.0, 25.0, -45.0, [-0.20, -0.02, 0.98]),
        ];

        let mut seed = 0x51A7_1234u32;
        for true_f in [600.0f32, 900.0f32, 1256.0f32] {
            let cal = CameraCalibrationF32::pinhole(true_f, true_f, cx, cy);
            let mut clean = [[[0.0f32; 2]; 4]; 8];
            let mut noisy = [[[0.0f32; 2]; 4]; 8];
            for (i, &(yaw, pitch, roll, t)) in views.iter().enumerate() {
                clean[i] = project_oblique_square(&cal, yaw, pitch, roll, t, 0.16);
                noisy[i] = add_corner_noise(clean[i], &mut seed, 0.20);
            }

            // 1. Noise-free exact recovery (< 0.1% error).
            let est_clean = estimate_pinhole_focal_from_squares_f32(&clean, cx, cy)
                .expect("clean focal estimate");
            assert!(est_clean.confident, "f={true_f} clean not confident");
            assert_eq!(est_clean.valid_quads, 8);
            let clean_err = (est_clean.focal_px - true_f).abs() / true_f;
            assert!(
                clean_err < 0.002,
                "f={true_f} clean error {:.3}% (got {})",
                clean_err * 100.0,
                est_clean.focal_px
            );

            // 2. Realistic noisy recovery (< 5% error).
            let est_noisy = estimate_pinhole_focal_from_squares_f32(&noisy, cx, cy)
                .expect("noisy focal estimate");
            assert!(est_noisy.confident, "f={true_f} noisy not confident");
            let noisy_err = (est_noisy.focal_px - true_f).abs() / true_f;
            assert!(
                noisy_err < 0.05,
                "f={true_f} noisy error {:.2}% >= 5% (got {}, med={}, spread={:.3})",
                noisy_err * 100.0,
                est_noisy.focal_px,
                est_noisy.median_focal_px,
                est_noisy.relative_spread
            );
        }
    }

    #[test]
    fn sanity_check_flags_wide_angle_lens_mismatch_and_online_estimator_converges() {
        let (cx, cy) = (640.0f32, 480.0f32);
        // True 130-deg wide-angle lens (fx = 520 px) accidentally configured with
        // a 54-deg default (fx = 1256 px)!
        let cal_wide = CameraCalibrationF32::pinhole(520.0, 520.0, cx, cy);
        let views: [(f32, f32, f32, [f32; 3]); 6] = [
            (30.0, 12.0, 10.0, [-0.15, -0.08, 0.85]),
            (-28.0, 18.0, -25.0, [0.18, -0.06, 0.90]),
            (22.0, -26.0, 40.0, [0.12, 0.14, 0.88]),
            (-32.0, -15.0, 15.0, [-0.12, 0.12, 0.92]),
            (0.0, 32.0, 0.0, [0.04, -0.10, 0.86]),
            // Include 1 head-on fronto-parallel tag (must be cleanly skipped!).
            (0.0, 0.0, 0.0, [0.0, 0.0, 1.0]),
        ];
        let mut seed = 0xBEEF_9876u32;
        let quads: [[[f32; 2]; 4]; 6] = core::array::from_fn(|i| {
            let (yaw, pitch, roll, t) = views[i];
            let q = project_oblique_square(&cal_wide, yaw, pitch, roll, t, 0.16);
            add_corner_noise(q, &mut seed, 0.20)
        });

        let check_bad =
            check_pinhole_focal_sanity_f32(&quads, cx, cy, 1256.0, 0.20).expect("mismatch check");
        assert!(check_bad.estimate.confident);
        assert!(
            check_bad.mismatch_detected,
            "expected mismatch_detected for fx=520 vs configured 1256 (est={})",
            check_bad.estimate.focal_px
        );
        assert!((check_bad.estimate.focal_px - 520.0).abs() / 520.0 < 0.05);

        let check_ok =
            check_pinhole_focal_sanity_f32(&quads, cx, cy, 520.0, 0.20).expect("matched check");
        assert!(!check_ok.mismatch_detected);

        // Online sliding-window accumulator across sequential frames + 1 outlier quad.
        let mut online = OnlineFocalEstimatorF32::<16>::new(cx, cy);
        for q in &quads[..5] {
            assert!(online.push_square(q));
        }
        // Head-on tag should be ignored as non-oblique.
        let head_on = project_oblique_square(&cal_wide, 0.0, 0.0, 0.0, [0.0, 0.0, 1.0], 0.16);
        assert!(!online.push_square(&head_on));
        assert_eq!(online.sample_count(), 5);

        // Inject a heavily warped outlier quad: MAD trimming keeps estimate < 5%.
        let mut bad_quad = quads[0];
        bad_quad[2][0] += 35.0;
        bad_quad[2][1] -= 20.0;
        let _ = online.push_square(&bad_quad);

        let online_check = online
            .check_sanity(1256.0, 0.20)
            .expect("online sanity check");
        assert!(online_check.mismatch_detected);
        assert!((online_check.estimate.focal_px - 520.0).abs() / 520.0 < 0.05);
    }
}
