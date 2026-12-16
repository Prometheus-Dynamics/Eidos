//! Sensor-fused localization (`eidos:localization.imu_fuse` and
//! `eidos:localization.multi_pose_fuse`).
//!
//! Combines visual multi-tag localization ([`MultiTagPose`], from
//! `eidos:aruco.multi_tag_pose`) with live IMU readings (batches, [`ImuBatch`],
//! `lemnos:imu_batch`, or single samples, [`ImuSample`], `lemnos:imu_sample`)
//! and/or fused AHRS orientation ([`OrientationSample`], `lemnos:orientation`)
//! from Lemnos's `liblemnos_daedalus_source.so` without any cross-repo crate
//! dependency (the types are mirrored here under the same keys and field order).
//!
//! Both nodes take heading and up from one [`HeadingEstimator`] (the method is in
//! [`heading`]), fed from `imu_batch` (every gyro and accelerometer reading in
//! stamp order, in board axes) or, when no batch is wired, from the `imu`
//! samples, with the same mount config (`board_from_imu`, `rig_from_board`).
//! In a graph the estimator for a board should be one: `eidos:localization.imu_attitude`
//! ([`imu_attitude`]) runs it and gives `up` (the pose nodes' `up_prior`, the
//! fusion nodes' `up`) and `heading` (the fusion nodes' `heading`, in place of
//! their own estimator, which then stays idle):
//!
//! 1. **Gravity/tilt flip rejection**: rejects single-tag visual fixes
//!    (`inlier_tags <= 1`) whose up vector disagrees with the IMU's up (in the
//!    rig's axes through `board_from_imu` and `rig_from_board`) by more than
//!    `max_tilt_err_deg` (`imu_fuse`) or 25 deg (`multi_pose_fuse`),
//!    eliminating IPPE planar tag-flip spikes.
//! 2. **Heading-aligned complementary fusion**: the IMU heading is the turn about
//!    world up from the raw gyro and accelerometer, taken at each frame's own
//!    timestamp. Its offset to the field is the last fused orientation at a known
//!    heading; that orientation turned about the field's +z by the heading change
//!    predicts the frame, blended toward vision with shortest-hemisphere SLERP;
//!    translation is smoothed exponentially.
//! 3. **Occlusion coasting**: when visual tags drop out or are rejected, turns
//!    the last fused orientation by the heading change while holding the last
//!    valid translation for up to `max_coast_ms`, then cleanly drops to
//!    `valid = false` / standby without fabricating position drift.
//!
//! `lemnos:orientation` gives no heading in either node (its ZYX yaw is a turn
//! about the chip's z axis); only up for the flip check when no IMU sample is in.
//!
//! Readings the IMU provider reports lost (`ImuBatch::lost`, summed since the
//! last reset) are shown in `status` once nonzero: `imu_fuse` as
//! `vision+imu (lost=N)`, `multi_pose_fuse` as `..., lost=N)`.
//!
//! Steady-state execution performs **zero heap allocations**: `fused_pose` is
//! reused via [`OutputPool<MultiTagPose>`] (preserving `tags` capacity),
//! `status` returns clones of pre-allocated `Arc<String>` labels (or pooled
//! strings once readings were lost), and batches are read by reference.

#[cfg(test)]
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::sync::Arc;

use daedalus::host::HostValue;
use daedalus::prelude::{NodeConfig, Type, WireForm, node};
use eidos_calibration::{
    CalibrationStatus, RotationMatrix3, Se3Transform, Translation3, se3_compose, se3_identity,
    se3_inverse, se3_quaternion,
};

pub mod heading;
mod imu_attitude;
mod imu_heading;

pub use heading::{HeadingConfig, HeadingEstimate, HeadingEstimator, HeadingStatus, UpEstimate};
pub use imu_attitude::{
    Heading, IMU_ATTITUDE_NODE, ImuAttitudeConfig, ImuAttitudeState, UpPrior, imu_attitude,
};
use imu_heading::{ImuHeading, ImuMount, mount_rotation};

use crate::support::OutputPool;
use crate::types::{CornerSource, FrameStamp, MultiTagPose};

/// Status string emitted when visual localization is fused with live IMU/AHRS.
pub const STATUS_VISION_IMU: &str = "vision+imu";
/// Status string emitted when visual tags are occluded and IMU is coasting orientation.
pub const STATUS_IMU_COAST: &str = "imu_coast";
/// Status string emitted when visual localization is running without live IMU/AHRS.
pub const STATUS_VISION: &str = "vision";
/// Status string emitted when no valid visual fix is active and coasting has expired.
pub const STATUS_STANDBY: &str = "standby";

/// Raw 6-axis IMU reading matching Lemnos `liblemnos_daedalus_source.so`
/// (`lemnos:imu_sample`): gyro rad/s and specific force (m/s^2 or g), stamped on
/// the camera frames' clock (CLOCK_MONOTONIC).
///
/// The fusion nodes turn the readings into board axes with their
/// `board_from_imu` config. The IMU provider already rotates its samples into
/// board axes (from the board file's mount), so with it that config stays
/// identity; it is for a source that reports the chip's own axes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Type, WireForm)]
#[type_key("lemnos:imu_sample")]
pub struct ImuSample {
    pub timestamp_ns: u64,
    pub ax: f64,
    pub ay: f64,
    pub az: f64,
    pub gx: f64,
    pub gy: f64,
    pub gz: f64,
    pub temp_c: f64,
    pub valid: bool,
}

impl ImuSample {
    /// Host inspection representation of this sample.
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            (
                "timestamp_ns".to_owned(),
                HostValue::Int(self.timestamp_ns as i64),
            ),
            ("ax".to_owned(), HostValue::Float(self.ax)),
            ("ay".to_owned(), HostValue::Float(self.ay)),
            ("az".to_owned(), HostValue::Float(self.az)),
            ("gx".to_owned(), HostValue::Float(self.gx)),
            ("gy".to_owned(), HostValue::Float(self.gy)),
            ("gz".to_owned(), HostValue::Float(self.gz)),
            ("temp_c".to_owned(), HostValue::Float(self.temp_c)),
            ("valid".to_owned(), HostValue::Bool(self.valid)),
        ])
    }
}

/// One stamped IMU reading of a batch, matching the IMU provider's `lemnos:imu_reading`: gyro rad/s
/// or specific force m/s^2, in board axes, stamped on CLOCK_MONOTONIC (the frames' clock).
#[derive(Clone, Copy, Debug, Default, PartialEq, Type, WireForm)]
#[type_key("lemnos:imu_reading")]
pub struct ImuReading {
    pub at_ns: u64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// True when the stamp comes from the device clock model, false for the tick time
    /// (before the model converges). Both are used.
    pub model: bool,
}

impl ImuReading {
    /// Host inspection representation of this reading.
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            ("at_ns".to_owned(), HostValue::Int(self.at_ns as i64)),
            ("x".to_owned(), HostValue::Float(self.x)),
            ("y".to_owned(), HostValue::Float(self.y)),
            ("z".to_owned(), HostValue::Float(self.z)),
            ("model".to_owned(), HostValue::Bool(self.model)),
        ])
    }
}

/// Every IMU reading since the source's last tick, matching the IMU provider's
/// `lemnos:imu_batch` (field names and order are the wire form).
/// Gyro and accelerometer are separate streams at their own rates, never paired; each list
/// is oldest first, in board axes (the provider rotates the chip's readings itself).
#[derive(Clone, Debug, Default, PartialEq, Type, WireForm)]
#[type_key("lemnos:imu_batch")]
pub struct ImuBatch {
    /// Gyro readings, rad/s.
    pub gyro: Vec<ImuReading>,
    /// Accelerometer readings (specific force), m/s^2.
    pub accel: Vec<ImuReading>,
    /// Readings the source dropped since its last tick (the graph was too slow).
    pub lost: u32,
    /// False while the provider is unavailable.
    pub valid: bool,
}

impl ImuBatch {
    /// Host inspection representation of this batch.
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            (
                "gyro".to_owned(),
                HostValue::List(self.gyro.iter().map(ImuReading::to_host_value).collect()),
            ),
            (
                "accel".to_owned(),
                HostValue::List(self.accel.iter().map(ImuReading::to_host_value).collect()),
            ),
            ("lost".to_owned(), HostValue::Int(i64::from(self.lost))),
            ("valid".to_owned(), HostValue::Bool(self.valid)),
        ])
    }
}

/// Fused orientation reading matching Lemnos `liblemnos_daedalus_source.so`
/// (`lemnos:orientation`). `imu_fuse` takes no heading from it (its ZYX yaw is
/// a turn about the chip's z axis, no heading unless the chip's z is up); only
/// its up, for flip rejection when no IMU sample is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Type, WireForm)]
#[type_key("lemnos:orientation")]
pub struct OrientationSample {
    pub timestamp_ns: u64,
    pub qw: f64,
    pub qx: f64,
    pub qy: f64,
    pub qz: f64,
    pub roll: f64,
    pub pitch: f64,
    pub yaw: f64,
    pub valid: bool,
}

impl OrientationSample {
    /// Host inspection representation of this sample.
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            (
                "timestamp_ns".to_owned(),
                HostValue::Int(self.timestamp_ns as i64),
            ),
            ("qw".to_owned(), HostValue::Float(self.qw)),
            ("qx".to_owned(), HostValue::Float(self.qx)),
            ("qy".to_owned(), HostValue::Float(self.qy)),
            ("qz".to_owned(), HostValue::Float(self.qz)),
            ("roll".to_owned(), HostValue::Float(self.roll)),
            ("pitch".to_owned(), HostValue::Float(self.pitch)),
            ("yaw".to_owned(), HostValue::Float(self.yaw)),
            ("valid".to_owned(), HostValue::Bool(self.valid)),
        ])
    }
}

/// Configuration of `eidos:localization.imu_fuse`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct ImuFuseConfig {
    #[port(
        default = 500,
        min = 0,
        max = 10000,
        step = 50,
        description = "Maximum occlusion coast duration, turning the last pose by the IMU heading, before reverting to standby.",
        label = "Max coast",
        unit = "ms",
        group = "Fusion",
        advanced = false
    )]
    pub max_coast_ms: u32,
    #[port(
        default = 20.0,
        min = 1.0,
        max = 90.0,
        step = 1.0,
        description = "Maximum single-tag disagreement between the pose's up and the IMU's up before rejecting a flipped visual pose.",
        label = "Max tilt error",
        unit = "deg",
        group = "Fusion",
        advanced = false
    )]
    pub max_tilt_err_deg: f64,
    #[port(
        default = 0.25,
        min = 0.0,
        max = 1.0,
        step = 0.05,
        description = "Complementary filter rotational blend toward the visual pose (0 = the last pose turned by the IMU heading, 1 = vision only).",
        label = "Rotation alpha",
        group = "Fusion",
        advanced = false
    )]
    pub rot_alpha: f64,
    #[port(
        default = 0.35,
        min = 0.0,
        max = 1.0,
        step = 0.05,
        description = "Exponential smoothing factor for visual translation updates (1 = no smoothing).",
        label = "Position alpha",
        group = "Fusion",
        advanced = false
    )]
    pub pos_alpha: f64,
    #[port(
        default = true,
        description = "Reject single-tag visual poses whose up disagrees with the IMU's up beyond max_tilt_err_deg.",
        label = "Reject tag flips",
        group = "Fusion",
        advanced = false
    )]
    pub reject_flips: bool,
    #[port(
        default = 1.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the IMU chip's axes to the board's, quaternion w (normalized; all zero = identity). Identity when the IMU provider already rotates samples into board axes. Ignored when `heading` is wired (the IMU node's mount counts).",
        label = "Board from IMU qw",
        group = "Mount",
        advanced = true
    )]
    pub board_from_imu_qw: f64,
    #[port(
        default = 0.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the IMU chip's axes to the board's, quaternion x (normalized; all zero = identity). Identity when the IMU provider already rotates samples into board axes. Ignored when `heading` is wired (the IMU node's mount counts).",
        label = "Board from IMU qx",
        group = "Mount",
        advanced = true
    )]
    pub board_from_imu_qx: f64,
    #[port(
        default = 0.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the IMU chip's axes to the board's, quaternion y (normalized; all zero = identity). Identity when the IMU provider already rotates samples into board axes. Ignored when `heading` is wired (the IMU node's mount counts).",
        label = "Board from IMU qy",
        group = "Mount",
        advanced = true
    )]
    pub board_from_imu_qy: f64,
    #[port(
        default = 0.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the IMU chip's axes to the board's, quaternion z (normalized; all zero = identity). Identity when the IMU provider already rotates samples into board axes. Ignored when `heading` is wired (the IMU node's mount counts).",
        label = "Board from IMU qz",
        group = "Mount",
        advanced = true
    )]
    pub board_from_imu_qz: f64,
    #[port(
        default = 1.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the board's axes to the rig's (the camera's when the camera pose has no rig), quaternion w (normalized; all zero = identity). Used only to compare up for flip rejection; the heading needs no mount. Ignored when `heading` is wired (up then comes from the `up` input).",
        label = "Rig from board qw",
        group = "Mount",
        advanced = true
    )]
    pub rig_from_board_qw: f64,
    #[port(
        default = 0.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the board's axes to the rig's (the camera's when the camera pose has no rig), quaternion x (normalized; all zero = identity). Used only to compare up for flip rejection; the heading needs no mount. Ignored when `heading` is wired (up then comes from the `up` input).",
        label = "Rig from board qx",
        group = "Mount",
        advanced = true
    )]
    pub rig_from_board_qx: f64,
    #[port(
        default = 0.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the board's axes to the rig's (the camera's when the camera pose has no rig), quaternion y (normalized; all zero = identity). Used only to compare up for flip rejection; the heading needs no mount. Ignored when `heading` is wired (up then comes from the `up` input).",
        label = "Rig from board qy",
        group = "Mount",
        advanced = true
    )]
    pub rig_from_board_qy: f64,
    #[port(
        default = 0.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the board's axes to the rig's (the camera's when the camera pose has no rig), quaternion z (normalized; all zero = identity). Used only to compare up for flip rejection; the heading needs no mount. Ignored when `heading` is wired (up then comes from the `up` input).",
        label = "Rig from board qz",
        group = "Mount",
        advanced = true
    )]
    pub rig_from_board_qz: f64,
}

impl Default for ImuFuseConfig {
    fn default() -> Self {
        Self {
            max_coast_ms: 500,
            max_tilt_err_deg: 20.0,
            rot_alpha: 0.25,
            pos_alpha: 0.35,
            reject_flips: true,
            board_from_imu_qw: 1.0,
            board_from_imu_qx: 0.0,
            board_from_imu_qy: 0.0,
            board_from_imu_qz: 0.0,
            rig_from_board_qw: 1.0,
            rig_from_board_qx: 0.0,
            rig_from_board_qy: 0.0,
            rig_from_board_qz: 0.0,
        }
    }
}

impl ImuFuseConfig {
    /// The IMU's mount, `board_from_imu`, as a rotation (identity when the quaternion is
    /// zero or not finite).
    pub fn board_from_imu(&self) -> RotationMatrix3 {
        mount_rotation([
            self.board_from_imu_qw,
            self.board_from_imu_qx,
            self.board_from_imu_qy,
            self.board_from_imu_qz,
        ])
    }

