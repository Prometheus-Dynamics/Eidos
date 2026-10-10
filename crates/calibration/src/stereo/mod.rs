use crate::{
    CalibrationSolveError, CalibrationView, CameraCalibration, FundamentalMatrix3,
    MultiCameraCalibrationPlan, NewCamera, PixelCoordinate, Point2, Se3Transform,
    StereoCalibrationPlan, StereoCalibrationProblem, StereoCalibrationStep, StereoCameraModel,
    StereoObservationPair, StereoSolvePlan, Translation3, UndistortRemap, se3_identity,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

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

    pub fn point_count(&self) -> usize {
        self.observations
            .iter()
            .map(StereoObservationPair::len)
            .sum()
    }
}

impl StereoCameraModel {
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

impl StereoCalibrationPlan {
    pub fn new(min_views: usize) -> Self {
        Self {
            min_views,
            require_matched_object_points: true,
            steps: vec![
                StereoCalibrationStep::ValidatePairedViews,
                StereoCalibrationStep::EstimatePerViewExtrinsics,
                StereoCalibrationStep::EstimateRelativePose,
                StereoCalibrationStep::RefineStereoBundle,
                StereoCalibrationStep::EstimateFundamentalEssential,
                StereoCalibrationStep::GenerateRectificationMaps,
                StereoCalibrationStep::ValidateTriangulation,
            ],
        }
    }
}

impl Default for StereoCalibrationPlan {
    fn default() -> Self {
        Self::new(2)
    }
}

pub fn validate_stereo_calibration_problem(
    problem: &StereoCalibrationProblem,
    plan: &StereoCalibrationPlan,
) -> Result<(), CalibrationSolveError> {
    if problem.view_count() < plan.min_views {
        return Err(CalibrationSolveError::InsufficientViews {
            required: plan.min_views,
            provided: problem.view_count(),
        });
    }

    for (view_index, observation) in problem.observations.iter().enumerate() {
        if !observation.has_matching_point_count() {
            return Err(CalibrationSolveError::MismatchedStereoViewPoints {
                view_index,
                left_points: observation.left.len(),
                right_points: observation.right.len(),
            });
        }

        if plan.require_matched_object_points && !observation.has_matching_object_points() {
            return Err(CalibrationSolveError::MismatchedStereoObjectPoints { view_index });
        }

        if observation.is_empty() {
            return Err(CalibrationSolveError::InsufficientPoints {
                required: 1,
                provided: 0,
            });
        }
    }

    Ok(())
}

pub fn stereo_solve_plan() -> StereoSolvePlan {
    StereoSolvePlan {
        solve_stereo_calibration: true,
        estimate_fundamental: true,
        estimate_essential: true,
        rectify: true,
        disparity_to_depth: true,
    }
}

pub fn default_stereo_camera_model(
    left: CameraCalibration,
    right: CameraCalibration,
) -> StereoCameraModel {
    StereoCameraModel::new(left, right, se3_identity())
}

pub fn estimate_fundamental_translation_only(model: &StereoCameraModel) -> FundamentalMatrix3 {
    let t = model.right_from_left.translation;
    FundamentalMatrix3 {
        m: [[0.0, -t.z, t.y], [t.z, 0.0, -t.x], [-t.y, t.x, 0.0]],
    }
}

pub fn epipolar_line(matrix: FundamentalMatrix3, point: PixelCoordinate) -> [f64; 3] {
    [
        matrix.m[0][0] * point.u + matrix.m[0][1] * point.v + matrix.m[0][2],
        matrix.m[1][0] * point.u + matrix.m[1][1] * point.v + matrix.m[1][2],
        matrix.m[2][0] * point.u + matrix.m[2][1] * point.v + matrix.m[2][2],
    ]
}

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

pub fn rectify_identity_points(points: &[Point2]) -> Vec<Point2> {
    points.to_vec()
}

pub fn generate_stereo_rectify_maps(
    width: u32,
    height: u32,
    model: &StereoCameraModel,
) -> Option<(UndistortRemap, UndistortRemap)> {
    let size = (width, height);
    Some((
        UndistortRemap::build(&model.left, size, size, NewCamera::Same)?,
        UndistortRemap::build(&model.right, size, size, NewCamera::Same)?,
    ))
}

pub fn multi_camera_calibration_plan() -> MultiCameraCalibrationPlan {
    MultiCameraCalibrationPlan {
        owns_camera_to_camera_extrinsics: true,
        hand_eye_deferred: true,
        target_board_models_owned_here: true,
        diagnostics_owned_here: true,
    }
}

pub fn camera_to_camera_extrinsics(translation: Translation3) -> Se3Transform {
    Se3Transform {
        translation,
        ..se3_identity()
    }
}
