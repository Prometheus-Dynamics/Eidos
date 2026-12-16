//! Heading about up from raw IMU samples, the heading `eidos:localization.imu_fuse` fuses.
//!
//! The heading is the board's turn about the world's up axis, counter-clockwise seen from
//! above, in radians, from an arbitrary zero (the first sample's heading is 0). It does not
//! come from an Euler angle of an orientation: a ZYX yaw is a turn about the chip's z axis,
//! which is no heading when the chip is mounted with z level, and is near gimbal lock when
//! the chip's x axis points up.
//!
//! The method:
//!
//! - **Up** in the board frame from the accelerometer's specific force (at rest it reads
//!   +g along up). Between readings that are trusted, up is carried by the gyro (rotated
//!   by minus the bias-corrected turn of each step). A reading moves up toward its own
//!   direction (time constant [`UP_TIME_CONSTANT_S`]) only when its magnitude is within
//!   [`UP_GATE`] of g, so accelerating or turning hard does not tilt it.
//! - **Heading** is the integral of `omega . up - bias_up` (trapezoid rule): the gyro's
//!   rate about up, which is the same for every frame fixed to the board, so the heading
//!   needs no mount to be right.
//! - **Gyro bias** is learnt while the board is still: the samples are taken in windows of
//!   [`STILL_WINDOW_NS`]; a window whose mean rate is small, whose rate and acceleration
//!   scatter is small and whose mean acceleration is g long is still. Its mean rate is the
//!   bias (averaged over every still window, older ones fading over [`BIAS_MEMORY_S`]), its
//!   mean acceleration sets up, and its heading is integrated again with the new bias, so
//!   the heading of a still board stays flat.
//! - **History**: the last [`HISTORY_NS`] of heading and up, so a camera frame gets the
//!   heading and up at its own timestamp by interpolation, never the latest sample's.
//!
//! - **Sigma** of the heading from the gyro noise, the learnt bias's spread over the time
//!   since the last still window, and an optional scale error ([`HeadingConfig`]); a fix from
//!   elsewhere ([`HeadingEstimator::set_reference`]) sets heading and sigma.
//! - **Sigma of up** ([`HeadingEstimator::up`]): the low-pass of the gated readings' noise,
//!   growing with the gyro's noise and the bias's spread over the time since the last gated
//!   reading, plus two terms the readings cannot show: the accelerometer's offset
//!   ([`HeadingConfig::accel_bias`]) and the rig's own acceleration in readings taken as
//!   gravity ([`HeadingConfig::accel_motion`]: a rig speeding up gently passes the gate and
//!   the still test).
//!
//! The accelerometer may read m/s^2 or g: the first reading's magnitude picks the unit (under
//! 3 means g). Gyro and accelerometer readings may come as separate streams at their own
//! rates and stamps ([`HeadingEstimator::push_gyro`], [`HeadingEstimator::push_accel`], fed
//! in stamp order, or a provider batch with [`HeadingEstimator::push_batch`]), or paired
//! ([`HeadingEstimator::push`]). Readings arrive in the IMU's axes; `board_from_imu` turns
//! up and the bias into the board frame (identity when the provider already rotates samples
//! into board axes, as with batches). Each stream's stamps must increase; a reading that
//! does not is ignored. A gap between stamps is integrated across from the stamps (no fixed
//! rate is assumed); one longer than 50 ms restarts the still window.

use std::collections::VecDeque;

use eidos_calibration::RotationMatrix3;

use super::ImuBatch;

/// How much heading and up history the estimator keeps, in nanoseconds (2 s).
pub const HISTORY_NS: u64 = 2_000_000_000;
/// Entries the history holds at most: 2 s at 2 kHz. A faster IMU keeps a shorter history.
const HISTORY_CAPACITY: usize = 4096;
/// Standard gravity, m/s^2.
const STANDARD_GRAVITY_M_S2: f64 = 9.80665;
/// Under this first-sample magnitude the accelerometer reads g, not m/s^2.
const G_UNIT_BELOW: f64 = 3.0;
/// Length of a still-detection window.
pub const STILL_WINDOW_NS: u64 = 100_000_000;
/// A still window needs at least this many gyro readings.
const STILL_MIN_SAMPLES: u32 = 5;
/// A still window needs at least this many accelerometer readings.
const STILL_MIN_ACCEL_SAMPLES: u32 = 3;
/// Largest mean rate of a still window before any bias is known, rad/s (about 2.9 deg/s,
/// above a MEMS gyro's turn-on offset).
pub const STILL_RATE_FIRST_RAD_S: f64 = 0.05;
/// Largest mean rate, less the known bias, of a still window, rad/s (about 0.6 deg/s).
pub const STILL_RATE_RAD_S: f64 = 0.01;
/// Largest rate scatter (RMS about the window's mean) of a still window, rad/s.
const STILL_RATE_SPREAD_RAD_S: f64 = 0.05;
/// Largest `| |mean a| / g - 1 |` of a still window.
const STILL_GRAVITY_TOLERANCE: f64 = 0.02;
/// Largest acceleration scatter (RMS about the window's mean) of a still window, in g.
const STILL_ACCEL_SPREAD_G: f64 = 0.03;
/// A moving sample corrects up only when `| |a| / g - 1 |` is under this.
pub const UP_GATE: f64 = 0.01;
/// Time constant of a moving sample's pull of up toward its acceleration.
pub const UP_TIME_CONSTANT_S: f64 = 2.0;
/// Older still windows' weight in the bias fades with this time constant.
pub const BIAS_MEMORY_S: f64 = 60.0;
/// A query past the newest sample extrapolates its rate by at most this long.
pub(super) const MAX_EXTRAPOLATION_NS: u64 = 50_000_000;
/// A gap longer than this between samples starts a new still window.
const MAX_STILL_GAP_NS: u64 = 50_000_000;

