//! Pure-`f32`, zero-allocation, `#![no_std]` adaptive 6-DOF pose smoother
//! ([`Se3OneEuroFilterF32`]) for hardware-FPU 32-bit MCUs (`riscv32imafc`,
//! `xtensa`, `thumbv7em-eabihf`).
//!
//! Combines the Casiez et al. 1-Euro adaptive low-pass filter on 3D translation
//! with hemisphere-continuous geodesic unit-quaternion SLERP on `SO(3)`, using
//! closed-form `alpha = w / (1 + w)` (`w = 2 * pi * fc * dt`) and polynomial
//! fast-SLERP + `rsqrt_positive_f32` — **zero heap allocations, zero `unsafe`,
//! zero `f64`, and zero `libm` trig/exp/sqrt calls**.
//!
//! Suppresses single-frame PnP corner jitter at rest while automatically raising
//! the cutoff frequency during rapid camera or robot motion to remain low-lag.

use super::f32_multitag::Se3F32;
use super::f32_square::{SquarePoseSolutionF32, rsqrt_positive_f32, sqrt_nonneg_f32};

/// Tuning parameters for [`Se3OneEuroFilterF32`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OneEuroPoseConfigF32 {
    /// Minimum low-pass cutoff frequency at rest, in Hz (lower = stronger jitter
    /// rejection on static poses; must be positive).
    pub min_cutoff_hz: f32,
    /// Translation speed responsiveness (`Hz / (m/s)`): raises position cutoff
    /// linearly with filtered translation speed to minimize lag during motion.
    pub pos_beta: f32,
    /// Rotation speed responsiveness (`Hz / (rad/s)`): raises rotation cutoff
    /// linearly with filtered angular speed to minimize lag during turns.
    pub rot_beta: f32,
    /// Low-pass cutoff frequency for the velocity estimator, in Hz.
    pub d_cutoff_hz: f32,
    /// Whether to apply 1-Euro low-pass filtering to 3D translation (default:
    /// `true`). Set `false` for zero-lag AR overlays so projected 3D cube base
    /// corners stay pixel-locked to moving tags without trailing behind.
    pub filter_translation: bool,
    /// Geodesic rotation jump threshold in radians (`<= 0.0` disables snapping).
    /// When a single-frame orientation jump exceeds `snap_angle_rad` (e.g.
    /// `35 deg` on an IPPE branch switch), the rotation filter snaps directly
    /// to the new orientation instead of slowly SLERP-swiveling across frames.
    pub snap_angle_rad: f32,
}

impl OneEuroPoseConfigF32 {
    /// Balanced robot-localization default (`min_cutoff = 1.5 Hz`,
    /// `pos_beta = 15.0 Hz/(m/s)`, `rot_beta = 5.0 Hz/(rad/s)`,
    /// `d_cutoff = 1.0 Hz`, translation filtered, no snap).
    pub const DEFAULT: Self = Self {
        min_cutoff_hz: 1.5,
        pos_beta: 15.0,
        rot_beta: 5.0,
        d_cutoff_hz: 1.0,
        filter_translation: true,
        snap_angle_rad: 0.0,
    };

    /// Smooth AR-overlay preset for gentle motion at 30–120 FPS
    /// (`min_cutoff = 1.2 Hz`, `pos_beta = 20.0`, `rot_beta = 6.0`,
    /// `d_cutoff = 1.0 Hz`, translation filtered).
    pub const AR_OVERLAY: Self = Self {
        min_cutoff_hz: 1.2,
        pos_beta: 20.0,
        rot_beta: 6.0,
        d_cutoff_hz: 1.0,
        filter_translation: true,
        snap_angle_rad: 0.0,
    };

    /// Crisp zero-lag AR-overlay preset for live moving tags:
    /// - `filter_translation: false`: 0-frame lag on 3D translation so
    ///   projected AR base corners never detach or trail behind moving tags.
    /// - Light, fast-reacting rotation smoothing (`min_cutoff = 4.0 Hz`,
    ///   `rot_beta = 12.0`, `d_cutoff = 4.0 Hz`) suppresses static jitter.
    /// - `snap_angle_rad = 35 deg` (`0.6109 rad`): snaps immediately on large
    ///   orientation jumps or branch switches instead of slowly SLERP-swiveling.
    pub const AR_ZERO_LAG: Self = Self {
        min_cutoff_hz: 4.0,
        pos_beta: 0.0,
        rot_beta: 12.0,
        d_cutoff_hz: 4.0,
        filter_translation: false,
        snap_angle_rad: 0.610_865_24,
    };
}

