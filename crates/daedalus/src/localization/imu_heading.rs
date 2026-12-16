//! The IMU side both fusion nodes share (`imu_fuse` and `multi_pose_fuse`), and the IMU node
//! runs (`imu_attitude`): the mounts, the [`HeadingEstimator`] fed from the `imu_batch` input
//! (or, without one, the `imu` input), up for flip rejection, and the heading's offset to the
//! field (an anchor: the last fused orientation at a known heading). A fusion node with its
//! `heading` input wired takes heading (and up, from `up`) from the IMU node instead: its own
//! estimator is then never fed or queried.

use eidos_calibration::RotationMatrix3;

use super::heading::{MAX_EXTRAPOLATION_NS, mat_vec};
use super::imu_attitude::{Heading, UpPrior};
use super::{
    HeadingEstimate, HeadingEstimator, HeadingStatus, ImuBatch, ImuSample, UpEstimate,
    accel_up_body, quat_from_yaw, quat_mul, quat_normalize, quat_slerp, rot_from_quat,
    up_body_from_quat,
};

/// Identity: batches are in board axes.
const IDENTITY: RotationMatrix3 = RotationMatrix3 {
    m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
};

/// A mount quaternion `[w, x, y, z]` from config as a rotation (identity when it is zero or
/// not finite).
pub(super) fn mount_rotation(q: [f64; 4]) -> RotationMatrix3 {
    rot_from_quat(quat_normalize(q).unwrap_or([1.0, 0.0, 0.0, 0.0]))
}

/// The two mounts a fusion node's config gives.
#[derive(Clone, Copy, Debug)]
pub(super) struct ImuMount {
    /// IMU chip axes to board axes.
    pub board_from_imu: RotationMatrix3,
    /// Board axes to the pose's rig (or camera, when the pose has no rig).
    pub rig_from_board: RotationMatrix3,
}

/// Heading, up and the heading's offset to the field, kept across ticks.
pub(super) struct ImuHeading {
    estimator: HeadingEstimator,
    /// A batch was seen: heading comes from batches only, the `imu` input is ignored for it.
    batch_mode: bool,
    /// The newest batch's `valid`.
    batch_valid: bool,
    /// Heading is given this tick (a valid sample, or batches flowing).
    live: bool,
    /// Readings the provider dropped, summed over every batch since the last reset.
    lost: u64,
    has_anchor: bool,
    anchor_quat: [f64; 4],
    anchor_heading: f64,
    /// The newest `heading` input, once one came: heading is then the IMU node's (wired),
    /// and the estimator stays idle.
    wired: Option<Heading>,
    // Newest-wins pose and attitude edges can arrive on separate ticks.
    wired_up: Option<UpPrior>,
}

impl Default for ImuHeading {
    fn default() -> Self {
        Self {
            estimator: HeadingEstimator::default(),
            batch_mode: false,
            batch_valid: false,
            live: false,
            lost: 0,
            has_anchor: false,
            anchor_quat: [1.0, 0.0, 0.0, 0.0],
            anchor_heading: 0.0,
            wired: None,
            wired_up: None,
        }
    }
}

impl ImuHeading {
    /// Forgets the samples, the bias and the anchor.
    pub(super) fn reset(&mut self) {
        self.estimator.reset();
        self.batch_mode = false;
        self.batch_valid = false;
        self.live = false;
        self.lost = 0;
        self.wired = None;
        self.wired_up = None;
        self.drop_anchor();
    }

    /// Forgets the heading's offset to the field (the next fix sets it again).
    pub(super) fn drop_anchor(&mut self) {
        self.has_anchor = false;
        self.anchor_quat = [1.0, 0.0, 0.0, 0.0];
        self.anchor_heading = 0.0;
    }

