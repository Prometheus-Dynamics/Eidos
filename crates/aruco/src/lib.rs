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
//! Every detection reports its corners in marker order: corner 0 is the
//! marker's top-left corner as printed (OpenCV's marker images for the
//! ArUco dictionaries, the AprilTag library's for the AprilTag families),
//! then top-right, bottom-right and bottom-left, clockwise on screen (`y`
//! down), whatever the marker's rotation in the image (`docs/pose.md`,
//! "Tag frame"; [`apriltag_library_order`] and [`opencv_order`] convert to
//! those libraries' orders). The candidate quads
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
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

use alloc::string::String;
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
pub use eidos_calibration::{
    BoardPoseConfigF32, BoardPoseResultF32, BoardPoseTrackResultF32, BoardTagObservationF32,
    BoardViewF32, CalibSolveConfigF32, CalibSolveResultF32, CalibrationStatus, CameraCalibration,
    CameraCalibrationF32, CameraDistortionF32, CameraExtrinsicF32, CameraExtrinsics,
    CameraIntrinsics, CameraIntrinsicsF32, CoplanarDisambiguationConfigF32,
    CoplanarDisambiguationResultF32, DistortionCoefficients, FocalEstimateF32, FocalSanityCheckF32,
    GridBoardLayoutF32, KnownTag, KnownTagPoses, LensModel, MAX_BOARD_OBSERVATIONS_F32,
    MAX_CALIB_VIEWS_F32, MAX_FOCAL_SAMPLES_F32, MirrorStatus, MultiCamConfigF32,
    MultiCamPoseSolutionF32, MultiCamTagObservationF32, MultiTagAlternative, MultiTagConfigF32,
    MultiTagPose, MultiTagPoseConfig, MultiTagPoseSolutionF32, MultiTagTagPose,
    OneEuroPoseConfigF32, OnlineFocalEstimatorF32, PinholeIntrinsicsF32, PlanarPointObsF32,
    PnpRefineConfig, PoseCandidate, PoseCandidateF32, PreparedCameraF32, RigidBoardTagObsF32,
    Se3F32, Se3OneEuroFilterF32, Se3TransformF32, SquarePoseSolution, SquarePoseSolutionF32,
    TagFieldObservationF32, TagFieldPoseF32, TemporalBoardPoseConfigF32,
    TemporalGridBoardPoseTrackerF32, TemporalTagPoseConfigF32, TemporalTagPoseTrackerF32, UpPrior,
    calibrate_planar_intrinsics_f32, check_pinhole_focal_sanity_f32,
    disambiguate_coplanar_poses_f32, disambiguate_coplanar_poses_with_prior_f32,
    distort_point_brown_conrady_f32, distort_quad_corners_f32, estimate_grid_board_pose_f32,
    estimate_multicam_field_pose_f32, estimate_multitag_pose_f32,
    estimate_pinhole_focal_from_distorted_squares_f32, estimate_pinhole_focal_from_squares_f32,
    intersect_ray_plane_f32, placement_sigma_covariance, project_pixel_to_plane_f32,
    solve_rigid_board_pose_distorted_f32, solve_rigid_board_pose_f32, try_unproject_pixel_ray_f32,
    undistort_point_brown_conrady_f32, undistort_quad_corners_f32, unproject_pixel_ray_f32,
};
use eidos_core::EidosError;
use eidos_core::sync::{Mutex, OnceLock};
pub use eidos_geometry::{PointF, PointI};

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
mod corner_order;
#[path = "detect/mod.rs"]
mod decode;
mod detection_dedup;
mod detections;
/// Direct `'static` references to every predefined ArUco / AprilTag dictionary.
///
/// Embedded callers that only use one or two dictionaries can reference
/// `&dictionaries::DICT_APRILTAG_36H11` or `&dictionaries::DICT_4X4_50`
/// directly instead of calling [`dictionary`], allowing LTO / linker garbage
/// collection to dead-strip all unused dictionary tables from `.rodata`.
pub mod dictionaries;
mod dictionary;
mod geometry;
mod grid_evidence;
mod mask_prep;
mod pose;
pub mod stage_record;
mod subpixel_quads;
mod types;

