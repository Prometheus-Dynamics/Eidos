//! The IMU node (`eidos:localization.imu_attitude`): one [`HeadingEstimator`] per board
//! gives, at each camera frame's own timestamp, world up in the rig's axes with its sigma
//! (`up`, [`UpPrior`]: the pose nodes' `up_prior` input, for their coplanar mirror check, and
//! the fusion nodes' `up`, for flip rejection) and the heading about up (`heading`,
//! [`Heading`]: the fusion nodes' `heading` input, in place of their own estimator).
//!
//! The node runs the fusion nodes' IMU side ([`ImuHeading`]: the estimator fed from
//! `imu_batch`, or from `imu` without batches, with the same mounts), and takes both outputs
//! from one interpolation ([`HeadingEstimator::estimate_and_up`]): a fusion node wired to it
//! gets the very heading and up its own estimator would give on the same readings.
//!
//! [`HeadingEstimator`]: super::HeadingEstimator
//! [`HeadingEstimator::estimate_and_up`]: super::HeadingEstimator::estimate_and_up

use daedalus::host::HostValue;
use daedalus::prelude::{NodeConfig, Type, WireForm, node};
use eidos_calibration::RotationMatrix3;

use super::heading::mat_vec;
use super::imu_heading::{ImuHeading, ImuMount, mount_rotation};
use super::{HeadingStatus, ImuBatch, ImuSample, batch_newest_ns};
use crate::frames::StyxFrame;
use crate::types::FrameStamp;

/// World up in a pose node's rig frame at one frame's time (`eidos:up_prior`): the
/// `extrinsics`' rig, or the camera's optical frame (`x` right, `y` down, `z` forward) for a
/// node without extrinsics. The known tags' frame is taken to have `+z` up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Type, WireForm)]
#[type_key("eidos:up_prior")]
pub struct UpPrior {
    /// The time it is for (the frame's timestamp; the frames' and the IMU's clock), ns.
    pub timestamp_ns: u64,
    /// Up, unit, in the rig's axes.
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// One standard deviation of up's angle, radians.
    pub sigma_rad: f64,
    /// False when no usable up is known at the frame (no IMU yet, or its stream stalled).
    pub valid: bool,
}

impl UpPrior {
    /// Up as a vector.
    pub fn up(&self) -> [f64; 3] {
        [self.x, self.y, self.z]
    }

    /// Valid, with a finite sigma of at least 0 and an up longer than 0.5.
    pub fn usable(&self) -> bool {
        let n = self.up().iter().map(|v| v * v).sum::<f64>().sqrt();
        self.valid
            && self.sigma_rad.is_finite()
            && self.sigma_rad >= 0.0
            && n.is_finite()
            && n > 0.5
    }

    /// Host inspection representation.
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            (
                "timestamp_ns".to_owned(),
                HostValue::Int(self.timestamp_ns as i64),
            ),
            ("x".to_owned(), HostValue::Float(self.x)),
            ("y".to_owned(), HostValue::Float(self.y)),
            ("z".to_owned(), HostValue::Float(self.z)),
            ("sigma_rad".to_owned(), HostValue::Float(self.sigma_rad)),
            ("valid".to_owned(), HostValue::Bool(self.valid)),
        ])
    }
}