    /// `rig_from_board` (board axes to the rig's, or the camera's when the pose has no rig) as
    /// a rotation (identity when the quaternion is zero or not finite).
    pub fn rig_from_board(&self) -> RotationMatrix3 {
        mount_rotation([
            self.rig_from_board_qw,
            self.rig_from_board_qx,
            self.rig_from_board_qy,
            self.rig_from_board_qz,
        ])
    }

    fn mount(&self) -> ImuMount {
        ImuMount {
            board_from_imu: self.board_from_imu(),
            rig_from_board: self.rig_from_board(),
        }
    }
}

/// Persistent filter state and pre-allocated outputs for [`imu_fuse`].
pub struct ImuFuseState {
    pool: OutputPool<MultiTagPose>,
    /// Status with the lost-reading count, once the provider reported any.
    status_pool: OutputPool<String>,
    status_vision_imu: Arc<String>,
    status_imu_coast: Arc<String>,
    status_vision: Arc<String>,
    status_standby: Arc<String>,
    locked: bool,
    imu: ImuHeading,
    last_visual_ns: u64,
    last_quat: [f64; 4],
    last_translation: [f64; 3],
    last_rig_from_camera: Option<Se3Transform>,
    last_cal_status: CalibrationStatus,
}

impl Default for ImuFuseState {
    fn default() -> Self {
        Self {
            pool: OutputPool::default(),
            status_pool: OutputPool::default(),
            status_vision_imu: Arc::new(STATUS_VISION_IMU.to_owned()),
            status_imu_coast: Arc::new(STATUS_IMU_COAST.to_owned()),
            status_vision: Arc::new(STATUS_VISION.to_owned()),
            status_standby: Arc::new(STATUS_STANDBY.to_owned()),
            locked: false,
            imu: ImuHeading::default(),
            last_visual_ns: 0,
            last_quat: [1.0, 0.0, 0.0, 0.0],
            last_translation: [0.0, 0.0, 0.0],
            last_rig_from_camera: None,
            last_cal_status: CalibrationStatus::Uncalibrated,
        }
    }
}

impl ImuFuseState {
    /// Clears temporal filter state while keeping pooled output buffers warm.
    pub fn reset(&mut self) {
        self.locked = false;
        self.imu.reset();
        self.last_visual_ns = 0;
        self.last_quat = [1.0, 0.0, 0.0, 0.0];
        self.last_translation = [0.0, 0.0, 0.0];
        self.last_rig_from_camera = None;
        self.last_cal_status = CalibrationStatus::Uncalibrated;
    }
}

/// `base`, or `base (lost=N)` from the pool once the IMU provider reported lost readings.
fn status_with_lost(pool: &mut OutputPool<String>, base: &Arc<String>, lost: u64) -> Arc<String> {
    if lost == 0 {
        return Arc::clone(base);
    }
    pool.fill::<!>(
        || Ok(String::with_capacity(48)),
        |out| {
            out.clear();
            let _ = write!(out, "{base} (lost={lost})");
            Ok(())
        },
    )
    .expect("infallible pool fill")
}

// ---------------------------------------------------------------------------
// Pure f64 3D quaternion / rotation helpers
// ---------------------------------------------------------------------------

#[cfg(test)]
fn wrap_pi(mut angle: f64) -> f64 {
    if !angle.is_finite() {
        return 0.0;
    }
    while angle > PI {
        angle -= 2.0 * PI;
    }
    while angle <= -PI {
        angle += 2.0 * PI;
    }
    angle
}

#[inline]
fn quat_normalize(q: [f64; 4]) -> Option<[f64; 4]> {
    if !q.iter().all(|v| v.is_finite()) {
        return None;
    }
    let norm_sq = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
    if norm_sq <= 1e-12 {
        return None;
    }
    let inv = norm_sq.sqrt().recip();
    Some([q[0] * inv, q[1] * inv, q[2] * inv, q[3] * inv])
}

#[inline]
fn quat_mul(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

#[inline]
fn quat_from_yaw(yaw: f64) -> [f64; 4] {
    let half = 0.5 * yaw;
    [half.cos(), 0.0, 0.0, half.sin()]
}

/// Intrinsic ZYX Euler (`R = Rz(yaw) * Ry(pitch) * Rx(roll)`) to unit quaternion `[w, x, y, z]`.
#[inline]
fn quat_from_euler_zyx(roll: f64, pitch: f64, yaw: f64) -> [f64; 4] {
    let (sr, cr) = (0.5 * roll).sin_cos();
    let (sp, cp) = (0.5 * pitch).sin_cos();
    let (sy, cy) = (0.5 * yaw).sin_cos();
    [
        cr * cp * cy + sr * sp * sy,
        sr * cp * cy - cr * sp * sy,
        cr * sp * cy + sr * cp * sy,
        cr * cp * sy - sr * sp * cy,
    ]
}

/// Yaw (ZYX heading about +Z) of a unit quaternion `[w, x, y, z]`: no heading unless the
/// quaternion's frame has +Z up (tests only; the nodes take heading from the IMU).
#[cfg(test)]
fn yaw_from_quat(q: [f64; 4]) -> f64 {
    let siny_cosp = 2.0 * (q[0] * q[3] + q[1] * q[2]);
    let cosy_cosp = 1.0 - 2.0 * (q[2] * q[2] + q[3] * q[3]);
    siny_cosp.atan2(cosy_cosp)
}

/// Body-frame world-up unit vector (`R^T * [0, 0, 1]`, third row of `R(q)`).
///
/// Invariant to yaw rotations about world +Z and free of Euler gimbal lock.
#[inline]
fn up_body_from_quat(q: [f64; 4]) -> [f64; 3] {
    let [w, x, y, z] = q;
    let ux = 2.0 * (x * z - w * y);
    let uy = 2.0 * (y * z + w * x);
    let uz = 1.0 - 2.0 * (x * x + y * y);
    [ux, uy, uz]
}

#[inline]
fn rot_from_quat(q: [f64; 4]) -> RotationMatrix3 {
    let [w, x, y, z] = q;
    let xx = x * x;
    let yy = y * y;
    let zz = z * z;
    let xy = x * y;
    let xz = x * z;
    let yz = y * z;
    let wx = w * x;
    let wy = w * y;
    let wz = w * z;
    RotationMatrix3 {
        m: [
            [1.0 - 2.0 * (yy + zz), 2.0 * (xy - wz), 2.0 * (xz + wy)],
            [2.0 * (xy + wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz - wx)],
            [2.0 * (xz - wy), 2.0 * (yz + wx), 1.0 - 2.0 * (xx + yy)],
        ],
    }
}

#[inline]
fn quat_from_se3(se3: &Se3Transform) -> [f64; 4] {
    let q = se3_quaternion(se3);
    quat_normalize([q.w, q.x, q.y, q.z]).unwrap_or([1.0, 0.0, 0.0, 0.0])
}

/// Shortest-hemisphere spherical linear interpolation between unit quaternions.
#[inline]
fn quat_slerp(a: [f64; 4], b: [f64; 4], alpha: f64) -> [f64; 4] {
    let t = alpha.clamp(0.0, 1.0);
    if t <= 0.0 {
        return a;
    }
    if t >= 1.0 {
        return b;
    }
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let mut b_adj = b;
    if dot < 0.0 {
        dot = -dot;
        b_adj = [-b[0], -b[1], -b[2], -b[3]];
    }
    if dot > 0.9995 {
        let out = [
            a[0] + t * (b_adj[0] - a[0]),
            a[1] + t * (b_adj[1] - a[1]),
            a[2] + t * (b_adj[2] - a[2]),
            a[3] + t * (b_adj[3] - a[3]),
        ];
        return quat_normalize(out).unwrap_or(b_adj);
    }
    let theta_0 = dot.clamp(-1.0, 1.0).acos();
    let sin_theta_0 = theta_0.sin();
    let theta = theta_0 * t;
    let s0 = (theta_0 - theta).sin() / sin_theta_0;
    let s1 = theta.sin() / sin_theta_0;
    let out = [
        s0 * a[0] + s1 * b_adj[0],
        s0 * a[1] + s1 * b_adj[1],
        s0 * a[2] + s1 * b_adj[2],
        s0 * a[3] + s1 * b_adj[3],
    ];
    quat_normalize(out).unwrap_or(b_adj)
}

/// Extracts a normalized unit quaternion from a valid [`OrientationSample`].
#[inline]
fn orientation_quat(sample: &OrientationSample) -> Option<[f64; 4]> {
    if !sample.valid {
        return None;
    }
    if let Some(q) = quat_normalize([sample.qw, sample.qx, sample.qy, sample.qz]) {
        return Some(q);
    }
    if sample.roll.is_finite() && sample.pitch.is_finite() && sample.yaw.is_finite() {
        return quat_normalize(quat_from_euler_zyx(sample.roll, sample.pitch, sample.yaw));
    }
    None
}

/// Extracts a normalized body-frame gravity/up unit vector from accelerometer readings.
///
/// Works identically whether the IMU reports `m/s^2` (~9.81) or `g` (~1.0).
#[inline]
fn accel_up_body(sample: &ImuSample) -> Option<[f64; 3]> {
    if !sample.valid {
        return None;
    }
    if !(sample.ax.is_finite() && sample.ay.is_finite() && sample.az.is_finite()) {
        return None;
    }
    let norm = (sample.ax * sample.ax + sample.ay * sample.ay + sample.az * sample.az).sqrt();
    // Accept both g-units (~1.0) and SI m/s^2 (~9.81), rejecting free-fall or extreme impacts.
    if !(0.2..=30.0).contains(&norm) {
        return None;
    }
    let inv = norm.recip();
    Some([sample.ax * inv, sample.ay * inv, sample.az * inv])
}

/// Geodesic tilt disagreement in degrees between two body-frame up vectors.
#[inline]
fn tilt_error_deg(up_a: [f64; 3], up_b: [f64; 3]) -> f64 {
    let dot = (up_a[0] * up_b[0] + up_a[1] * up_b[1] + up_a[2] * up_b[2]).clamp(-1.0, 1.0);
    dot.acos().to_degrees()
}

/// Chooses a monotonic clock sample in nanoseconds, preferring sensor timestamps
/// whenever present so visual and coast ticks share a single clock epoch.
#[inline]
fn current_clock_ns(
    camera_pose: Option<&MultiTagPose>,
    imu: Option<&ImuSample>,
    orientation: Option<&OrientationSample>,
    batch_ns: Option<u64>,
) -> u64 {
    if let Some(o) = orientation.filter(|o| o.valid && o.timestamp_ns > 0) {
        return o.timestamp_ns;
    }
    if let Some(s) = imu.filter(|s| s.valid && s.timestamp_ns > 0) {
        return s.timestamp_ns;
    }
    if let Some(t) = batch_ns.filter(|&t| t > 0) {
        return t;
    }
    camera_pose.map_or(0, |p| p.stamp.timestamp_ns)
}

/// The newest reading this tick brought: the batch's, else (wired) the IMU node's.
fn tick_newest_ns(batch: Option<&ImuBatch>, heading: Option<&Heading>) -> Option<u64> {
    batch_newest_ns(batch).or_else(|| heading.map(|h| h.newest_ns).filter(|&t| t > 0))
}

/// The newest reading's stamp of a valid batch that carries any.
fn batch_newest_ns(batch: Option<&ImuBatch>) -> Option<u64> {
    let b = batch.filter(|b| b.valid)?;
    let g = b.gyro.last().map(|r| r.at_ns);
    let a = b.accel.last().map(|r| r.at_ns);
    g.max(a)
}

#[inline]
fn write_se3_into_multi_tag(
    out: &mut eidos_calibration::MultiTagPose,
    q: [f64; 4],
    t: [f64; 3],
    rig_from_camera: Option<Se3Transform>,
) {
    let fused_se3 = Se3Transform {
        rotation: rot_from_quat(q),
        translation: Translation3 {
            x: t[0],
            y: t[1],
            z: t[2],
        },
    };
    if let Some(rfc) = rig_from_camera {
        let ref_from_cam = se3_compose(fused_se3, rfc);
        out.reference_from_rig = Some(fused_se3);
        out.reference_from_camera = ref_from_cam;
        out.camera_from_reference = se3_inverse(ref_from_cam);
    } else {
        out.reference_from_rig = None;
        out.reference_from_camera = fused_se3;
        out.camera_from_reference = se3_inverse(fused_se3);
    }
}

/// Fuses visual multi-tag localization with the IMU's heading about up for
/// tag-flip rejection, heading-aligned complementary smoothing, and short-term
/// occlusion coasting.
///
/// Heading is the board's turn about the world's up axis, from the raw gyro and
/// accelerometer readings on `imu_batch` (or, when no batch is wired, the samples
/// on `imu`) ([`HeadingEstimator`]): up from the
/// accelerometer, carried by the gyro, and the gyro's rate about up less its
/// bias, learnt while the board is still. Each camera frame takes the heading and
/// up at its own timestamp from a 2 s history. The heading's offset to the field
/// is the last fused orientation at a known heading: the next frame's prediction
/// is that orientation turned about the field's +z by the heading change since,
/// so the reference frame's +z must be up. Up (turned by `board_from_imu` and
/// `rig_from_board`) is compared with each single-tag pose's up to reject flips.
///
/// `orientation` (an AHRS quaternion in the chip's axes) is accepted, but gives no
/// heading: a ZYX yaw of a chip orientation is no heading when the chip's axes are
/// not the world's (with the chip's x axis up it is near gimbal lock). Its up
/// (turned by the mounts) is used for flip rejection when no IMU sample is in.
///
/// With `imu_batch` wired, every reading of each batch goes in by stamp (gyro
/// and accelerometer are separate streams; gaps are integrated across from the
/// stamps), the `imu` port no longer feeds the heading, and every tick fuses
/// while the newest batch was valid: frames up to 50 ms past the newest reading
/// are carried at its rate, later ones hold the pose until batches resume (the
/// heading then continues from the same anchor). Without batches every IMU sample should reach the
/// node (a queued edge): the heading integrates the samples it sees, and a tick
/// with a valid IMU sample or orientation fuses (`vision+imu`) and may coast; a
/// tick with neither runs vision only, as before.
///
/// With `heading` wired (`eidos:heading`, from `eidos:localization.imu_attitude`, one
/// estimator per board), the node runs on it in place of its own estimator, which is then
/// never fed or queried: heading at the frame's time (another time within 50 ms carried by
/// its yaw rate), `live` and `lost` from it, the clock from its `newest_ns`, and up for flip
/// rejection from `up` (`eidos:up_prior`, the same node's) only. The mount fields
/// (`board_from_imu_*`, `rig_from_board_*`) are then ignored; set them on the IMU node. On
/// the same readings and frames the output is the same, bit for bit, as with `imu_batch`
/// wired here. Once a heading came, a tick without one keeps the last (as a tick without a
/// batch does). Unwired, the node is as before.
#[node(
    id = "eidos:localization.imu_fuse",
    summary = "Fuses visual multi-tag pose with the IMU heading about up (gyro and accelerometer) for flip rejection, complementary smoothing, and occlusion coasting",
    inputs(
        "camera_pose",
        "imu",
        "orientation",
        "imu_batch",
        "heading",
        "up",
        config = ImuFuseConfig
    ),
    outputs("fused_pose", "status"),
    state(ImuFuseState)
)]
#[allow(clippy::too_many_arguments)]
pub fn imu_fuse(
    camera_pose: Option<&MultiTagPose>,
    imu: Option<&ImuSample>,
    orientation: Option<&OrientationSample>,
    imu_batch: Option<&ImuBatch>,
    heading: Option<&Heading>,
    up: Option<&UpPrior>,
    config: ImuFuseConfig,
    state: &mut ImuFuseState,
) -> (Arc<MultiTagPose>, Arc<String>) {
    let mount = config.mount();
    let orient_q = orientation.and_then(orientation_quat);
    let valid_imu = state.imu.take(&mount, imu, imu_batch, heading);
    state.imu.observe_up(up);
    let lost = state.imu.lost();

    let now_ns = current_clock_ns(
        camera_pose,
        imu,
        orientation,
        tick_newest_ns(imu_batch, heading),
    );
    let frame_ns = camera_pose
        .map(|p| p.stamp.timestamp_ns)
        .filter(|&t| t > 0)
        .unwrap_or(now_ns);
    // Heading and up at the frame (or this sample) from the readings taken so far: on
    // ticks that carry an IMU sample, or with batches while they are flowing.
    let frame_heading = state.imu.at(frame_ns);
    // With batches the IMU counts while the newest batch was valid; past 50 ms beyond its
    // newest reading there is no heading, so the pose is held (a short gap keeps the lock).
    let has_sensor = orient_q.is_some() || valid_imu.is_some() || state.imu.live();
    let imu_up = state
        .imu
        .up_rig(&mount, frame_heading, orient_q, valid_imu, frame_ns);

    let rot_alpha = if config.rot_alpha.is_finite() {
        config.rot_alpha.clamp(0.0, 1.0)
    } else {
        0.25
    };
    let pos_alpha = if config.pos_alpha.is_finite() {
        config.pos_alpha.clamp(0.0, 1.0)
    } else {
        0.35
    };
    let max_tilt_err_deg = if config.max_tilt_err_deg.is_finite() {
        config.max_tilt_err_deg.max(0.0)
    } else {
        20.0
    };

    // Determine whether the incoming visual fix is valid and survives flip rejection.
    let accepted_vis = camera_pose.filter(|vis| {
        if !vis.pose.valid {
            return false;
        }
        if config.reject_flips
            && vis.pose.inlier_tags <= 1
            && let Some(ref_up) = imu_up
        {
            let active_se3 = vis
                .pose
                .reference_from_rig
                .unwrap_or(vis.pose.reference_from_camera);
            let vis_up = up_body_from_quat(quat_from_se3(&active_se3));
            if tilt_error_deg(vis_up, ref_up) > max_tilt_err_deg {
                return false;
            }
        }
        true
    });

    if let Some(vis) = accepted_vis {
        let (active_se3, rig_from_camera) = match vis.pose.reference_from_rig {
            Some(rig) => (
                rig,
                Some(se3_compose(
                    se3_inverse(rig),
                    vis.pose.reference_from_camera,
                )),
            ),
            None => (vis.pose.reference_from_camera, None),
        };
        let q_vis = quat_from_se3(&active_se3);
        let t_vis = [
            active_se3.translation.x,
            active_se3.translation.y,
            active_se3.translation.z,
        ];

        let (q_fused, t_fused, status_arc) = if has_sensor {
            // The last fused orientation turned about the field's up by the IMU's turn since
            // its frame, blended toward vision; orientation only: vision's (no heading).
            let q_out = state
                .imu
                .fuse(state.locked, frame_heading, q_vis, rot_alpha);
            let t_out = if state.locked {
                [
                    state.last_translation[0] + pos_alpha * (t_vis[0] - state.last_translation[0]),
                    state.last_translation[1] + pos_alpha * (t_vis[1] - state.last_translation[1]),
                    state.last_translation[2] + pos_alpha * (t_vis[2] - state.last_translation[2]),
                ]
            } else {
                t_vis
            };
            let status = status_with_lost(&mut state.status_pool, &state.status_vision_imu, lost);
            (q_out, t_out, status)
        } else {
            state.imu.drop_anchor();
            let status = status_with_lost(&mut state.status_pool, &state.status_vision, lost);
            (q_vis, t_vis, status)
        };

        state.locked = true;
        state.last_visual_ns = now_ns;
        state.last_quat = q_fused;
        state.last_translation = t_fused;
        state.last_rig_from_camera = rig_from_camera;
        state.last_cal_status = vis.pose.status;

        let fused = state
            .pool
            .fill::<!>(
                || Ok(MultiTagPose::default()),
                |out| {
                    out.stamp = vis.stamp;
                    out.covariance = vis.covariance;
                    out.corners = vis.corners;
                    out.pose.status = vis.pose.status;
                    out.pose.valid = true;
                    write_se3_into_multi_tag(&mut out.pose, q_fused, t_fused, rig_from_camera);
                    out.pose.rms_px = vis.pose.rms_px;
                    out.pose.inlier_tags = vis.pose.inlier_tags;
                    out.pose.ambiguity = vis.pose.ambiguity;
                    out.pose.unknown_tags = vis.pose.unknown_tags;
                    out.pose.unsolved_tags = vis.pose.unsolved_tags;
                    out.pose.tags.clear();
                    out.pose.tags.extend_from_slice(&vis.pose.tags);
                    Ok(())
                },
            )
            .expect("infallible pool fill");

        return (fused, status_arc);
    }

    // Visual fix absent, invalid, or rejected: attempt IMU occlusion coasting.
    let max_coast_ns = u64::from(config.max_coast_ms).saturating_mul(1_000_000);
    let elapsed_ns = now_ns.saturating_sub(state.last_visual_ns);
    if state.locked && has_sensor && config.max_coast_ms > 0 && elapsed_ns <= max_coast_ns {
        // The last fused orientation turned about the field's up by the IMU's turn since
        // (at this tick's frame time, or the sensor's when no frame came); held without a
        // heading (orientation only).
        let q_coast = state.imu.coast(frame_heading, state.last_quat);

        state.last_quat = q_coast;
        let t_coast = state.last_translation;
        let rig_from_camera = state.last_rig_from_camera;
        let cal_status = state.last_cal_status;
        let stamp = camera_pose.map_or(
            FrameStamp {
                timestamp_ns: now_ns,
                sequence: 0,
            },
            |p| p.stamp,
        );

        let fused = state
            .pool
            .fill::<!>(
                || Ok(MultiTagPose::default()),
                |out| {
                    out.stamp = stamp;
                    out.covariance = None;
                    out.corners = CornerSource::None;
                    out.pose.status = cal_status;
                    out.pose.valid = true;
                    write_se3_into_multi_tag(&mut out.pose, q_coast, t_coast, rig_from_camera);
                    out.pose.rms_px = 0.0;
                    out.pose.inlier_tags = 0;
                    out.pose.ambiguity = 0.0;
                    out.pose.unknown_tags = camera_pose.map_or(0, |p| p.pose.unknown_tags);
                    out.pose.unsolved_tags = camera_pose.map_or(0, |p| p.pose.unsolved_tags);
                    out.pose.tags.clear();
                    Ok(())
                },
            )
            .expect("infallible pool fill");

        let status = status_with_lost(&mut state.status_pool, &state.status_imu_coast, lost);
        return (fused, status);
    }

    // Coast window expired or no prior lock: drop cleanly to standby.
    state.locked = false;
    state.imu.drop_anchor();
    let stamp = camera_pose.map_or(
        FrameStamp {
            timestamp_ns: now_ns,
            sequence: 0,
        },
        |p| p.stamp,
    );
    let fallback_status = camera_pose.map_or(CalibrationStatus::Uncalibrated, |p| p.pose.status);
    let unknown_tags = camera_pose.map_or(0, |p| p.pose.unknown_tags);
    let unsolved_tags = camera_pose.map_or(0, |p| p.pose.unsolved_tags);

    let fused = state
        .pool
        .fill::<!>(
            || Ok(MultiTagPose::default()),
            |out| {
                out.stamp = stamp;
                out.covariance = None;
                out.corners = CornerSource::None;
                out.pose.status = fallback_status;
                out.pose.valid = false;
                out.pose.camera_from_reference = se3_identity();
                out.pose.reference_from_camera = se3_identity();
                out.pose.reference_from_rig = None;
                out.pose.rms_px = 0.0;
                out.pose.inlier_tags = 0;
                out.pose.ambiguity = 0.0;
                out.pose.unknown_tags = unknown_tags;
                out.pose.unsolved_tags = unsolved_tags;
                out.pose.tags.clear();
                Ok(())
            },
        )
        .expect("infallible pool fill");

    let status = status_with_lost(&mut state.status_pool, &state.status_standby, lost);
    (fused, status)
}

