use crate::{
    DetectorPipelineReport, DetectorStage, DetectorSubstage, EidosResult, StageBreakdown,
    StageDiagnostic, StageTimer,
};
use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, DecodeQuadsArgs, QuadDetectionDecoder, dictionary,
};
use eidos_core::prelude::*;
use eidos_core::{
    ColorRange, ColorSpace, EidosError, FourCc, FrameLease, FrameRef, MaskFrame, MediaFormat,
    allocate_host_frame,
};
use eidos_frame::FrameRoi;

pub use eidos_aruco::{
    ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig, CandidateQuadFinder,
    CandidateQuadFinderArgs, CandidateQuadFinderCompactRunBandsRoiArgs, CandidateQuadFinderConfig,
    CandidateQuadFinderReport, CandidateQuadFinderRoiArgs, CandidateQuadRunsReport,
    CandidateQuadTiming, CompactRunImage, MarkerValidationConfig, QuadDecodePolicy, RowRun,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArucoDetectorConfig {
    pub dictionary: ArucoDictionaryKind,
    pub max_correction_bits: u8,
    pub mask: ArucoMaskPrepConfig,
    pub quads: CandidateQuadFinderConfig,
    /// Bit sampling and validation of the decode stage. The default is
    /// the per-quad adaptive [`QuadDecodePolicy::ADAPTIVE`]; before it the
    /// detector decoded with [`QuadDecodePolicy::POINT_128`], which stays
    /// available here.
    pub decode: QuadDecodePolicy,
}

impl Default for ArucoDetectorConfig {
    fn default() -> Self {
        Self {
            dictionary: ArucoDictionaryKind::Aruco4x4_50,
            max_correction_bits: dictionary(ArucoDictionaryKind::Aruco4x4_50).max_correction_bits,
            mask: ArucoMaskPrepConfig::default(),
            quads: CandidateQuadFinderConfig::default(),
            decode: QuadDecodePolicy::default(),
        }
    }
}

pub struct ArucoDetector {
    config: ArucoDetectorConfig,
    mask_prep: ArucoMaskPrep,
    quad_finder: CandidateQuadFinder,
    decoder: QuadDetectionDecoder,
    mask: Option<MaskFrame>,
    report: DetectorPipelineReport,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreparedArucoDetectorPlan {
    config: ArucoDetectorConfig,
    width: u32,
    height: u32,
    marker_size: u8,
    max_correction_bits: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArucoDetectorOutput {
    pub detections: ArucoDetections,
    pub report: DetectorPipelineReport,
}

pub struct ArucoDetectorRoiArgs<'a> {
    pub frame: FrameRef<'a>,
    pub roi: FrameRoi,
}

mod coarse;
mod detector;
mod prepared;
mod tracked;

pub use coarse::{CoarseSearch, CoarseSlices};
pub use eidos_temporal::{
    FramePlan, FullSearchReason, LossSearch, TagTrack, TagTracker, TagTrackerConfig, TrackRoi,
    TrackUpdate,
};
pub use tracked::{
    FINE_BAND_OVERLAP, FINE_BAND_ROWS, FINE_FULL_SEARCH_MAX_AREA, FINE_RELEASE_SIDE,
    FINE_WINDOW_MAX_AREA, LEVEL_MIN_COMPONENT_SIDE, LevelSlices, TrackWindowRoute,
    TrackWindowSearch, TrackedDetections, TrackedDetectionsMut, TrackedFrameReport, TrackedTagArgs,
    TrackedTagConfig, TrackedTagDetector, TrackedTagOutput, TrackedTagSlices, TrackedTagStages,
    coarse_fits, fine_band, fine_band_count, fine_band_fits, mark_unreadable_tracks,
    merge_new_detections, probation_windows_into, repeats_quad, tracked_pairs, union_subpixel,
};

#[cfg(test)]
mod tests;
