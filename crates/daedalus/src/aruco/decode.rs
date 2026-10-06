//! Stages 3 to 6: decode, marker validation, sub-pixel corners and pose,
//! all on the full-resolution frame.

use std::sync::Arc;

use daedalus::macros::node;
use daedalus::runtime::{ExecutionContext, NodeError};
use daedalus::{DaedalusToValue, NodeConfig};
use eidos_aruco::{
    CameraCalibration, CameraIntrinsics, CornerRefineArgs, CornerRefineCornersArgs, CornerRefiner,
    CornerRefinerConfig, DecodeQuadsArgs, DecodeSubpixelQuadsArgs, DistortionCoefficients,
    LensModel, MarkerValidateArgs, MarkerValidateSubpixelArgs, MarkerValidationConfig,
    MarkerValidator, PoseArgs, QuadDecodePolicy, QuadDetectionDecoder, RefinedPoseArgs,
    TagPoseEstimator, ValidatedDetections, dictionary,
};
use eidos_core::FrameLease;

use super::params::{Dictionary, Sampler};
use super::telemetry::{NodeTelemetry, StageReport, grid_loads};
use crate::support::{CachedStage, OutputPool, frame_size, node_error};
use crate::types::{Detections, Quads, RefinedCorners, RejectedMarkers, TagPoses};
use eidos_aruco::{ArucoDetection2d, RefinedQuad, RejectedMarker, StageBytes, StageSub};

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

/// Bit sampling and dictionary decode (`QuadDetectionDecoder` with a
/// `QuadDecodePolicy`).
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct DecodeConfig {
    #[port(
        default = "aruco_4x4_50",
        description = "Marker dictionary, ArUco or AprilTag."
    )]
    pub dictionary: Dictionary,
    #[port(
        default = "mean3x3_otsu",
        description = "How each bit cell is read and thresholded."
    )]
    pub sampler: Sampler,
    #[port(
        default = 128,
        min = 0,
        max = 255,
        description = "Fixed threshold of the fixed-threshold samplers, and the fallback of the adaptive ones."
    )]
    pub threshold: u8,
    #[port(
        default = -1,
        min = -1,
        max = 64,
        description = "Most bits the decoder corrects; -1 uses the dictionary's own maximum.",
    )]
    pub max_correction_bits: i16,
    #[port(
        default = true,
        description = "Run the decoder's built-in marker validation (default gates); turn it off when an `aruco.validate` node follows."
    )]
    pub validate: bool,
    #[port(
        default = true,
        description = "Refine the corners of weak decodes (one bit past the correction limit, or more corrections than validation allows) and decode them again."
    )]
    pub refine_weak: bool,
    #[port(
        default = true,
        description = "Reject quads whose sampled border is mostly bright (Otsu level) before the dictionary lookup."
    )]
    pub require_dark_border: bool,
}

impl Default for DecodeConfig {
    fn default() -> Self {
        Self {
            dictionary: Dictionary::Aruco4x4_50,
            sampler: Sampler::Mean3x3Otsu,
            threshold: 128,
            max_correction_bits: -1,
            validate: true,
            refine_weak: true,
            require_dark_border: true,
        }
    }
}

