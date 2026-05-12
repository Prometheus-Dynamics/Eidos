use crate::validation::{validate_edge_dst, validate_luma_dst};
use crate::{
    BorderMode, DifferenceOfGaussians, DifferenceOfGaussiansConfig, EdgeArgs, EdgeConfig,
    EdgeKernel, EdgeLuma, EdgeToEdgeArgs, EidosResult, FrameToFrameArgs, GradientOutput,
    GradientOutputArgs, LaplacianOfGaussian, LaplacianOfGaussianConfig, NonMaxSuppression,
    NonMaxSuppressionConfig, SobelEdges,
};
use eidos_core::EidosError;
use eidos_frame::{
    LumaPolicy, LumaRow, LumaRows, LumaSourceKind, PackedChannels, luma_source, packed_luma,
    validate_no_alias_if_required, validate_same_dimensions, validate_writable,
};
use eidos_sampling::sample_luma;

mod baseline;
mod dog;
mod edge_luma;
mod gradient_output;
mod log;
mod non_max;
mod sobel;
