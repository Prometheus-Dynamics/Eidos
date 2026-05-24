use crate::{
    AdaptiveGaussianThreshold, AdaptiveMeanThreshold, AdaptiveMeanThresholdDiagnostics,
    AdaptiveThresholdConfig, BinaryRun, BoxLocalHighPassThreshold, BoxLocalHighPassThresholdConfig,
    BradleyRothThreshold, BradleyRothThresholdConfig, CompactRunImage, EidosResult,
    HysteresisThreshold, HysteresisThresholdConfig, HysteresisThresholdDiagnostics,
    IntegralNiblackThreshold, IntegralSauvolaThreshold, LocalThresholdConfig, MaskOutput,
    MaskOutputResult, MaskSpec, MeanSauvolaCascadeThreshold, MeanSauvolaCascadeThresholdConfig,
    NiblackThreshold, OtsuThresholdArgs, RoiThresholdArgs, RowRun, RunImage, SauvolaThreshold,
    ThresholdArgs, ThresholdConfig, ThresholdLuma, ThresholdOutputArgs, TriangleThreshold,
};
use eidos_core::{
    CvBackendKind, CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvOperationId,
    CvOperationMetrics, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
    FrameLease, MaskFrame,
};
use eidos_frame::{
    FrameFormatClass, LumaPolicy, LumaSourceKind, PackedChannels, allocate_mask_like, luma_source,
    roi_view, validate_mask_dst, validate_no_alias_if_required, validate_same_dimensions,
    validate_writable, visible_frame_bytes,
};
use eidos_scratch::{Scratch, ScratchDiagnostics};

mod adaptive;
mod baseline;
mod fixed;
mod global;
mod hysteresis;
mod output;

pub use global::OtsuThreshold;
