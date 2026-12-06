//! Sensor-fused localization (`eidos:localization.imu_fuse`).
//!
//! Combines visual multi-tag localization ([`MultiTagPose`], from
//! `eidos:aruco.multi_tag_pose`) with live IMU readings ([`ImuSample`],
//! `lemnos:imu_sample`) and/or fused AHRS orientation ([`OrientationSample`],
//! `lemnos:orientation`) from Lemnos's `liblemnos_daedalus_source.so` without
//! any cross-repo crate dependency:
//!
//! 1. **Gravity/tilt flip rejection**: rejects single-tag visual fixes
//!    (`inlier_tags <= 1`) whose body-frame gravity/up vector disagrees with
//!    IMU orientation or accelerometer gravity by more than `max_tilt_err_deg`,
//!    eliminating IPPE planar tag-flip spikes.
//! 2. **Yaw-aligned complementary fusion**: aligns the IMU's arbitrary heading
//!    to the visual field frame (`yaw_offset = wrap_pi(vis_yaw - imu_yaw)`),
//!    blends orientation with shortest-hemisphere SLERP (`rot_alpha`), and
//!    exponentially smooths translation (`pos_alpha`).
//! 3. **Occlusion coasting**: when visual tags drop out or are rejected,
//!    propagates the last valid orientation from live IMU orientation or
//!    integrated gyroscope deltas while holding the last valid translation for
//!    up to `max_coast_ms`, then cleanly drops to `valid = false` / `"standby"`
//!    without fabricating position drift.
//!
//! Steady-state execution performs **zero heap allocations**: `fused_pose` is
//! reused via [`OutputPool<MultiTagPose>`] (preserving `tags` capacity) and
//! `status` returns clones of pre-allocated `Arc<String>` labels.

use std::convert::Infallible;
use std::f64::consts::PI;
use std::sync::Arc;

use daedalus::host::HostValue;
use daedalus::prelude::{NodeConfig, Type, WireForm, node};
use eidos_calibration::{
    CalibrationStatus, RotationMatrix3, Se3Transform, Translation3, se3_compose, se3_identity,
    se3_inverse, se3_quaternion,
};

use crate::support::OutputPool;
use crate::types::{FrameStamp, MultiTagPose};

/// Status string emitted when visual localization is fused with live IMU/AHRS.
pub const STATUS_VISION_IMU: &str = "vision+imu";
/// Status string emitted when visual tags are occluded and IMU is coasting orientation.
pub const STATUS_IMU_COAST: &str = "imu_coast";
/// Status string emitted when visual localization is running without live IMU/AHRS.
pub const STATUS_VISION: &str = "vision";
/// Status string emitted when no valid visual fix is active and coasting has expired.
pub const STATUS_STANDBY: &str = "standby";

/// Raw 6-axis IMU reading matching Lemnos `liblemnos_daedalus_source.so`
/// (`lemnos:imu_sample`).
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

/// Fused orientation reading matching Lemnos `liblemnos_daedalus_source.so`
/// (`lemnos:orientation`).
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
        description = "Maximum occlusion coast duration using IMU orientation before reverting to standby.",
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
        description = "Maximum single-tag roll/pitch disagreement against IMU/gravity before rejecting a flipped visual pose.",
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
        description = "Complementary filter rotational blend toward visual pose (0 = IMU only, 1 = vision only).",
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
        description = "Reject single-tag visual poses whose tilt disagrees with IMU/gravity beyond max_tilt_err_deg.",
        label = "Reject tag flips",
        group = "Fusion",
        advanced = false
    )]
    pub reject_flips: bool,
}

impl Default for ImuFuseConfig {
    fn default() -> Self {
        Self {
            max_coast_ms: 500,
            max_tilt_err_deg: 20.0,
            rot_alpha: 0.25,
            pos_alpha: 0.35,
            reject_flips: true,
        }
    }
}

/// Persistent filter state and pre-allocated outputs for [`imu_fuse`].
pub struct ImuFuseState {
    pool: OutputPool<MultiTagPose>,
    status_vision_imu: Arc<String>,
    status_imu_coast: Arc<String>,
    status_vision: Arc<String>,
    status_standby: Arc<String>,
    locked: bool,
    has_yaw_offset: bool,
    yaw_offset: f64,
    last_visual_ns: u64,
    last_imu_ns: u64,
    last_quat: [f64; 4],
    last_translation: [f64; 3],
    last_rig_from_camera: Option<Se3Transform>,
    last_cal_status: CalibrationStatus,
}

