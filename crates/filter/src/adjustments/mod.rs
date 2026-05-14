use crate::validation::validate_luma_dst;
use crate::{
    ApplyLut, ContrastStretch, ContrastStretchConfig, EidosResult, EqualizeHistogram, GammaConfig,
    GammaCorrection, HighBoostConfig, HighBoostSharpen, LumaInPlaceArgs, LutArgs, MinMaxNormalize,
    UnsharpMask, UnsharpMaskConfig,
};
use eidos_core::{
    CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvMetricsState, CvOperationId,
    CvOperationMetrics, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
};
use eidos_frame::validate_writable;

mod baseline;
mod contrast;
mod equalize;
mod gamma;
mod high_boost;
mod lut;
mod normalize;
mod unsharp;

pub(crate) const fn in_place_luma_path(
    operation_id: CvOperationId,
    format: FourCc,
) -> CvPathDeclaration {
    CvPathDeclaration::new(operation_id, CvPathKind::Native, format, format, 1, 1)
        .with_scratch(true)
}

pub(crate) fn luma_frame_bytes(width: u32, height: u32) -> u64 {
    u64::from(width) * u64::from(height)
}