/// Settings of the heading's uncertainty (`sigma_heading_rad`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadingConfig {
    /// Gyro white-noise density, rad/s/sqrt(Hz). Default 0.014 deg/s/sqrt(Hz), the
    /// figure measured on the target board's gyro.
    pub gyro_noise_density: f64,
    /// Gyro sensitivity (scale factor) error, as a fraction, one sigma: the heading's sigma
    /// grows by this share of the angle turned about up. Default 0 (the rendered drive's
    /// simulated gyros have none). Set it from the gyro datasheet's sensitivity tolerance
    /// (e.g. 0.01 for +/-1 %; a misaligned mount adds to it) or measure it with a spin test
    /// (several full turns against a known angle).
    pub scale_error: f64,
    /// Spread of the gyro bias before any still window, rad/s. Default 0.3 deg/s.
    pub bias_prior: f64,
    /// Spread (one sigma) of the yaw acceleration, rad/s^2, for a heading carried past the
    /// newest gyro reading at its rate: adds `yaw_accel_sigma * ahead^2 / 2`. Default
    /// 30 rad/s^2, fitted on the rendered drive (the robot reaches 44 rad/s^2 starting and
    /// stopping turns) so every frame up to 20 ms ahead falls within two sigma. Set it from
    /// the platform's largest yaw acceleration (about two thirds of it).
    pub yaw_accel_sigma: f64,
    /// Accelerometer white-noise density, in g/sqrt(Hz) (a share of gravity), for up's
    /// sigma. Default 175 ug/sqrt(Hz), the target board's accelerometer's datasheet figure.
    pub accel_noise_density: f64,
    /// Accelerometer offset left after calibration, in g, one sigma: up's sigma never falls
    /// below its tilt (`accel_bias` radians). Default 0.003 g (0.17 deg; the rendered drive's
    /// simulated offsets are 0.03 m/s^2). An accelerometer used without an offset
    /// calibration should take its datasheet offset (e.g. 0.02 g, 1.1 deg).
    pub accel_bias: f64,
    /// The rig's own horizontal acceleration in the readings up is taken from, in g, one
    /// sigma: a reading within [`UP_GATE`] of g, or a still window's mean (within 2 % of g),
    /// may still carry a gentle speed-up, which tilts up by `accel_motion` radians and no
    /// test of the readings can tell. Default 0.01 g (0.57 deg), fitted on the rendered drive
    /// (its front board's up is off by up to 0.65 deg after the robot speeds up from rest).
    pub accel_motion: f64,
}

impl Default for HeadingConfig {
    fn default() -> Self {
        Self {
            gyro_noise_density: 0.014_f64.to_radians(),
            scale_error: 0.0,
            bias_prior: 0.3_f64.to_radians(),
            yaw_accel_sigma: 30.0,
            accel_noise_density: 175e-6,
            accel_bias: 0.003,
            accel_motion: 0.01,
        }
    }
}

/// The largest tilt a reading the up gate ([`UP_GATE`]) lets through can carry from the
/// rig's own horizontal acceleration: `|f| = g / cos(tilt)` within `UP_GATE` of g. The
/// spread of up from a single reading.
fn gate_tilt_rad() -> f64 {
    (1.0 / (1.0 + UP_GATE)).acos()
}

/// Whether a [`HeadingEstimate`] is usable, and why not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadingStatus {
    /// Inside the history, with the gyro bias learnt.
    Valid,
    /// Past the newest gyro reading by `ahead_ns` (at most 50 ms), with the gyro bias
    /// learnt: the newest rate carries the heading, and the sigma grows with the time
    /// carried ([`HeadingConfig::yaw_accel_sigma`] and the newest reading's noise). Usable.
    Extrapolated {
        /// How far past the newest gyro reading, nanoseconds.
        ahead_ns: u64,
    },
    /// No gyro reading taken yet (everything else in the estimate is zero, up is +z).
    NoSamples,
    /// No still window seen yet, so the gyro bias is not known: the heading drifts by the
    /// whole bias (the values are given, with `sigma_heading_rad` from the bias prior).
    NoBias,
    /// Before the oldest kept reading (the oldest is given) or more than 50 ms past the
    /// newest (the newest rate carries it for 50 ms).
    OutsideHistory,
}

/// The heading and up at one instant ([`HeadingEstimator::estimate`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadingEstimate {
    /// Turn about up, radians, counter-clockwise seen from above, continuous (not wrapped):
    /// from the first reading, or from the last [`HeadingEstimator::set_reference`].
    pub heading_rad: f64,
    /// Rate about up with the learnt bias removed, rad/s.
    pub yaw_rate_rad_s: f64,
    /// World up as a unit vector in the board's axes.
    pub up_board: [f64; 3],
    /// One standard deviation of `heading_rad` since its zero (the first reading or the
    /// last reference), radians.
    pub sigma_heading_rad: f64,
    /// Whether the estimate is usable.
    pub status: HeadingStatus,
}

impl HeadingEstimate {
    /// True when the estimate is usable: [`HeadingStatus::Valid`] or
    /// [`HeadingStatus::Extrapolated`].
    pub fn valid(&self) -> bool {
        matches!(
            self.status,
            HeadingStatus::Valid | HeadingStatus::Extrapolated { .. }
        )
    }
}

/// World up at one instant with its uncertainty ([`HeadingEstimator::up`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UpEstimate {
    /// World up as a unit vector in the board's axes (as [`HeadingEstimate::up_board`]).
    pub up_board: [f64; 3],
    /// One standard deviation of the angle between `up_board` and the true up, radians.
    pub sigma_rad: f64,
    /// The heading's status at the same time; up does not need the gyro bias, so
    /// [`HeadingStatus::NoBias`] is usable here ([`Self::valid`]).
    pub status: HeadingStatus,
}