impl DecodeConfig {
    /// The decode policy.
    pub fn policy(&self) -> QuadDecodePolicy {
        QuadDecodePolicy {
            sample_mode: self.sampler.mode(),
            threshold: self.threshold,
            validation: self.validate.then_some(MarkerValidationConfig::DEFAULT),
            refine_weak: self.refine_weak,
            require_dark_border: self.require_dark_border,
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
    telemetry: NodeTelemetry,
}

/// Output bytes and capacity of `detections`.
#[cfg_attr(not(feature = "stage-timing"), allow(dead_code))]
fn detections_bytes(detections: &Detections) -> (u64, usize) {
    let written = detections.detections.items.len() * size_of::<ArucoDetection2d>()
        + detections.subpixel.items.len() * size_of::<RefinedQuad>();
    let capacity = detections.detections.items.capacity() * size_of::<ArucoDetection2d>()
        + detections.subpixel.items.capacity() * size_of::<RefinedQuad>();
    (written as u64, capacity)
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
    ctx: &ExecutionContext,
) -> Result<Arc<Detections>, NodeError> {
    check_frame(frame, quads.frame_width, quads.frame_height)?;
    let DecodeState {
        stage,
        outputs,
        telemetry,
    } = state;
    let start = telemetry.start();
    let decoder = stage.get(config, DecodeConfig::decoder);
    let out = outputs
        .fill(
            || Ok(Detections::default()),
            |out| {
                out.frame_width = quads.frame_width;
                out.frame_height = quads.frame_height;
                match quads.subpixel_corners() {
                    Some(subpixel) => decoder.apply_subpixel_into(
                        DecodeSubpixelQuadsArgs {
                            frame,
                            quads: subpixel,
                        },
                        &mut out.detections,
                        &mut out.subpixel,
                    ),
                    None => {
                        out.subpixel.items.clear();
                        decoder.apply_into(
                            DecodeQuadsArgs {
                                frame,
                                quads: &quads.quads,
                            },
                            &mut out.detections,
                        )
                    }
                }
            },
        )
        .map_err(node_error)?;
    telemetry.record(ctx, start, "decode", Some(frame), || {
        let report = decoder.last_report();
        let loads = grid_loads(dictionary(config.dictionary.kind()).marker_size);
        let (written, capacity) = detections_bytes(&out);
        StageReport::new(
            StageSub::Decode(report.substage_ns),
            StageBytes {
                read: (report.input_count + report.weak_refine_count) as u64 * loads,
                written,
                scratch_in_use: 0,
            },
            capacity,
        )
    });
    Ok(out)
}

/// Marker validation gates (`MarkerValidationConfig`), OpenCV-equivalent
/// by default.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct ValidateConfig {
    #[port(
        default = "aruco_4x4_50",
        description = "Marker dictionary the detections were decoded with."
    )]
    pub dictionary: Dictionary,
    #[port(
        default = true,
        description = "Reject quads that are not strictly convex."
    )]
    pub require_convex: bool,
    #[port(
        default = 30,
        min = 0,
        max = 4000,
        description = "Smallest quad perimeter, in per mille of the frame's larger dimension; 0 turns the gate off."
    )]
    pub min_perimeter_permille: u16,
    #[port(
        default = 50,
        min = 0,
        max = 250,
        description = "Smallest distance between neighbouring corners, in per mille of the perimeter; 0 turns the gate off."
    )]
    pub min_corner_distance_permille: u16,
    #[port(
        default = 3,
        min = 0,
        max = 1000,
        description = "Smallest distance of every corner from the frame edge, in pixels."
    )]
    pub min_distance_to_border: u16,
    #[port(
        default = 60,
        min = 0,
        max = 100,
        description = "Corrected bits allowed, in percent of the dictionary's maximum, rounded down."
    )]
    pub error_correction_percent: u8,
    #[port(
        default = 35,
        min = 0,
        max = 100,
        description = "Largest share of border cells, in percent, that may read bright."
    )]
    pub max_border_error_percent: u8,
    #[port(
        default = 20,
        min = 0,
        max = 255,
        description = "Smallest luma difference between the mean bright and mean dark cells."
    )]
    pub min_contrast: u8,
}

