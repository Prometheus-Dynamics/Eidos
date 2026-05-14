use crate::validation::validate_motion_dst;
use crate::{
    AbsoluteDifference, AbsoluteDifferenceArgs, AbsoluteDifferenceRoiArgs, EidosResult,
    FrameDifference, FrameDifferenceArgs, FrameDifferenceConfig, FrameDifferenceRoiArgs,
    HeatMapFade, HeatMapFadeArgs, HeatMapFadeConfig, MotionTrail, MotionTrailArgs,
    MotionTrailConfig, ThresholdDifference, ThresholdDifferenceConfig,
};
use eidos_core::{
    CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvOperationId, CvOperationMetrics,
    CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
};
use eidos_frame::{
    FrameFormatClass, PackedChannels, luma_source, validate_no_alias_if_required,
    validate_same_dimensions, validate_writable, visible_frame_bytes,
};

mod absolute;
mod baseline;
mod frame_difference;
mod heatmap;
mod threshold;
mod trail;
