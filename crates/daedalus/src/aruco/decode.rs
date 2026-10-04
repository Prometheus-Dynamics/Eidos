//! Stages 3 to 6: decode, marker validation, sub-pixel corners and pose,
//! all on the full-resolution frame.

use std::sync::Arc;

use daedalus::macros::node;
use daedalus::runtime::NodeError;
use eidos_aruco::{
    CameraCalibration, CameraIntrinsics, CornerRefineArgs, CornerRefiner, CornerRefinerConfig,
    DecodeQuadsArgs, DistortionCoefficients, LensModel, MarkerValidateArgs, MarkerValidationConfig,
    MarkerValidator, QuadDecodePolicy, QuadDetectionDecoder, RefinedPoseArgs, TagPoseEstimator,
    ValidatedDetections, dictionary,
};
use eidos_core::FrameLease;

use super::params::{Dictionary, Sampler};
use crate::config::node_config;
use crate::support::{CachedStage, OutputPool, frame_size, node_error};
use crate::types::{Detections, Quads, RefinedCorners, RejectedMarkers, TagPoses};

/// Errors when `frame` is not the frame the coordinates refer to.
fn check_frame(frame: &FrameLease, width: u32, height: u32) -> Result<(), NodeError> {
    if frame_size(frame) == (width, height) {
        Ok(())
    } else {
        Err(NodeError::InvalidInput(format!(
            "frame is {:?} but the markers are in a {width}x{height} frame",
            frame_size(frame)
        )))
    }
}

node_config! {
    /// Bit sampling and dictionary decode (`QuadDetectionDecoder` with a
    /// `QuadDecodePolicy`).
    pub struct DecodeConfig {
        /// Marker dictionary, ArUco or AprilTag.
        dictionary: Dictionary = Dictionary::Aruco4x4_50;
        /// How each bit cell is read and thresholded.
        sampler: Sampler = Sampler::Mean3x3Otsu;
        /// Fixed threshold of the fixed-threshold samplers, and the fallback of the adaptive ones.
        threshold: u8 = 128, range(0, 255);
        /// Most bits the decoder corrects; -1 uses the dictionary's own maximum.
        max_correction_bits: i16 = -1, range(-1, 64);
        /// Run the decoder's built-in marker validation (default gates); turn it off when an `aruco.validate` node follows.
        validate: bool = true;
    }
}

impl DecodeConfig {
    /// The decode policy.
    pub fn policy(&self) -> QuadDecodePolicy {
        QuadDecodePolicy {
            sample_mode: self.sampler.mode(),
            threshold: self.threshold,
            validation: self.validate.then_some(MarkerValidationConfig::DEFAULT),
        }
    }

    /// The decoder these settings describe.
    pub fn decoder(&self) -> QuadDetectionDecoder {
        let dictionary = dictionary(self.dictionary.kind());
        let max_correction_bits =
            u8::try_from(self.max_correction_bits).unwrap_or(dictionary.max_correction_bits);
        QuadDetectionDecoder::new_with_policy(dictionary, max_correction_bits, self.policy())
    }
}

#[derive(Default)]
pub struct DecodeState {
    stage: CachedStage<DecodeConfig, QuadDetectionDecoder>,
    outputs: OutputPool<Detections>,
}

/// Samples each quad's bit grid on the full frame and decodes it
/// (`eidos:quads` to `eidos:detections`).
#[node(
    id = "aruco.decode",
    summary = "ArUco/AprilTag decode: bit-grid sampling and dictionary lookup",
    inputs("frame", "quads", config = DecodeConfig),
    outputs("detections"),
    state(DecodeState)
)]
pub fn decode(
    frame: &FrameLease,
    quads: &Quads,
    config: DecodeConfig,
    state: &mut DecodeState,
) -> Result<Arc<Detections>, NodeError> {
    check_frame(frame, quads.frame_width, quads.frame_height)?;
    let DecodeState { stage, outputs } = state;
    let decoder = stage.get(config, DecodeConfig::decoder);
    outputs
        .fill(
            || Ok(Detections::default()),
            |out| {
                out.frame_width = quads.frame_width;
                out.frame_height = quads.frame_height;
                decoder.apply_into(
                    DecodeQuadsArgs {
                        frame,
                        quads: &quads.quads,
                    },
                    &mut out.detections,
                )
            },
        )
        .map_err(node_error)
}