    /// Takes this tick's IMU input. With a batch (`imu_batch` wired) every reading of it goes
    /// to the estimator in stamp order (board axes, so `board_from_imu` is not applied), and
    /// from the first batch on `imu` no longer feeds the heading. Without batches a valid
    /// `imu` sample is pushed with the configured mount. Returns the valid sample (still used
    /// for up when the estimator has none, and for the clock).
    ///
    /// From the first `heading` on (the IMU node's, wired) nothing goes to the estimator:
    /// `live` and `lost` are the newest heading's, kept on ticks without one, and `batch` and
    /// `imu` feed no heading.
    pub(super) fn take<'a>(
        &mut self,
        mount: &ImuMount,
        imu: Option<&'a ImuSample>,
        batch: Option<&ImuBatch>,
        heading: Option<&Heading>,
    ) -> Option<&'a ImuSample> {
        let valid = imu.filter(|s| s.valid);
        if let Some(h) = heading {
            self.wired = Some(*h);
            self.live = h.live;
            self.lost = h.lost;
        }
        if self.wired.is_some() {
            return valid;
        }
        if let Some(b) = batch {
            if !self.batch_mode {
                // Samples taken so far were in the chip's axes, with another clock path.
                self.estimator.reset();
                self.estimator.set_board_from_imu(IDENTITY);
                self.batch_mode = true;
            }
            self.lost = self.lost.saturating_add(u64::from(b.lost));
            self.batch_valid = b.valid;
            self.estimator.push_batch(b);
        }
        if self.batch_mode {
            self.live = self.batch_valid && self.estimator.newest_ns().is_some();
        } else {
            self.estimator.set_board_from_imu(mount.board_from_imu);
            if let Some(s) = valid {
                self.estimator
                    .push(s.timestamp_ns, [s.gx, s.gy, s.gz], [s.ax, s.ay, s.az]);
            }
            self.live = valid.is_some();
        }
        valid
    }

    /// An unstamped prior applies on arrival only. A new invalid sample clears
    /// the previous prior just as an invalid camera frame clears its slot.
    pub(super) fn observe_up(&mut self, up: Option<&UpPrior>) {
        if let Some(sample) = up {
            self.wired_up = sample.usable().then_some(*sample);
        } else if self.wired_up.is_some_and(|u| u.timestamp_ns == 0) {
            self.wired_up = None;
        }
    }

    /// Readings the provider reported lost, summed since the last reset.
    pub(super) fn lost(&self) -> u64 {
        self.lost
    }

    /// Whether this tick counts as having the IMU: it carries a valid `imu` sample, or
    /// batches are wired and the newest was valid.
    pub(super) fn live(&self) -> bool {
        self.live
    }

    /// Heading and up at `t_ns` on a live tick. From batches, none past 50 ms beyond the
    /// newest reading (the stream stalled) or before the history.
    ///
    /// Wired, the IMU node's heading: as given at its own timestamp (or at its `newest_ns`),
    /// carried by its yaw rate to another `t_ns` within 50 ms of it (a fusion node asks at its
    /// frames' times or the newest reading's, which are the IMU node's when both take the
    /// same frames and readings), none when it is not valid. Its
    /// `up_board` is not set (up comes from the `up` input, [`Self::up_rig`]).
    pub(super) fn at(&self, t_ns: u64) -> Option<HeadingEstimate> {
        if !self.live {
            return None;
        }
        if let Some(h) = self.wired {
            return wired_at(&h, t_ns);
        }
        self.filter_heading(self.estimator.estimate(t_ns))
    }

    /// The estimate, when it gives a heading: not before any reading, and from batches not
    /// outside the history.
    fn filter_heading(&self, e: HeadingEstimate) -> Option<HeadingEstimate> {
        match e.status {
            HeadingStatus::NoSamples => None,
            HeadingStatus::OutsideHistory if self.batch_mode => None,
            _ => Some(e),
        }
    }

    /// The estimate at `t_ns` (`None` on a tick that is not live) and what [`Self::at`] and
    /// up (when usable, [`HeadingEstimator::up`]) give from it, in one interpolation: the
    /// IMU node's outputs.
    pub(super) fn attitude_at(
        &self,
        t_ns: u64,
    ) -> (
        Option<HeadingEstimate>,
        Option<HeadingEstimate>,
        Option<UpEstimate>,
    ) {
        if !self.live {
            return (None, None, None);
        }
        let (e, up) = self.estimator.estimate_and_up(t_ns);
        (
            Some(e),
            self.filter_heading(e),
            Some(up).filter(UpEstimate::valid),
        )
    }

    /// The newest reading the estimator took.
    pub(super) fn newest_ns(&self) -> Option<u64> {
        self.estimator.newest_ns()
    }

    /// The estimator's heading at `t_ns`, whatever its status.
    pub(super) fn heading_at(&self, t_ns: u64) -> f64 {
        self.estimator.estimate(t_ns).heading_rad
    }

    /// The estimator has learnt the gyro bias (a still window was seen).
    pub(super) fn bias_learnt(&self) -> bool {
        self.estimator.gyro_bias_board().is_some()
    }

    /// World up in the rig's (or camera's) axes for flip rejection: the estimator's
    /// (`heading`), else the orientation's (`orient_q`, an AHRS quaternion world from chip),
    /// else this sample's acceleration; each turned by the mounts. Wired (a `heading` came),
    /// the `up` input's when valid, else none: the mounts are the IMU node's.
    pub(super) fn up_rig(
        &self,
        mount: &ImuMount,
        heading: Option<HeadingEstimate>,
        orient_q: Option<[f64; 4]>,
        imu: Option<&ImuSample>,
        pose_ns: u64,
    ) -> Option<[f64; 3]> {
        if self.wired.is_some() {
            return self
                .wired_up
                .as_ref()
                .filter(|u| {
                    u.timestamp_ns == 0 || u.timestamp_ns.abs_diff(pose_ns) <= MAX_EXTRAPOLATION_NS
                })
                .map(UpPrior::up);
        }
        heading
            .map(|h| h.up_board)
            .or_else(|| orient_q.map(|q| mat_vec(&mount.board_from_imu, up_body_from_quat(q))))
            .or_else(|| {
                imu.and_then(accel_up_body)
                    .map(|u| mat_vec(&mount.board_from_imu, u))
            })
            .map(|u| mat_vec(&mount.rig_from_board, u))
    }

    /// The anchor turned about the field's +z by the heading change since it was set.
    fn predict(&self, heading: HeadingEstimate) -> Option<[f64; 4]> {
        quat_normalize(quat_mul(
            quat_from_yaw(heading.heading_rad - self.anchor_heading),
            self.anchor_quat,
        ))
    }

    /// The orientation of a visual fix `q_vis` (field from rig): the prediction (when
    /// `locked` and anchored) blended toward vision by `rot_alpha`. The result becomes the
    /// anchor. Without a heading (no IMU sample) it is `q_vis` and the anchor is dropped.
    pub(super) fn fuse(
        &mut self,
        locked: bool,
        heading: Option<HeadingEstimate>,
        q_vis: [f64; 4],
        rot_alpha: f64,
    ) -> [f64; 4] {
        let Some(h) = heading else {
            self.drop_anchor();
            return q_vis;
        };
        let q_pred = if locked && self.has_anchor {
            self.predict(h).unwrap_or(q_vis)
        } else {
            q_vis
        };
        let q_out = quat_slerp(q_pred, q_vis, rot_alpha);
        self.anchor_quat = q_out;
        self.anchor_heading = h.heading_rad;
        self.has_anchor = true;
        q_out
    }

    /// The coasting orientation: the anchor (set to `last_quat` if there is none) turned by
    /// the heading change; `last_quat` held without a heading.
    pub(super) fn coast(
        &mut self,
        heading: Option<HeadingEstimate>,
        last_quat: [f64; 4],
    ) -> [f64; 4] {
        let Some(h) = heading else {
            return last_quat;
        };
        if !self.has_anchor {
            self.anchor_quat = last_quat;
            self.anchor_heading = h.heading_rad;
            self.has_anchor = true;
        }
        self.predict(h).unwrap_or(last_quat)
    }
}

/// The IMU node's heading `h` at `t_ns` (see [`ImuHeading::at`]).
fn wired_at(h: &Heading, t_ns: u64) -> Option<HeadingEstimate> {
    if !h.valid {
        return None;
    }
    let dt_ns = i128::from(t_ns) - i128::from(h.timestamp_ns);
    if dt_ns.unsigned_abs() > u128::from(MAX_EXTRAPOLATION_NS) {
        return None;
    }
    let heading_rad = if dt_ns == 0 {
        h.heading_rad
    } else if h.newest_ns > 0 && t_ns == h.newest_ns {
        h.newest_heading_rad
    } else {
        h.heading_rad + h.yaw_rate_rad_s * (dt_ns as f64 * 1e-9)
    };
    let status = if !h.bias_learnt {
        HeadingStatus::NoBias
    } else if h.ahead_ns > 0 {
        HeadingStatus::Extrapolated {
            ahead_ns: h.ahead_ns,
        }
    } else {
        HeadingStatus::Valid
    };
    Some(HeadingEstimate {
        heading_rad,
        yaw_rate_rad_s: h.yaw_rate_rad_s,
        up_board: [0.0, 0.0, 1.0],
        sigma_heading_rad: h.sigma_rad,
        status,
    })
}