impl UpEstimate {
    /// True when up is usable: [`HeadingStatus::Valid`], [`HeadingStatus::Extrapolated`] or
    /// [`HeadingStatus::NoBias`] (the bias's prior spread is in the sigma).
    pub fn valid(&self) -> bool {
        matches!(
            self.status,
            HeadingStatus::Valid | HeadingStatus::Extrapolated { .. } | HeadingStatus::NoBias
        )
    }
}

#[derive(Clone, Copy, Debug)]
struct Entry {
    t_ns: u64,
    heading: f64,
    /// Raw gyro rate about up (bias not removed), rad/s.
    rate_up: f64,
    /// Up in the IMU frame.
    up: [f64; 3],
    /// Variance of up's angle at this reading, rad^2 (without the accelerometer offset).
    up_var: f64,
    /// The last gated accelerometer reading at or before this one (`None` before any).
    up_ns: Option<u64>,
    /// Uncertainty at this reading.
    cov: Cov,
    /// A still window closed at this reading.
    still: Option<StillClose>,
}

/// A still window that closed at a reading: where it started, and the share of the old
/// bias's error left in the new bias (`1 - k`, `k` the window's share of the still time).
#[derive(Clone, Copy, Debug)]
struct StillClose {
    start_ns: u64,
    keep: f64,
}

/// The heading's uncertainty, kept with each reading: the joint spread of the heading error
/// and the error of the gyro bias about up (a still window's bias also sets the heading's
/// drift after it, so the two are correlated across windows).
#[derive(Clone, Copy, Debug, Default)]
struct Cov {
    /// Variance of the heading since the reference, rad^2 (without the scale term).
    hh: f64,
    /// Covariance of the heading error and the bias error about up, rad^2/s.
    hb: f64,
    /// Variance of the bias error about up, (rad/s)^2, after this reading.
    bb: f64,
    /// Angle turned about up since the reference (absolute), radians.
    psi: f64,
}

#[derive(Clone, Copy, Debug, Default)]
struct StillWindow {
    start_ns: u64,
    n_w: u32,
    sum_w: [f64; 3],
    sum_w2: f64,
    n_a: u32,
    sum_a: [f64; 3],
    sum_a2: f64,
}

/// Heading about up and up from raw gyro and accelerometer samples (the method is in the
/// module docs), with the heading's sigma.
///
/// Readings go in by time (each stream's stamps increasing): [`push_gyro`](Self::push_gyro)
/// and [`push_accel`](Self::push_accel) one at a time, [`push_batch`](Self::push_batch) for a
/// whole provider batch. [`estimate`](Self::estimate) gives heading, yaw rate, up and sigma
/// at any time in the last [`HISTORY_NS`]; [`set_reference`](Self::set_reference) ties the
/// heading to an external fix. The history has a fixed capacity: no allocation after
/// construction.
///
/// The sigma (`sigma_heading_rad`) of the heading since its zero comes from the joint spread
/// of the heading error `h` and the bias error about up `e`: per step `dt`, `h` grows by
/// `-e dt` and the gyro noise (`N^2 dt`, noise density `N`). `e`'s spread is the prior
/// before any still window, then `N^2 / still seconds`; a still window's new bias keeps
/// `1 - k` of the old one's error (`k` = the window's share of the still time), so the
/// heading error the old bias left stays correlated with the new bias's. On top: the scale
/// error `s` of the angle turned (`(s psi)^2`), and past the newest reading the carry at its
/// rate. A reference sets the sigma to its own, uncorrelated with the bias. The settings are
/// in [`HeadingConfig`].
///
/// One instance per board gives both the heading ([`HeadingEstimator::estimate`]) and up
/// with its sigma ([`HeadingEstimator::up`], the same estimate's up) at any instant of its
/// history: in a graph, `eidos:localization.imu_attitude` runs it and feeds the pose nodes'
/// `up_prior` and the fusion nodes' `heading`.
///
/// ```
/// use eidos_daedalus::localization::{HeadingEstimator, HeadingStatus};
///
/// // Readings in board axes (z up here), so the default (identity) mount.
/// let mut est = HeadingEstimator::default();
/// // Still for 0.5 s, so the gyro bias is learnt, then turning at 0.5 rad/s for 1 s.
/// for k in 0..=1500u64 {
///     let t_ns = k * 1_000_000;
///     let rate = if k <= 500 { 0.0 } else { 0.5 };
///     est.push_accel(t_ns, [0.0, 0.0, 9.81]);
///     est.push_gyro(t_ns, [0.001, 0.0, rate + 0.002]); // with a small bias
/// }
/// let e = est.estimate(1_500_000_000);
/// assert_eq!(e.status, HeadingStatus::Valid);
/// assert!((e.heading_rad - 0.5).abs() < 1e-3);
/// assert!(e.sigma_heading_rad > 0.0);
///
/// // The same instance, pushed once, gives up at the same instant: the estimate's up, with
/// // its sigma (one estimator per board feeds both the heading and the up prior).
/// let up = est.up(1_500_000_000);
/// assert!(up.valid());
/// assert_eq!(est.estimate_and_up(1_500_000_000), (e, up));
/// assert_eq!(up.up_board, e.up_board);
/// assert_eq!(up.status, e.status);
/// assert!(up.sigma_rad > 0.0 && up.sigma_rad < 1f64.to_radians());
///
/// // A fix says the heading was 1.2 rad at 1.4 s, to 0.5 deg.
/// est.set_reference(1_400_000_000, 1.2, 0.5_f64.to_radians());
/// assert!((est.estimate(1_500_000_000).heading_rad - 1.25).abs() < 1e-3);
/// ```
#[derive(Clone, Debug)]
pub struct HeadingEstimator {
    board_from_imu: RotationMatrix3,
    config: HeadingConfig,
    /// 1 or standard gravity once the first acceleration picked the unit; 0 before.
    gravity: f64,
    up: [f64; 3],
    /// Variance of up's angle, rad^2 (without the accelerometer offset).
    up_var: f64,
    /// The last accelerometer reading that moved up (gated, or a still window's mean).
    up_ns: Option<u64>,
    last_accel_ns: Option<u64>,
    bias: [f64; 3],
    /// Still time the bias is averaged over (older windows fading), seconds.
    bias_seconds: f64,
    bias_learnt: bool,
    last_bias_ns: u64,
    last_gyro: [f64; 3],
    heading: f64,
    /// Added to every heading given out (set by `set_reference`).
    heading_offset: f64,
    /// Uncertainty at the newest reading.
    cov: Cov,
    /// Time of the last reference, if any.
    ref_ns: Option<u64>,
    history: VecDeque<Entry>,
    window: StillWindow,
}

