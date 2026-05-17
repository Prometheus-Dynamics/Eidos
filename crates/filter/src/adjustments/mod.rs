use crate::validation::validate_luma_dst;
use crate::{
    ApplyLut, ContrastStretch, ContrastStretchConfig, EidosResult, EqualizeHistogram,
    FrameToFrameArgs, GammaConfig, GammaCorrection, HighBoostConfig, HighBoostSharpen,
    IntegralMeanStddevNormalize, IntegralMeanStddevNormalizeConfig, LogIntensityConfig,
    LogIntensityCorrection, LumaInPlaceArgs, LutArgs, MinMaxNormalize, RowRingMeanStddevNormalize,
    RowRingMeanStddevNormalizeConfig, TileMeanGainMapConfig, TileMeanGainMapCorrection,
    TileMeanStddevFixedPointNormalize, TileMeanStddevNormalize, TileMeanStddevNormalizeConfig,
    TilePercentileContrastConfig, TilePercentileContrastStretch, UnsharpMask, UnsharpMaskConfig,
};
use eidos_core::{
    CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvMetricsState, CvOperationId,
    CvOperationMetrics, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
};
use eidos_frame::validate_writable;
use eidos_frame::{
    LumaPolicy, LumaSourceKind, luma_source, validate_no_alias_if_required,
    validate_same_dimensions,
};

mod baseline;
mod contrast;
mod equalize;
mod gamma;
mod high_boost;
mod integral_mean_stddev;
mod log_intensity;
mod lut;
mod normalize;
mod row_ring_mean_stddev;
mod tile_gain_map;
mod tile_mean_stddev;
mod tile_percentile;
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

pub(crate) fn apply_luma_lut_in_place(
    frame: &mut eidos_core::LumaFrame,
    table: &[u8; 256],
) -> EidosResult<()> {
    validate_luma_dst(frame)?;
    validate_writable(frame.as_frame_mut())?;
    let mut rows = frame.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|_, mut row| {
        for value in row.data().iter_mut() {
            *value = table[*value as usize];
        }
    });
    Ok(())
}