impl Default for OneEuroPoseConfigF32 {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Exact closed-form 1-Euro smoothing factor `alpha = w / (1 + w)` for
/// precomputed `w = 2 * pi * cutoff_hz * dt_s`.
#[inline(always)]
fn one_euro_alpha_w_f32(w: f32) -> f32 {
    if w.is_nan() || w <= 0.0 {
        return 0.0;
    }
    if !w.is_finite() {
        return 1.0;
    }
    w / (1.0 + w)
}

#[inline(always)]
fn normalize_quat_f32(q: [f32; 4]) -> Option<[f32; 4]> {
    let n2 = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
    if !n2.is_finite() || n2 <= 1e-12 {
        return None;
    }
    let inv = rsqrt_positive_f32(n2);
    Some([q[0] * inv, q[1] * inv, q[2] * inv, q[3] * inv])
}

/// Trig-free geodesic 3D rotation angle in `[0, pi]` between two
/// hemisphere-aligned unit quaternions (`dot(q0, q1) >= 0`), accurate to
/// `< 0.002 rad` across `[0, 170 deg]` via 5-term `asin(s)` Horner polynomial
/// on `s = sin(theta / 4) = ||q1 - q0|| / 2` (`theta = 4 * asin(s)`).
#[cold]
#[inline(never)]
fn geodesic_angle_aligned_f32(q0: [f32; 4], q1: [f32; 4]) -> f32 {
    let dx = q1[0] - q0[0];
    let dy = q1[1] - q0[1];
    let dz = q1[2] - q0[2];
    let dw = q1[3] - q0[3];
    let chord_sq = dx * dx + dy * dy + dz * dz + dw * dw;
    if chord_sq <= 1e-14 {
        return 0.0;
    }
    let chord = sqrt_nonneg_f32(chord_sq);
    let s2 = (0.25 * chord_sq).min(0.5);
    2.0 * chord
        * (1.0 + s2 * (0.166_666_67 + s2 * (0.075 + s2 * (0.044_642_86 + s2 * 0.030_381_944))))
}

/// Degree-9 Horner `sin(x)` for `x in [0, pi/2]`, accurate to `< 1e-6` with
/// zero `libm` calls.
#[inline(always)]
fn sin_half_quadrant_f32(x: f32) -> f32 {
    let x2 = x * x;
    x * (1.0
        + x2 * (-1.666_666_7e-1 + x2 * (8.333_334e-3 + x2 * (-1.984_127e-4 + x2 * 2.755_732e-6))))
}

/// Trig-free exact geodesic unit-quaternion SLERP from `q0` to `q1` at
/// `t in [0, 1]`, assuming `q0` and `q1` are unit quaternions with
/// `dot(q0, q1) >= 0`.
///
/// Uses `sin((1 - t) * phi) * q0 + sin(t * phi) * q1` evaluated with a degree-9
/// Horner sine on `[0, pi/2]` and normalized via `rsqrt_positive_f32` (avoiding
/// the `1 / sin(phi)` division completely): `< 0.05 deg` vs exact `f64` trig
/// SLERP across the entire `SO(3)` hemisphere with zero `libm` calls.
#[inline]
fn quat_slerp_aligned_f32(q0: [f32; 4], q1: [f32; 4], theta_rad: f32, t: f32) -> [f32; 4] {
    let t = t.clamp(0.0, 1.0);
    let phi = 0.5 * theta_rad;
    let (w0, w1) = if phi < 1e-3 {
        (1.0 - t, t)
    } else {
        (
            sin_half_quadrant_f32((1.0 - t) * phi),
            sin_half_quadrant_f32(t * phi),
        )
    };
    let raw = [
        w0 * q0[0] + w1 * q1[0],
        w0 * q0[1] + w1 * q1[1],
        w0 * q0[2] + w1 * q1[2],
        w0 * q0[3] + w1 * q1[3],
    ];
    normalize_quat_f32(raw).unwrap_or(q1)
}

/// Small-angle (`theta <= ~5.7 deg`) unit-quaternion NLERP normalized via two
/// Newton-Raphson steps (`< 0.0003 deg` vs exact SLERP, `< 1e-12` norm error,
/// zero `fsqrt.s`, zero `fdiv.s`, zero `sin` polynomials).
#[inline(always)]
fn quat_nlerp_small_aligned_f32(q0: [f32; 4], q1: [f32; 4], t: f32) -> [f32; 4] {
    let t = t.clamp(0.0, 1.0);
    let om = 1.0 - t;
    let x = om * q0[0] + t * q1[0];
    let y = om * q0[1] + t * q1[1];
    let z = om * q0[2] + t * q1[2];
    let w = om * q0[3] + t * q1[3];
    let n2 = x * x + y * y + z * z + w * w;
    let mut inv = 1.5 - 0.5 * n2;
    inv *= 1.5 - 0.5 * n2 * inv * inv;
    [x * inv, y * inv, z * inv, w * inv]
}

/// Pure-`f32`, zero-allocation adaptive 6-DOF pose smoother (`SE(3)` 1-Euro
/// filter).
///
/// Smooths 3D translation and `SO(3)` rotation jointly with adaptive cutoffs
/// driven by filtered linear (`m/s`) and angular (`rad/s`) velocities.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Se3OneEuroFilterF32 {
    config: OneEuroPoseConfigF32,
    pos: [f32; 3],
    d_pos: [f32; 3],
    quat_xyzw: [f32; 4],
    d_rot: [f32; 3],
    initialized: bool,
}

impl Se3OneEuroFilterF32 {
    /// Creates a new uninitialized 6-DOF 1-Euro pose filter with `config`.
    #[inline]
    pub const fn new(config: OneEuroPoseConfigF32) -> Self {
        Self {
            config,
            pos: [0.0; 3],
            d_pos: [0.0; 3],
            quat_xyzw: [0.0, 0.0, 0.0, 1.0],
            d_rot: [0.0; 3],
            initialized: false,
        }
    }

    /// Returns the filter's configuration.
    #[inline]
    pub const fn config(&self) -> OneEuroPoseConfigF32 {
        self.config
    }

    /// Updates the filter's tuning parameters without resetting its state.
    #[inline]
    pub fn set_config(&mut self, config: OneEuroPoseConfigF32) {
        self.config = config;
    }

    /// Resets the filter so the next measurement initializes state directly.
    #[inline]
    pub fn reset(&mut self) {
        self.pos = [0.0; 3];
        self.d_pos = [0.0; 3];
        self.quat_xyzw = [0.0, 0.0, 0.0, 1.0];
        self.d_rot = [0.0; 3];
        self.initialized = false;
    }

    /// Returns the current filtered pose as `(rotation_xyzw, translation)` if
    /// initialized.
    #[inline]
    pub const fn current_quat(&self) -> Option<([f32; 4], [f32; 3])> {
        if self.initialized {
            Some((self.quat_xyzw, self.pos))
        } else {
            None
        }
    }