impl Default for HeadingEstimator {
    fn default() -> Self {
        Self::new(IDENTITY)
    }
}

const IDENTITY: RotationMatrix3 = RotationMatrix3 {
    m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
};

impl HeadingEstimator {
    /// An estimator for an IMU mounted as `board_from_imu` (IMU axes to board axes; identity
    /// when the samples are already in board axes), with the default [`HeadingConfig`].
    pub fn new(board_from_imu: RotationMatrix3) -> Self {
        Self::with_config(board_from_imu, HeadingConfig::default())
    }

    /// An estimator with its own uncertainty settings.
    pub fn with_config(board_from_imu: RotationMatrix3, config: HeadingConfig) -> Self {
        Self {
            board_from_imu,
            config,
            gravity: 0.0,
            up: [0.0, 0.0, 1.0],
            up_var: 0.0,
            up_ns: None,
            last_accel_ns: None,
            bias: [0.0; 3],
            bias_seconds: 0.0,
            bias_learnt: false,
            last_bias_ns: 0,
            last_gyro: [0.0; 3],
            heading: 0.0,
            heading_offset: 0.0,
            cov: Cov::default(),
            ref_ns: None,
            history: VecDeque::with_capacity(HISTORY_CAPACITY),
            window: StillWindow::default(),
        }
    }

    /// Replaces the IMU's mount. Heading and bias are kept: they do not depend on it.
    pub fn set_board_from_imu(&mut self, board_from_imu: RotationMatrix3) {
        self.board_from_imu = board_from_imu;
    }

    /// Forgets every sample and the learnt bias, keeping the history's storage.
    pub fn reset(&mut self) {
        let (board_from_imu, config) = (self.board_from_imu, self.config);
        let mut history = std::mem::take(&mut self.history);
        history.clear();
        *self = Self {
            history,
            ..Self::with_config(board_from_imu, config)
        };
    }

    /// The uncertainty settings.
    pub fn config(&self) -> HeadingConfig {
        self.config
    }

    /// The newest gyro sample's timestamp, if any was taken.
    pub fn newest_ns(&self) -> Option<u64> {
        self.history.back().map(|e| e.t_ns)
    }

    /// The learnt gyro bias in the board frame (rad/s), once a still window was seen.
    pub fn gyro_bias_board(&self) -> Option<[f64; 3]> {
        self.bias_learnt
            .then(|| mat_vec(&self.board_from_imu, self.bias))
    }

    /// Takes a gyro and an accelerometer reading stamped together: the acceleration first,
    /// then the rate. Returns whether the rate was used (see [`push_gyro`](Self::push_gyro)).
    pub fn push(&mut self, t_ns: u64, gyro: [f64; 3], accel: [f64; 3]) -> bool {
        self.push_accel(t_ns, accel);
        self.push_gyro(t_ns, gyro)
    }

    /// Takes one accelerometer reading (specific force, m/s^2 or g, in the IMU's axes).
    /// Accelerometer stamps must increase among themselves; they need not match the gyro's.
    /// The first reading gives up and the unit; later ones pull up toward their direction
    /// when their magnitude is near g, and feed the still-window test. Returns false when the
    /// reading is not used (not finite, zero, or not after the previous reading).
    pub fn push_accel(&mut self, t_ns: u64, accel: [f64; 3]) -> bool {
        let a_norm = norm(accel);
        if !(accel.iter().all(|v| v.is_finite()) && a_norm > 1e-9) {
            return false;
        }
        if self.last_accel_ns.is_some_and(|last| t_ns <= last) {
            return false;
        }
        let a_dir = scale(accel, a_norm.recip());
        match self.last_accel_ns {
            None => {
                self.gravity = if a_norm < G_UNIT_BELOW {
                    1.0
                } else {
                    STANDARD_GRAVITY_M_S2
                };
                if self.history.is_empty() {
                    self.up = a_dir;
                    // One reading, perhaps taken while accelerating: up to the gate's tilt.
                    self.up_var = gate_tilt_rad().powi(2);
                    self.up_ns = Some(t_ns);
                }
            }
            Some(last) => {
                if !self.history.is_empty() && (a_norm / self.gravity - 1.0).abs() < UP_GATE {
                    let dt = (t_ns - last) as f64 * 1e-9;
                    let k = (dt / UP_TIME_CONSTANT_S).min(1.0);
                    let up = [
                        self.up[0] + k * (a_dir[0] - self.up[0]),
                        self.up[1] + k * (a_dir[1] - self.up[1]),
                        self.up[2] + k * (a_dir[2] - self.up[2]),
                    ];
                    self.up = normalized(up).unwrap_or(self.up);
                    // The low-pass of one reading's noise over the step (the rig's own
                    // acceleration is `accel_motion`, added in `up`).
                    let reading_var = if dt > 0.0 {
                        self.config.accel_noise_density.powi(2) / dt
                    } else {
                        0.0
                    };
                    self.up_var = (1.0 - k).powi(2) * self.up_var + k * k * reading_var;
                    self.up_ns = Some(t_ns);
                }
            }
        }
        self.last_accel_ns = Some(t_ns);
        let w = &mut self.window;
        w.n_a += 1;
        for (s, a) in w.sum_a.iter_mut().zip(accel) {
            *s += a;
        }
        w.sum_a2 += dot(accel, accel);
        true
    }