impl Default for ImuFuseState {
    fn default() -> Self {
        Self {
            pool: OutputPool::default(),
            status_vision_imu: Arc::new(STATUS_VISION_IMU.to_owned()),
            status_imu_coast: Arc::new(STATUS_IMU_COAST.to_owned()),
            status_vision: Arc::new(STATUS_VISION.to_owned()),
            status_standby: Arc::new(STATUS_STANDBY.to_owned()),
            locked: false,
            has_yaw_offset: false,
            yaw_offset: 0.0,
            last_visual_ns: 0,
            last_imu_ns: 0,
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
        self.has_yaw_offset = false;
        self.yaw_offset = 0.0;
        self.last_visual_ns = 0;
        self.last_imu_ns = 0;
        self.last_quat = [1.0, 0.0, 0.0, 0.0];
        self.last_translation = [0.0, 0.0, 0.0];
        self.last_rig_from_camera = None;
        self.last_cal_status = CalibrationStatus::Uncalibrated;
    }
}

// ---------------------------------------------------------------------------
// Pure f64 3D quaternion / rotation helpers
// ---------------------------------------------------------------------------

#[inline]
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

/// Yaw (ZYX heading about +Z) of a unit quaternion `[w, x, y, z]`.
#[inline]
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

/// Incremental body-frame rotation quaternion from angular rate `(gx, gy, gz)` in rad/s over `dt_s`.
#[inline]
fn quat_from_gyro_delta(gx: f64, gy: f64, gz: f64, dt_s: f64) -> [f64; 4] {
    if !(gx.is_finite() && gy.is_finite() && gz.is_finite() && dt_s.is_finite() && dt_s > 0.0) {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let dx = gx * dt_s;
    let dy = gy * dt_s;
    let dz = gz * dt_s;
    let angle = (dx * dx + dy * dy + dz * dz).sqrt();
    if angle < 1e-12 {
        return [1.0, 0.5 * dx, 0.5 * dy, 0.5 * dz];
    }
    let half = 0.5 * angle;
    let scale = half.sin() / angle;
    [half.cos(), dx * scale, dy * scale, dz * scale]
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
) -> u64 {
    if let Some(o) = orientation.filter(|o| o.valid && o.timestamp_ns > 0) {
        return o.timestamp_ns;
    }
    if let Some(s) = imu.filter(|s| s.valid && s.timestamp_ns > 0) {
        return s.timestamp_ns;
    }
    camera_pose.map_or(0, |p| p.stamp.timestamp_ns)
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

/// Fuses visual multi-tag localization with live IMU/AHRS sensor readings for
/// tag-flip rejection, yaw-aligned complementary smoothing, and short-term
/// occlusion coasting.
#[node(
    id = "eidos:localization.imu_fuse",
    summary = "Fuses visual multi-tag pose with IMU orientation/accel/gyro for flip rejection, complementary smoothing, and occlusion coasting",
    inputs("camera_pose", "imu", "orientation", config = ImuFuseConfig),
    outputs("fused_pose", "status"),
    state(ImuFuseState)
)]
pub fn imu_fuse(
    camera_pose: Option<&MultiTagPose>,
    imu: Option<&ImuSample>,
    orientation: Option<&OrientationSample>,
    config: ImuFuseConfig,
    state: &mut ImuFuseState,
) -> (Arc<MultiTagPose>, Arc<String>) {
    let orient_q = orientation.and_then(orientation_quat);
    let valid_imu = imu.filter(|s| s.valid);
    let accel_up = valid_imu.and_then(accel_up_body);
    let imu_up = orient_q.map(up_body_from_quat).or(accel_up);
    let has_sensor = orient_q.is_some() || valid_imu.is_some();

    let now_ns = current_clock_ns(camera_pose, imu, orientation);
    let gyro_dt_s = match valid_imu {
        Some(s) if s.timestamp_ns > 0 && state.last_imu_ns > 0 => {
            let dt_ns = s.timestamp_ns.saturating_sub(state.last_imu_ns);
            (dt_ns as f64 * 1e-9).clamp(0.0, 0.2)
        }
        _ => 0.0,
    };
    if let Some(s) = valid_imu.filter(|s| s.timestamp_ns > 0) {
        state.last_imu_ns = s.timestamp_ns;
    }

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

        let (q_fused, t_fused, status_arc) = if let Some(q_imu) = orient_q {
            let vis_yaw = yaw_from_quat(q_vis);
            let imu_yaw = yaw_from_quat(q_imu);
            let meas_yaw_offset = wrap_pi(vis_yaw - imu_yaw);
            if !state.locked || !state.has_yaw_offset {
                state.yaw_offset = meas_yaw_offset;
                state.has_yaw_offset = true;
            } else {
                let err = wrap_pi(meas_yaw_offset - state.yaw_offset);
                state.yaw_offset = wrap_pi(state.yaw_offset + rot_alpha * err);
            }
            let q_imu_field =
                quat_normalize(quat_mul(quat_from_yaw(state.yaw_offset), q_imu)).unwrap_or(q_vis);
            let q_out = quat_slerp(q_imu_field, q_vis, rot_alpha);
            let t_out = if state.locked {
                [
                    state.last_translation[0] + pos_alpha * (t_vis[0] - state.last_translation[0]),
                    state.last_translation[1] + pos_alpha * (t_vis[1] - state.last_translation[1]),
                    state.last_translation[2] + pos_alpha * (t_vis[2] - state.last_translation[2]),
                ]
            } else {
                t_vis
            };
            (q_out, t_out, Arc::clone(&state.status_vision_imu))
        } else if let Some(s) = valid_imu {
            let q_pred = if state.locked && gyro_dt_s > 0.0 {
                let dq = quat_from_gyro_delta(s.gx, s.gy, s.gz, gyro_dt_s);
                quat_normalize(quat_mul(state.last_quat, dq)).unwrap_or(q_vis)
            } else {
                q_vis
            };
            let q_out = quat_slerp(q_pred, q_vis, rot_alpha);
            let t_out = if state.locked {
                [
                    state.last_translation[0] + pos_alpha * (t_vis[0] - state.last_translation[0]),
                    state.last_translation[1] + pos_alpha * (t_vis[1] - state.last_translation[1]),
                    state.last_translation[2] + pos_alpha * (t_vis[2] - state.last_translation[2]),
                ]
            } else {
                t_vis
            };
            (q_out, t_out, Arc::clone(&state.status_vision_imu))
        } else {
            (q_vis, t_vis, Arc::clone(&state.status_vision))
        };

        state.locked = true;
        state.last_visual_ns = now_ns;
        state.last_quat = q_fused;
        state.last_translation = t_fused;
        state.last_rig_from_camera = rig_from_camera;
        state.last_cal_status = vis.pose.status;

        let fused = state
            .pool
            .fill::<Infallible>(
                || Ok(MultiTagPose::default()),
                |out| {
                    out.stamp = vis.stamp;
                    out.covariance = vis.covariance;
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
        let q_coast = if let Some(q_imu) = orient_q {
            if !state.has_yaw_offset {
                state.yaw_offset = wrap_pi(yaw_from_quat(state.last_quat) - yaw_from_quat(q_imu));
                state.has_yaw_offset = true;
            }
            quat_normalize(quat_mul(quat_from_yaw(state.yaw_offset), q_imu))
                .unwrap_or(state.last_quat)
        } else if let Some(s) = valid_imu {
            let dq = quat_from_gyro_delta(s.gx, s.gy, s.gz, gyro_dt_s);
            quat_normalize(quat_mul(state.last_quat, dq)).unwrap_or(state.last_quat)
        } else {
            state.last_quat
        };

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
            .fill::<Infallible>(
                || Ok(MultiTagPose::default()),
                |out| {
                    out.stamp = stamp;
                    out.covariance = None;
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

        return (fused, Arc::clone(&state.status_imu_coast));
    }

    // Coast window expired or no prior lock: drop cleanly to standby.
    state.locked = false;
    state.has_yaw_offset = false;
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
        .fill::<Infallible>(
            || Ok(MultiTagPose::default()),
            |out| {
                out.stamp = stamp;
                out.covariance = None;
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

    (fused, Arc::clone(&state.status_standby))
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
}