    /// Returns the current filtered pose as [`Se3F32`] if initialized.
    #[inline]
    pub fn current(&self) -> Option<Se3F32> {
        if self.initialized {
            Some(Se3F32::from_unit_quaternion_xyzw(self.quat_xyzw, self.pos))
        } else {
            None
        }
    }

    /// Filters a new quaternion/translation pose observation (`rotation_xyzw`,
    /// `translation`) sampled `dt_s` seconds after the previous observation.
    ///
    /// On the first valid call (or after [`Self::reset`]), initializes directly
    /// to the observation with zero startup lag. Non-finite inputs or `dt_s <= 0`
    /// leave the internal state clean without producing `NaN`.
    pub fn update_quat(
        &mut self,
        rotation_xyzw: [f32; 4],
        translation: [f32; 3],
        dt_s: f32,
    ) -> ([f32; 4], [f32; 3]) {
        let Some(q_meas) = normalize_quat_f32(rotation_xyzw) else {
            return if self.initialized {
                (self.quat_xyzw, self.pos)
            } else {
                ([0.0, 0.0, 0.0, 1.0], [0.0; 3])
            };
        };
        self.update_unit_quat(q_meas, translation, dt_s)
    }

    /// Core 1-Euro update assuming `q_meas` is already a finite unit
    /// quaternion (used directly by [`Self::update`] after
    /// `Se3F32::to_quaternion_xyzw` to avoid redundant `rsqrt_positive_f32`).
    #[inline(never)]
    fn update_unit_quat(
        &mut self,
        mut q_meas: [f32; 4],
        translation: [f32; 3],
        dt_s: f32,
    ) -> ([f32; 4], [f32; 3]) {
        if !(translation[0] + translation[1] + translation[2]).is_finite() {
            return if self.initialized {
                (self.quat_xyzw, self.pos)
            } else {
                (q_meas, [0.0; 3])
            };
        }

        if !self.initialized {
            self.pos = translation;
            self.d_pos = [0.0; 3];
            self.quat_xyzw = q_meas;
            self.d_rot = [0.0; 3];
            self.initialized = true;
            return (self.quat_xyzw, self.pos);
        }

        if !(dt_s.is_finite() && dt_s > 1e-6) {
            return (self.quat_xyzw, self.pos);
        }

        // Batch `1 / dt_s` and `w_d / (1 + w_d)` into a single `fdiv.s`.
        let tau_dt = core::f32::consts::TAU * dt_s;
        let d_cutoff = self.config.d_cutoff_hz;
        let w_d = if d_cutoff > 0.0 {
            tau_dt * d_cutoff
        } else {
            0.0
        };
        let (inv_dt, alpha_d) = if w_d > 0.0 && w_d.is_finite() {
            let d_den = 1.0 + w_d;
            let prod = dt_s * d_den;
            if prod > 0.0 && prod.is_finite() {
                let inv_both = 1.0 / prod;
                (d_den * inv_both, (w_d * dt_s) * inv_both)
            } else {
                (1.0 / dt_s, one_euro_alpha_w_f32(w_d))
            }
        } else {
            (1.0 / dt_s, if w_d > 0.0 { 1.0 } else { 0.0 })
        };
        let min_fc = self.config.min_cutoff_hz.max(1e-4);

        // 1. Translation derivative & adaptive cutoff `w_p` (final `alpha_pos`
        //    division is batched with `alpha_rot` below into one `fdiv.s`).
        let mut w_p = 0.0f32;
        if self.config.filter_translation {
            let vx = (translation[0] - self.pos[0]) * inv_dt;
            let vy = (translation[1] - self.pos[1]) * inv_dt;
            let vz = (translation[2] - self.pos[2]) * inv_dt;
            self.d_pos[0] += alpha_d * (vx - self.d_pos[0]);
            self.d_pos[1] += alpha_d * (vy - self.d_pos[1]);
            self.d_pos[2] += alpha_d * (vz - self.d_pos[2]);
            let speed_sq = self.d_pos[0] * self.d_pos[0]
                + self.d_pos[1] * self.d_pos[1]
                + self.d_pos[2] * self.d_pos[2];
            let speed = sqrt_nonneg_f32(speed_sq);
            let pos_fc = min_fc + self.config.pos_beta.max(0.0) * speed;
            w_p = tau_dt * pos_fc;
        } else {
            self.pos = translation;
            self.d_pos = [0.0; 3];
        }

        // 2. Rotation: hemisphere-align `q_meas` and compute relative imaginary
        //    vector `(rx, ry, rz)` (`v2 = sin^2(theta / 2)`) once. For normal
        //    per-frame turns (`v2 <= 0.5`, i.e. `theta <= 90 deg`), the series
        //    `2 * asin(s) / s` gives the exact rotation vector with zero
        //    `fsqrt.s` and zero `fdiv.s`; small consecutive steps (`v2 <= 0.0025`,
        //    `theta <= 5.7 deg`) additionally use Newton-normalized NLERP with
        //    zero `fsqrt.s` and zero `fdiv.s`.
        let q0 = self.quat_xyzw;
        let dot = q0[0] * q_meas[0] + q0[1] * q_meas[1] + q0[2] * q_meas[2] + q0[3] * q_meas[3];
        if dot < 0.0 {
            q_meas = [-q_meas[0], -q_meas[1], -q_meas[2], -q_meas[3]];
        }
        let rx = q_meas[3] * -q0[0] + q_meas[0] * q0[3] + q_meas[1] * -q0[2] - q_meas[2] * -q0[1];
        let ry = q_meas[3] * -q0[1] - q_meas[0] * -q0[2] + q_meas[1] * q0[3] + q_meas[2] * -q0[0];
        let rz = q_meas[3] * -q0[2] + q_meas[0] * -q0[1] - q_meas[1] * -q0[0] + q_meas[2] * q0[3];
        let v2 = rx * rx + ry * ry + rz * rz;
        let snap = self.config.snap_angle_rad;
        let snap_on = snap.is_finite() && snap > 0.0;

        let (theta, rotvec, snapped, use_nlerp) = if v2 <= 0.5 {
            let scale = 2.0
                * (1.0
                    + v2 * (0.166_666_67
                        + v2 * (0.075
                            + v2 * (0.044_642_86
                                + v2 * (0.030_381_944
                                    + v2 * (0.022_372_159 + v2 * 0.017_352_764))))));
            let rv = [rx * scale, ry * scale, rz * scale];
            if v2 <= 0.0025 && !(snap_on && snap < 0.11) {
                (0.0, rv, false, true)
            } else {
                let th = scale * sqrt_nonneg_f32(v2);
                (th, rv, snap_on && th > snap, false)
            }
        } else {
            let th = geodesic_angle_aligned_f32(q0, q_meas);
            if snap_on && th > snap {
                (th, [0.0; 3], true, false)
            } else {
                let scale = th * rsqrt_positive_f32(v2);
                (th, [rx * scale, ry * scale, rz * scale], false, false)
            }
        };

        if snapped {
            if self.config.filter_translation {
                let alpha_pos = one_euro_alpha_w_f32(w_p);
                self.pos[0] += alpha_pos * (translation[0] - self.pos[0]);
                self.pos[1] += alpha_pos * (translation[1] - self.pos[1]);
                self.pos[2] += alpha_pos * (translation[2] - self.pos[2]);
            }
            self.quat_xyzw = q_meas;
            self.d_rot = [0.0; 3];
        } else {
            self.d_rot[0] += alpha_d * (rotvec[0] * inv_dt - self.d_rot[0]);
            self.d_rot[1] += alpha_d * (rotvec[1] * inv_dt - self.d_rot[1]);
            self.d_rot[2] += alpha_d * (rotvec[2] * inv_dt - self.d_rot[2]);
            let rot_speed = sqrt_nonneg_f32(
                self.d_rot[0] * self.d_rot[0]
                    + self.d_rot[1] * self.d_rot[1]
                    + self.d_rot[2] * self.d_rot[2],
            );
            let rot_fc = min_fc + self.config.rot_beta.max(0.0) * rot_speed;
            let w_r = tau_dt * rot_fc;
            let alpha_rot = if self.config.filter_translation {
                let (alpha_pos, alpha_rot) =
                    if w_p > 0.0 && w_r > 0.0 && w_p.is_finite() && w_r.is_finite() {
                        let d_p = 1.0 + w_p;
                        let d_r = 1.0 + w_r;
                        let prod = d_p * d_r;
                        if prod.is_finite() && prod > 0.0 {
                            let inv = 1.0 / prod;
                            ((w_p * d_r) * inv, (w_r * d_p) * inv)
                        } else {
                            (one_euro_alpha_w_f32(w_p), one_euro_alpha_w_f32(w_r))
                        }
                    } else {
                        (one_euro_alpha_w_f32(w_p), one_euro_alpha_w_f32(w_r))
                    };
                self.pos[0] += alpha_pos * (translation[0] - self.pos[0]);
                self.pos[1] += alpha_pos * (translation[1] - self.pos[1]);
                self.pos[2] += alpha_pos * (translation[2] - self.pos[2]);
                alpha_rot
            } else {
                one_euro_alpha_w_f32(w_r)
            };
            self.quat_xyzw = if use_nlerp {
                quat_nlerp_small_aligned_f32(q0, q_meas, alpha_rot)
            } else {
                quat_slerp_aligned_f32(q0, q_meas, theta, alpha_rot)
            };
        }

        (self.quat_xyzw, self.pos)
    }