/// The board's heading about world up at one frame's time (`eidos:heading`), from
/// [`HeadingEstimator::estimate`](super::HeadingEstimator::estimate), with what a fusion node
/// needs to run on it in place of its own estimator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Type, WireForm)]
#[type_key("eidos:heading")]
pub struct Heading {
    /// The time it is for (the frame's timestamp; without a frame, the newest reading's), ns.
    pub timestamp_ns: u64,
    /// Turn about up, radians, counter-clockwise seen from above, continuous, from an
    /// arbitrary zero (the estimator's first reading).
    pub heading_rad: f64,
    /// Rate about up with the learnt gyro bias removed, rad/s.
    pub yaw_rate_rad_s: f64,
    /// One standard deviation of `heading_rad` since its zero, radians.
    pub sigma_rad: f64,
    /// How far past the newest gyro reading `timestamp_ns` is (carried at its rate, at most
    /// 50 ms), ns; 0 inside the readings.
    pub ahead_ns: u64,
    /// A still window has given the gyro bias (without one the heading drifts by the whole
    /// bias, and `sigma_rad` is from the bias prior).
    pub bias_learnt: bool,
    /// The heading can be used: the IMU is live and the time is within the readings (or
    /// up to 50 ms past them). A fusion node fuses and coasts on it only then.
    pub valid: bool,
    /// The IMU counts this tick (the newest batch was valid, or a valid sample came): a fusion
    /// node with no valid heading on a live tick holds its pose, as with its own estimator.
    pub live: bool,
    /// Readings the provider reported lost, summed since the node started.
    pub lost: u64,
    /// The newest reading of this tick's input (a valid batch's, else the valid sample's),
    /// 0 when none came: the fusion node's clock, as when the batch reaches it.
    pub newest_ns: u64,
    /// The heading at `newest_ns` (when it is not 0): where `multi_pose_fuse` coasts to.
    pub newest_heading_rad: f64,
}

impl Heading {
    /// Host inspection representation.
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            (
                "timestamp_ns".to_owned(),
                HostValue::Int(self.timestamp_ns as i64),
            ),
            ("heading_rad".to_owned(), HostValue::Float(self.heading_rad)),
            (
                "yaw_rate_rad_s".to_owned(),
                HostValue::Float(self.yaw_rate_rad_s),
            ),
            ("sigma_rad".to_owned(), HostValue::Float(self.sigma_rad)),
            ("ahead_ns".to_owned(), HostValue::Int(self.ahead_ns as i64)),
            ("bias_learnt".to_owned(), HostValue::Bool(self.bias_learnt)),
            ("valid".to_owned(), HostValue::Bool(self.valid)),
            ("live".to_owned(), HostValue::Bool(self.live)),
            ("lost".to_owned(), HostValue::Int(self.lost as i64)),
            (
                "newest_ns".to_owned(),
                HostValue::Int(self.newest_ns as i64),
            ),
            (
                "newest_heading_rad".to_owned(),
                HostValue::Float(self.newest_heading_rad),
            ),
        ])
    }
}

/// Configuration of `eidos:localization.imu_attitude`: the IMU's mounts (on the fusion nodes
/// too, for their own estimator; with `heading` wired only these count).
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct ImuAttitudeConfig {
    #[port(
        default = 1.0,
        min = -1.0,
        max = 1.0,
        step = 0.01,
        description = "Rotation from the IMU chip's axes to the board's, quaternion w (normalized; all zero = identity). Identity when the IMU provider already rotates samples into board axes (batches always are).",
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
        description = "Rotation from the IMU chip's axes to the board's, quaternion x.",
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
        description = "Rotation from the IMU chip's axes to the board's, quaternion y.",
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
        description = "Rotation from the IMU chip's axes to the board's, quaternion z.",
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
        description = "Rotation from the board's axes to the pose node's rig (its extrinsics' rig; the camera's optical frame for a node without extrinsics), quaternion w (normalized; all zero = identity).",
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
        description = "Rotation from the board's axes to the pose node's rig, quaternion x.",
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
        description = "Rotation from the board's axes to the pose node's rig, quaternion y.",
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
        description = "Rotation from the board's axes to the pose node's rig, quaternion z.",
        label = "Rig from board qz",
        group = "Mount",
        advanced = true
    )]
    pub rig_from_board_qz: f64,
}