node_config! {
    /// Marker validation gates (`MarkerValidationConfig`), OpenCV-equivalent
    /// by default.
    pub struct ValidateConfig {
        /// Marker dictionary the detections were decoded with.
        dictionary: Dictionary = Dictionary::Aruco4x4_50;
        /// Reject quads that are not strictly convex.
        require_convex: bool = true;
        /// Smallest quad perimeter, in per mille of the frame's larger dimension; 0 turns the gate off.
        min_perimeter_permille: u16 = 30, range(0, 4000);
        /// Smallest distance between neighbouring corners, in per mille of the perimeter; 0 turns the gate off.
        min_corner_distance_permille: u16 = 50, range(0, 250);
        /// Smallest distance of every corner from the frame edge, in pixels.
        min_distance_to_border: u16 = 3, range(0, 1000);
        /// Corrected bits allowed, in percent of the dictionary's maximum, rounded down.
        error_correction_percent: u8 = 60, range(0, 100);
        /// Largest share of border cells, in percent, that may read bright.
        max_border_error_percent: u8 = 35, range(0, 100);
        /// Smallest luma difference between the mean bright and mean dark cells.
        min_contrast: u8 = 20, range(0, 255);
    }
}

impl ValidateConfig {
    /// The validation gates.
    pub fn gates(&self) -> MarkerValidationConfig {
        MarkerValidationConfig {
            require_convex: self.require_convex,
            min_perimeter_permille: self.min_perimeter_permille,
            min_corner_distance_permille: self.min_corner_distance_permille,
            min_distance_to_border: self.min_distance_to_border,
            error_correction_percent: self.error_correction_percent,
            max_border_error_percent: self.max_border_error_percent,
            min_contrast: self.min_contrast,
        }
    }

    /// The validator these settings describe.
    pub fn validator(&self) -> MarkerValidator {
        MarkerValidator::new(dictionary(self.dictionary.kind()), self.gates())
    }
}

#[derive(Default)]
pub struct ValidateState {
    stage: CachedStage<ValidateConfig, MarkerValidator>,
    validated: ValidatedDetections,
    kept: OutputPool<Detections>,
    rejected: OutputPool<RejectedMarkers>,
}

/// Validates decoded markers as a stage of its own: the kept detections in
/// input order, and the rejected ones with the gate that dropped each.
#[node(
    id = "aruco.validate",
    summary = "ArUco/AprilTag marker validation gates",
    inputs("frame", "detections", config = ValidateConfig),
    outputs("detections", "rejected"),
    state(ValidateState)
)]
pub fn validate(
    frame: &FrameLease,
    detections: &Detections,
    config: ValidateConfig,
    state: &mut ValidateState,
) -> Result<(Arc<Detections>, Arc<RejectedMarkers>), NodeError> {
    check_frame(frame, detections.frame_width, detections.frame_height)?;
    let ValidateState {
        stage,
        validated,
        kept,
        rejected,
    } = state;
    stage
        .get(config, ValidateConfig::validator)
        .apply_into(
            MarkerValidateArgs {
                frame,
                detections: &detections.detections,
            },
            validated,
        )
        .map_err(node_error)?;
    let kept = kept.fill::<NodeError>(
        || Ok(Detections::default()),
        |out| {
            out.frame_width = detections.frame_width;
            out.frame_height = detections.frame_height;
            out.detections.items.clear();
            out.detections
                .items
                .extend_from_slice(&validated.kept.items);
            Ok(())
        },
    )?;
    let rejected = rejected.fill::<NodeError>(
        || Ok(RejectedMarkers::default()),
        |out| {
            out.items.clear();
            out.items.extend_from_slice(&validated.rejected);
            Ok(())
        },
    )?;
    Ok((kept, rejected))
}

node_config! {
    /// Sub-pixel corner refinement (`CornerRefinerConfig`).
    pub struct RefineConfig {
        /// First-pass search radius as a fraction of the side length.
        search_rate: f32 = 0.06, range(0.0, 0.5);
        /// Lower bound of the first-pass radius, in pixels.
        min_radius: f32 = 3.0, range(0.5, 15.75);
        /// Upper bound of the first-pass radius, in pixels.
        max_radius: f32 = 12.0, range(0.5, 15.75);
        /// Radius of the second, polishing pass; 0 skips it.
        polish_radius: f32 = 1.5, range(0.0, 15.75);
        /// Weakest accepted edge step, as the luma difference across one pixel.
        min_step: f32 = 4.0, range(0.0, 255.0);
        /// Most edge points per side.
        max_side_samples: usize = 32, range(4, 64);
    }
}