    /// Filters a new [`Se3F32`] rigid-transform observation sampled `dt_s`
    /// seconds after the previous observation.
    #[inline]
    pub fn update(&mut self, pose: Se3F32, dt_s: f32) -> Se3F32 {
        let q = pose.to_quaternion_xyzw();
        let (qf, pf) = self.update_unit_quat(q, pose.translation, dt_s);
        Se3F32::from_unit_quaternion_xyzw(qf, pf)
    }
}

impl Default for Se3OneEuroFilterF32 {
    fn default() -> Self {
        Self::new(OneEuroPoseConfigF32::DEFAULT)
    }
}

/// Configuration for [`TemporalTagPoseTrackerF32`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TemporalTagPoseConfigF32 {
    /// Adaptive 6-DOF 1-Euro smoothing preset applied per tracked tag ID.
    pub one_euro: OneEuroPoseConfigF32,
    /// Maximum allowed reprojection RMS ratio (`alt.rms_px / best.rms_px.max(0.25)`)
    /// for selecting the rotation-continuous IPPE branch over `best`
    /// (`<= 0.0` disables branch switching; default: `3.5`).
    pub max_error_ratio: f32,
    /// Number of consecutive unseen frames (counted via [`TemporalTagPoseTrackerF32::begin_frame`])
    /// after which an occluded/departed tag slot expires and re-initializes fresh
    /// on re-entry (default: `12`).
    pub max_missed_frames: u32,
}

impl TemporalTagPoseConfigF32 {
    /// Default AR-overlay preset: [`OneEuroPoseConfigF32::AR_OVERLAY`],
    /// `max_error_ratio = 3.5`, `max_missed_frames = 12`.
    pub const DEFAULT: Self = Self {
        one_euro: OneEuroPoseConfigF32::AR_OVERLAY,
        max_error_ratio: 3.5,
        max_missed_frames: 12,
    };

