use crate::validation::validate_luma_dst;
use crate::{
    BilateralConfig, BilateralFilter, BilateralSpatialSupport, BlurConfig, BorderMode, BoxBlur,
    EidosResult, FrameToFrameArgs, GaussianBlur, LocalFilter, LocalFilterConfig, LocalFilterMode,
    MedianBlur, SpeckleDenoise, SpeckleDenoiseConfig,
};
use eidos_core::{
    CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvMetricsState, CvOperationId,
    CvOperationMetrics, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
};
use eidos_frame::{
    FrameFormatClass, LumaPolicy, LumaRows, LumaSourceKind, PackedChannels, luma_source,
    median_3x3_u8_clamp_row, validate_no_alias_if_required, validate_same_dimensions,
    validate_writable, visible_frame_bytes,
};
use eidos_sampling::{border_coord, sample_luma};

mod baseline;
mod bilateral;
mod bilateral_backend;
mod box_blur;
mod gaussian;
mod local;
mod median;
mod speckle;
