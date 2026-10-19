//! The factor graph: variables (rig poses and landmarks), the rig's
//! cameras, and the factors between them. The caller owns it; the solver
//! reads and updates its values and keeps nothing of it between calls but
//! reusable buffers.

use crate::constraints::{
    LandmarkPrior, PixelObservation, PosePrior, RelativePoseConstraint, Timestamp,
};
use crate::factors::linearize;
use crate::linalg::small::sqrt_information;
use eidos_calibration::{CameraCalibration, Point3, RobustLoss, Se3Transform, se3_identity};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A rig pose variable: the rig body's pose in the reference frame
/// (`reference_T_body`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PoseId(pub usize);

/// A landmark variable: a point in the reference frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct LandmarkId(pub usize);

/// One camera of the rig.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CameraId(pub usize);

/// A factor, in the order factors were added.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FactorId(pub usize);

/// A camera fixed to the rig: its calibration (pinhole or fisheye, see
/// [`eidos_calibration::LensModel`]) and its pose in the rig body
/// (`body_T_camera`, the camera's extrinsics).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RigCamera {
    pub calibration: CameraCalibration,
    pub body_from_camera: Se3Transform,
}

impl RigCamera {
    /// A camera at the body origin, looking along the body's `z`.
    pub fn at_body_origin(calibration: CameraCalibration) -> Self {
        Self {
            calibration,
            body_from_camera: se3_identity(),
        }
    }
}

/// Why a factor was not added.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GraphError {
    UnknownPose(PoseId),
    UnknownLandmark(LandmarkId),
    UnknownCamera(CameraId),
    UnknownFactor(FactorId),
    /// The information matrix is not symmetric positive definite.
    InvalidInformation,
    /// A relative-pose constraint between a pose and itself.
    SamePose(PoseId),
    /// No pose of a [`crate::PoseGraph`] carries the constraint's time.
    NoPoseAt(Timestamp),
}

impl core::fmt::Display for GraphError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnknownPose(id) => write!(f, "unknown pose {}", id.0),
            Self::UnknownLandmark(id) => write!(f, "unknown landmark {}", id.0),
            Self::UnknownCamera(id) => write!(f, "unknown camera {}", id.0),
            Self::UnknownFactor(id) => write!(f, "unknown factor {}", id.0),
            Self::InvalidInformation => f.write_str("information matrix is not positive definite"),
            Self::SamePose(id) => write!(f, "relative pose from pose {} to itself", id.0),
            Self::NoPoseAt(time) => write!(f, "no pose at time {} ns", time.0),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for GraphError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Variable {
    Pose(usize),
    Landmark(usize),
}

