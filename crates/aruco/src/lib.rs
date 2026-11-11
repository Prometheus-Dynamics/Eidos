//! ArUco and AprilTag dictionaries, marker decode, validation, sub-pixel
//! corners and pose.
//!
//! The staged pipeline is a chain of `apply_into` stages with caller-held
//! outputs:
//!
//! 1. [`ArucoMaskPrep`] thresholds a luma plane (often a half-size one);
//! 2. [`CandidateQuadFinder`] finds candidate quads in the mask (rescale them
//!    with [`scale_coord_between_levels`] when the mask is smaller than the
//!    decode frame, or with [`rescale_quads_subpixel`] to sub-pixel corners,
//!    which the `*_subpixel_into` and [`CornerRefiner::apply_corners_into`]
//!    stages below read);
//! 3. [`QuadDetectionDecoder`] samples each quad's bit grid and decodes it,
//!    and reports the corners in marker order (see below).
//!    The default, [`QuadDecodePolicy::ADAPTIVE`], thresholds each quad with
//!    Otsu over its whole grid, refines the corners of weak decodes and
//!    decodes them again, and validates every decode with
//!    [`MarkerValidationConfig::DEFAULT`];
//! 4. [`MarkerValidator`] runs the same validation as its own stage, for
//!    decoders with validation off;
//! 5. [`CornerRefiner`] fits sub-pixel corners into [`RefinedCorners`];
//! 6. [`TagPoseEstimator`] estimates poses from integer or refined corners,
//!    through the calibration's lens model (pinhole or fisheye), with both
//!    IPPE solutions, their reprojection errors and the ambiguity
//!    ([`TagPoseSolution`]); [`MultiTagPoseEstimator`] solves one camera
//!    pose in the caller's reference frame from every tag whose pose is
//!    known ([`KnownTagPoses`]).
//!
//! # Corner order
//!
//! Every detection reports its corners in marker order, the ArUco/AprilTag
//! and OpenCV convention: corner 0 is the marker's own top-left corner,
//! then top-right, bottom-right and bottom-left, clockwise on screen (`y`
//! down), whatever the marker's rotation in the image. The candidate quads
//! of stage 2 start at an arbitrary corner, in either winding; the decoder
//! makes them clockwise, decodes, and applies the decoded rotation once, to
//! the integer quad and to the sub-pixel corners alike. The stages after it
//! keep that order, so [`RefinedCorners`] and [`TagPoseEstimator`] see the
//! same physical corner first in every frame. A detection's `rotation` is
//! relative to its reported corners and is therefore 0 for decoder outputs
//! ([`RefinedQuad::marker_order`] is then the identity). [`marker_order`] and
//! [`clockwise_corners`] apply the convention to corners from elsewhere.
//!
//! Decode, validation and refinement read one-byte luma planes (R8, GREY,
//! NV12 luma) in place, tight or strided. The `rayon` feature is optional;
//! without it the crate does not link rayon.

pub use eidos_calibration::{
    CalibrationStatus, CameraCalibration, CameraExtrinsics, CameraIntrinsics,
    DistortionCoefficients, KnownTag, KnownTagPoses, LensModel, MultiTagPose, MultiTagPoseConfig,
    MultiTagTagPose, PnpRefineConfig, PoseCandidate, SquarePoseSolution,
    placement_sigma_covariance,
};
use eidos_core::EidosError;
pub use eidos_geometry::{PointF, PointI};
use std::sync::{Mutex, OnceLock};

pub type EidosResult<T> = Result<T, EidosError>;

static CORNER_TRACE_LABEL: OnceLock<Mutex<String>> = OnceLock::new();

pub fn set_corner_trace_label(label: &str) -> String {
    let mut current = CORNER_TRACE_LABEL
        .get_or_init(|| Mutex::new(String::new()))
        .lock()
        .expect("corner trace label mutex poisoned");
    let previous = current.clone();
    current.clear();
    current.push_str(label);
    previous
}

pub fn corner_trace_current_label() -> String {
    CORNER_TRACE_LABEL
        .get_or_init(|| Mutex::new(String::new()))
        .lock()
        .expect("corner trace label mutex poisoned")
        .clone()
}