// ---------------------------------------------------------------------------
// Multi-camera & external vision + IMU 6-DOF pose fusion
// (`eidos:localization.multi_pose_fuse`)
// ---------------------------------------------------------------------------

mod pairing;

/// Configuration of `eidos:localization.multi_pose_fuse`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct MultiPoseFuseConfig {
    #[port(
        default = 250,
        min = 0,
        max = 10000,
        step = 10,
        description = "Maximum pose age relative to the newest sensor/pose timestamp before discarding a stale source (0 = disabled).",
        label = "Max pose age",
        unit = "ms",
        group = "Fusion",
        advanced = false
    )]
    pub max_age_ms: u32,
    #[port(
        default = 0,
        min = 0,
        max = 10000,
        step = 1,
        description = "Pair poses within this many milliseconds. Zero follows the slowest active camera’s delivery interval plus 10%, with 35 ms during startup.",
        label = "Pairing window",
        unit = "ms",
        group = "Fusion",
        advanced = false
    )]
    pub sync_window_ms: u32,
    #[port(
        default = 0.20,
        min = 0.0,
        max = 1.0,
        step = 0.01,
        description = "Maximum single-tag pose ambiguity accepted into fusion (0 = disabled).",
        label = "Max ambiguity",
        group = "Fusion",
        advanced = false
    )]
    pub max_ambiguity: f64,
    #[port(
        default = 1.5,
        min = 0.1,
        max = 20.0,
        step = 0.1,
        description = "Maximum Euclidean translation disagreement from the running state or peer consensus before rejecting an outlier source.",
        label = "Outlier gate",
        unit = "m",
        group = "Fusion",
        advanced = false
    )]
    pub outlier_gate_m: f64,
    #[port(
        default = 500,
        min = 0,
        max = 10000,
        step = 50,
        description = "Maximum occlusion coast duration, turning the last pose by the IMU heading, when all vision sources drop out.",
        label = "Max coast",
        unit = "ms",
        group = "Fusion",
        advanced = false
    )]
    pub max_coast_ms: u32,
    #[port(
        default = 4.0,
        min = 1.0,
        max = 20.0,
        step = 0.5,
        description = "Base inverse-variance weight multiplier favoring multi-tag solves (2+ inliers) over single-tag solves.",
        label = "Multi-tag weight",
        group = "Fusion",
        advanced = false
    )]
    pub multi_tag_weight: f64,
    #[port(
        default = 1.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the IMU chip's axes to the board's, quaternion w (normalized; all zero = identity). Identity when the IMU provider already rotates samples into board axes. Ignored when `heading` is wired (the IMU node's mount counts).",
        label = "Board from IMU qw",
        group = "Mount",
        advanced = true
    )]
    pub board_from_imu_qw: f64,
    #[port(
        default = 0.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the IMU chip's axes to the board's, quaternion x (normalized; all zero = identity). Identity when the IMU provider already rotates samples into board axes. Ignored when `heading` is wired (the IMU node's mount counts).",
        label = "Board from IMU qx",
        group = "Mount",
        advanced = true
    )]
    pub board_from_imu_qx: f64,
    #[port(
        default = 0.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the IMU chip's axes to the board's, quaternion y (normalized; all zero = identity). Identity when the IMU provider already rotates samples into board axes. Ignored when `heading` is wired (the IMU node's mount counts).",
        label = "Board from IMU qy",
        group = "Mount",
        advanced = true
    )]
    pub board_from_imu_qy: f64,
    #[port(
        default = 0.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the IMU chip's axes to the board's, quaternion z (normalized; all zero = identity). Identity when the IMU provider already rotates samples into board axes. Ignored when `heading` is wired (the IMU node's mount counts).",
        label = "Board from IMU qz",
        group = "Mount",
        advanced = true
    )]
    pub board_from_imu_qz: f64,
    #[port(
        default = 1.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the board's axes to the rig's (the camera's when the poses have no rig; several cameras should share a rig), quaternion w (normalized; all zero = identity). Used only to compare up for flip rejection; the heading needs no mount. Ignored when `heading` is wired (up then comes from the `up` input).",
        label = "Rig from board qw",
        group = "Mount",
        advanced = true
    )]
    pub rig_from_board_qw: f64,
    #[port(
        default = 0.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the board's axes to the rig's (the camera's when the poses have no rig; several cameras should share a rig), quaternion x (normalized; all zero = identity). Used only to compare up for flip rejection; the heading needs no mount. Ignored when `heading` is wired (up then comes from the `up` input).",
        label = "Rig from board qx",
        group = "Mount",
        advanced = true
    )]
    pub rig_from_board_qx: f64,
    #[port(
        default = 0.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the board's axes to the rig's (the camera's when the poses have no rig; several cameras should share a rig), quaternion y (normalized; all zero = identity). Used only to compare up for flip rejection; the heading needs no mount. Ignored when `heading` is wired (up then comes from the `up` input).",
        label = "Rig from board qy",
        group = "Mount",
        advanced = true
    )]
    pub rig_from_board_qy: f64,
    #[port(
        default = 15.0,
        min = 0.0,
        max = 300.0,
        step = 0.5,
        unit = "s",
        description = "Maximum seconds to coast on aligned visual-odometry deltas after the last AprilTag anchor (0 disables VO coasting).",
        label = "VO coast max",
        group = "Coasting"
    )]
    pub vo_coast_max_s: f64,
    #[port(
        default = true,
        description = "Allow live local-frame VO/IMU pose output before any AprilTag field anchor has been seen (snaps immediately to field frame once a tag appears).",
        label = "Allow local VO/IMU",
        group = "Coasting"
    )]
    pub allow_local_vo: bool,
    #[port(
        default = 0.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the board's axes to the rig's (the camera's when the poses have no rig; several cameras should share a rig), quaternion z (normalized; all zero = identity). Used only to compare up for flip rejection; the heading needs no mount. Ignored when `heading` is wired (up then comes from the `up` input).",
        label = "Rig from board qz",
        group = "Mount",
        advanced = true
    )]
    pub rig_from_board_qz: f64,
}

impl Default for MultiPoseFuseConfig {
    fn default() -> Self {
        Self {
            max_age_ms: 250,
            sync_window_ms: 0,
            max_ambiguity: 0.20,
            outlier_gate_m: 1.5,
            max_coast_ms: 500,
            multi_tag_weight: 4.0,
            vo_coast_max_s: 15.0,
            allow_local_vo: true,
            board_from_imu_qw: 1.0,
            board_from_imu_qx: 0.0,
            board_from_imu_qy: 0.0,
            board_from_imu_qz: 0.0,
            rig_from_board_qw: 1.0,
            rig_from_board_qx: 0.0,
            rig_from_board_qy: 0.0,
            rig_from_board_qz: 0.0,
        }
    }
}

