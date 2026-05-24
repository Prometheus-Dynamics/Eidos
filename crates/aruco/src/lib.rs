pub use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel,
};
use eidos_core::EidosError;
pub use eidos_geometry::PointI;

pub type EidosResult<T> = Result<T, EidosError>;

mod aruco3;
#[path = "detect/mod.rs"]
mod decode;
mod detections;
mod dictionaries;
mod dictionary;
mod geometry;
mod pose;
mod types;

pub use aruco3::{
    Aruco3SegmentationConfig, aruco3_best_decode_level_by_width, aruco3_segmentation_scale,
    quad_manhattan_perimeter, scale_coord_between_levels,
};
pub use decode::{
    BitGrid, BitGridSampleMode, BitGridSampler, BitGridSamplerArgs, BitGridSamplerConfig,
    DecodeQuadsArgs, DecodeQuadsReport, DecodeReject, DecodedMarker, QuadDecoder,
    QuadDetectionDecoder, QuadDetectionDecoderConfig, decode_packed_bytes,
};
pub use dictionary::{detector_boundary, dictionary, hamming_bytes};
pub use pose::{
    PoseArgs, TagPose, TagPoseEstimator, TagPoses, estimate_tag_homography, estimate_tag_pose,
    project_tag_corners,
};
pub use types::{
    ArucoDetection2d, ArucoDetections, ArucoDetectorBoundary, ArucoDictionary, ArucoDictionaryKind,
    ArucoMarker, ArucoQuad, ArucoQuads, CandidateQuad, CorrectionPolicy, DecodedMarkerHandoff,
    DetectionAreaFilterConfig, DetectionIdFilterConfig, DetectionSelectMode, DictionaryCollision,
    DictionaryLookupEntry, DictionaryLookupTable, DictionaryValidationReport, MarkerMetadata,
    RejectedCandidate, SampledGrid, SpatialMergeConfig, SpatialMergeScratch,
};

#[cfg(test)]
mod tests;