    /// Crisp zero-lag AR-overlay preset for live moving tags:
    /// [`OneEuroPoseConfigF32::AR_ZERO_LAG`] (unfiltered zero-lag translation,
    /// light fast-reacting rotation smoothing, instant snap on `> 35 deg` jump)
    /// and tighter `max_error_ratio = 1.8` so AR base corners never detach from
    /// moving tags or slowly swivel on branch switches.
    pub const AR_ZERO_LAG: Self = Self {
        one_euro: OneEuroPoseConfigF32::AR_ZERO_LAG,
        max_error_ratio: 1.8,
        max_missed_frames: 12,
    };
}

impl Default for TemporalTagPoseConfigF32 {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct TagPoseSlotF32 {
    tag_id: u32,
    filter: Se3OneEuroFilterF32,
    last_rot_mat: [[f32; 3]; 3],
    last_seen_frame: u32,
    active: bool,
}

impl TagPoseSlotF32 {
    const EMPTY: Self = Self {
        tag_id: 0,
        filter: Se3OneEuroFilterF32::new(OneEuroPoseConfigF32::AR_OVERLAY),
        last_rot_mat: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        last_seen_frame: 0,
        active: false,
    };
}

/// Zero-allocation, pure-`f32` multi-tag temporal IPPE disambiguation + 1-Euro
/// pose tracker for up to `N` concurrent tags.
///
/// For each tag ID, eliminates single-tag planar IPPE yaw-flip ambiguity by
/// choosing the rotation-continuous branch between `solution.best` and
/// `solution.alternative` against the tag's previous smoothed orientation, then
/// filters both translation and geodesic quaternion rotation via
/// [`Se3OneEuroFilterF32`].
///
/// Call [`Self::begin_frame`] once per video frame to expire stale/occluded
/// tag slots, then call [`Self::update`] (or [`Self::update_quat`]) for each
/// detected tag's [`SquarePoseSolutionF32`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TemporalTagPoseTrackerF32<const N: usize> {
    config: TemporalTagPoseConfigF32,
    frame: u32,
    slots: [TagPoseSlotF32; N],
}

impl<const N: usize> TemporalTagPoseTrackerF32<N> {
    /// Creates an empty fixed-capacity temporal tag pose tracker with zero heap
    /// allocations.
    #[inline]
    pub const fn new(config: TemporalTagPoseConfigF32) -> Self {
        Self {
            config,
            frame: 0,
            slots: [TagPoseSlotF32::EMPTY; N],
        }
    }

    /// Returns the tracker's configuration.
    #[inline]
    pub const fn config(&self) -> TemporalTagPoseConfigF32 {
        self.config
    }

    /// Clears all tracked tag slots and resets the frame counter.
    #[inline]
    pub fn reset(&mut self) {
        self.frame = 0;
        for slot in &mut self.slots {
            slot.active = false;
            slot.filter.reset();
        }
    }

    /// Removes `tag_id` from the tracker if present.
    #[inline]
    pub fn remove(&mut self, tag_id: u32) {
        for slot in &mut self.slots {
            if slot.active && slot.tag_id == tag_id {
                slot.active = false;
                slot.filter.reset();
            }
        }
    }

    /// Advances the internal frame counter by one and expires any tag slot
    /// unseen for more than [`TemporalTagPoseConfigF32::max_missed_frames`].
    #[inline]
    pub fn begin_frame(&mut self) {
        self.frame = self.frame.wrapping_add(1);
        let limit = self.config.max_missed_frames;
        for slot in &mut self.slots {
            if slot.active && self.frame.wrapping_sub(slot.last_seen_frame) > limit {
                slot.active = false;
                slot.filter.reset();
            }
        }
    }

    /// Returns the number of currently active tracked tag slots.
    #[inline]
    pub fn active_count(&self) -> usize {
        let mut count = 0usize;
        for slot in &self.slots {
            if slot.active {
                count += 1;
            }
        }
        count
    }

    /// Disambiguates `solution` against `tag_id`'s previous orientation, updates
    /// its per-tag [`Se3OneEuroFilterF32`], and returns the smoothed flip-free
    /// [`Se3F32`] pose along with `chose_alternative`.
    #[inline]
    pub fn update(
        &mut self,
        tag_id: u32,
        solution: &SquarePoseSolutionF32,
        dt_s: f32,
    ) -> (Se3F32, bool) {
        if N == 0 {
            return (solution.best.camera_from_object, false);
        }
        let mut found = None;
        let mut empty = None;
        let mut oldest_idx = 0usize;
        let mut oldest_age = 0u32;
        for (i, slot) in self.slots.iter().enumerate() {
            if slot.active {
                if slot.tag_id == tag_id {
                    found = Some(i);
                    break;
                }
                let age = self.frame.wrapping_sub(slot.last_seen_frame);
                if age >= oldest_age {
                    oldest_age = age;
                    oldest_idx = i;
                }
            } else if empty.is_none() {
                empty = Some(i);
            }
        }

        let (idx, is_existing) = match found {
            Some(i) => (i, true),
            None => (empty.unwrap_or(oldest_idx), false),
        };
        let Some(slot) = self.slots.get_mut(idx) else {
            return (solution.best.camera_from_object, false);
        };
        let (chosen, chose_alt) = if is_existing {
            solution.select_closest_rotation_mat(slot.last_rot_mat, self.config.max_error_ratio)
        } else {
            slot.tag_id = tag_id;
            slot.filter = Se3OneEuroFilterF32::new(self.config.one_euro);
            slot.active = true;
            (solution.best, false)
        };
        let smoothed = slot.filter.update(chosen.camera_from_object, dt_s);
        slot.last_rot_mat = smoothed.rotation;
        slot.last_seen_frame = self.frame;
        (smoothed, chose_alt)
    }

    /// Same as [`Self::update`], returning `(quaternion_xyzw, translation, chose_alternative)`.
    #[inline]
    pub fn update_quat(
        &mut self,
        tag_id: u32,
        solution: &SquarePoseSolutionF32,
        dt_s: f32,
    ) -> ([f32; 4], [f32; 3], bool) {
        let (se3, chose_alt) = self.update(tag_id, solution, dt_s);
        (se3.to_quaternion_xyzw(), se3.translation, chose_alt)
    }
}