impl Variable {
    pub(crate) fn dim(self) -> usize {
        match self {
            Self::Pose(_) => 6,
            Self::Landmark(_) => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum FactorKind {
    Reprojection {
        pose: usize,
        camera: usize,
        landmark: usize,
        observation: PixelObservation,
    },
    RelativePose {
        from: usize,
        to: usize,
        constraint: RelativePoseConstraint,
    },
    PosePrior {
        pose: usize,
        prior: PosePrior,
    },
    LandmarkPrior {
        landmark: usize,
        prior: LandmarkPrior,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Factor {
    pub kind: FactorKind,
    pub loss: RobustLoss,
    /// The upper-triangular square root of the information, top-left
    /// `dim x dim` used.
    pub sqrt_information: [[f64; 6]; 6],
    pub enabled: bool,
}

impl Factor {
    pub(crate) fn variables(&self) -> [Option<Variable>; 2] {
        match self.kind {
            FactorKind::Reprojection { pose, landmark, .. } => [
                Some(Variable::Pose(pose)),
                Some(Variable::Landmark(landmark)),
            ],
            FactorKind::RelativePose { from, to, .. } => {
                [Some(Variable::Pose(from)), Some(Variable::Pose(to))]
            }
            FactorKind::PosePrior { pose, .. } => [Some(Variable::Pose(pose)), None],
            FactorKind::LandmarkPrior { landmark, .. } => {
                [Some(Variable::Landmark(landmark)), None]
            }
        }
    }

    fn tag(&self) -> u64 {
        match self.kind {
            FactorKind::Reprojection { .. } => 1,
            FactorKind::RelativePose { .. } => 2,
            FactorKind::PosePrior { .. } => 3,
            FactorKind::LandmarkPrior { .. } => 4,
        }
    }
}

/// A factor graph over rig poses and landmarks (see the crate docs).
///
/// Values are updated in place by [`crate::Solver::solve`]. Factors can be
/// switched off ([`FactorGraph::set_factor_enabled`]) and variables held
/// fixed; neither removes anything, so ids stay valid. [`FactorGraph::clear`]
/// empties the graph and keeps its memory for the next problem.
#[derive(Clone, Debug, Default)]
pub struct FactorGraph {
    pub(crate) poses: Vec<Se3Transform>,
    pub(crate) pose_fixed: Vec<bool>,
    pub(crate) landmarks: Vec<[f64; 3]>,
    pub(crate) landmark_fixed: Vec<bool>,
    pub(crate) cameras: Vec<RigCamera>,
    pub(crate) factors: Vec<Factor>,
}

impl FactorGraph {
    pub fn new() -> Self {
        Self::default()
    }

    /// Empties the graph, keeping its allocations.
    pub fn clear(&mut self) {
        self.poses.clear();
        self.pose_fixed.clear();
        self.landmarks.clear();
        self.landmark_fixed.clear();
        self.cameras.clear();
        self.factors.clear();
    }

    pub fn add_camera(&mut self, camera: RigCamera) -> CameraId {
        self.cameras.push(camera);
        CameraId(self.cameras.len() - 1)
    }

    pub fn camera(&self, id: CameraId) -> Option<&RigCamera> {
        self.cameras.get(id.0)
    }

    /// Replaces a camera (a new calibration or extrinsics); the structure
    /// of the problem is unchanged.
    pub fn set_camera(&mut self, id: CameraId, camera: RigCamera) -> Result<(), GraphError> {
        *self
            .cameras
            .get_mut(id.0)
            .ok_or(GraphError::UnknownCamera(id))? = camera;
        Ok(())
    }

    /// Adds a rig pose variable with its initial value.
    pub fn add_pose(&mut self, initial: Se3Transform) -> PoseId {
        self.poses.push(initial);
        self.pose_fixed.push(false);
        PoseId(self.poses.len() - 1)
    }

    /// Adds a landmark variable with its initial position.
    pub fn add_landmark(&mut self, initial: Point3) -> LandmarkId {
        self.landmarks.push([initial.x, initial.y, initial.z]);
        self.landmark_fixed.push(false);
        LandmarkId(self.landmarks.len() - 1)
    }

    pub fn pose_count(&self) -> usize {
        self.poses.len()
    }

    pub fn landmark_count(&self) -> usize {
        self.landmarks.len()
    }

    pub fn factor_count(&self) -> usize {
        self.factors.len()
    }

    pub fn pose(&self, id: PoseId) -> Option<Se3Transform> {
        self.poses.get(id.0).copied()
    }

    pub fn poses(&self) -> &[Se3Transform] {
        &self.poses
    }

    pub fn set_pose(&mut self, id: PoseId, value: Se3Transform) -> Result<(), GraphError> {
        *self
            .poses
            .get_mut(id.0)
            .ok_or(GraphError::UnknownPose(id))? = value;
        Ok(())
    }

    pub fn landmark(&self, id: LandmarkId) -> Option<Point3> {
        self.landmarks.get(id.0).map(|p| Point3 {
            x: p[0],
            y: p[1],
            z: p[2],
        })
    }

    pub fn set_landmark(&mut self, id: LandmarkId, value: Point3) -> Result<(), GraphError> {
        *self
            .landmarks
            .get_mut(id.0)
            .ok_or(GraphError::UnknownLandmark(id))? = [value.x, value.y, value.z];
        Ok(())
    }

    /// Holds a pose at its current value (or frees it). A problem needs
    /// something to fix its reference frame: a fixed pose, a pose prior or
    /// enough landmark priors.
    pub fn set_pose_fixed(&mut self, id: PoseId, fixed: bool) -> Result<(), GraphError> {
        *self
            .pose_fixed
            .get_mut(id.0)
            .ok_or(GraphError::UnknownPose(id))? = fixed;
        Ok(())
    }

    pub fn is_pose_fixed(&self, id: PoseId) -> bool {
        self.pose_fixed.get(id.0).copied().unwrap_or(false)
    }

    pub fn set_landmark_fixed(&mut self, id: LandmarkId, fixed: bool) -> Result<(), GraphError> {
        *self
            .landmark_fixed
            .get_mut(id.0)
            .ok_or(GraphError::UnknownLandmark(id))? = fixed;
        Ok(())
    }

    pub fn is_landmark_fixed(&self, id: LandmarkId) -> bool {
        self.landmark_fixed.get(id.0).copied().unwrap_or(false)
    }

    /// A camera of the rig at `pose` saw `landmark`.
    pub fn add_reprojection(
        &mut self,
        pose: PoseId,
        camera: CameraId,
        landmark: LandmarkId,
        observation: PixelObservation,
        loss: RobustLoss,
    ) -> Result<FactorId, GraphError> {
        self.check_pose(pose)?;
        self.check_landmark(landmark)?;
        if camera.0 >= self.cameras.len() {
            return Err(GraphError::UnknownCamera(camera));
        }
        let w = sqrt_information(observation.information).ok_or(GraphError::InvalidInformation)?;
        Ok(self.push(
            FactorKind::Reprojection {
                pose: pose.0,
                camera: camera.0,
                landmark: landmark.0,
                observation,
            },
            loss,
            embed(&w),
        ))
    }

    /// The rig moved from `from` to `to` as `constraint` measures.
    pub fn add_relative_pose(
        &mut self,
        from: PoseId,
        to: PoseId,
        constraint: RelativePoseConstraint,
        loss: RobustLoss,
    ) -> Result<FactorId, GraphError> {
        self.check_pose(from)?;
        self.check_pose(to)?;
        if from == to {
            return Err(GraphError::SamePose(from));
        }
        let w = sqrt_information(constraint.information).ok_or(GraphError::InvalidInformation)?;
        Ok(self.push(
            FactorKind::RelativePose {
                from: from.0,
                to: to.0,
                constraint,
            },
            loss,
            w,
        ))
    }

    /// `pose` is near `prior.pose` in the reference frame.
    pub fn add_pose_prior(
        &mut self,
        pose: PoseId,
        prior: PosePrior,
        loss: RobustLoss,
    ) -> Result<FactorId, GraphError> {
        self.check_pose(pose)?;
        let w = sqrt_information(prior.information).ok_or(GraphError::InvalidInformation)?;
        Ok(self.push(
            FactorKind::PosePrior {
                pose: pose.0,
                prior,
            },
            loss,
            w,
        ))
    }

    /// `landmark` is near `prior.position` in the reference frame.
    pub fn add_landmark_prior(
        &mut self,
        landmark: LandmarkId,
        prior: LandmarkPrior,
        loss: RobustLoss,
    ) -> Result<FactorId, GraphError> {
        self.check_landmark(landmark)?;
        let w = sqrt_information(prior.information).ok_or(GraphError::InvalidInformation)?;
        Ok(self.push(
            FactorKind::LandmarkPrior {
                landmark: landmark.0,
                prior,
            },
            loss,
            embed(&w),
        ))
    }

    /// Switches a factor on or off; an off factor is kept but ignored.
    pub fn set_factor_enabled(&mut self, id: FactorId, enabled: bool) -> Result<(), GraphError> {
        self.factors
            .get_mut(id.0)
            .ok_or(GraphError::UnknownFactor(id))?
            .enabled = enabled;
        Ok(())
    }

    pub fn is_factor_enabled(&self, id: FactorId) -> bool {
        self.factors.get(id.0).is_some_and(|f| f.enabled)
    }

    /// Replaces a factor's robust loss.
    pub fn set_factor_loss(&mut self, id: FactorId, loss: RobustLoss) -> Result<(), GraphError> {
        self.factors
            .get_mut(id.0)
            .ok_or(GraphError::UnknownFactor(id))?
            .loss = loss;
        Ok(())
    }

    /// The factor's squared whitened error `r^T Information r` at the
    /// current values (its chi-square, before the robust loss); `None` for
    /// an unknown factor or one that cannot be evaluated (a landmark behind
    /// its camera).
    pub fn factor_error(&self, id: FactorId) -> Option<f64> {
        let factor = self.factors.get(id.0)?;
        linearize(factor, &self.poses, &self.landmarks, &self.cameras, false)
            .map(|l| l.squared_norm())
    }

    /// The total cost `1/2 sum rho(r^T Information r)` over the enabled
    /// factors at the current values, and how many could not be evaluated.
    pub fn cost(&self) -> (f64, usize) {
        evaluate_cost(&self.factors, &self.poses, &self.landmarks, &self.cameras)
    }

    fn check_pose(&self, id: PoseId) -> Result<(), GraphError> {
        if id.0 < self.poses.len() {
            Ok(())
        } else {
            Err(GraphError::UnknownPose(id))
        }
    }

    fn check_landmark(&self, id: LandmarkId) -> Result<(), GraphError> {
        if id.0 < self.landmarks.len() {
            Ok(())
        } else {
            Err(GraphError::UnknownLandmark(id))
        }
    }

    fn push(
        &mut self,
        kind: FactorKind,
        loss: RobustLoss,
        sqrt_information: [[f64; 6]; 6],
    ) -> FactorId {
        self.factors.push(Factor {
            kind,
            loss,
            sqrt_information,
            enabled: true,
        });
        FactorId(self.factors.len() - 1)
    }

    /// A hash of everything the solver's analysis depends on: the variable
    /// counts, which variables are fixed, and each enabled factor's kind and
    /// variables.
    pub(crate) fn structure_signature(&self) -> u64 {
        let mut hash = Fnv::default();
        hash.write(self.poses.len() as u64);
        hash.write(self.landmarks.len() as u64);
        for (i, &fixed) in self.pose_fixed.iter().enumerate() {
            if fixed {
                hash.write(i as u64);
            }
        }
        hash.write(u64::MAX);
        for (i, &fixed) in self.landmark_fixed.iter().enumerate() {
            if fixed {
                hash.write(i as u64);
            }
        }
        hash.write(u64::MAX);
        for factor in &self.factors {
            if !factor.enabled {
                hash.write(0);
                continue;
            }
            hash.write(factor.tag());
            for variable in factor.variables().into_iter().flatten() {
                match variable {
                    Variable::Pose(p) => hash.write(p as u64),
                    Variable::Landmark(l) => hash.write(!(l as u64)),
                }
            }
        }
        hash.0
    }
}

pub(crate) fn evaluate_cost(
    factors: &[Factor],
    poses: &[Se3Transform],
    landmarks: &[[f64; 3]],
    cameras: &[RigCamera],
) -> (f64, usize) {
    let mut cost = 0.0;
    let mut invalid = 0;
    for factor in factors.iter().filter(|f| f.enabled) {
        match linearize(factor, poses, landmarks, cameras, false) {
            Some(l) => cost += 0.5 * factor.loss.evaluate(l.squared_norm())[0],
            None => invalid += 1,
        }
    }
    (cost, invalid)
}

fn embed<const N: usize>(w: &[[f64; N]; N]) -> [[f64; 6]; 6] {
    let mut out = [[0.0; 6]; 6];
    for i in 0..N {
        out[i][..N].copy_from_slice(&w[i]);
    }
    out
}

struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl Fnv {
    fn write(&mut self, value: u64) {
        for byte in value.to_le_bytes() {
            self.0 ^= u64::from(byte);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
}