impl RefineConfig {
    /// The refiner configuration.
    pub fn stage_config(&self) -> CornerRefinerConfig {
        CornerRefinerConfig {
            search_rate: self.search_rate,
            min_radius: self.min_radius,
            max_radius: self.max_radius,
            polish_radius: self.polish_radius,
            min_step: self.min_step,
            max_side_samples: self.max_side_samples,
        }
    }
}

#[derive(Default)]
pub struct RefineState {
    stage: CachedStage<RefineConfig, CornerRefiner>,
    outputs: OutputPool<RefinedCorners>,
}

/// Fits sub-pixel corners to the detections on the full frame
/// (`eidos:detections` to `eidos:refined_corners`, parallel to them).
#[node(
    id = "aruco.refine",
    summary = "ArUco/AprilTag sub-pixel corner refinement",
    inputs("frame", "detections", config = RefineConfig),
    outputs("refined_corners"),
    state(RefineState)
)]
pub fn refine(
    frame: &FrameLease,
    detections: &Detections,
    config: RefineConfig,
    state: &mut RefineState,
) -> Result<Arc<RefinedCorners>, NodeError> {
    check_frame(frame, detections.frame_width, detections.frame_height)?;
    let RefineState { stage, outputs } = state;
    let refiner = stage.get(config, |config| CornerRefiner::new(config.stage_config()));
    outputs
        .fill(
            || Ok(RefinedCorners::default()),
            |out| {
                refiner.apply_into(
                    CornerRefineArgs {
                        frame,
                        detections: &detections.detections,
                    },
                    &mut out.corners,
                )
            },
        )
        .map_err(node_error)
}

node_config! {
    /// Tag pose (`TagPoseEstimator`): the tag's edge length and a pinhole
    /// camera with Brown-Conrady distortion.
    pub struct PoseConfig {
        /// Edge length of the marker's black square, in metres.
        tag_size_m: f64 = 0.1, range(0.000001, 1000.0);
        /// Focal length along x, in pixels.
        fx: f64 = 1.0, range(0.000001, 1000000.0);
        /// Focal length along y, in pixels.
        fy: f64 = 1.0, range(0.000001, 1000000.0);
        /// Principal point x, in pixels.
        cx: f64 = 0.0;
        /// Principal point y, in pixels.
        cy: f64 = 0.0;
        /// Radial distortion k1.
        k1: f64 = 0.0;
        /// Radial distortion k2.
        k2: f64 = 0.0;
        /// Radial distortion k3.
        k3: f64 = 0.0;
        /// Tangential distortion p1.
        p1: f64 = 0.0;
        /// Tangential distortion p2.
        p2: f64 = 0.0;
    }
}

impl PoseConfig {
    /// The camera calibration.
    pub fn calibration(&self) -> CameraCalibration {
        CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: self.fx,
                fy: self.fy,
                cx: self.cx,
                cy: self.cy,
                skew: 0.0,
            },
            distortion: DistortionCoefficients {
                k1: self.k1,
                k2: self.k2,
                k3: self.k3,
                p1: self.p1,
                p2: self.p2,
                ..DistortionCoefficients::default()
            },
            undistort_iters: 5,
            lens_model: LensModel::Pinhole,
        }
    }
}

#[derive(Default)]
pub struct PoseState {
    stage: CachedStage<PoseConfig, TagPoseEstimator>,
    outputs: OutputPool<TagPoses>,
}

/// Estimates each detection's pose from its refined corners
/// (`TagPoseEstimator::apply_refined_into`; `eidos:tag_poses`). A detection
/// whose pose has no solution is left out.
#[node(
    id = "aruco.pose",
    summary = "ArUco/AprilTag tag pose from refined corners",
    inputs("detections", "refined_corners", config = PoseConfig),
    outputs("poses"),
    state(PoseState)
)]
pub fn pose(
    detections: &Detections,
    refined_corners: &RefinedCorners,
    config: PoseConfig,
    state: &mut PoseState,
) -> Result<Arc<TagPoses>, NodeError> {
    let PoseState { stage, outputs } = state;
    let estimator = stage.get(config, |config| {
        TagPoseEstimator::new(config.tag_size_m as f32)
    });
    let calibration = config.calibration();
    outputs
        .fill(
            || Ok(TagPoses::default()),
            |out| {
                estimator.apply_refined_into(
                    RefinedPoseArgs {
                        detections: &detections.detections,
                        corners: &refined_corners.corners,
                        calibration: &calibration,
                    },
                    &mut out.poses,
                )
            },
        )
        .map_err(node_error)
}