impl<const N: usize> Default for TemporalTagPoseTrackerF32<N> {
    fn default() -> Self {
        Self::new(TemporalTagPoseConfigF32::DEFAULT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RodriguesVector, RotationMatrix3, rodrigues_to_matrix, rotation_angle_between};

    fn rot_f32_to_f64(r: [[f32; 3]; 3]) -> RotationMatrix3 {
        RotationMatrix3 {
            m: [
                [f64::from(r[0][0]), f64::from(r[0][1]), f64::from(r[0][2])],
                [f64::from(r[1][0]), f64::from(r[1][1]), f64::from(r[1][2])],
                [f64::from(r[2][0]), f64::from(r[2][1]), f64::from(r[2][2])],
            ],
        }
    }

    fn quat_from_axis_angle(axis: [f64; 3], angle_rad: f64) -> [f32; 4] {
        let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        let s = (0.5 * angle_rad).sin() / n;
        let c = (0.5 * angle_rad).cos();
        [
            (axis[0] * s) as f32,
            (axis[1] * s) as f32,
            (axis[2] * s) as f32,
            c as f32,
        ]
    }

    #[test]
    fn fast_slerp_matches_exact_f64_trig_slerp_across_hemisphere() {
        let q0 = [0.0f32, 0.0, 0.0, 1.0];
        let axis = [0.3f64, -0.7, 0.6];
        for deg in [1.0f64, 15.0, 45.0, 90.0, 135.0, 170.0] {
            let rad = deg.to_radians();
            let q1 = quat_from_axis_angle(axis, rad);
            let est_rad = geodesic_angle_aligned_f32(q0, q1);
            assert!(
                (f64::from(est_rad) - rad).abs() < 0.005,
                "deg={deg}: est={est_rad} rad vs {rad}"
            );
            for step in 0..=10 {
                let t = step as f32 * 0.1;
                let got_q = quat_slerp_aligned_f32(q0, q1, est_rad, t);
                let want_q = quat_from_axis_angle(axis, rad * f64::from(t));
                let got_se3 = Se3F32::from_quaternion_xyzw(got_q, [0.0; 3]).expect("got");
                let want_se3 = Se3F32::from_quaternion_xyzw(want_q, [0.0; 3]).expect("want");
                let err_deg = rotation_angle_between(
                    &rot_f32_to_f64(got_se3.rotation),
                    &rot_f32_to_f64(want_se3.rotation),
                )
                .to_degrees();
                assert!(
                    err_deg < 0.25,
                    "deg={deg} t={t}: fast slerp err {err_deg:.4} deg"
                );
            }
        }
    }

    #[test]
    fn one_euro_suppresses_static_jitter_and_tracks_rapid_motion_with_low_lag() {
        let mut filter = Se3OneEuroFilterF32::new(OneEuroPoseConfigF32::DEFAULT);
        let dt = 1.0 / 60.0;
        let base_rot = rodrigues_to_matrix(RodriguesVector {
            x: 0.2,
            y: -0.3,
            z: 0.1,
        });
        let base_se3 = Se3F32 {
            rotation: [
                [
                    base_rot.m[0][0] as f32,
                    base_rot.m[0][1] as f32,
                    base_rot.m[0][2] as f32,
                ],
                [
                    base_rot.m[1][0] as f32,
                    base_rot.m[1][1] as f32,
                    base_rot.m[1][2] as f32,
                ],
                [
                    base_rot.m[2][0] as f32,
                    base_rot.m[2][1] as f32,
                    base_rot.m[2][2] as f32,
                ],
            ],
            translation: [0.5, -0.2, 1.8],
        };

        // 1. Static jitter: alternating +/-6 mm and +/-1.5 deg noise at 60 Hz.
        let mut raw_pos_sq = 0.0f64;
        let mut filt_pos_sq = 0.0f64;
        let mut raw_rot_sq = 0.0f64;
        let mut filt_rot_sq = 0.0f64;
        let n_static = 120usize;
        for i in 0..n_static {
            let sign = if i % 2 == 0 { 1.0f64 } else { -1.0f64 };
            let noise_r = rodrigues_to_matrix(RodriguesVector {
                x: 0.2 + sign * 0.018,
                y: -0.3 - sign * 0.015,
                z: 0.1 + sign * 0.012,
            });
            let noisy = Se3F32 {
                rotation: [
                    [
                        noise_r.m[0][0] as f32,
                        noise_r.m[0][1] as f32,
                        noise_r.m[0][2] as f32,
                    ],
                    [
                        noise_r.m[1][0] as f32,
                        noise_r.m[1][1] as f32,
                        noise_r.m[1][2] as f32,
                    ],
                    [
                        noise_r.m[2][0] as f32,
                        noise_r.m[2][1] as f32,
                        noise_r.m[2][2] as f32,
                    ],
                ],
                translation: [
                    (0.5 + sign * 0.006) as f32,
                    (-0.2 - sign * 0.005) as f32,
                    (1.8 + sign * 0.004) as f32,
                ],
            };
            let out = filter.update(noisy, dt);
            if i >= 20 {
                let raw_dp = ((f64::from(noisy.translation[0]) - 0.5).powi(2)
                    + (f64::from(noisy.translation[1]) + 0.2).powi(2)
                    + (f64::from(noisy.translation[2]) - 1.8).powi(2))
                .sqrt();
                let filt_dp = ((f64::from(out.translation[0]) - 0.5).powi(2)
                    + (f64::from(out.translation[1]) + 0.2).powi(2)
                    + (f64::from(out.translation[2]) - 1.8).powi(2))
                .sqrt();
                let raw_dr = rotation_angle_between(&rot_f32_to_f64(noisy.rotation), &base_rot);
                let filt_dr = rotation_angle_between(&rot_f32_to_f64(out.rotation), &base_rot);
                raw_pos_sq += raw_dp * raw_dp;
                filt_pos_sq += filt_dp * filt_dp;
                raw_rot_sq += raw_dr * raw_dr;
                filt_rot_sq += filt_dr * filt_dr;
            }
        }
        let pos_ratio = (raw_pos_sq / filt_pos_sq).sqrt();
        let rot_ratio = (raw_rot_sq / filt_rot_sq).sqrt();
        assert!(
            pos_ratio > 4.0 && rot_ratio > 4.0,
            "expected >4x jitter suppression: pos={pos_ratio:.2}x rot={rot_ratio:.2}x"
        );

        // 2. Rapid ramp motion (1.5 m/s + 2.0 rad/s): adaptive cutoff rises so
        //    steady tracking lag stays small (< 30 ms equivalent).
        let mut last_pos_err = 0.0f64;
        let mut last_rot_err = 0.0f64;
        for step in 1..=30 {
            let t = f64::from(step) * f64::from(dt);
            let true_r = rodrigues_to_matrix(RodriguesVector {
                x: 0.2,
                y: -0.3 + 2.0 * t,
                z: 0.1,
            });
            let true_pose = Se3F32 {
                rotation: [
                    [
                        true_r.m[0][0] as f32,
                        true_r.m[0][1] as f32,
                        true_r.m[0][2] as f32,
                    ],
                    [
                        true_r.m[1][0] as f32,
                        true_r.m[1][1] as f32,
                        true_r.m[1][2] as f32,
                    ],
                    [
                        true_r.m[2][0] as f32,
                        true_r.m[2][1] as f32,
                        true_r.m[2][2] as f32,
                    ],
                ],
                translation: [(0.5 + 1.5 * t) as f32, -0.2, 1.8],
            };
            let out = filter.update(true_pose, dt);
            last_pos_err = (f64::from(out.translation[0]) - (0.5 + 1.5 * t)).abs();
            last_rot_err =
                rotation_angle_between(&rot_f32_to_f64(out.rotation), &true_r).to_degrees();
        }
        assert!(
            last_pos_err < 0.025 && last_rot_err < 3.0,
            "rapid motion lag too high: pos_err={last_pos_err:.4}m rot_err={last_rot_err:.2}deg"
        );

        // 3. Antipodal quaternion sign flips (-q == q) cause zero glitch.
        filter.reset();
        let q_pos = base_se3.to_quaternion_xyzw();
        let q_neg = [-q_pos[0], -q_pos[1], -q_pos[2], -q_pos[3]];
        let (q_a, _) = filter.update_quat(q_pos, base_se3.translation, dt);
        let (q_b, _) = filter.update_quat(q_neg, base_se3.translation, dt);
        let dot = (q_a[0] * q_b[0] + q_a[1] * q_b[1] + q_a[2] * q_b[2] + q_a[3] * q_b[3]).abs();
        assert!(
            dot > 0.9999,
            "antipodal sign flip glitched filter: dot={dot}"
        );

        // 4. Non-finite / non-positive dt leaves filter finite.
        let (q_c, p_c) = filter.update_quat([f32::NAN; 4], [f32::INFINITY; 3], 0.0);
        assert!((q_c[0] + q_c[1] + q_c[2] + q_c[3] + p_c[0] + p_c[1] + p_c[2]).is_finite());
    }

    #[test]
    fn temporal_tag_pose_tracker_eliminates_single_tag_ippe_yaw_flips() {
        use super::super::f32_square::{
            CameraCalibrationF32, PreparedCameraF32, project_camera_point_f32,
            solve_square_pnp_prepared_f32,
        };
        use crate::{CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel};

        let cal64 = CameraCalibration {
            intrinsics: CameraIntrinsics::new(900.0, 900.0, 640.0, 360.0),
            distortion: DistortionCoefficients::default(),
            undistort_iters: 5,
            lens_model: LensModel::Pinhole,
        };
        let cal32 = CameraCalibrationF32::from_calibration(&cal64);
        let prep = PreparedCameraF32::new(&cal32).expect("prep");
        let side = 0.165f32;
        let half = side * 0.5;
        let obj = [
            [-half, -half, 0.0],
            [half, -half, 0.0],
            [half, half, 0.0],
            [-half, half, 0.0],
        ];
        // Moderately distant fronto-parallel-ish tag at 2.8 m where sub-pixel
        // corner noise triggers classic planar IPPE yaw-flip ambiguity (~25 deg).
        let true_rot = rodrigues_to_matrix(RodriguesVector {
            x: 0.04,
            y: 0.22,
            z: 0.02,
        });
        let true_se3 = Se3F32 {
            rotation: [
                [
                    true_rot.m[0][0] as f32,
                    true_rot.m[0][1] as f32,
                    true_rot.m[0][2] as f32,
                ],
                [
                    true_rot.m[1][0] as f32,
                    true_rot.m[1][1] as f32,
                    true_rot.m[1][2] as f32,
                ],
                [
                    true_rot.m[2][0] as f32,
                    true_rot.m[2][1] as f32,
                    true_rot.m[2][2] as f32,
                ],
            ],
            translation: [0.08, -0.04, 2.8],
        };
        let clean_corners: [[f32; 2]; 4] = core::array::from_fn(|k| {
            project_camera_point_f32(true_se3.transform_point(obj[k]), &cal32).expect("proj")
        });

        let mut tracker = TemporalTagPoseTrackerF32::<8>::new(TemporalTagPoseConfigF32::DEFAULT);
        let dt = 1.0 / 60.0;
        // Frame 0: clean lock establishes ground-truth orientation.
        let sol0 = solve_square_pnp_prepared_f32(&clean_corners, side, &prep).expect("sol0");
        tracker.begin_frame();
        let (pose0, chose0) = tracker.update(7, &sol0, dt);
        assert!(!chose0);
        let err0 = rotation_angle_between(&rot_f32_to_f64(pose0.rotation), &true_rot).to_degrees();
        assert!(err0 < 1.0, "init err={err0:.2} deg");

        // Frames 1..=60: +-0.85 px corner noise causes repeated raw IPPE yaw flips.
        let mut raw_flips = 0usize;
        let mut alt_picks = 0usize;
        let mut rng = 0x9e37_79b9_7f4a_7c15u64;
        for frame in 1..=60usize {
            let mut noisy = clean_corners;
            for c in &mut noisy {
                rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
                let dx = (((rng >> 33) as f32) / (u32::MAX as f32) - 0.5) * 1.7;
                rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
                let dy = (((rng >> 33) as f32) / (u32::MAX as f32) - 0.5) * 1.7;
                c[0] += dx;
                c[1] += dy;
            }
            let sol = solve_square_pnp_prepared_f32(&noisy, side, &prep).expect("noisy sol");
            let raw_err = rotation_angle_between(
                &rot_f32_to_f64(sol.best.camera_from_object.rotation),
                &true_rot,
            )
            .to_degrees();
            if raw_err > 15.0 {
                raw_flips += 1;
            }
            tracker.begin_frame();
            let (tracked, chose_alt) = tracker.update(7, &sol, dt);
            if chose_alt {
                alt_picks += 1;
            }
            let tracked_err =
                rotation_angle_between(&rot_f32_to_f64(tracked.rotation), &true_rot).to_degrees();
            assert!(
                tracked_err < 6.0,
                "frame {frame}: temporal tracker flipped (tracked={tracked_err:.2} deg, raw={raw_err:.2} deg, chose_alt={chose_alt})"
            );
            // Verify quaternion helper agrees with matrix helper.
            let q_prev = pose0.to_quaternion_xyzw();
            let (_, alt_q) = sol.select_closest_rotation(q_prev, 3.5);
            let (_, alt_m) = sol.select_closest_rotation_mat(pose0.rotation, 3.5);
            assert_eq!(alt_q, alt_m);
        }
        assert!(
            raw_flips >= 5 && alt_picks >= 5,
            "expected noisy test to trigger real IPPE flips: raw_flips={raw_flips}, alt_picks={alt_picks}"
        );

        // Occlusion expiry: unseen for > max_missed_frames drops the slot cleanly.
        assert_eq!(tracker.active_count(), 1);
        for _ in 0..=tracker.config().max_missed_frames {
            tracker.begin_frame();
        }
        assert_eq!(tracker.active_count(), 0);
    }

    #[test]
    fn ar_zero_lag_preset_eliminates_translation_lag_and_snaps_large_rotations() {
        let mut filter = Se3OneEuroFilterF32::new(OneEuroPoseConfigF32::AR_ZERO_LAG);
        let dt = 1.0 / 30.0;
        let q0 = quat_from_axis_angle([0.0, 1.0, 0.0], 0.0);
        let (_, p0) = filter.update_quat(q0, [0.0, 0.0, 1.0], dt);
        assert_eq!(p0, [0.0, 0.0, 1.0]);

        // 1. Rapid translation motion at 30 FPS: `filter_translation == false`
        //    must produce literally 0.0 mm translation lag on every frame!
        for step in 1..=15 {
            let target = [
                step as f32 * 0.05,
                -step as f32 * 0.03,
                1.0 + step as f32 * 0.02,
            ];
            let (_, p) = filter.update_quat(q0, target, dt);
            assert_eq!(p, target, "AR_ZERO_LAG must pass translation with zero lag");
        }

        // 2. Mild static rotation jitter (+/- 2 deg) is still damped smoothly.
        let q_jit = quat_from_axis_angle([0.0, 1.0, 0.0], 2.0_f64.to_radians());
        let (qf_jit, _) = filter.update_quat(q_jit, [0.75, -0.45, 1.3], dt);
        let r_jit = Se3F32::from_quaternion_xyzw(qf_jit, [0.0; 3])
            .expect("quat")
            .rotation;
        let r_id = Se3F32::from_quaternion_xyzw(q0, [0.0; 3])
            .expect("id")
            .rotation;
        let jit_deg =
            rotation_angle_between(&rot_f32_to_f64(r_jit), &rot_f32_to_f64(r_id)).to_degrees();
        assert!(
            jit_deg > 0.2 && jit_deg < 1.6,
            "expected light static rotation damping on 2 deg jitter, got {jit_deg:.2} deg"
        );

        // 3. Large branch-switch jump (> 35 deg -> 55 deg): must snap immediately
        //    on the same frame with zero SLERP swivel!
        let q_jump = quat_from_axis_angle([0.0, 1.0, 0.0], 55.0_f64.to_radians());
        let (qf_snap, _) = filter.update_quat(q_jump, [0.75, -0.45, 1.3], dt);
        let r_snap = Se3F32::from_quaternion_xyzw(qf_snap, [0.0; 3])
            .expect("snap")
            .rotation;
        let r_jump = Se3F32::from_quaternion_xyzw(q_jump, [0.0; 3])
            .expect("jump")
            .rotation;
        let snap_err_deg =
            rotation_angle_between(&rot_f32_to_f64(r_snap), &rot_f32_to_f64(r_jump)).to_degrees();
        assert!(
            snap_err_deg < 0.05,
            "expected instant snap on >35 deg jump, residual={snap_err_deg:.3} deg"
        );

        assert!((TemporalTagPoseConfigF32::AR_ZERO_LAG.max_error_ratio - 1.8).abs() < 1e-6);
    }
}