impl MultiPoseFuseConfig {
    /// The IMU's mount, `board_from_imu`, as a rotation (identity when the quaternion is
    /// zero or not finite).
    pub fn board_from_imu(&self) -> RotationMatrix3 {
        mount_rotation([
            self.board_from_imu_qw,
            self.board_from_imu_qx,
            self.board_from_imu_qy,
            self.board_from_imu_qz,
        ])
    }

    /// `rig_from_board` (board axes to the poses' rig, or camera without a rig) as a
    /// rotation (identity when the quaternion is zero or not finite).
    pub fn rig_from_board(&self) -> RotationMatrix3 {
        mount_rotation([
            self.rig_from_board_qw,
            self.rig_from_board_qx,
            self.rig_from_board_qy,
            self.rig_from_board_qz,
        ])
    }

    fn mount(&self) -> ImuMount {
        ImuMount {
            board_from_imu: self.board_from_imu(),
            rig_from_board: self.rig_from_board(),
        }
    }
}

/// Persistent filter state and pooled outputs for [`multi_pose_fuse`].
pub struct MultiPoseFuseState {
    pairing: pairing::Pairing,
    pose_pool: OutputPool<MultiTagPose>,
    status_pool: OutputPool<String>,
    locked: bool,
    imu: ImuHeading,
    last_visual_ns: u64,
    last_quat: [f64; 4],
    last_translation: [f64; 3],
    last_rig_from_camera: Option<Se3Transform>,
    last_cal_status: CalibrationStatus,
    /// Field-from-VO rigid alignment anchored strictly from AprilTag poses.
    vo_field_from_vo: Option<Se3Transform>,
    /// Most recent VO pose (expressed in the fused target frame).
    last_vo_pose: Option<Se3Transform>,
    /// Timestamp (ns) of the most recent valid AprilTag field anchor.
    last_tag_anchor_ns: u64,
    /// Translation (m) of the most recent valid AprilTag field anchor.
    last_tag_anchor_translation: [f64; 3],
    /// True when the last emitted pose came from bounded VO coasting rather than AprilTags.
    last_was_vo_coast: bool,
    /// True once at least one authoritative AprilTag field anchor has been established.
    has_tag_anchor: bool,
    /// Most recent local-frame VO translation (used for step-jump gating before first tag anchor).
    last_local_translation: Option<[f64; 3]>,
}

impl Default for MultiPoseFuseState {
    fn default() -> Self {
        Self {
            pairing: pairing::Pairing::default(),
            pose_pool: OutputPool::default(),
            status_pool: OutputPool::default(),
            locked: false,
            imu: ImuHeading::default(),
            last_visual_ns: 0,
            last_quat: [1.0, 0.0, 0.0, 0.0],
            last_translation: [0.0, 0.0, 0.0],
            last_rig_from_camera: None,
            last_cal_status: CalibrationStatus::Uncalibrated,
            vo_field_from_vo: None,
            last_vo_pose: None,
            last_tag_anchor_ns: 0,
            last_tag_anchor_translation: [0.0, 0.0, 0.0],
            last_was_vo_coast: false,
            has_tag_anchor: false,
            last_local_translation: None,
        }
    }
}

impl MultiPoseFuseState {
    /// Pairing window used on the most recent stamped vision tick, in nanoseconds.
    pub fn sync_window_ns(&self) -> u64 {
        self.pairing.window_ns
    }

    /// Clears temporal filter state while keeping pooled output buffers warm.
    pub fn reset(&mut self) {
        self.pairing.reset();
        self.locked = false;
        self.imu.reset();
        self.last_visual_ns = 0;
        self.last_quat = [1.0, 0.0, 0.0, 0.0];
        self.last_translation = [0.0, 0.0, 0.0];
        self.last_rig_from_camera = None;
        self.last_cal_status = CalibrationStatus::Uncalibrated;
        self.vo_field_from_vo = None;
        self.last_vo_pose = None;
        self.last_tag_anchor_ns = 0;
        self.last_tag_anchor_translation = [0.0, 0.0, 0.0];
        self.last_was_vo_coast = false;
        self.has_tag_anchor = false;
        self.last_local_translation = None;
    }
}

/// Antipodal-safe Markley weighted average of up to 4 unit quaternions via
/// power iteration on the 4x4 weighted scatter matrix `M = sum_i w_i q_i q_i^T`.
fn markley_weighted_quat_avg(quats: &[[f64; 4]], weights: &[f64]) -> [f64; 4] {
    debug_assert_eq!(quats.len(), weights.len());
    if quats.is_empty() {
        return [1.0, 0.0, 0.0, 0.0];
    }
    if quats.len() == 1 {
        return quat_normalize(quats[0]).unwrap_or([1.0, 0.0, 0.0, 0.0]);
    }

    // Align hemispheres to the highest-weight quaternion for clean initialization.
    let mut ref_idx = 0usize;
    let mut best_w = weights[0];
    for (i, &w) in weights.iter().enumerate().skip(1) {
        if w > best_w {
            best_w = w;
            ref_idx = i;
        }
    }
    let q_ref = quats[ref_idx];

    let mut m = [[0.0f64; 4]; 4];
    let mut init = [0.0f64; 4];
    for (&q_raw, &w) in quats.iter().zip(weights.iter()) {
        if w <= 0.0 {
            continue;
        }
        let dot =
            q_raw[0] * q_ref[0] + q_raw[1] * q_ref[1] + q_raw[2] * q_ref[2] + q_raw[3] * q_ref[3];
        let q = if dot < 0.0 {
            [-q_raw[0], -q_raw[1], -q_raw[2], -q_raw[3]]
        } else {
            q_raw
        };
        for a in 0..4 {
            init[a] += w * q[a];
            for b in 0..4 {
                m[a][b] += w * q[a] * q[b];
            }
        }
    }

    let mut v = quat_normalize(init).unwrap_or(q_ref);
    for _ in 0..12 {
        let next = [
            m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2] + m[0][3] * v[3],
            m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2] + m[1][3] * v[3],
            m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2] + m[2][3] * v[3],
            m[3][0] * v[0] + m[3][1] * v[1] + m[3][2] * v[2] + m[3][3] * v[3],
        ];
        if let Some(unit) = quat_normalize(next) {
            v = unit;
        } else {
            break;
        }
    }
    v
}

#[inline]
fn dist_3d(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Estimates mean camera-to-tag distance in meters from `pose.tags`, falling
/// back to a neutral `1.5 m` when tag transforms are absent or unpopulated.
#[inline]
fn estimate_avg_tag_distance_m(pose: &eidos_calibration::MultiTagPose) -> f64 {
    let mut sum = 0.0f64;
    let mut count = 0u32;
    for tag in &pose.tags {
        if !tag.inlier {
            continue;
        }
        let t = tag.camera_from_tag.translation;
        let d = (t.x * t.x + t.y * t.y + t.z * t.z).sqrt();
        if d.is_finite() && d > 1e-4 {
            sum += d;
            count += 1;
        }
    }
    if count == 0 {
        for tag in &pose.tags {
            let t = tag.camera_from_tag.translation;
            let d = (t.x * t.x + t.y * t.y + t.z * t.z).sqrt();
            if d.is_finite() && d > 1e-4 {
                sum += d;
                count += 1;
            }
        }
    }
    if count > 0 {
        (sum / f64::from(count)).clamp(0.25, 25.0)
    } else {
        1.5
    }
}

const MAX_TAG_CANDIDATES: usize = 4;
const VO_BLEND_MAX_DIST_M: f64 = 0.25;
const VO_BLEND_MAX_ROT_DEG: f64 = 25.0;
const VO_BLEND_MAX_WEIGHT_RATIO: f64 = 0.05;
const VO_COAST_MAX_STEP_M: f64 = 0.6;
const VO_COAST_MAX_DRIFT_M: f64 = 6.0;

#[derive(Clone, Copy)]
struct PoseCandidateEntry {
    slot: usize,
    q: [f64; 4],
    t: [f64; 3],
    rig_from_camera: Option<Se3Transform>,
    raw_weight: f64,
}

#[derive(Clone, Copy)]
struct ValidVoSample {
    se3: Se3Transform,
    has_rig: bool,
    rig_from_camera: Option<Se3Transform>,
    stamp: FrameStamp,
    rms_px: f64,
    sigma_pos_m: [f64; 3],
    sigma_rot_deg: [f64; 3],
    raw_weight: f64,
}

#[inline]
fn quat_angle_deg(a: [f64; 4], b: [f64; 4]) -> f64 {
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3])
        .abs()
        .clamp(0.0, 1.0);
    2.0 * dot.acos().to_degrees()
}

/// Expresses a VO sample in the fused target frame (rig frame if the fused
/// AprilTag poses are rig-framed while VO is camera-framed).
#[inline]
fn vo_in_target_frame(
    vo: &ValidVoSample,
    target_rig_from_camera: Option<Se3Transform>,
) -> Se3Transform {
    match (vo.has_rig, target_rig_from_camera) {
        (false, Some(rig_from_cam)) => se3_compose(vo.se3, se3_inverse(rig_from_cam)),
        _ => vo.se3,
    }
}

#[inline]
fn se3_is_finite(tf: &Se3Transform) -> bool {
    tf.translation.x.is_finite()
        && tf.translation.y.is_finite()
        && tf.translation.z.is_finite()
        && tf.rotation.m.iter().flatten().all(|v| v.is_finite())
}

/// Evaluates an optional metric [`crate::atomic_depth::DepthPointCloud`] on
/// the stack (zero heap allocations): returns `Some((valid_count, median_range_m,
/// trans_variance_scale))` when at least 32 valid finite points lie in
/// `0.15..=12.0 m` and the cloud is within `max_age_ns`.
fn evaluate_depth_support(
    depth: Option<&crate::atomic_depth::DepthPointCloud>,
    now_ns: u64,
    max_age_ms: u32,
    max_age_ns: u64,
) -> Option<(usize, f64, f64)> {
    let dc = depth?;
    if dc.points.is_empty() {
        return None;
    }
    if max_age_ms > 0
        && dc.stamp.timestamp_ns > 0
        && now_ns > dc.stamp.timestamp_ns
        && now_ns - dc.stamp.timestamp_ns > max_age_ns
    {
        return None;
    }
    let mut samples = [0.0f64; 256];
    let mut sample_count = 0usize;
    let mut valid_count = 0usize;
    let stride = (dc.points.len() / 256).max(1);
    for (idx, pt) in dc.points.iter().enumerate() {
        if !(pt.x.is_finite() && pt.y.is_finite() && pt.z.is_finite()) {
            continue;
        }
        let range = if dc.world_frame {
            f64::from(pt.x)
                .hypot(f64::from(pt.y))
                .hypot(f64::from(pt.z))
        } else {
            f64::from(pt.z)
        };
        if (0.15..=12.0).contains(&range) {
            valid_count += 1;
            if idx % stride == 0 && sample_count < samples.len() {
                samples[sample_count] = range;
                sample_count += 1;
            }
        }
    }
    if valid_count < 32 || sample_count == 0 {
        return None;
    }
    samples[..sample_count].sort_unstable_by(f64::total_cmp);
    let median = samples[sample_count / 2];
    if !(0.15..=12.0).contains(&median) {
        return None;
    }
    // Up to 15% tighter translation variance when metric depth has strong coverage.
    let coverage = (valid_count.min(256) as f64) / 256.0;
    let trans_var_scale = 1.0 - 0.15 * coverage;
    Some((valid_count, median, trans_var_scale))
}