pub use aruco3::{
    Aruco3SegmentationConfig, aruco3_best_decode_level_by_width, aruco3_segmentation_scale,
    quad_manhattan_perimeter, scale_coord_between_levels,
};
pub use candidate_quads::{
    CandidateQuadFinder, CandidateQuadFinderArgs, CandidateQuadFinderCompactRunBandsRoiArgs,
    CandidateQuadFinderConfig, CandidateQuadFinderReport, CandidateQuadFinderRoiArgs,
    CandidateQuadRunsReport, CandidateQuadTiming,
};
pub use corner_order::{apriltag_library_order, clockwise_corners, marker_order, opencv_order};
pub use corner_order::{clockwise_quad, quad_signed_area2};
pub use decode::{
    BitGrid, BitGridSampleMode, BitGridSampler, BitGridSamplerArgs, BitGridSamplerConfig,
    CornerRefineArgs, CornerRefineCornersArgs, CornerRefineQuadsArgs, CornerRefiner,
    CornerRefinerConfig, DecodeQuadsArgs, DecodeRoute, DecodeSubpixelQuadsArgs, InputTransfer,
    LinearizationTable, LinearizationTableError, MarkerRejectReason, MarkerValidateArgs,
    MarkerValidateSubpixelArgs, MarkerValidationConfig, MarkerValidator, NESTED_MIN_SIDE_RATIO,
    NESTED_SIDE_RATIO, QuadDecodePolicy, QuadDecoder, QuadDetectionDecoder,
    QuadDetectionDecoderConfig, RejectedMarker, RelockCandidate, ValidatedDetections,
    decode_packed_bytes, is_nested_read, parse_bit_grid_sample_mode, weak_decode_retry,
};
pub use decode::{
    CornerRefineReport, DecodeQuadsReport, DecodeReject, DecodedMarker, MAX_BRIGHT_BORDER_PERCENT,
    WEAK_REFINE_MAX_BRIGHT_BORDER_PERCENT,
};
pub use dictionary::dictionary;
pub use dictionary::hamming_bytes;
/// The state of a sliced pass ([`ArucoMaskPrep::advance_runs_slices`],
/// [`CandidateQuadFinder::advance_runs_slices`]).
pub use eidos_contour::RunComponentFilter;
pub use eidos_contour::RunQuadSlices;
pub use eidos_mask::CompactRunSlices;
pub use eidos_mask::{CompactRunImage, RowRun};
pub use geometry::quad_area;
pub use geometry::quad_center;
pub use grid_evidence::detection_grid_evidence_score;
pub use grid_evidence::{
    DetectionGridEvidenceScore, lookup_marker_bytes, marker_bit, mean3x3_clamped_u8,
};
pub use mask_prep::{ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig};
pub use pose::{
    IntrinsicsSigma, MultiTagCovarianceScratch, MultiTagPoseArgs, MultiTagPoseEstimator, PoseArgs,
    PoseCovarianceMatrix, PoseUncertainty, TagCornersArgs, TagPose, TagPoseEstimator,
    TagPoseSolution, TagPoseSolutionF32, TagPoseSolutions, TagPoses, left_perturbation_covariance,
    multi_tag_covariance_with, multi_tag_covariance_with_scratch, pose_covariance_with,
};
pub use pose::{RefinedPoseArgs, pose_covariance};
pub use stage_record::{DecodeSubstageNs, MaskSubstageNs, RefineSubstageNs};
pub use stage_record::{FrameStageRecord, STAGE_TIMING, StageBytes, StageEntry, StageSub};
pub use subpixel_quads::{SUBPIXEL_QUAD_EDGE_OFFSET, rescale_quads_subpixel};
pub use types::{
    ArucoDetection2d, ArucoDetections, ArucoDictionaryKind, ArucoQuad, ArucoQuads,
    DictionaryLookupTable, RefinedCorners, RefinedQuad,
};
pub use types::{
    ArucoDictionary, ArucoMarker, CorrectionPolicy, DetectionAreaFilterConfig,
    DetectionIdFilterConfig, DetectionSelectMode, DictionaryCollision, DictionaryLookupEntry,
    DictionaryValidationReport, MarkerMetadata, SpatialMergeConfig, SpatialMergeScratch,
};