    /// Takes one gyro reading (rad/s in the IMU's axes). Gyro stamps must increase; the
    /// heading integrates from stamp to stamp (trapezoid), gaps included. Returns false when
    /// the reading is not used (not finite, no acceleration yet to give up, or not after the
    /// newest gyro reading).
    pub fn push_gyro(&mut self, t_ns: u64, gyro: [f64; 3]) -> bool {
        if !gyro.iter().all(|v| v.is_finite()) || self.gravity == 0.0 {
            return false;
        }
        let Some(last) = self.history.back().copied() else {
            self.heading = 0.0;
            self.last_gyro = gyro;
            self.cov = Cov {
                bb: self.bias_variance(),
                ..Cov::default()
            };
            self.history.push_back(Entry {
                t_ns,
                heading: 0.0,
                rate_up: dot(gyro, self.up),
                up: self.up,
                up_var: self.up_var,
                up_ns: self.up_ns,
                cov: self.cov,
                still: None,
            });
            self.window = StillWindow {
                start_ns: t_ns,
                ..StillWindow::default()
            };
            return true;
        };
        if t_ns <= last.t_ns {
            return false;
        }
        let dt_ns = t_ns - last.t_ns;
        let dt = dt_ns as f64 * 1e-9;

        // Carry up by the step's bias-corrected turn.
        let turn = [
            0.5 * (gyro[0] + self.last_gyro[0]) - self.bias[0],
            0.5 * (gyro[1] + self.last_gyro[1]) - self.bias[1],
            0.5 * (gyro[2] + self.last_gyro[2]) - self.bias[2],
        ];
        self.up = normalized(rotate(self.up, scale(turn, -dt))).unwrap_or(self.up);

        let rate_up = dot(gyro, self.up);
        self.heading += 0.5 * (rate_up + last.rate_up) * dt - dot(self.bias, self.up) * dt;
        self.last_gyro = gyro;
        let turned = (rate_up - dot(self.bias, self.up)).abs() * dt;
        self.cov = self.propagate(self.cov, dt, turned);
        let since = self
            .up_ns
            .map_or(0.0, |u| last.t_ns.saturating_sub(u) as f64 * 1e-9);
        self.up_var += self.up_growth(since, dt);
        while self.history.len() >= HISTORY_CAPACITY
            || self
                .history
                .front()
                .is_some_and(|e| e.t_ns.saturating_add(HISTORY_NS) < t_ns)
        {
            self.history.pop_front();
        }
        self.history.push_back(Entry {
            t_ns,
            heading: self.heading,
            rate_up,
            up: self.up,
            up_var: self.up_var,
            up_ns: self.up_ns,
            cov: self.cov,
            still: None,
        });

        if dt_ns > MAX_STILL_GAP_NS {
            self.window = StillWindow {
                start_ns: t_ns,
                ..StillWindow::default()
            };
            return true;
        }
        let w = &mut self.window;
        w.n_w += 1;
        for (s, g) in w.sum_w.iter_mut().zip(gyro) {
            *s += g;
        }
        w.sum_w2 += dot(gyro, gyro);
        if t_ns - w.start_ns >= STILL_WINDOW_NS {
            self.close_window(t_ns);
        }
        true
    }