impl Default for ValidateConfig {
    fn default() -> Self {
        Self {
            dictionary: Dictionary::Aruco4x4_50,
            require_convex: true,
            min_perimeter_permille: 30,
            min_corner_distance_permille: 50,
            min_distance_to_border: 3,
            error_correction_percent: 60,
            max_border_error_percent: 35,
            min_contrast: 20,
        }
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
    kept_subpixel: eidos_aruco::RefinedCorners,
    kept: OutputPool<Detections>,
    rejected: OutputPool<RejectedMarkers>,
    telemetry: NodeTelemetry,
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
    ctx: &ExecutionContext,
) -> Result<(Arc<Detections>, Arc<RejectedMarkers>), NodeError> {
    check_frame(frame, detections.frame_width, detections.frame_height)?;
    let ValidateState {
        stage,
        validated,
        kept_subpixel,
        kept,
        rejected,
        telemetry,
    } = state;
    let start = telemetry.start();
    let validator = stage.get(config, ValidateConfig::validator);
    let subpixel = detections.subpixel_corners();
    match subpixel {
        Some(corners) => validator.apply_subpixel_into(
            MarkerValidateSubpixelArgs {
                frame,
                detections: &detections.detections,
                corners,
            },
            validated,
            kept_subpixel,
        ),
        None => validator.apply_into(
            MarkerValidateArgs {
                frame,
                detections: &detections.detections,
            },
            validated,
        ),
    }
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
            out.subpixel.items.clear();
            if subpixel.is_some() {
                out.subpixel.items.extend_from_slice(&kept_subpixel.items);
            }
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
    telemetry.record(ctx, start, "validate", Some(frame), || {
        let loads = grid_loads(dictionary(config.dictionary.kind()).marker_size);
        let (kept_bytes, kept_capacity) = detections_bytes(&kept);
        let rejected_bytes = rejected.items.len() * size_of::<RejectedMarker>();
        let capacity = kept_capacity
            + rejected.items.capacity() * size_of::<RejectedMarker>()
            + validated.kept.items.capacity() * size_of::<ArucoDetection2d>()
            + validated.rejected.capacity() * size_of::<RejectedMarker>()
            + kept_subpixel.items.capacity() * size_of::<RefinedQuad>();
        StageReport::new(
            StageSub::None,
            StageBytes {
                read: detections.detections.items.len() as u64 * loads,
                written: kept_bytes + rejected_bytes as u64,
                scratch_in_use: 0,
            },
            capacity,
        )
    });
    Ok((kept, rejected))
}

/// Sub-pixel corner refinement (`CornerRefinerConfig`).
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct RefineConfig {
    #[port(
        default = 0.06,
        min = 0.0,
        max = 0.5,
        description = "First-pass search radius as a fraction of the side length."
    )]
    pub search_rate: f32,
    #[port(
        default = 3.0,
        min = 0.5,
        max = 15.75,
        description = "Lower bound of the first-pass radius, in pixels."
    )]
    pub min_radius: f32,
    #[port(
        default = 12.0,
        min = 0.5,
        max = 15.75,
        description = "Upper bound of the first-pass radius, in pixels."
    )]
    pub max_radius: f32,
    #[port(
        default = 1.5,
        min = 0.0,
        max = 15.75,
        description = "Radius of the second, polishing pass; 0 skips it."
    )]
    pub polish_radius: f32,
    #[port(
        default = 4.0,
        min = 0.0,
        max = 255.0,
        description = "Weakest accepted edge step, as the luma difference across one pixel."
    )]
    pub min_step: f32,
    #[port(
        default = 32,
        min = 4,
        max = 64,
        description = "Most edge points per side."
    )]
    pub max_side_samples: usize,
}