impl Default for ImuAttitudeConfig {
    fn default() -> Self {
        Self {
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

impl ImuAttitudeConfig {
    /// `board_from_imu` as a rotation (identity when the quaternion is zero or not finite).
    pub fn board_from_imu(&self) -> RotationMatrix3 {
        mount_rotation([
            self.board_from_imu_qw,
            self.board_from_imu_qx,
            self.board_from_imu_qy,
            self.board_from_imu_qz,
        ])
    }

    /// `rig_from_board` as a rotation (identity when the quaternion is zero or not finite).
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

/// The IMU state of [`imu_attitude`], kept across ticks: one estimator for the board.
#[derive(Default)]
pub struct ImuAttitudeState {
    imu: ImuHeading,
}

impl ImuAttitudeState {
    /// One tick of [`imu_attitude`] without a frame value: takes the readings, then gives up
    /// and heading at `t_ns` (the frame's time; `None` for the newest reading's).
    pub fn step(
        &mut self,
        config: &ImuAttitudeConfig,
        t_ns: Option<u64>,
        imu_batch: Option<&ImuBatch>,
        imu: Option<&ImuSample>,
    ) -> (UpPrior, Heading) {
        let mount = config.mount();
        let sample = self.imu.take(&mount, imu, imu_batch, None);
        let newest_ns = batch_newest_ns(imu_batch)
            .or_else(|| sample.map(|s| s.timestamp_ns))
            .unwrap_or(0);
        let t = t_ns
            .filter(|&t| t > 0)
            .or((newest_ns > 0).then_some(newest_ns))
            .or_else(|| self.imu.newest_ns())
            .unwrap_or(0);
        let (estimate, heading, up) = self.imu.attitude_at(t);
        let up = match up {
            Some(up) => {
                let [x, y, z] = mat_vec(&mount.rig_from_board, up.up_board);
                UpPrior {
                    timestamp_ns: t,
                    x,
                    y,
                    z,
                    sigma_rad: up.sigma_rad,
                    valid: true,
                }
            }
            None => UpPrior {
                timestamp_ns: t,
                z: 1.0,
                sigma_rad: core::f64::consts::PI,
                ..UpPrior::default()
            },
        };
        let mut out = Heading {
            timestamp_ns: t,
            valid: heading.is_some(),
            live: self.imu.live(),
            lost: self.imu.lost(),
            newest_ns,
            ..Heading::default()
        };
        if let Some(e) = estimate {
            out.heading_rad = e.heading_rad;
            out.yaw_rate_rad_s = e.yaw_rate_rad_s;
            out.sigma_rad = e.sigma_heading_rad;
            out.ahead_ns = match e.status {
                HeadingStatus::Extrapolated { ahead_ns } => ahead_ns,
                _ => 0,
            };
            out.bias_learnt = self.imu.bias_learnt();
            out.newest_heading_rad = if newest_ns == t || newest_ns == 0 {
                e.heading_rad
            } else {
                self.imu.heading_at(newest_ns)
            };
        }
        (up, out)
    }
}

/// World up and the heading about it at each frame's own timestamp, from one estimator fed by
/// the IMU (`imu_batch`, or `imu` samples without batches). `up` is in the pose node's rig
/// axes (`rig_from_board`), with its sigma: the `up_prior` input of `aruco.multi_tag_pose` and
/// `detectors.apriltag_pose`, and the `up` input of the fusion nodes. `heading` is the fusion
/// nodes' `heading` input. Without a frame (a tick with readings only) both are for the
/// newest reading's time. `valid` is false until the IMU gives a usable value at the time
/// (and when its stream stalls).
#[node(
    id = "eidos:localization.imu_attitude",
    summary = "One IMU estimator per board: world up (rig axes, with its sigma) and the heading about up at each frame's timestamp, for the pose nodes' mirror check and the fusion nodes",
    inputs("frame", "imu_batch", "imu", config = ImuAttitudeConfig),
    outputs("up", "heading"),
    state(ImuAttitudeState)
)]
pub fn imu_attitude(
    frame: Option<&StyxFrame>,
    imu_batch: Option<&ImuBatch>,
    imu: Option<&ImuSample>,
    config: ImuAttitudeConfig,
    state: &mut ImuAttitudeState,
) -> (UpPrior, Heading) {
    let t_ns = frame.map(|f| FrameStamp::of(f).timestamp_ns);
    state.step(&config, t_ns, imu_batch, imu)
}