    /// Ends the current still window at `t_ns` (the newest gyro reading) and starts the next.
    fn close_window(&mut self, t_ns: u64) {
        let w = self.window;
        self.window = StillWindow {
            start_ns: t_ns,
            ..StillWindow::default()
        };
        if w.n_w < STILL_MIN_SAMPLES || w.n_a < STILL_MIN_ACCEL_SAMPLES {
            return;
        }
        let n_w = f64::from(w.n_w);
        let n_a = f64::from(w.n_a);
        let mean_w = scale(w.sum_w, n_w.recip());
        let mean_a = scale(w.sum_a, n_a.recip());
        let spread_w = (w.sum_w2 / n_w - dot(mean_w, mean_w)).max(0.0).sqrt();
        let spread_a = (w.sum_a2 / n_a - dot(mean_a, mean_a)).max(0.0).sqrt();
        let mean_a_norm = norm(mean_a);
        let (reference, rate_limit) = if self.bias_learnt {
            (self.bias, STILL_RATE_RAD_S)
        } else {
            ([0.0; 3], STILL_RATE_FIRST_RAD_S)
        };
        let still = norm(sub(mean_w, reference)) < rate_limit
            && spread_w < STILL_RATE_SPREAD_RAD_S
            && (mean_a_norm / self.gravity - 1.0).abs() < STILL_GRAVITY_TOLERANCE
            && spread_a / self.gravity < STILL_ACCEL_SPREAD_G;
        if !still {
            return;
        }

        let window_s = (t_ns - w.start_ns) as f64 * 1e-9;
        if self.bias_learnt {
            let age_s = t_ns.saturating_sub(self.last_bias_ns) as f64 * 1e-9;
            self.bias_seconds *= (-age_s / BIAS_MEMORY_S).exp();
        }
        self.bias_seconds += window_s;
        let k = window_s / self.bias_seconds;
        self.bias = [
            self.bias[0] + k * (mean_w[0] - self.bias[0]),
            self.bias[1] + k * (mean_w[1] - self.bias[1]),
            self.bias[2] + k * (mean_w[2] - self.bias[2]),
        ];
        self.bias_learnt = true;
        self.last_bias_ns = t_ns;
        if let Some(up) = normalized(mean_a) {
            self.up = up;
            // The window's mean: the noise averaged over its readings (a still board adds no
            // acceleration of its own).
            self.up_var = self.config.accel_noise_density.powi(2) / window_s.max(1e-3);
            self.up_ns = Some(t_ns);
        }

        // Integrate the window's heading again with the new bias (a reference inside the
        // window keeps its heading).
        let start = self
            .history
            .iter()
            .rposition(|e| e.t_ns <= w.start_ns)
            .unwrap_or(0);
        let ref_in_window = self
            .ref_ns
            .filter(|&r| r > self.history[start].t_ns && r <= t_ns);
        let ref_before = ref_in_window.map(|r| self.interpolate(r).0);
        for j in start + 1..self.history.len() {
            let prev = self.history[j - 1];
            let e = &mut self.history[j];
            let dt = (e.t_ns - prev.t_ns) as f64 * 1e-9;
            e.heading =
                prev.heading + 0.5 * (e.rate_up + prev.rate_up) * dt - dot(self.bias, e.up) * dt;
        }
        if let (Some(r), Some(before)) = (ref_in_window, ref_before) {
            self.heading_offset -= self.interpolate(r).0 - before;
        }
        let bb = self.bias_variance();
        let close = self.history.len() - 1;
        let e = &mut self.history[close];
        self.heading = e.heading;
        e.up = self.up;
        e.up_var = self.up_var;
        e.up_ns = self.up_ns;
        e.cov.bb = bb;
        e.still = Some(StillClose {
            start_ns: w.start_ns,
            keep: 1.0 - k,
        });
        self.apply_still(close);
        self.cov = self.history[close].cov;
    }

    /// The uncertainty over the still window that closed at `history[close]` (its `cov.bb`
    /// already the new bias's), from the window's start or the reference, if later (`t0`,
    /// `T` from it). Integrated again with the new bias `e' = keep e + (1 - keep) n` (`n` the
    /// window's mean noise, spread `N^2 / window`), the heading error over the window is
    /// `T keep (n - e)`: so the first window (keep 0) adds nothing, and the new bias's error is
    /// correlated with the heading's. The readings inside the window are interpolated.
    fn apply_still(&mut self, close: usize) {
        let e = self.history[close];
        let Some(still) = e.still else {
            return;
        };
        let t0 = still
            .start_ns
            .max(self.ref_ns.unwrap_or(0))
            .max(self.history[0].t_ns);
        if t0 >= e.t_ns {
            return;
        }
        let c0 = self.interpolate(t0).3;
        let t = (e.t_ns - t0) as f64 * 1e-9;
        let window_s = (e.t_ns - still.start_ns) as f64 * 1e-9;
        let mean_var = self.config.gyro_noise_density.powi(2) / window_s;
        let keep = still.keep;
        let tk = t * keep;
        let c1 = Cov {
            hh: c0.hh - 2.0 * tk * c0.hb + tk * tk * (c0.bb + mean_var),
            hb: keep * c0.hb - tk * keep * c0.bb + tk * (1.0 - keep) * mean_var,
            bb: e.cov.bb,
            psi: e.cov.psi,
        };
        let lo = self.history.partition_point(|x| x.t_ns <= t0);
        for j in lo..close {
            let f = (self.history[j].t_ns - t0) as f64 / (e.t_ns - t0) as f64;
            let c = &mut self.history[j].cov;
            c.hh = c0.hh + f * (c1.hh - c0.hh);
            c.hb = c0.hb + f * (c1.hb - c0.hb);
        }
        self.history[close].cov = c1;
    }

    /// Squared spread of the gyro bias, (rad/s)^2: the noise averaged over the still time,
    /// or the prior before any still window.
    fn bias_variance(&self) -> f64 {
        if self.bias_learnt && self.bias_seconds > 0.0 {
            self.config.gyro_noise_density.powi(2) / self.bias_seconds
        } else {
            self.config.bias_prior.powi(2)
        }
    }

    /// The uncertainty `dt` seconds after `c`, with `turned` radians turned about up in
    /// between: the heading error grows by the bias error times `dt` and by the gyro noise
    /// (`N^2 dt`), the turn adds the scale term (in [`Self::sigma_of`]).
    fn propagate(&self, c: Cov, dt: f64, turned: f64) -> Cov {
        Cov {
            hh: c.hh - 2.0 * c.hb * dt
                + c.bb * dt * dt
                + self.config.gyro_noise_density.powi(2) * dt,
            hb: c.hb - c.bb * dt,
            bb: c.bb,
            psi: c.psi + turned,
        }
    }

    /// Growth of up's variance over `dt` seconds starting `since` seconds after the last
    /// gated reading: the gyro's noise (`N^2 dt`) and the bias's spread carried over the time
    /// (`b^2 ((since + dt)^2 - since^2)`, `b^2` the bias variance per axis).
    fn up_growth(&self, since: f64, dt: f64) -> f64 {
        self.config.gyro_noise_density.powi(2) * dt
            + self.bias_variance() * ((since + dt).powi(2) - since * since)
    }

    /// The heading's standard deviation for `c`: its variance plus the scale term
    /// `(s psi)^2` (scale error `s` of the angle `psi` turned).
    fn sigma_of(&self, c: &Cov) -> f64 {
        (c.hh + (self.config.scale_error * c.psi).powi(2))
            .max(0.0)
            .sqrt()
    }