impl Default for RefineConfig {
    fn default() -> Self {
        Self {
            search_rate: 0.06,
            min_radius: 3.0,
            max_radius: 12.0,
            polish_radius: 1.5,
            min_step: 4.0,
            max_side_samples: 32,
        }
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
    telemetry: NodeTelemetry,
}

/// Fits sub-pixel corners to the detections on the full frame
/// (`eidos:detections` to `eidos:refined_corners`, parallel to them),
/// starting from their sub-pixel corners when they carry them.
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
    ctx: &ExecutionContext,
) -> Result<Arc<RefinedCorners>, NodeError> {
    check_frame(frame, detections.frame_width, detections.frame_height)?;
    let RefineState {
        stage,
        outputs,
        telemetry,
    } = state;
    let start = telemetry.start();
    let refiner = stage.get(config, |config| CornerRefiner::new(config.stage_config()));
    let out = outputs
        .fill(
            || Ok(RefinedCorners::default()),
            |out| match detections.subpixel_corners() {
                Some(corners) => refiner.apply_corners_into(
                    CornerRefineCornersArgs { frame, corners },
                    &mut out.corners,
                ),
                None => refiner.apply_into(
                    CornerRefineArgs {
                        frame,
                        detections: &detections.detections,
                    },
                    &mut out.corners,
                ),
            },
        )
        .map_err(node_error)?;
    telemetry.record(ctx, start, "refine", Some(frame), || {
        let phases = refiner.last_report().substage_ns;
        StageReport::new(
            StageSub::Refine(phases),
            StageBytes {
                read: phases.sample_loads,
                written: (out.corners.items.len() * size_of::<RefinedQuad>()) as u64,
                scratch_in_use: 0,
            },
            out.corners.items.capacity() * size_of::<RefinedQuad>(),
        )
    });
    Ok(out)
}

/// Tag pose (`TagPoseEstimator`): the tag's edge length and a pinhole
/// camera with Brown-Conrady distortion.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct PoseConfig {
    #[port(
        default = 0.1,
        min = 0.000001,
        max = 1000.0,
        description = "Edge length of the marker's black square, in metres."
    )]
    pub tag_size_m: f64,
    #[port(
        default = 1.0,
        min = 0.000001,
        max = 1000000.0,
        description = "Focal length along x, in pixels."
    )]
    pub fx: f64,
    #[port(
        default = 1.0,
        min = 0.000001,
        max = 1000000.0,
        description = "Focal length along y, in pixels."
    )]
    pub fy: f64,
    #[port(default = 0.0, description = "Principal point x, in pixels.")]
    pub cx: f64,
    #[port(default = 0.0, description = "Principal point y, in pixels.")]
    pub cy: f64,
    #[port(default = 0.0, description = "Radial distortion k1.")]
    pub k1: f64,
    #[port(default = 0.0, description = "Radial distortion k2.")]
    pub k2: f64,
    #[port(default = 0.0, description = "Radial distortion k3.")]
    pub k3: f64,
    #[port(default = 0.0, description = "Tangential distortion p1.")]
    pub p1: f64,
    #[port(default = 0.0, description = "Tangential distortion p2.")]
    pub p2: f64,
}

impl Default for PoseConfig {
    fn default() -> Self {
        Self {
            tag_size_m: 0.1,
            fx: 1.0,
            fy: 1.0,
            cx: 0.0,
            cy: 0.0,
            k1: 0.0,
            k2: 0.0,
            k3: 0.0,
            p1: 0.0,
            p2: 0.0,
        }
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

/// Estimates each detection's pose (`eidos:tag_poses`) from its refined
/// corners when `refined_corners` is connected
/// (`TagPoseEstimator::apply_refined_into`), else from the decoded integer
/// corners (`TagPoseEstimator::apply`). A detection whose pose has no
/// solution is left out.
#[node(
    id = "aruco.pose",
    summary = "ArUco/AprilTag tag pose from refined or decoded corners",
    inputs("detections", "refined_corners", config = PoseConfig),
    outputs("poses"),
    state(PoseState)
)]
pub fn pose(
    detections: &Detections,
    refined_corners: Option<&RefinedCorners>,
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
            |out| match refined_corners {
                Some(refined) => estimator.apply_refined_into(
                    RefinedPoseArgs {
                        detections: &detections.detections,
                        corners: &refined.corners,
                        calibration: &calibration,
                    },
                    &mut out.poses,
                ),
                None => {
                    let poses = estimator.apply(PoseArgs {
                        detections: &detections.detections,
                        calibration: &calibration,
                    })?;
                    out.poses.items.clear();
                    out.poses.items.extend_from_slice(&poses.items);
                    Ok(())
                }
            },
        )
        .map_err(node_error)
}
