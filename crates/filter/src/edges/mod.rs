use crate::blur::{
    LumaFilterKernel, luma_filter_input_bytes, luma_filter_output_bytes, luma_filter_path,
};
use crate::validation::{validate_edge_dst, validate_luma_dst};
use crate::{
    BorderMode, DifferenceOfGaussians, DifferenceOfGaussiansConfig, EdgeArgs, EdgeConfig,
    EdgeKernel, EdgeLuma, EdgeToEdgeArgs, EidosResult, FrameToFrameArgs, GradientOutput,
    GradientOutputArgs, LaplacianOfGaussian, LaplacianOfGaussianConfig, NonMaxSuppression,
    NonMaxSuppressionConfig, SobelEdges,
};
use eidos_core::{
    CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvMetricsState, CvOperationId,
    CvOperationMetrics, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
};
use eidos_frame::{
    Gradient3x3MagnitudeMode, LumaPolicy, LumaRow, LumaRows, LumaSourceKind, PackedChannels,
    gradient_3x3_magnitude_u8_clamp_row, luma_source, validate_no_alias_if_required,
    validate_same_dimensions, validate_writable,
};
use eidos_sampling::sample_luma;

mod baseline;
mod dog;
mod edge_luma;
mod gradient_output;
mod log;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
mod non_max;
mod sobel;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;