    /// Takes a whole batch: its gyro and accelerometer readings (board axes; use this with
    /// `board_from_imu` identity) merged in stamp order, an accelerometer reading before a
    /// gyro reading on the same stamp. A batch with `valid` false is skipped. Returns how
    /// many readings were used.
    pub fn push_batch(&mut self, batch: &ImuBatch) -> usize {
        if !batch.valid {
            return 0;
        }
        let (mut g, mut a, mut used) = (0, 0, 0);
        while g < batch.gyro.len() || a < batch.accel.len() {
            let take_accel = match (batch.gyro.get(g), batch.accel.get(a)) {
                (Some(gr), Some(ar)) => ar.at_ns <= gr.at_ns,
                (None, Some(_)) => true,
                _ => false,
            };
            let taken = if take_accel {
                let r = &batch.accel[a];
                a += 1;
                self.push_accel(r.at_ns, [r.x, r.y, r.z])
            } else {
                let r = &batch.gyro[g];
                g += 1;
                self.push_gyro(r.at_ns, [r.x, r.y, r.z])
            };
            used += usize::from(taken);
        }
        used
    }

    /// Sets the heading at `t_ns` to `heading_rad` with spread `sigma_rad` (an external fix,
    /// e.g. from vision): later headings are given from it, and their sigma grows from
    /// `sigma_rad`. A time before the oldest kept reading is taken as the oldest; past the
    /// newest, as the newest. Does nothing before the first gyro reading.
    pub fn set_reference(&mut self, t_ns: u64, heading_rad: f64, sigma_rad: f64) {
        let (Some(oldest), Some(newest)) = (self.history.front(), self.history.back()) else {
            return;
        };
        let t_ns = t_ns.clamp(oldest.t_ns, newest.t_ns);
        let start = self.history.partition_point(|e| e.t_ns <= t_ns) - 1;
        let here = self.interpolate(t_ns);
        self.heading_offset = heading_rad - here.0;
        let sigma2 = if sigma_rad.is_finite() {
            sigma_rad * sigma_rad
        } else {
            0.0
        };
        // The fix's error is its own (no share of the bias error); the spread grows again
        // from it over the readings after it.
        self.ref_ns = Some(t_ns);
        // `start` is at or before the fix; the fix's cov stands at its time (with `start`'s
        // bias spread), and readings after it are grown from it again.
        let mut c = Cov {
            hh: sigma2,
            hb: 0.0,
            bb: self.history[start].cov.bb,
            psi: 0.0,
        };
        self.history[start].cov = c;
        let mut prev_ns = t_ns;
        for j in start + 1..self.history.len() {
            let e = self.history[j];
            let dt = (e.t_ns - prev_ns) as f64 * 1e-9;
            let turned = (e.rate_up - dot(self.bias, e.up)).abs() * dt;
            c = self.propagate(c, dt, turned);
            prev_ns = e.t_ns;
            self.history[j].cov = c;
            if e.still.is_some() {
                self.history[j].cov.bb = e.cov.bb;
                self.apply_still(j);
                c = self.history[j].cov;
            }
        }
        self.cov = c;
    }

    /// Heading, rate, up (IMU axes) and uncertainty at `t_ns` inside the history,
    /// interpolated between the readings around it (the history is not empty): the rate
    /// linearly, so the heading along the parabola it integrates to.
    fn interpolate(&self, t_ns: u64) -> (f64, f64, [f64; 3], Cov) {
        let rate = |e: &Entry| e.rate_up - dot(self.bias, e.up);
        let hi = self
            .history
            .partition_point(|e| e.t_ns <= t_ns)
            .clamp(1, self.history.len());
        let a = self.history[hi - 1];
        if hi == self.history.len() || t_ns <= a.t_ns {
            return (a.heading, rate(&a), a.up, a.cov);
        }
        let b = self.history[hi];
        let f = (t_ns - a.t_ns) as f64 / (b.t_ns - a.t_ns) as f64;
        let lerp = |x: f64, y: f64| x + f * (y - x);
        let up = [
            lerp(a.up[0], b.up[0]),
            lerp(a.up[1], b.up[1]),
            lerp(a.up[2], b.up[2]),
        ];
        // The rate is linear between the readings (as the trapezoid integrates it), so the
        // heading follows a parabola through both: the chord plus its bow.
        let (ra, rb) = (rate(&a), rate(&b));
        let dt = (b.t_ns - a.t_ns) as f64 * 1e-9;
        (
            lerp(a.heading, b.heading) + 0.5 * dt * (rb - ra) * (f * f - f),
            lerp(ra, rb),
            normalized(up).unwrap_or(a.up),
            Cov {
                hh: lerp(a.cov.hh, b.cov.hh),
                hb: lerp(a.cov.hb, b.cov.hb),
                bb: a.cov.bb,
                psi: lerp(a.cov.psi, b.cov.psi),
            },
        )
    }