#[cfg(test)]
mod accel;
mod aruco3;
mod candidate_quads;
pub mod catalog;
mod collapsed_quad_repair;
mod compact_run_materialize;
mod corner_order;
mod current_boundary_extrema;
mod current_fused_hull_dp;
#[path = "detect/mod.rs"]
mod decode;
mod detection_dedup;
mod detection_runtime;
mod detections;
mod dictionaries;
mod dictionary;
mod family_grid_discriminator;
mod fastedge_decode_guards;
mod final_geometry_cleanup;
mod final_geometry_refine;
mod geometry;
mod grid_corner_refine;
mod grid_evidence;
mod labeled_rowrun_bands;
mod live_detector_impl;
mod live_fastedge_runtime;
mod mask_cached_grids;
mod mask_prep;
mod parallel;
mod pose;
mod predecode_pregate;
mod predecode_variants;
mod roi_frontend_env;
mod runtime_env;
pub mod stage_record;
mod subpixel_quads;
mod trace_roi_rank_decode;
mod types;
mod variant_grid_evidence;

pub use aruco3::{
    Aruco3SegmentationConfig, aruco3_best_decode_level_by_width, aruco3_segmentation_scale,
    quad_manhattan_perimeter, scale_coord_between_levels,
};
pub use candidate_quads::{
    CandidateQuadFinder, CandidateQuadFinderArgs, CandidateQuadFinderCompactRunBandsRoiArgs,
    CandidateQuadFinderConfig, CandidateQuadFinderReport, CandidateQuadFinderRoiArgs,
    CandidateQuadRunsReport, CandidateQuadTiming,
};
pub use corner_order::{clockwise_corners, clockwise_quad, marker_order, quad_signed_area2};
pub use decode::{
    BitGrid, BitGridSampleMode, BitGridSampler, BitGridSamplerArgs, BitGridSamplerConfig,
    CornerRefineArgs, CornerRefineCornersArgs, CornerRefineQuadsArgs, CornerRefineReport,
    CornerRefiner, CornerRefinerConfig, DecodeQuadsArgs, DecodeQuadsReport, DecodeReject,
    DecodeRoute, DecodeSubpixelQuadsArgs, DecodedMarker, MAX_BRIGHT_BORDER_PERCENT,
    MarkerRejectReason, MarkerValidateArgs, MarkerValidateSubpixelArgs, MarkerValidationConfig,
    MarkerValidator, NESTED_MIN_SIDE_RATIO, NESTED_SIDE_RATIO, QuadDecodePolicy, QuadDecoder,
    QuadDetectionDecoder, QuadDetectionDecoderConfig, RejectedMarker, ValidatedDetections,
    WEAK_REFINE_MAX_BRIGHT_BORDER_PERCENT, decode_packed_bytes, is_nested_read,
    parse_bit_grid_sample_mode, weak_decode_retry,
};
pub use detection_dedup::{
    DetectionDedupMeta, LatticeExtrapolatedQuadConfig, QuadDedupConfig,
    append_lattice_extrapolated_detection_quads, dedup_detection_metas_overlapping_any_id,
    dedup_detection_metas_prefer_first, dedup_detection_metas_spatial_local,
    dedup_detections_after_decode_cached, dedup_detections_after_decode_cached_with_scratch,
    dedup_detections_prefer_first, dedup_detections_spatial_local,
    dedup_overlapping_detections_prefer_first_any_id, dedup_quads_spatial_local,
    detection_dedup_meta, detection_metas_likely_share_physical_tag,
    detections_likely_share_physical_tag, filter_variant_detections_by_support,
    filter_variant_quads_not_near_detections,
    filter_variant_quads_not_near_detections_with_scratch, quad_bbox_iou, quad_bbox_iou_from_boxes,
    variant_detections_support_each_other,
};
pub use dictionary::{detector_boundary, dictionary, hamming_bytes};
/// The state of a sliced pass ([`ArucoMaskPrep::advance_runs_slices`],
/// [`CandidateQuadFinder::advance_runs_slices`]).
pub use eidos_contour::RunQuadSlices;
pub use eidos_mask::CompactRunSlices;
pub use eidos_mask::{CompactRunImage, RowRun};
pub use family_grid_discriminator::{
    FamilyGridDiscrimination, FamilyGridDiscriminator, FamilyGridDiscriminatorArgs,
    FamilyGridDiscriminatorConfig, FamilyGridDiscriminatorError, FamilyGridLargerLatticeWitness,
    FamilyGridMatch, FamilyGridPhotometricFit,
};
pub use final_geometry_cleanup::{
    FinalGeometryCleanupConfig, cleanup_final_detection_geometry,
    cleanup_final_detection_geometry_with_scratch, quad_is_axis_aligned_bbox_like,
};
pub use geometry::{quad_area, quad_center};
pub use grid_evidence::{
    DetectionGridEvidenceScore, FastFalsePositiveGateConfig, detection_border_contrast_passes,
    detection_grid_evidence_gate_passes, detection_grid_evidence_prefer,
    detection_grid_evidence_score, detection_grid_evidence_weak_rejects,
    detection_outer_border_contrast_passes, fast_false_positive_gate_rejects_detection,
    fast_fp_expected_grid_evidence_is_weak, fast_fp_hamming_corrected_grid_evidence_passes,
    fast_fp_outer_border_delta, lookup_marker_bytes, marker_bit, mean3x3_clamped_u8,
    near_frame_partial_rejects_detection,
};
pub use live_fastedge_runtime::{
    LiveDecodeDebugQuads, LiveDecodePassStats, LiveFastedgeComponents, LiveFastedgeDetector,
    LiveFastedgeExternalCcRuns, LiveFastedgeOutput, LiveFastedgeTiming,
    set_live_debug_decode_quads_enabled,
};
pub use mask_prep::{ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig};
pub use pose::{
    IntrinsicsSigma, MultiTagCovarianceScratch, MultiTagPoseArgs, MultiTagPoseEstimator, PoseArgs,
    PoseCovarianceMatrix, PoseUncertainty, RefinedPoseArgs, TagCornersArgs, TagPose,
    TagPoseEstimator, TagPoseSolution, TagPoseSolutions, TagPoses, estimate_tag_homography,
    estimate_tag_homography_from_corners, estimate_tag_pose, estimate_tag_pose_from_corners,
    estimate_tag_pose_solution, left_perturbation_covariance, multi_tag_covariance,
    multi_tag_covariance_with, multi_tag_covariance_with_scratch, pose_covariance,
    pose_covariance_with, project_tag_corners,
};
pub use predecode_pregate::{
    apriltag16h5_predecode_tables, build_dictionary_key_bits16, build_dictionary_min_hamming16,
    predecode_grid_pregate_enabled, predecode_point_pregate_enabled,
    predecode_quad_grid_pregate_passes, predecode_quad_point_pregate_passes, top4_mean_u8,
};
pub use stage_record::{
    DecodeSubstageNs, FrameStageRecord, MaskSubstageNs, RefineSubstageNs, STAGE_TIMING, StageBytes,
    StageEntry, StageSub,
};
pub use subpixel_quads::{SUBPIXEL_QUAD_EDGE_OFFSET, rescale_quads_subpixel};
pub use types::{
    ArucoDetection2d, ArucoDetections, ArucoDetectorBoundary, ArucoDictionary, ArucoDictionaryKind,
    ArucoMarker, ArucoQuad, ArucoQuads, CandidateQuad, CorrectionPolicy, DecodedMarkerHandoff,
    DetectionAreaFilterConfig, DetectionIdFilterConfig, DetectionSelectMode, DictionaryCollision,
    DictionaryLookupEntry, DictionaryLookupTable, DictionaryValidationReport, MarkerMetadata,
    RefinedCorners, RefinedQuad, RejectedCandidate, SampledGrid, SpatialMergeConfig,
    SpatialMergeScratch,
};
pub use variant_grid_evidence::variant_grid_evidence_passes;

#[cfg(test)]
mod tests;