/// Fuses up to 4 independent 6-DOF visual pose streams (`pose_0..=pose_3`,
/// e.g. multiple AprilTag cameras and/or external `helios-fusion-source`
/// streams), optional 3D visual-odometry/mapping poses (`map_pose`), optional
/// metric depth point clouds (`depth`), and optional IMU heading about up
/// using inverse-variance weighting, outlier gating, antipodal-safe Markley
/// quaternion averaging, and short-term IMU occlusion coasting.
/// A new camera timestamp can pair with other cameras' most recent poses.
/// An invalid solve clears that input. Unstamped poses apply only on arrival.
/// An IMU-only tick never reuses a held pose as a new visual correction.
///
/// The IMU side is `imu_fuse`'s, shared: heading is the board's turn about the
/// world's up axis from the readings on `imu_batch` (or the samples on `imu`
/// without batches) ([`HeadingEstimator`]), taken
/// at the newest accepted pose's timestamp; the averaged visual orientation is
/// blended with the last fused orientation turned about the field's +z by the
/// heading change since, and coasting turns it the same way. Each single-tag
/// source is checked against up (through `board_from_imu` and `rig_from_board`)
/// at its own timestamp. `orientation` gives no heading, only up for the flip
/// check when no IMU sample is in.
///
/// `heading` and `up` (from `eidos:localization.imu_attitude`) replace the
/// node's own estimator as in `imu_fuse`; the mount fields are then ignored.
/// Wired, each source's flip check uses the newest `up` within 50 ms of
/// its frame. The heading at the newest reading (where it coasts to) is the IMU
/// node's `newest_heading_rad`, and at another source's time it is carried by
/// its yaw rate (within 50 ms): the same as the node's own estimator when the
/// sources share the IMU node's frame times.
#[node(
    id = "eidos:localization.multi_pose_fuse",
    summary = "Fuses up to 4 6-DOF visual pose streams, optional 3D VO/mapping pose, optional metric depth support, and optional IMU heading about up using inverse-variance weighting, outlier gating, Markley quaternion averaging, and occlusion coasting",
    inputs(
        "pose_0",
        "pose_1",
        "pose_2",
        "pose_3",
        "imu",
        "orientation",
        "imu_batch",
        "heading",
        "up",
        "map_pose",
        "depth",
        config = MultiPoseFuseConfig
    ),
    outputs("fused_pose", "status"),
    state(MultiPoseFuseState)
)]
#[allow(clippy::too_many_arguments)]
pub fn multi_pose_fuse(
    pose_0: Option<&MultiTagPose>,
    pose_1: Option<&MultiTagPose>,
    pose_2: Option<&MultiTagPose>,
    pose_3: Option<&MultiTagPose>,
    imu: Option<&ImuSample>,
    orientation: Option<&OrientationSample>,
    imu_batch: Option<&ImuBatch>,
    heading: Option<&Heading>,
    up: Option<&UpPrior>,
    map_pose: Option<&crate::mapping::MapPose>,
    depth: Option<&crate::atomic_depth::DepthPointCloud>,
    config: MultiPoseFuseConfig,
    state: &mut MultiPoseFuseState,
) -> (Arc<MultiTagPose>, Arc<String>) {
    let inputs = [pose_0, pose_1, pose_2, pose_3];
    let mount = config.mount();
    let orient_q = orientation.and_then(orientation_quat);
    let valid_imu = state.imu.take(&mount, imu, imu_batch, heading);
    state.imu.observe_up(up);
    let lost = state.imu.lost();

    // Monotonic clock reference: newest valid timestamp across sensors and poses.
    let mut now_ns = 0u64;
    if let Some(o) = orientation.filter(|o| o.valid) {
        now_ns = now_ns.max(o.timestamp_ns);
    }
    if let Some(s) = valid_imu {
        now_ns = now_ns.max(s.timestamp_ns);
    }
    if let Some(t) = tick_newest_ns(imu_batch, heading) {
        now_ns = now_ns.max(t);
    }
    for p in inputs.into_iter().flatten() {
        now_ns = now_ns.max(p.stamp.timestamp_ns);
    }
    let mp_ts = map_pose
        .filter(|mp| mp.estimate.is_some())
        .and_then(|mp| u64::try_from(mp.t_ns).ok())
        .unwrap_or(0);
    if mp_ts > 0 {
        now_ns = now_ns.max(mp_ts);
    }
    if let Some(dc) = depth
        && !dc.points.is_empty()
    {
        now_ns = now_ns.max(dc.stamp.timestamp_ns);
    }
    // With batches the IMU counts while the newest batch was valid (see `imu_fuse`).
    let has_sensor = orient_q.is_some() || valid_imu.is_some() || state.imu.live();

    let max_age_ns = u64::from(config.max_age_ms).saturating_mul(1_000_000);
    let max_ambiguity = if config.max_ambiguity.is_finite() {
        config.max_ambiguity.clamp(0.0, 1.0)
    } else {
        0.20
    };
    let outlier_gate_m = if config.outlier_gate_m.is_finite() {
        config.outlier_gate_m.max(0.05)
    } else {
        1.5
    };
    let multi_tag_weight = if config.multi_tag_weight.is_finite() {
        config.multi_tag_weight.max(1.0)
    } else {
        4.0
    };

    // Stage 1: Per-source validity, age, ambiguity, and IMU tilt-flip screening
    // for AprilTag/global vision sources (`pose_0..=pose_3`) ONLY.
    // Tier 1 (multi-tag) and Tier 2 (low-ambiguity, tilt-gated single-tag) are
    // the ONLY sources allowed to establish or reset the global field anchor.
    let mut candidates: [Option<PoseCandidateEntry>; MAX_TAG_CANDIDATES] =
        [None; MAX_TAG_CANDIDATES];
    let mut cand_count = 0usize;
    let mut rejected = 0usize;

    let selected = state
        .pairing
        .select(inputs, config.sync_window_ms, &mut rejected);
    for (i, p) in state.pairing.poses.iter_mut().enumerate() {
        if !selected[i] {
            continue;
        }
        if config.max_age_ms > 0
            && p.stamp.timestamp_ns > 0
            && now_ns > p.stamp.timestamp_ns
            && now_ns - p.stamp.timestamp_ns > max_age_ns
        {
            p.pose.valid = false;
            rejected += usize::from(inputs[i].is_some());
            continue;
        }
        if max_ambiguity > 0.0
            && p.pose.inlier_tags <= 1
            && p.pose.ambiguity.is_finite()
            && p.pose.ambiguity > max_ambiguity
        {
            p.pose.valid = false;
            rejected += usize::from(inputs[i].is_some());
            continue;
        }

        let (active_se3, rig_from_camera) = match p.pose.reference_from_rig {
            Some(rig) => (
                rig,
                Some(se3_compose(se3_inverse(rig), p.pose.reference_from_camera)),
            ),
            None => (p.pose.reference_from_camera, None),
        };
        let t = [
            active_se3.translation.x,
            active_se3.translation.y,
            active_se3.translation.z,
        ];
        if !t.iter().all(|v| v.is_finite()) {
            p.pose.valid = false;
            rejected += usize::from(inputs[i].is_some());
            continue;
        }
        let q = quat_from_se3(&active_se3);

        let source_ns = if p.stamp.timestamp_ns > 0 {
            p.stamp.timestamp_ns
        } else {
            now_ns
        };
        if p.pose.inlier_tags <= 1
            && let Some(ref_up) = state.imu.up_rig(
                &mount,
                state.imu.at(source_ns),
                orient_q,
                valid_imu,
                source_ns,
            )
        {
            let vis_up = up_body_from_quat(q);
            if tilt_error_deg(vis_up, ref_up) > 25.0 {
                p.pose.valid = false;
                rejected += usize::from(inputs[i].is_some());
                continue;
            }
        }

        let tag_factor = if p.pose.inlier_tags >= 2 {
            multi_tag_weight * (f64::from(p.pose.inlier_tags) * 0.5)
        } else {
            1.0
        };
        let avg_dist_m = estimate_avg_tag_distance_m(&p.pose);
        let dist_factor = 1.0 / (avg_dist_m * avg_dist_m);
        let amb = if p.pose.inlier_tags >= 2 {
            let ratio = p.pose.ambiguity;
            if ratio.is_finite() {
                (ratio * ratio).clamp(0.05, 1.0)
            } else {
                1.0
            }
        } else if p.pose.ambiguity.is_finite() && p.pose.ambiguity > 0.0 {
            p.pose.ambiguity.clamp(0.02, 1.0)
        } else {
            0.15
        };
        let amb_factor = 1.0 / amb;
        let rms_factor = if p.pose.rms_px.is_finite() && p.pose.rms_px > 0.0 {
            1.0 / (1.0 + p.pose.rms_px * p.pose.rms_px)
        } else {
            1.0
        };
        let raw_weight = (tag_factor * dist_factor * amb_factor * rms_factor).max(1e-6);

        candidates[cand_count] = Some(PoseCandidateEntry {
            slot: i,
            q,
            t,
            rig_from_camera,
            raw_weight,
        });
        cand_count += 1;
    }

    // Optional Stage 1b: Validate 3D Mapping / VO sample (`map_pose`).
    // VO is NEVER admitted as an unanchored global candidate; it is only
    // aligned against AprilTag anchors and used for gentle in-gate blending,
    // bounded relative-delta coasting, or Open-World local tracking when
    // `allow_local_vo` is enabled.
    //
    // Cross-graph VO arrives asynchronously over Orion and may carry a
    // different clock epoch than wall-stamped IMU/orientation readings, so
    // only apply staleness within the same clock domain (< 60 s skew) and
    // allow at least 1.0 s of async transport headroom.
    let mut vo_sample: Option<ValidVoSample> = None;
    if let Some(mp) = map_pose
        && let Some(est) = mp.estimate.as_ref()
    {
        const CLOCK_DOMAIN_WINDOW_NS: u64 = 60_000_000_000;
        let vo_max_age_ns = max_age_ns.max(1_000_000_000);
        let stale = config.max_age_ms > 0
            && mp_ts > 0
            && now_ns > mp_ts
            && (now_ns - mp_ts) < CLOCK_DOMAIN_WINDOW_NS
            && (now_ns - mp_ts) > vo_max_age_ns;
        if stale {
            rejected += 1;
        } else {
            let (active_se3, has_rig, rig_from_camera) = match est.rig.as_ref() {
                Some(rig) => (
                    rig.reference_from_rig,
                    true,
                    Some(se3_compose(
                        se3_inverse(rig.reference_from_rig),
                        est.reference_from_camera,
                    )),
                ),
                None => (est.reference_from_camera, false, None),
            };
            if se3_is_finite(&active_se3) {
                let sig_pos = est.sigma.position_m;
                let pos_sigma = if sig_pos.iter().all(|v| v.is_finite() && *v > 0.0) {
                    (sig_pos[0] * sig_pos[0] + sig_pos[1] * sig_pos[1] + sig_pos[2] * sig_pos[2])
                        .sqrt()
                        .max(0.05)
                } else {
                    0.08
                };
                let pts_factor = ((est.points.min(80) as f64) / 40.0).clamp(0.25, 1.5);
                let rms_factor = if est.rms_px.is_finite() && est.rms_px > 0.0 {
                    1.0 / (1.0 + est.rms_px * est.rms_px)
                } else {
                    1.0
                };
                let raw_weight = (0.25 * pts_factor * rms_factor
                    / (1.0 + pos_sigma * pos_sigma * 16.0))
                    .clamp(1e-4, 2.0);
                vo_sample = Some(ValidVoSample {
                    se3: active_se3,
                    has_rig,
                    rig_from_camera,
                    stamp: FrameStamp {
                        timestamp_ns: mp_ts,
                        sequence: mp.sequence,
                    },
                    rms_px: if est.rms_px.is_finite() {
                        est.rms_px
                    } else {
                        0.0
                    },
                    sigma_pos_m: est.sigma.position_m,
                    sigma_rot_deg: est.sigma.rotation_deg,
                    raw_weight,
                });
            } else {
                rejected += 1;
            }
        }
    }

    let depth_support = evaluate_depth_support(depth, now_ns, config.max_age_ms, max_age_ns);

    // Stage 2: Outlier gating & group consensus over global AprilTag candidates.
    // A held observation may be the source of the lock itself. Only a new
    // observation can independently corroborate that lock. When returning from
    // VO coasting, a fresh AprilTag is allowed to reset the field anchor.
    let is_fresh = |slot: usize| -> bool { inputs[slot].is_some() };
    let tag_locked = state.locked && !state.last_was_vo_coast;
    let mut keep = [false; MAX_TAG_CANDIDATES];
    let group = &candidates[..cand_count];
    let mut fresh_in_gate = false;
    if tag_locked {
        for (i, c) in group.iter().flatten().enumerate() {
            if dist_3d(c.t, state.last_translation) <= outlier_gate_m {
                keep[i] = true;
                fresh_in_gate |= is_fresh(c.slot);
            }
        }
    }
    if !fresh_in_gate && cand_count > 0 {
        // On a cold start, after VO coasting, or when comparing a new observation
        // with held peers, prefer the largest agreeing group and break ties by
        // weight. Preserve the single-source jump guard for tag-locked updates.
        let require_peers = tag_locked && group.iter().flatten().all(|c| is_fresh(c.slot));
        let mut best_count = 0;
        let mut best_weight = 0.0;
        keep = [false; MAX_TAG_CANDIDATES];
        for center in group.iter().flatten() {
            let mut mask = [false; MAX_TAG_CANDIDATES];
            let mut count = 0;
            let mut weight = 0.0;
            for (j, c) in group.iter().flatten().enumerate() {
                if dist_3d(center.t, c.t) <= outlier_gate_m {
                    mask[j] = true;
                    count += 1;
                    weight += c.raw_weight;
                }
            }
            if (!require_peers || count >= 2)
                && (count > best_count || (count == best_count && weight > best_weight))
            {
                keep = mask;
                best_count = count;
                best_weight = weight;
            }
        }
    }

    // Compact accepted AprilTag candidates on the stack (zero allocations).
    let mut accepted: [Option<PoseCandidateEntry>; MAX_TAG_CANDIDATES] = [None; MAX_TAG_CANDIDATES];
    let mut active = 0usize;
    let mut weight_sum = 0.0f64;
    for (i, c) in group.iter().flatten().enumerate() {
        if keep[i] {
            accepted[active] = Some(*c);
            weight_sum += c.raw_weight;
            active += 1;
        } else {
            // A rejected outlier must not return as the only held pose.
            state.pairing.poses[c.slot].pose.valid = false;
            rejected += usize::from(is_fresh(c.slot));
        }
    }

    const ROT_ALPHA: f64 = 0.35;
    const POS_ALPHA: f64 = 0.50;

    if active > 0 && weight_sum > 0.0 {
        let mut norm_weights = [0.0f64; MAX_TAG_CANDIDATES + 1];
        let mut quats = [[1.0f64, 0.0, 0.0, 0.0]; MAX_TAG_CANDIDATES + 1];
        let mut t_tag = [0.0f64; 3];
        let mut best_w = -1.0f64;
        let mut newest_stamp = FrameStamp::default();
        let mut total_inliers = 0u32;
        let mut weighted_rms = 0.0f64;
        let mut weighted_amb = 0.0f64;
        let mut any_rig: Option<Se3Transform> = None;
        let mut cal_status = CalibrationStatus::Uncalibrated;

        for i in 0..active {
            let c = accepted[i].unwrap();
            let nw = c.raw_weight / weight_sum;
            norm_weights[i] = nw;
            quats[i] = c.q;
            t_tag[0] += nw * c.t[0];
            t_tag[1] += nw * c.t[1];
            t_tag[2] += nw * c.t[2];

            let src = &state.pairing.poses[c.slot];
            total_inliers = total_inliers.saturating_add(src.pose.inlier_tags);
            if src.pose.rms_px.is_finite() {
                weighted_rms += nw * src.pose.rms_px;
            }
            if src.pose.ambiguity.is_finite() {
                weighted_amb += nw * src.pose.ambiguity;
            }
            if nw > best_w {
                best_w = nw;
                cal_status = src.pose.status;
                if c.rig_from_camera.is_some() {
                    any_rig = c.rig_from_camera;
                }
            }
            if src.stamp.timestamp_ns >= newest_stamp.timestamp_ns {
                newest_stamp = src.stamp;
            }
            if any_rig.is_none() && c.rig_from_camera.is_some() {
                any_rig = c.rig_from_camera;
            }
        }

        let q_tag = markley_weighted_quat_avg(&quats[..active], &norm_weights[..active]);
        let t_field_tag = Se3Transform {
            rotation: rot_from_quat(q_tag),
            translation: Translation3 {
                x: t_tag[0],
                y: t_tag[1],
                z: t_tag[2],
            },
        };

        // Anchor/blend aligned VO against the authoritative AprilTag pose:
        // - If VO has an existing alignment AND agrees within 0.25 m / 25 deg,
        //   blend it gently (AprilTag dominates with >= 95% weight).
        // - Otherwise reject VO for this tick (AprilTag wins with 0 mm error!)
        //   and cleanly anchor/re-anchor `vo_field_from_vo = T_field_tag * T_vo^-1`.
        let mut t_vis = t_tag;
        let mut q_vis = q_tag;
        let mut total_sources = active;
        let mut vo_used = false;
        if let Some(vo) = vo_sample {
            let vo_target = vo_in_target_frame(&vo, any_rig);
            if let Some(t_align) = state.vo_field_from_vo {
                let aligned = se3_compose(t_align, vo_target);
                if se3_is_finite(&aligned) {
                    let aligned_t = [
                        aligned.translation.x,
                        aligned.translation.y,
                        aligned.translation.z,
                    ];
                    let aligned_q = quat_from_se3(&aligned);
                    let pos_err_m = dist_3d(aligned_t, t_tag);
                    let rot_err_deg = quat_angle_deg(aligned_q, q_tag);
                    if pos_err_m < VO_BLEND_MAX_DIST_M && rot_err_deg < VO_BLEND_MAX_ROT_DEG {
                        let vo_w = vo
                            .raw_weight
                            .min(weight_sum * VO_BLEND_MAX_WEIGHT_RATIO)
                            .max(1e-6);
                        let combined_sum = weight_sum + vo_w;
                        let tag_scale = weight_sum / combined_sum;
                        let vo_nw = vo_w / combined_sum;
                        for w in &mut norm_weights[..active] {
                            *w *= tag_scale;
                        }
                        norm_weights[active] = vo_nw;
                        quats[active] = aligned_q;
                        t_vis = [
                            t_tag[0] * tag_scale + aligned_t[0] * vo_nw,
                            t_tag[1] * tag_scale + aligned_t[1] * vo_nw,
                            t_tag[2] * tag_scale + aligned_t[2] * vo_nw,
                        ];
                        q_vis = markley_weighted_quat_avg(
                            &quats[..active + 1],
                            &norm_weights[..active + 1],
                        );
                        weighted_rms = weighted_rms * tag_scale + vo.rms_px * vo_nw;
                        total_sources = active + 1;
                        vo_used = true;
                    } else {
                        rejected += 1;
                    }
                } else {
                    rejected += 1;
                }
            }
            // Refresh field-from-VO alignment strictly from the authoritative AprilTag pose.
            state.vo_field_from_vo = Some(se3_compose(t_field_tag, se3_inverse(vo_target)));
            state.last_vo_pose = Some(vo_target);
        }

        // Stage 3: Complementary IMU fusion (when IMU/AHRS is wired and valid).
        let (q_fused, t_fused) = if has_sensor {
            let frame_ns = if newest_stamp.timestamp_ns > 0 {
                newest_stamp.timestamp_ns
            } else {
                now_ns
            };
            let heading = state.imu.at(frame_ns);
            let q_out = state.imu.fuse(state.locked, heading, q_vis, ROT_ALPHA);
            let t_out = if state.locked && !state.last_was_vo_coast {
                [
                    state.last_translation[0] + POS_ALPHA * (t_vis[0] - state.last_translation[0]),
                    state.last_translation[1] + POS_ALPHA * (t_vis[1] - state.last_translation[1]),
                    state.last_translation[2] + POS_ALPHA * (t_vis[2] - state.last_translation[2]),
                ]
            } else {
                t_vis
            };
            (q_out, t_out)
        } else {
            state.imu.drop_anchor();
            (q_vis, t_vis)
        };

        let depth_active = depth_support.is_some();
        let mode_label: &'static str = if !vo_used && !depth_active {
            // Preserve exact legacy status labels when neither VO nor depth is active.
            if has_sensor {
                if active >= 2 {
                    "MultiVision+IMU"
                } else {
                    "Vision+IMU"
                }
            } else if active >= 2 {
                "MultiVision"
            } else {
                "Vision"
            }
        } else {
            match (vo_used, depth_active, has_sensor) {
                (true, true, true) => "vision+vo+depth+imu",
                (true, true, false) => "vision+vo+depth",
                (true, false, true) => "vision+vo+imu",
                (true, false, false) => "vision+vo",
                (false, true, true) => "vision+depth+imu",
                (false, true, false) => "vision+depth",
                _ => "Vision",
            }
        };

        // When metric depth support is active, emit a tightened 6x6 diagonal pose
        // covariance (scaling translation variance down by up to 15%).
        let fused_cov = depth_support.map(|(_, _, trans_var_scale)| {
            let base_rot_var = 1e-4;
            let base_pos_var = 4e-4;
            let tv = base_pos_var * trans_var_scale;
            let mut m = [[0.0f64; 6]; 6];
            m[0][0] = base_rot_var;
            m[1][1] = base_rot_var;
            m[2][2] = base_rot_var;
            m[3][3] = tv;
            m[4][4] = tv;
            m[5][5] = tv;
            m
        });

        let tag_anchor_ns = if newest_stamp.timestamp_ns == 0 {
            now_ns
        } else {
            newest_stamp.timestamp_ns
        };
        state.locked = true;
        state.has_tag_anchor = true;
        state.last_local_translation = None;
        // Reusing a peer cannot extend the coast timeout beyond that image.
        state.last_visual_ns = tag_anchor_ns;
        state.last_tag_anchor_ns = tag_anchor_ns;
        state.last_tag_anchor_translation = t_fused;
        state.last_was_vo_coast = false;
        state.last_quat = q_fused;
        state.last_translation = t_fused;
        state.last_rig_from_camera = any_rig;
        state.last_cal_status = cal_status;

        let fused = state
            .pose_pool
            .fill::<!>(
                || Ok(MultiTagPose::default()),
                |out| {
                    out.stamp = newest_stamp;
                    out.covariance = fused_cov;
                    out.corners = CornerSource::None;
                    out.pose.status = cal_status;
                    out.pose.valid = true;
                    write_se3_into_multi_tag(&mut out.pose, q_fused, t_fused, any_rig);
                    out.pose.rms_px = weighted_rms;
                    out.pose.inlier_tags = total_inliers;
                    // Combining sources must not erase a reported ambiguity.
                    out.pose.ambiguity = weighted_amb;
                    out.pose.unknown_tags = 0;
                    out.pose.unsolved_tags = 0;
                    out.pose.tags.clear();
                    for c in accepted[..active].iter().flatten() {
                        for tag in &state.pairing.poses[c.slot].pose.tags {
                            if out.pose.tags.len() >= 64 {
                                break;
                            }
                            if !out.pose.tags.iter().any(|existing| existing.id == tag.id) {
                                out.pose.tags.push(*tag);
                            }
                        }
                    }
                    Ok(())
                },
            )
            .expect("infallible pool fill");

        let status = state
            .status_pool
            .fill::<!>(
                || Ok(String::with_capacity(160)),
                |out| {
                    out.clear();
                    let _ = write!(
                        out,
                        "{mode_label} (sources={total_sources}, rejected={rejected}, w=["
                    );
                    for (idx, &nw) in norm_weights[..total_sources].iter().enumerate() {
                        if idx > 0 {
                            out.push(',');
                        }
                        let _ = write!(out, "{nw:.2}");
                    }
                    out.push(']');
                    if lost > 0 {
                        let _ = write!(out, ", lost={lost}");
                    }
                    out.push(')');
                    Ok(())
                },
            )
            .expect("infallible pool fill");

        return (fused, status);
    }

    // Stage 3b: No accepted AprilTag pose -> attempt bounded, anchored VO coasting.
    let mut vo_coast_expired = false;
    let vo_coast_max_ns = if config.vo_coast_max_s.is_finite() && config.vo_coast_max_s > 0.0 {
        (config.vo_coast_max_s * 1e9) as u64
    } else {
        0
    };
    if state.locked
        && vo_coast_max_ns > 0
        && let Some(vo) = vo_sample
    {
        const CLOCK_DOMAIN_WINDOW_NS: u64 = 60_000_000_000;
        let vo_clock_ns = if vo.stamp.timestamp_ns > 0
            && state.last_tag_anchor_ns > 0
            && vo.stamp.timestamp_ns.abs_diff(state.last_tag_anchor_ns) < CLOCK_DOMAIN_WINDOW_NS
        {
            vo.stamp.timestamp_ns
        } else {
            now_ns
        };
        let coast_elapsed_ns = vo_clock_ns.saturating_sub(state.last_tag_anchor_ns);
        let non_monotonic = vo_clock_ns > 0
            && state.last_tag_anchor_ns > 0
            && vo_clock_ns < state.last_tag_anchor_ns;
        let target_rig = state.last_rig_from_camera;
        let vo_target = vo_in_target_frame(&vo, target_rig);
        // Lazy post-tag VO alignment: if `map_pose` was not present on the exact
        // tick the last AprilTag disappeared (async Orion topic), anchor VO to
        // the last authoritative fused pose on the first post-tag tick while
        // still inside the bounded coast window.
        if state.vo_field_from_vo.is_none()
            && !non_monotonic
            && coast_elapsed_ns <= vo_coast_max_ns
            && se3_is_finite(&vo_target)
        {
            let last_fused_se3 = Se3Transform {
                rotation: rot_from_quat(state.last_quat),
                translation: Translation3 {
                    x: state.last_translation[0],
                    y: state.last_translation[1],
                    z: state.last_translation[2],
                },
            };
            state.vo_field_from_vo = Some(se3_compose(last_fused_se3, se3_inverse(vo_target)));
            state.last_vo_pose = Some(vo_target);
        }
        if let Some(t_align) = state.vo_field_from_vo {
            if non_monotonic {
                rejected += 1;
            } else if coast_elapsed_ns > vo_coast_max_ns {
                // Bounded coast window expired: invalidate VO coast instead of drifting forever.
                state.vo_field_from_vo = None;
                state.last_vo_pose = None;
                vo_coast_expired = true;
            } else {
                let aligned = se3_compose(t_align, vo_target);
                if se3_is_finite(&aligned) {
                    let t_aligned = [
                        aligned.translation.x,
                        aligned.translation.y,
                        aligned.translation.z,
                    ];
                    let step_m = dist_3d(t_aligned, state.last_translation);
                    let drift_m = dist_3d(t_aligned, state.last_tag_anchor_translation);
                    if step_m > VO_COAST_MAX_STEP_M || drift_m > VO_COAST_MAX_DRIFT_M {
                        // Physical jump / excessive drift gate: eject VO and invalidate coast!
                        rejected += 1;
                        state.vo_field_from_vo = None;
                        state.last_vo_pose = None;
                    } else {
                        let q_aligned = quat_from_se3(&aligned);
                        let q_coast = if has_sensor {
                            let frame_ns = if vo.stamp.timestamp_ns > 0 {
                                vo.stamp.timestamp_ns
                            } else {
                                now_ns
                            };
                            let heading = state.imu.at(frame_ns);
                            state.imu.fuse(true, heading, q_aligned, ROT_ALPHA)
                        } else {
                            state.imu.drop_anchor();
                            q_aligned
                        };

                        state.last_quat = q_coast;
                        state.last_translation = t_aligned;
                        state.last_vo_pose = Some(vo_target);
                        state.last_was_vo_coast = true;
                        // Intentionally do NOT advance `last_tag_anchor_ns` or `last_visual_ns`:
                        // VO coasting cannot extend the bounded coast timeout beyond the last AprilTag.

                        let elapsed_s = (coast_elapsed_ns as f64) * 1e-9;
                        let rx = vo.sigma_rot_deg[0].to_radians();
                        let ry = vo.sigma_rot_deg[1].to_radians();
                        let rz = vo.sigma_rot_deg[2].to_radians();
                        let base_rv = if rx.is_finite() && ry.is_finite() && rz.is_finite() {
                            ((rx * rx + ry * ry + rz * rz) / 3.0).clamp(1e-4, 0.25)
                        } else {
                            1e-3
                        };
                        let sp = vo.sigma_pos_m;
                        let base_pv = if sp.iter().all(|v| v.is_finite()) {
                            ((sp[0] * sp[0] + sp[1] * sp[1] + sp[2] * sp[2]) / 3.0).clamp(1e-3, 0.5)
                        } else {
                            4e-3
                        };
                        let rot_var = (base_rv + 0.005 * elapsed_s * elapsed_s).max(4e-4);
                        let raw_pos_var =
                            (base_pv + 0.02 * elapsed_s * elapsed_s + 0.01 * drift_m * drift_m)
                                .max(2.5e-3);
                        let trans_var_scale = depth_support.map_or(1.0, |(_, _, s)| s);
                        let pos_var = raw_pos_var * trans_var_scale;
                        let mut cov = [[0.0f64; 6]; 6];
                        cov[0][0] = rot_var;
                        cov[1][1] = rot_var;
                        cov[2][2] = rot_var;
                        cov[3][3] = pos_var;
                        cov[4][4] = pos_var;
                        cov[5][5] = pos_var;

                        let depth_active = depth_support.is_some();
                        let mode_label = match (depth_active, has_sensor) {
                            (true, true) => "vo_coast+depth+imu",
                            (true, false) => "vo_coast+depth",
                            (false, true) => "vo_coast+imu",
                            (false, false) => "vo_coast",
                        };
                        let rig_from_camera = state.last_rig_from_camera.or(vo.rig_from_camera);
                        let cal_status = state.last_cal_status;

                        let fused = state
                            .pose_pool
                            .fill::<!>(
                                || Ok(MultiTagPose::default()),
                                |out| {
                                    out.stamp = if vo.stamp.timestamp_ns > 0 {
                                        vo.stamp
                                    } else {
                                        FrameStamp {
                                            timestamp_ns: now_ns,
                                            sequence: vo.stamp.sequence,
                                        }
                                    };
                                    out.covariance = Some(cov);
                                    out.corners = CornerSource::None;
                                    out.pose.status = cal_status;
                                    out.pose.valid = true;
                                    write_se3_into_multi_tag(
                                        &mut out.pose,
                                        q_coast,
                                        t_aligned,
                                        rig_from_camera,
                                    );
                                    out.pose.rms_px = vo.rms_px;
                                    out.pose.inlier_tags = 0;
                                    out.pose.ambiguity = 0.0;
                                    out.pose.unknown_tags = 0;
                                    out.pose.unsolved_tags = 0;
                                    out.pose.tags.clear();
                                    Ok(())
                                },
                            )
                            .expect("infallible pool fill");

                        let status = state
                            .status_pool
                            .fill::<!>(
                                || Ok(String::with_capacity(160)),
                                |out| {
                                    out.clear();
                                    let _ = write!(
                                        out,
                                        "{mode_label} (sources=1, rejected={rejected}, drift={drift_m:.2}m"
                                    );
                                    if lost > 0 {
                                        let _ = write!(out, ", lost={lost}");
                                    }
                                    out.push(')');
                                    Ok(())
                                },
                            )
                            .expect("infallible pool fill");

                        return (fused, status);
                    }
                } else {
                    rejected += 1;
                    state.vo_field_from_vo = None;
                    state.last_vo_pose = None;
                }
            }
        }
    }

    // Stage 4: No accepted visual sources -> attempt IMU occlusion coasting.
    let max_coast_ns = u64::from(config.max_coast_ms).saturating_mul(1_000_000);
    let elapsed_ns = now_ns.saturating_sub(state.last_visual_ns);
    if state.locked && has_sensor && config.max_coast_ms > 0 && elapsed_ns <= max_coast_ns {
        // The last fused orientation turned about the field's up by the IMU's turn since;
        // held without a heading (orientation only).
        let heading = state.imu.at(now_ns);
        let q_coast = state.imu.coast(heading, state.last_quat);

        state.last_quat = q_coast;
        let t_coast = state.last_translation;
        let rig_from_camera = state.last_rig_from_camera;
        let cal_status = state.last_cal_status;

        let depth_active = depth_support.is_some();
        let imu_cov = depth_support.map(|(_, _, trans_var_scale)| {
            let tv = 2.5e-3 * trans_var_scale;
            let mut m = [[0.0f64; 6]; 6];
            m[0][0] = 4e-4;
            m[1][1] = 4e-4;
            m[2][2] = 4e-4;
            m[3][3] = tv;
            m[4][4] = tv;
            m[5][5] = tv;
            m
        });

        let fused = state
            .pose_pool
            .fill::<!>(
                || Ok(MultiTagPose::default()),
                |out| {
                    out.stamp = FrameStamp {
                        timestamp_ns: now_ns,
                        sequence: 0,
                    };
                    out.covariance = imu_cov;
                    out.corners = CornerSource::None;
                    out.pose.status = cal_status;
                    out.pose.valid = true;
                    write_se3_into_multi_tag(&mut out.pose, q_coast, t_coast, rig_from_camera);
                    out.pose.rms_px = 0.0;
                    out.pose.inlier_tags = 0;
                    out.pose.ambiguity = 0.0;
                    out.pose.unknown_tags = 0;
                    out.pose.unsolved_tags = 0;
                    out.pose.tags.clear();
                    Ok(())
                },
            )
            .expect("infallible pool fill");

        let coast_label = if depth_active {
            "IMU Coast+depth"
        } else {
            "IMU Coast"
        };
        let status = state
            .status_pool
            .fill::<!>(
                || Ok(String::with_capacity(160)),
                |out| {
                    out.clear();
                    let _ = write!(out, "{coast_label} (sources=0, rejected={rejected}");
                    if lost > 0 {
                        let _ = write!(out, ", lost={lost}");
                    }
                    out.push(')');
                    Ok(())
                },
            )
            .expect("infallible pool fill");

        return (fused, status);
    }

    // Stage 4b: Pre-AprilTag / Open-World local tracking (`!state.has_tag_anchor`).
    // When no AprilTag field anchor has ever been seen yet and `allow_local_vo` is
    // enabled, publish live local-frame VO + IMU (or IMU-only) pose so the robot/camera
    // tracks its motion immediately with zero AprilTags; `state.locked` remains `false`
    // so the very first AprilTag snaps immediately to global field coordinates with zero lag.
    if !state.has_tag_anchor && config.allow_local_vo {
        let live_orient_q = orientation.and_then(orientation_quat);
        if let Some(vo) = vo_sample {
            let vo_target = vo_in_target_frame(&vo, vo.rig_from_camera);
            if se3_is_finite(&vo_target) {
                let t_local = [
                    vo_target.translation.x,
                    vo_target.translation.y,
                    vo_target.translation.z,
                ];
                let jump = state
                    .last_local_translation
                    .is_some_and(|prev| dist_3d(t_local, prev) > VO_COAST_MAX_STEP_M);
                if jump {
                    rejected += 1;
                } else {
                    let had_local = state.last_local_translation.is_some();
                    state.last_local_translation = Some(t_local);
                    let q_vo = quat_from_se3(&vo_target);
                    let q_local = if let Some(q_o) = live_orient_q {
                        q_o
                    } else if has_sensor {
                        let frame_ns = if vo.stamp.timestamp_ns > 0 {
                            vo.stamp.timestamp_ns
                        } else {
                            now_ns
                        };
                        let heading = state.imu.at(frame_ns);
                        state.imu.fuse(had_local, heading, q_vo, ROT_ALPHA)
                    } else {
                        q_vo
                    };
                    state.last_quat = q_local;
                    let depth_active = depth_support.is_some();
                    let imu_active = live_orient_q.is_some() || has_sensor;
                    let mode_label = match (depth_active, imu_active) {
                        (true, true) => "local_vo+depth+imu",
                        (true, false) => "local_vo+depth",
                        (false, true) => "local_vo+imu",
                        (false, false) => "local_vo",
                    };
                    let trans_var_scale = depth_support.map_or(1.0, |(_, _, s)| s);
                    let mut cov = [[0.0f64; 6]; 6];
                    cov[0][0] = 1e-3;
                    cov[1][1] = 1e-3;
                    cov[2][2] = 1e-3;
                    cov[3][3] = 4e-3 * trans_var_scale;
                    cov[4][4] = 4e-3 * trans_var_scale;
                    cov[5][5] = 4e-3 * trans_var_scale;
                    let fused = state
                        .pose_pool
                        .fill::<!>(
                            || Ok(MultiTagPose::default()),
                            |out| {
                                out.stamp = if vo.stamp.timestamp_ns > 0 {
                                    vo.stamp
                                } else {
                                    FrameStamp {
                                        timestamp_ns: now_ns,
                                        sequence: vo.stamp.sequence,
                                    }
                                };
                                out.covariance = Some(cov);
                                out.corners = CornerSource::None;
                                out.pose.status = CalibrationStatus::Calibrated;
                                out.pose.valid = true;
                                write_se3_into_multi_tag(
                                    &mut out.pose,
                                    q_local,
                                    t_local,
                                    vo.rig_from_camera,
                                );
                                out.pose.rms_px = vo.rms_px;
                                out.pose.inlier_tags = 0;
                                out.pose.ambiguity = 0.0;
                                out.pose.unknown_tags = 0;
                                out.pose.unsolved_tags = 0;
                                out.pose.tags.clear();
                                Ok(())
                            },
                        )
                        .expect("infallible pool fill");
                    let status = state
                        .status_pool
                        .fill::<!>(
                            || Ok(String::with_capacity(160)),
                            |out| {
                                out.clear();
                                let _ = write!(out, "{mode_label} (sources=1, rejected={rejected}");
                                if lost > 0 {
                                    let _ = write!(out, ", lost={lost}");
                                }
                                out.push(')');
                                Ok(())
                            },
                        )
                        .expect("infallible pool fill");
                    return (fused, status);
                }
            }
        } else if let Some(q_imu) = live_orient_q {
            state.last_quat = q_imu;
            let depth_active = depth_support.is_some();
            let mode_label = if depth_active {
                "local_imu+depth"
            } else {
                "local_imu"
            };
            let mut cov = [[0.0f64; 6]; 6];
            cov[0][0] = 4e-4;
            cov[1][1] = 4e-4;
            cov[2][2] = 4e-4;
            cov[3][3] = 1e-2;
            cov[4][4] = 1e-2;
            cov[5][5] = 1e-2;
            let fused = state
                .pose_pool
                .fill::<!>(
                    || Ok(MultiTagPose::default()),
                    |out| {
                        out.stamp = FrameStamp {
                            timestamp_ns: now_ns,
                            sequence: 0,
                        };
                        out.covariance = Some(cov);
                        out.corners = CornerSource::None;
                        out.pose.status = CalibrationStatus::Calibrated;
                        out.pose.valid = true;
                        write_se3_into_multi_tag(&mut out.pose, q_imu, [0.0, 0.0, 0.0], None);
                        out.pose.rms_px = 0.0;
                        out.pose.inlier_tags = 0;
                        out.pose.ambiguity = 0.0;
                        out.pose.unknown_tags = 0;
                        out.pose.unsolved_tags = 0;
                        out.pose.tags.clear();
                        Ok(())
                    },
                )
                .expect("infallible pool fill");
            let status = state
                .status_pool
                .fill::<!>(
                    || Ok(String::with_capacity(160)),
                    |out| {
                        out.clear();
                        let _ = write!(out, "{mode_label} (sources=0, rejected={rejected}");
                        if lost > 0 {
                            let _ = write!(out, ", lost={lost}");
                        }
                        out.push(')');
                        Ok(())
                    },
                )
                .expect("infallible pool fill");
            return (fused, status);
        }
    }

    // Stage 5: Standby / Coast Expired.
    state.locked = false;
    state.last_was_vo_coast = false;
    state.vo_field_from_vo = None;
    state.last_vo_pose = None;
    state.imu.drop_anchor();
    let fused = state
        .pose_pool
        .fill::<!>(
            || Ok(MultiTagPose::default()),
            |out| {
                out.stamp = FrameStamp {
                    timestamp_ns: now_ns,
                    sequence: 0,
                };
                out.covariance = None;
                out.corners = CornerSource::None;
                out.pose.status = CalibrationStatus::Uncalibrated;
                out.pose.valid = false;
                out.pose.camera_from_reference = se3_identity();
                out.pose.reference_from_camera = se3_identity();
                out.pose.reference_from_rig = None;
                out.pose.rms_px = 0.0;
                out.pose.inlier_tags = 0;
                out.pose.ambiguity = 0.0;
                out.pose.unknown_tags = 0;
                out.pose.unsolved_tags = 0;
                out.pose.tags.clear();
                Ok(())
            },
        )
        .expect("infallible pool fill");

    let standby_label = if vo_coast_expired {
        "coast_expired"
    } else {
        "Standby"
    };
    let status = state
        .status_pool
        .fill::<!>(
            || Ok(String::with_capacity(160)),
            |out| {
                out.clear();
                let _ = write!(out, "{standby_label} (sources=0, rejected={rejected}");
                if lost > 0 {
                    let _ = write!(out, ", lost={lost}");
                }
                out.push(')');
                Ok(())
            },
        )
        .expect("infallible pool fill");

    (fused, status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn euler_quat_up_vector_round_trip() {
        let roll = 12.0_f64.to_radians();
        let pitch = -8.0_f64.to_radians();
        let yaw = 135.0_f64.to_radians();
        let q = quat_from_euler_zyx(roll, pitch, yaw);
        let q_other_yaw = quat_from_euler_zyx(roll, pitch, -42.0_f64.to_radians());

        // Yaw-invariance of body-frame up vector.
        let err = tilt_error_deg(up_body_from_quat(q), up_body_from_quat(q_other_yaw));
        assert!(err < 1e-9, "expected yaw-invariant tilt, got {err}");

        // Yaw extraction matches input.
        assert!((wrap_pi(yaw_from_quat(q) - yaw)).abs() < 1e-12);

        // Rotation matrix matches quaternion.
        let se3 = Se3Transform {
            rotation: rot_from_quat(q),
            translation: Translation3 {
                x: 1.0,
                y: 2.0,
                z: 0.5,
            },
        };
        let q_back = quat_from_se3(&se3);
        let dot = (q[0] * q_back[0] + q[1] * q_back[1] + q[2] * q_back[2] + q[3] * q_back[3]).abs();
        assert!((dot - 1.0).abs() < 1e-12);
    }

    #[test]
    fn slerp_takes_shortest_hemisphere_arc() {
        let a = quat_from_yaw(0.1);
        let b = quat_from_yaw(-0.1);
        let b_neg = [-b[0], -b[1], -b[2], -b[3]];
        let mid = quat_slerp(a, b_neg, 0.5);
        assert!(yaw_from_quat(mid).abs() < 1e-12);
    }

    fn make_valid_map_pose(
        tx: f64,
        ty: f64,
        tz: f64,
        yaw_rad: f64,
        t_ns: i64,
    ) -> crate::mapping::MapPose {
        let se3 = Se3Transform {
            rotation: rot_from_quat(quat_from_yaw(yaw_rad)),
            translation: Translation3 {
                x: tx,
                y: ty,
                z: tz,
            },
        };
        crate::mapping::MapPose {
            frame: 1,
            t_ns,
            sequence: 1,
            state: "tracking",
            reason: "vo_test".to_owned(),
            estimate: Some(eidos_mapping::PoseEstimate {
                reference_from_camera: se3,
                covariance: [[0.0; 6]; 6],
                sigma: eidos_estimation::PoseSigma {
                    position_m: [0.04, 0.04, 0.04],
                    rotation_deg: [0.8, 0.8, 0.8],
                },
                pose_from: eidos_mapping::PoseFrom::Features,
                source: "vo",
                rms_px: 0.9,
                points: 45,
                hypotheses: Vec::new(),
                chosen: 0,
                why: String::new(),
                rig: None,
            }),
            ..crate::mapping::MapPose::default()
        }
    }

    fn make_depth_cloud(n: usize, z_m: f32, t_ns: u64) -> crate::atomic_depth::DepthPointCloud {
        let points = (0..n)
            .map(|i| crate::atomic_depth::ColoredPoint3 {
                x: (i as f32) * 0.01 - 0.5,
                y: 0.0,
                z: z_m,
                r: 128,
                g: 128,
                b: 128,
            })
            .collect();
        crate::atomic_depth::DepthPointCloud {
            frame: 1,
            stamp: FrameStamp {
                timestamp_ns: t_ns,
                sequence: 1,
            },
            world_frame: false,
            width: 64,
            height: 48,
            points,
        }
    }

    fn make_tag_pose(tx: f64, ty: f64, tz: f64, yaw_rad: f64, t_ns: u64) -> MultiTagPose {
        let se3 = Se3Transform {
            rotation: rot_from_quat(quat_from_yaw(yaw_rad)),
            translation: Translation3 {
                x: tx,
                y: ty,
                z: tz,
            },
        };
        let mut out = MultiTagPose {
            stamp: FrameStamp {
                timestamp_ns: t_ns,
                sequence: 1,
            },
            ..MultiTagPose::default()
        };
        out.pose.status = CalibrationStatus::Calibrated;
        out.pose.valid = true;
        out.pose.inlier_tags = 2;
        out.pose.rms_px = 0.4;
        out.pose.ambiguity = 0.05;
        out.pose.reference_from_camera = se3;
        out.pose.camera_from_reference = se3_inverse(se3);
        out
    }

    #[test]
    fn unanchored_vo_and_depth_respect_allow_local_vo_and_snap_cleanly_to_apriltag() {
        // 1. Strict field-only mode (`allow_local_vo = false`): never emits unanchored VO.
        let strict_cfg = MultiPoseFuseConfig {
            allow_local_vo: false,
            ..MultiPoseFuseConfig::default()
        };
        let mut strict_state = MultiPoseFuseState::default();
        let mp = make_valid_map_pose(-0.536, -0.430, -1.167, 0.2, 1_000_000_000);
        let cloud = make_depth_cloud(128, 2.0, 1_000_000_000);

        let (fused_strict, status_strict) = multi_pose_fuse(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some(&mp),
            Some(&cloud),
            strict_cfg,
            &mut strict_state,
        );
        assert!(
            !fused_strict.pose.valid,
            "strict mode must not publish unanchored VO, got status={status_strict}"
        );
        assert!(
            status_strict.starts_with("Standby ("),
            "expected Standby status, got {status_strict}"
        );

        // 2. Default Open-World mode (`allow_local_vo = true`): tracks motion locally with zero
        //    AprilTags, then snaps immediately (< 1e-9 m) when an AprilTag field anchor appears.
        let cfg = MultiPoseFuseConfig::default();
        let mut state = MultiPoseFuseState::default();
        let orient = OrientationSample {
            timestamp_ns: 1_000_000_000,
            qw: (0.25_f64).cos(),
            qx: 0.0,
            qy: 0.0,
            qz: (0.25_f64).sin(),
            valid: true,
            ..OrientationSample::default()
        };
        let vo_local = make_valid_map_pose(0.15, 0.05, 0.0, 0.5, 1_000_000_000);
        let (local_out, local_status) = multi_pose_fuse(
            None,
            None,
            None,
            None,
            None,
            Some(&orient),
            None,
            None,
            None,
            Some(&vo_local),
            Some(&cloud),
            cfg,
            &mut state,
        );
        assert!(
            local_out.pose.valid,
            "expected live local pose ({local_status})"
        );
        assert!(
            local_status.starts_with("local_vo+depth+imu"),
            "expected local_vo+depth+imu, got {local_status}"
        );
        assert!((local_out.pose.reference_from_camera.translation.x - 0.15).abs() < 1e-9);

        // AprilTag appears at (11.3, 4.3, 1.1): must SNAP immediately with zero fighting/lerp!
        let tag_pose = make_tag_pose(11.3, 4.3, 1.1, 0.0, 1_100_000_000);
        let (snapped, snap_status) = multi_pose_fuse(
            Some(&tag_pose),
            None,
            None,
            None,
            None,
            Some(&orient),
            None,
            None,
            None,
            Some(&vo_local),
            None,
            cfg,
            &mut state,
        );
        assert!(snapped.pose.valid, "snapped tag pose valid ({snap_status})");
        assert!(
            (snapped.pose.reference_from_camera.translation.x - 11.3).abs() < 1e-9,
            "must snap immediately to field x=11.3, got {}",
            snapped.pose.reference_from_camera.translation.x
        );
        assert!(
            (snapped.pose.reference_from_camera.translation.y - 4.3).abs() < 1e-9,
            "must snap immediately to field y=4.3"
        );
    }

    #[test]
    fn apriltag_anchor_enables_bounded_relative_delta_vo_coasting_in_field_frame() {
        let cfg = MultiPoseFuseConfig {
            vo_coast_max_s: 2.5,
            ..MultiPoseFuseConfig::default()
        };
        let mut state = MultiPoseFuseState::default();

        // Tick 1: AprilTag anchors robot in field frame at (11.3, 4.3, 1.1), yaw = 90 deg,
        // while VO starts in its completely separate local frame at (0, 0, 0), yaw = 0.
        let tag_pose = make_tag_pose(11.3, 4.3, 1.1, std::f64::consts::FRAC_PI_2, 1_000_000_000);
        let vo_t0 = make_valid_map_pose(0.0, 0.0, 0.0, 0.0, 1_000_000_000);
        let (anchored, s0) = multi_pose_fuse(
            Some(&tag_pose),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some(&vo_t0),
            None,
            cfg,
            &mut state,
        );
        assert!(anchored.pose.valid, "anchor tick valid ({s0})");
        // Initial anchor tick must NOT let unanchored VO pull AprilTag even 1 mm.
        assert!((anchored.pose.reference_from_camera.translation.x - 11.3).abs() < 1e-9);
        assert!((anchored.pose.reference_from_camera.translation.y - 4.3).abs() < 1e-9);
        assert!((anchored.pose.reference_from_camera.translation.z - 1.1).abs() < 1e-9);

        // Tick 2: AprilTags disappear, VO moves +0.30 m along local +X (which is field +Y
        // because the field anchor had yaw = +90 deg!).
        let vo_t1 = make_valid_map_pose(0.30, 0.0, 0.0, 0.0, 1_200_000_000);
        let cloud = make_depth_cloud(256, 2.5, 1_200_000_000);
        let (coast, s1) = multi_pose_fuse(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some(&vo_t1),
            Some(&cloud),
            cfg,
            &mut state,
        );
        assert!(coast.pose.valid, "expected valid VO coast ({s1})");
        assert!(
            s1.starts_with("vo_coast+depth ("),
            "expected vo_coast+depth status, got {s1}"
        );
        let t1 = coast.pose.reference_from_camera.translation;
        assert!(
            (t1.x - 11.3).abs() < 1e-6,
            "field x unchanged, got {}",
            t1.x
        );
        assert!(
            (t1.y - 4.6).abs() < 1e-6,
            "local +0.3 X maps to field +0.3 Y, got {}",
            t1.y
        );
        assert!((t1.z - 1.1).abs() < 1e-6, "field z unchanged, got {}", t1.z);
        assert!(
            coast.covariance.is_some(),
            "VO coast emits elevated drift covariance"
        );

        // Tick 3: After 2.6 s (> 2.5 s bounded coast window), VO coast MUST expire.
        let vo_expired = make_valid_map_pose(0.35, 0.0, 0.0, 0.0, 3_600_000_000);
        let (expired, s2) = multi_pose_fuse(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some(&vo_expired),
            Some(&cloud),
            cfg,
            &mut state,
        );
        assert!(
            !expired.pose.valid,
            "VO coast must expire after 2.5 s without AprilTag re-anchor ({s2})"
        );
        assert!(
            s2.starts_with("coast_expired ("),
            "expected coast_expired status, got {s2}"
        );
    }

    #[test]
    fn wild_vo_jump_during_coasting_is_ejected_cleanly() {
        let cfg = MultiPoseFuseConfig::default();
        let mut state = MultiPoseFuseState::default();

        // Establish AprilTag + VO anchor.
        let tag_pose = make_tag_pose(5.0, 2.0, 0.6, 0.0, 1_000_000_000);
        let vo_t0 = make_valid_map_pose(0.0, 0.0, 0.0, 0.0, 1_000_000_000);
        let (anchored, _) = multi_pose_fuse(
            Some(&tag_pose),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some(&vo_t0),
            None,
            cfg,
            &mut state,
        );
        assert!(anchored.pose.valid);

        // Wild VO glitch (+5.0 m in a single tick) -> MUST be ejected!
        let vo_glitch = make_valid_map_pose(5.0, 0.0, 0.0, 0.0, 1_050_000_000);
        let (ejected, s_eject) = multi_pose_fuse(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some(&vo_glitch),
            None,
            cfg,
            &mut state,
        );
        assert!(
            !ejected.pose.valid,
            "5 m VO glitch must be ejected rather than teleporting ({s_eject})"
        );
        assert!(
            s_eject.contains("rejected=1"),
            "expected rejected=1 in status, got {s_eject}"
        );
    }

    #[test]
    fn apriltag_wins_completely_over_disagreeing_vo_and_reanchors_cleanly() {
        let cfg = MultiPoseFuseConfig::default();
        let mut state = MultiPoseFuseState::default();

        // Tick 1: Establish anchor at (11.3, 4.3, 1.1) with VO at (0, 0, 0).
        let tag_t1 = make_tag_pose(11.3, 4.3, 1.1, 0.0, 2_000_000_000);
        let vo_t1 = make_valid_map_pose(0.0, 0.0, 0.0, 0.0, 2_000_000_000);
        let cloud1 = make_depth_cloud(256, 2.5, 2_000_000_000);
        let (f1, s1) = multi_pose_fuse(
            Some(&tag_t1),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some(&vo_t1),
            Some(&cloud1),
            cfg,
            &mut state,
        );
        assert!(f1.pose.valid, "{s1}");
        assert!((f1.pose.reference_from_camera.translation.x - 11.3).abs() < 1e-9);
        assert!(
            s1.starts_with("vision+depth ("),
            "initial anchor tick uses tag+depth without raw VO blend: {s1}"
        );

        // Tick 2: Aligned VO agrees closely (+0.05 m delta vs +0.06 m tag motion) -> gentle blend!
        let tag_t2 = make_tag_pose(11.36, 4.3, 1.1, 0.0, 2_050_000_000);
        let vo_t2 = make_valid_map_pose(0.05, 0.0, 0.0, 0.0, 2_050_000_000);
        let cloud2 = make_depth_cloud(256, 2.5, 2_050_000_000);
        let (f2, s2) = multi_pose_fuse(
            Some(&tag_t2),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some(&vo_t2),
            Some(&cloud2),
            cfg,
            &mut state,
        );
        assert!(f2.pose.valid, "{s2}");
        assert!(
            s2.starts_with("vision+vo+depth (sources=2,"),
            "expected gentle vision+vo+depth fusion, got {s2}"
        );
        let x2 = f2.pose.reference_from_camera.translation.x;
        assert!(
            (x2 - 11.36).abs() < 0.002,
            "AprilTag must dominate (>95% weight), got x={x2}"
        );
        let cov2 = f2.covariance.expect("depth-tightened covariance");
        assert!(cov2[3][3] < 4e-4, "translation variance tightened by depth");

        // Tick 3: AprilTag visible at (11.4, 4.3, 1.1) while VO suddenly disagrees by 10 m!
        // AprilTag MUST win completely (< 1 mm error, zero fighting!) AND re-anchor VO!
        let tag_t3 = make_tag_pose(11.4, 4.3, 1.1, 0.0, 2_100_000_000);
        let vo_jump = make_valid_map_pose(10.0, 0.0, 0.0, 0.0, 2_100_000_000);
        let (f3, s3) = multi_pose_fuse(
            Some(&tag_t3),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some(&vo_jump),
            None,
            cfg,
            &mut state,
        );
        assert!(f3.pose.valid, "{s3}");
        let err_m = dist_3d(
            [
                f3.pose.reference_from_camera.translation.x,
                f3.pose.reference_from_camera.translation.y,
                f3.pose.reference_from_camera.translation.z,
            ],
            [11.4, 4.3, 1.1],
        );
        assert!(
            err_m < 1e-3,
            "AprilTag must win completely (<1 mm error) against 10 m VO disagreement, err={err_m}m ({s3})"
        );
        assert!(s3.contains("rejected=1"), "disagreeing VO rejected ({s3})");

        // Tick 4: Verify Tick 3 cleanly re-anchored VO so a small +0.10 m VO step coasts
        // smoothly from (11.4, 4.3, 1.1) -> (11.5, 4.3, 1.1)!
        let vo_t4 = make_valid_map_pose(10.1, 0.0, 0.0, 0.0, 2_150_000_000);
        let (f4, s4) = multi_pose_fuse(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some(&vo_t4),
            None,
            cfg,
            &mut state,
        );
        assert!(f4.pose.valid, "re-anchored VO coast valid ({s4})");
        assert!(s4.starts_with("vo_coast ("), "expected vo_coast, got {s4}");
        assert!(
            (f4.pose.reference_from_camera.translation.x - 11.5).abs() < 1e-6,
            "re-anchored VO must coast to 11.5, got {}",
            f4.pose.reference_from_camera.translation.x
        );
    }

    #[test]
    fn open_world_async_clock_vo_and_imu_tracks_smoothly_without_dropout() {
        let cfg = MultiPoseFuseConfig::default();
        let mut state = MultiPoseFuseState::default();

        // Cross-epoch timestamps: VO is on monotonic clock (~10 s) while orientation is on
        // wall-clock epoch (~1.77e18 ns), AND VO lags behind on async Orion updates.
        let mut last_x = -1.0;
        for step in 0u64..8 {
            let vo_x = step as f64 * 0.08;
            let vo_yaw = step as f64 * 0.06;
            let vo = make_valid_map_pose(
                vo_x,
                0.02 * step as f64,
                0.0,
                vo_yaw,
                (10_000_000_000 + step * 50_000_000) as i64,
            );
            let half = 0.5 * vo_yaw;
            let orient = OrientationSample {
                timestamp_ns: 1_776_000_000_000_000_000 + step * 50_000_000,
                qw: half.cos(),
                qx: 0.0,
                qy: 0.0,
                qz: half.sin(),
                valid: true,
                ..OrientationSample::default()
            };
            let (out, status) = multi_pose_fuse(
                None,
                None,
                None,
                None,
                None,
                Some(&orient),
                None,
                None,
                None,
                Some(&vo),
                None,
                cfg,
                &mut state,
            );
            assert!(
                out.pose.valid,
                "Open World step {step} must stay valid, got {status}"
            );
            assert!(
                status.starts_with("local_vo+imu"),
                "expected local_vo+imu, got {status}"
            );
            let x = out.pose.reference_from_camera.translation.x;
            assert!(
                (x - vo_x).abs() < 1e-6 && x > last_x,
                "expected monotonic VO x={vo_x}, got {x}"
            );
            last_x = x;
        }

        // Same-epoch async lag: VO is 450 ms older than orientation (> 250 ms tag max_age_ms,
        // but within the >= 1.0 s async VO window) -> must NOT drop out.
        let vo_lag = make_valid_map_pose(0.72, 0.18, 0.0, 0.5, 20_000_000_000);
        let orient_ahead = OrientationSample {
            timestamp_ns: 20_450_000_000,
            qw: (0.25_f64).cos(),
            qx: 0.0,
            qy: 0.0,
            qz: (0.25_f64).sin(),
            valid: true,
            ..OrientationSample::default()
        };
        let (out_lag, status_lag) = multi_pose_fuse(
            None,
            None,
            None,
            None,
            None,
            Some(&orient_ahead),
            None,
            None,
            None,
            Some(&vo_lag),
            None,
            cfg,
            &mut state,
        );
        assert!(
            out_lag.pose.valid,
            "async 450ms VO must stay valid ({status_lag})"
        );
        assert!(
            status_lag.starts_with("local_vo+imu"),
            "expected local_vo+imu, got {status_lag}"
        );
        assert!((out_lag.pose.reference_from_camera.translation.x - 0.72).abs() < 1e-6);

        // Open World with VO only (no orientation, no IMU): emits `local_vo`.
        let mut vo_only_state = MultiPoseFuseState::default();
        let vo_only = make_valid_map_pose(0.25, -0.10, 0.05, 0.1, 30_000_000_000);
        let (out_vo, status_vo) = multi_pose_fuse(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some(&vo_only),
            None,
            cfg,
            &mut vo_only_state,
        );
        assert!(out_vo.pose.valid, "VO-only Open World valid ({status_vo})");
        assert!(
            status_vo.starts_with("local_vo ("),
            "expected local_vo, got {status_vo}"
        );
    }

    #[test]
    fn lazy_post_tag_vo_anchoring_tracks_smooth_translation_and_yaw_coast() {
        let cfg = MultiPoseFuseConfig::default();
        let mut state = MultiPoseFuseState::default();

        // Tick 0: AprilTag anchors at (5.0, 2.0, 0.8), yaw = 0, while VO has NOT published yet!
        let tag0 = make_tag_pose(5.0, 2.0, 0.8, 0.0, 10_000_000_000);
        let orient0 = OrientationSample {
            timestamp_ns: 10_000_000_000,
            qw: 1.0,
            qx: 0.0,
            qy: 0.0,
            qz: 0.0,
            valid: true,
            ..OrientationSample::default()
        };
        let (f0, s0) = multi_pose_fuse(
            Some(&tag0),
            None,
            None,
            None,
            None,
            Some(&orient0),
            None,
            None,
            None,
            None,
            None,
            cfg,
            &mut state,
        );
        assert!(f0.pose.valid, "{s0}");
        assert!(state.vo_field_from_vo.is_none());

        // Tick 1: Tag disappears; VO arrives in its own unanchored frame (0.2, 0.1, 0.0).
        // Lazy anchor locks VO onto (5.0, 2.0, 0.8) without jumping!
        let vo1 = make_valid_map_pose(0.2, 0.1, 0.0, 0.0, 10_100_000_000);
        let orient1 = OrientationSample {
            timestamp_ns: 10_100_000_000,
            qw: 1.0,
            qx: 0.0,
            qy: 0.0,
            qz: 0.0,
            valid: true,
            ..OrientationSample::default()
        };
        let (f1, s1) = multi_pose_fuse(
            None,
            None,
            None,
            None,
            None,
            Some(&orient1),
            None,
            None,
            None,
            Some(&vo1),
            None,
            cfg,
            &mut state,
        );
        assert!(f1.pose.valid, "lazy post-tag VO coast must be valid ({s1})");
        assert!(
            s1.starts_with("vo_coast+imu"),
            "expected vo_coast+imu, got {s1}"
        );
        assert!((f1.pose.reference_from_camera.translation.x - 5.0).abs() < 1e-6);
        assert!((f1.pose.reference_from_camera.translation.y - 2.0).abs() < 1e-6);

        // Ticks 2..6: Handheld translation (+0.15 m/step along +X) + yaw (+12 deg/step).
        for step in 1u64..=5 {
            let dx = step as f64 * 0.15;
            let yaw = step as f64 * 0.21;
            let t_ns = 10_100_000_000 + step * 100_000_000;
            let vo = make_valid_map_pose(0.2 + dx, 0.1, 0.0, yaw, t_ns as i64);
            let half = 0.5 * yaw;
            let orient = OrientationSample {
                timestamp_ns: t_ns,
                qw: half.cos(),
                qx: 0.0,
                qy: 0.0,
                qz: half.sin(),
                valid: true,
                ..OrientationSample::default()
            };
            let (f, s) = multi_pose_fuse(
                None,
                None,
                None,
                None,
                None,
                Some(&orient),
                None,
                None,
                None,
                Some(&vo),
                None,
                cfg,
                &mut state,
            );
            assert!(f.pose.valid, "step {step} coast valid ({s})");
            assert!(
                s.starts_with("vo_coast+imu"),
                "expected vo_coast+imu at step {step}, got {s}"
            );
            let expected_x = 5.0 + dx;
            assert!(
                (f.pose.reference_from_camera.translation.x - expected_x).abs() < 1e-5,
                "step {step} expected x={expected_x}, got {}",
                f.pose.reference_from_camera.translation.x
            );
        }
    }
}