    /// Heading, yaw rate, up and the heading's sigma at `t_ns`, interpolated between the
    /// readings around it (never just the newest reading). Past the newest reading the
    /// newest rate carries the heading for at most 50 ms; before the oldest kept reading the
    /// oldest is given. [`HeadingEstimate::status`] says whether it is usable.
    pub fn estimate(&self, t_ns: u64) -> HeadingEstimate {
        let (Some(oldest), Some(newest)) = (self.history.front(), self.history.back()) else {
            return HeadingEstimate {
                heading_rad: 0.0,
                yaw_rate_rad_s: 0.0,
                up_board: [0.0, 0.0, 1.0],
                sigma_heading_rad: 0.0,
                status: HeadingStatus::NoSamples,
            };
        };
        let (mut heading, rate, up, mut cov) = self.interpolate(t_ns);
        let mut outside = t_ns < oldest.t_ns;
        let mut ahead_ns = 0;
        let mut carry_var = 0.0;
        if t_ns > newest.t_ns {
            ahead_ns = t_ns - newest.t_ns;
            outside = ahead_ns > MAX_EXTRAPOLATION_NS;
            ahead_ns = ahead_ns.min(MAX_EXTRAPOLATION_NS);
            let ahead = ahead_ns as f64 * 1e-9;
            heading += rate * ahead;
            cov = self.propagate(cov, ahead, rate.abs() * ahead);
            // Carrying the newest rate: the turn's change of rate (`a ahead^2 / 2`, `a` the
            // yaw acceleration's spread) and the newest reading's own noise (`N^2 / step`).
            let step = self
                .history
                .len()
                .checked_sub(2)
                .map_or(0.0, |i| (newest.t_ns - self.history[i].t_ns) as f64 * 1e-9);
            let rate_var = if step > 0.0 {
                self.config.gyro_noise_density.powi(2) / step
            } else {
                0.0
            };
            carry_var = (0.5 * self.config.yaw_accel_sigma * ahead * ahead).powi(2)
                + rate_var * ahead * ahead;
        }
        let status = if outside {
            HeadingStatus::OutsideHistory
        } else if !self.bias_learnt {
            HeadingStatus::NoBias
        } else if ahead_ns > 0 {
            HeadingStatus::Extrapolated { ahead_ns }
        } else {
            HeadingStatus::Valid
        };
        let sigma = self.sigma_of(&cov);
        HeadingEstimate {
            heading_rad: heading + self.heading_offset,
            yaw_rate_rad_s: rate,
            up_board: mat_vec(&self.board_from_imu, up),
            sigma_heading_rad: (sigma * sigma + carry_var).sqrt(),
            status,
        }
    }

    /// World up in the board's axes at `t_ns` with its sigma: up as in
    /// [`estimate`](Self::estimate), and the spread of its angle from the readings around
    /// `t_ns` (past the newest, grown by the gyro's noise and the bias's spread over the time
    /// carried), with the accelerometer's offset ([`HeadingConfig::accel_bias`]) and the
    /// rig's own acceleration ([`HeadingConfig::accel_motion`]) added.
    /// [`UpEstimate::valid`] says whether it is usable.
    pub fn up(&self, t_ns: u64) -> UpEstimate {
        self.up_of(self.estimate(t_ns), t_ns)
    }

    /// [`estimate`](Self::estimate) and [`up`](Self::up) at `t_ns` from one interpolation:
    /// the same values as the two calls.
    pub fn estimate_and_up(&self, t_ns: u64) -> (HeadingEstimate, UpEstimate) {
        let e = self.estimate(t_ns);
        (e, self.up_of(e, t_ns))
    }

    /// Up's sigma at `t_ns` around `e`, the estimate at `t_ns`.
    fn up_of(&self, e: HeadingEstimate, t_ns: u64) -> UpEstimate {
        let offset = self.config.accel_bias.powi(2) + self.config.accel_motion.powi(2);
        let (Some(newest), Some(_)) = (self.history.back(), self.history.front()) else {
            return UpEstimate {
                up_board: e.up_board,
                sigma_rad: core::f64::consts::PI,
                status: e.status,
            };
        };
        let hi = self
            .history
            .partition_point(|x| x.t_ns <= t_ns)
            .clamp(1, self.history.len());
        let a = self.history[hi - 1];
        let var = if t_ns > newest.t_ns {
            let ahead = (t_ns - newest.t_ns).min(MAX_EXTRAPOLATION_NS) as f64 * 1e-9;
            let since = newest
                .up_ns
                .map_or(0.0, |u| newest.t_ns.saturating_sub(u) as f64 * 1e-9);
            newest.up_var + self.up_growth(since, ahead)
        } else if hi < self.history.len() && t_ns > a.t_ns {
            let b = self.history[hi];
            let f = (t_ns - a.t_ns) as f64 / (b.t_ns - a.t_ns) as f64;
            a.up_var + f * (b.up_var - a.up_var)
        } else {
            a.up_var
        };
        UpEstimate {
            up_board: e.up_board,
            sigma_rad: (var.max(0.0) + offset).sqrt(),
            status: e.status,
        }
    }
}

#[inline]
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

#[inline]
fn scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

#[inline]
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn normalized(a: [f64; 3]) -> Option<[f64; 3]> {
    let n = norm(a);
    (n > 1e-12 && n.is_finite()).then(|| scale(a, n.recip()))
}

#[inline]
pub(super) fn mat_vec(r: &RotationMatrix3, v: [f64; 3]) -> [f64; 3] {
    [dot(r.m[0], v), dot(r.m[1], v), dot(r.m[2], v)]
}

/// `v` turned by the rotation vector `rv` (axis times angle, Rodrigues).
#[inline]
fn rotate(v: [f64; 3], rv: [f64; 3]) -> [f64; 3] {
    let angle = norm(rv);
    if angle < 1e-12 {
        let c = cross(rv, v);
        return [v[0] + c[0], v[1] + c[1], v[2] + c[2]];
    }
    let k = scale(rv, angle.recip());
    let (s, c) = angle.sin_cos();
    let kxv = cross(k, v);
    let kv = dot(k, v) * (1.0 - c);
    [
        v[0] * c + kxv[0] * s + k[0] * kv,
        v[1] * c + kxv[1] * s + k[1] * kv,
        v[2] * c + kxv[2] * s + k[2] * kv,
    ]
}

#[cfg(test)]
mod tests;
