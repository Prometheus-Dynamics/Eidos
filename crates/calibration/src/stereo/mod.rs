//! Stereo and two-view geometry: epipolar matrices from matches with RANSAC
//! and pose recovery ([`epipolar`]), stereo calibration from paired target
//! views ([`calibrate`]), and Bouguet rectification with its maps
//! ([`rectify`]). The conventions are OpenCV's; `docs/stereo.md` lists them.

use crate::{
    CalibrationView, CameraCalibration, Se3Transform, StereoCalibrationProblem, StereoCameraModel,
    StereoObservationPair,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(crate) mod calibrate;
pub(crate) mod epipolar;
pub(crate) mod linalg;
pub(crate) mod rectify;

impl StereoObservationPair {
    pub fn new(left: CalibrationView, right: CalibrationView) -> Self {
        Self { left, right }
    }

    pub fn len(&self) -> usize {
        self.left.len()
    }

    pub fn is_empty(&self) -> bool {
        self.left.is_empty() && self.right.is_empty()
    }

    pub fn has_matching_point_count(&self) -> bool {
        self.left.len() == self.right.len()
    }

    pub fn has_matching_object_points(&self) -> bool {
        self.has_matching_point_count()
            && self
                .left
                .points
                .iter()
                .zip(&self.right.points)
                .all(|(left, right)| left.object == right.object)
    }

    pub fn is_complete(&self) -> bool {
        !self.is_empty() && self.has_matching_object_points()
    }
}

impl StereoCalibrationProblem {
    /// `left` and `right` are each camera's calibration (from
    /// [`crate::calibrate_camera`]); `observations` are the paired views.
    pub fn new(
        left: CameraCalibration,
        right: CameraCalibration,
        observations: Vec<StereoObservationPair>,
    ) -> Self {
        Self {
            left,
            right,
            observations,
        }
    }

    pub fn view_count(&self) -> usize {
        self.observations.len()
    }

    /// Points per camera over every view.
    pub fn point_count(&self) -> usize {
        self.observations
            .iter()
            .map(StereoObservationPair::len)
            .sum()
    }
}

impl StereoCameraModel {
    /// `right_from_left` is OpenCV's `(R, T)`: `X_right = R X_left + T`.
    pub fn new(
        left: CameraCalibration,
        right: CameraCalibration,
        right_from_left: Se3Transform,
    ) -> Self {
        Self {
            left,
            right,
            right_from_left,
        }
    }
}

/// Depth from disparity on a rectified pair: `f b / d`. `None` for a
/// non-finite input or a disparity of zero.
pub fn disparity_to_depth(focal_length_px: f64, baseline: f64, disparity: f64) -> Option<f64> {
    if !focal_length_px.is_finite()
        || !baseline.is_finite()
        || !disparity.is_finite()
        || disparity.abs() <= 1e-12
    {
        return None;
    }
    Some(focal_length_px * baseline / disparity)
}