#[cfg(test)]
mod tests;
pub use dictionary::detector_boundary;
pub use pose::disambiguate_coplanar_tag_poses_f32;
pub use pose::estimate_grid_board_pose_from_detections_f32;
pub use pose::estimate_pinhole_focal_from_detections_f32;
pub use pose::estimate_tag_homography;
pub use pose::estimate_tag_homography_from_corners;
pub use pose::estimate_tag_pose;
pub use pose::estimate_tag_pose_f32;
pub use pose::estimate_tag_pose_from_corners;
pub use pose::estimate_tag_pose_solution;
pub use pose::estimate_tag_pose_solution_f32;
pub use pose::estimate_tag_pose_solution_undistorted_f32;
pub use pose::estimate_tag_poses_f32_with_executor;
pub use pose::multi_tag_covariance;
pub use pose::project_tag_axes_f32;
pub use pose::project_tag_corners;
pub use pose::project_tag_cube_f32;
pub use pose::refine_coplanar_tag_orientations_f32;
pub use types::ArucoDetectorBoundary;
pub use types::CandidateQuad;
pub use types::DecodedMarkerHandoff;
pub use types::RejectedCandidate;
pub use types::SampledGrid;

/// The kernels this crate was built with ([`eidos_core::SimdPath`]).
pub const SIMD_PATH: eidos_core::SimdPath = eidos_core::simd_path!();

/// Zero-allocation [`eidos_core::BandExecutor`] backed by Rayon's existing
/// thread pool, avoiding per-frame OS thread spawns while splitting work into
/// up to 16 disjoint bands.
#[cfg(feature = "rayon")]
#[derive(Clone, Copy, Debug)]
pub struct RayonBandExecutor {
    workers: usize,
}

#[cfg(feature = "rayon")]
impl RayonBandExecutor {
    /// Creates an executor using at most `workers` Rayon workers (`1..=16`).
    pub fn new(workers: usize) -> Self {
        Self {
            workers: workers.clamp(1, 16),
        }
    }

    /// Creates an executor matching the current Rayon pool (capped at 8 bands).
    pub fn current_pool() -> Self {
        Self::new(rayon::current_num_threads().min(8))
    }
}

#[cfg(feature = "rayon")]
impl eidos_core::BandExecutor for RayonBandExecutor {
    #[inline]
    fn worker_count(&self) -> usize {
        self.workers.min(rayon::current_num_threads()).max(1)
    }

    fn run_bands<F>(&self, total_rows: usize, f: F)
    where
        F: Fn(usize, core::ops::Range<usize>) + Sync,
    {
        if total_rows == 0 {
            return;
        }
        let w = self.worker_count().min(total_rows);
        if w <= 1 {
            f(0, 0..total_rows);
            return;
        }
        use rayon::prelude::*;
        let mut ranges: [core::ops::Range<usize>; 16] = core::array::from_fn(|_| 0..0);
        let step = total_rows.div_ceil(w);
        let mut count = 0usize;
        let mut start = 0usize;
        while start < total_rows && count < 16 {
            let end = (start + step).min(total_rows);
            ranges[count] = start..end;
            count += 1;
            start = end;
        }
        ranges[..count]
            .par_iter()
            .enumerate()
            .for_each(|(idx, range)| f(idx, range.clone()));
    }

    fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
    where
        F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
    {
        if total_rows == 0 {
            return;
        }
        let w = self.worker_count().min(total_rows);
        if w <= 1 {
            let take = total_rows.saturating_mul(dst_stride).min(dst.len());
            f(0, 0..total_rows, &mut dst[..take]);
            return;
        }
        use rayon::prelude::*;
        type Band<'a> = (usize, core::ops::Range<usize>, &'a mut [u8]);
        let mut bands: [Option<Band<'_>>; 16] = Default::default();
        let step = total_rows.div_ceil(w);
        let mut rem = dst;
        let mut count = 0usize;
        let mut start = 0usize;
        while start < total_rows && count < 16 {
            let end = (start + step).min(total_rows);
            let rows = end - start;
            let take = rows.saturating_mul(dst_stride).min(rem.len());
            let (slice, rest) = rem.split_at_mut(take);
            rem = rest;
            bands[count] = Some((count, start..end, slice));
            count += 1;
            start = end;
        }
        bands[..count].par_iter_mut().for_each(|slot| {
            if let Some((idx, range, slice)) = slot.take() {
                f(idx, range, slice);
            }
        });
    }
}
