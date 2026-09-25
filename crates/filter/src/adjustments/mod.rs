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
    CvBackendKind, CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvMetricsState, CvOperationId,
    CvOperationMetrics, CvParallelismKind, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError,
    FourCc,
};
use eidos_frame::{
    LumaPolicy, LumaSourceKind, luma_source, row_execution, validate_no_alias_if_required,
    validate_same_dimensions, validate_writable,
};

macro_rules! impl_luma_adjustment_instrumented_op {
    ($type:ty, $operation_id:expr, $paths:expr) => {
        impl $type {
            pub fn supported_paths() -> &'static [CvPathDeclaration] {
                $paths
            }

            pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
                self.set_metrics_level(level);
                self
            }

            pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
                self.set_path_policy(policy);
                self
            }
        }

        impl CvInstrumentedOp for $type {
            fn operation_id(&self) -> CvOperationId {
                $operation_id
            }

            fn supported_paths(&self) -> &'static [CvPathDeclaration] {
                Self::supported_paths()
            }

            fn metrics_level(&self) -> CvMetricsLevel {
                self.metrics.level()
            }

            fn set_metrics_level(&mut self, level: CvMetricsLevel) {
                self.metrics.set_level(level);
            }

            fn path_policy(&self) -> CvPathPolicy {
                self.metrics.path_policy()
            }

            fn set_path_policy(&mut self, policy: CvPathPolicy) {
                self.metrics.set_path_policy(policy);
            }

            fn metrics(&self) -> &CvOperationMetrics {
                self.metrics.metrics()
            }

            fn reset_metrics(&mut self) {
                self.metrics.reset();
            }
        }
    };
}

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

pub(crate) const fn in_place_luma_paths(
    operation_id: CvOperationId,
    input_reads_per_pixel: u8,
    expects_scratch: bool,
) -> [CvPathDeclaration; 2] {
    let r8 = CvPathDeclaration::new(
        operation_id,
        CvPathKind::Native,
        FourCc::R8,
        FourCc::R8,
        input_reads_per_pixel,
        1,
    );
    let grey = CvPathDeclaration::new(
        operation_id,
        CvPathKind::Native,
        FourCc::GREY,
        FourCc::GREY,
        input_reads_per_pixel,
        1,
    );
    if expects_scratch {
        [r8.with_scratch(true), grey.with_scratch(true)]
    } else {
        [r8, grey]
    }
}

pub(crate) fn luma_frame_bytes(width: u32, height: u32) -> u64 {
    u64::from(width) * u64::from(height)
}

pub(crate) fn apply_luma_lut_in_place(
    frame: &mut eidos_core::LumaFrame,
    table: &[u8; 256],
) -> EidosResult<row_execution::RowExecutionReport> {
    validate_luma_dst(frame)?;
    validate_writable(frame.as_frame_mut())?;
    row_execution::for_each_visible_row_mut(frame.as_frame_mut(), 0, |_, row| {
        for value in row {
            *value = table[*value as usize];
        }
        Ok(())
    })
}

pub(crate) fn apply_luma_exact_stretch_affine_in_place(
    frame: &mut eidos_core::LumaFrame,
    low: u8,
    range: u8,
    affine: crate::ExactU8StretchAffine,
) -> EidosResult<row_execution::RowExecutionReport> {
    validate_luma_dst(frame)?;
    validate_writable(frame.as_frame_mut())?;
    row_execution::for_each_visible_row_mut(frame.as_frame_mut(), 0, |_, row| {
        for value in row {
            *value = baseline::exact_u8_stretch_affine_value(*value, low, range, affine);
        }
        Ok(())
    })
}

pub(crate) fn run_luma_lut_operation(
    metrics: &mut CvMetricsState,
    frame: &mut eidos_core::LumaFrame,
    table: &[u8; 256],
    retained_bytes: usize,
) -> EidosResult<()> {
    let descriptor = frame.as_frame().descriptor();
    let timer = metrics.begin(
        descriptor.fourcc,
        descriptor.fourcc,
        CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        },
        None,
    );
    let result = apply_luma_lut_in_place(frame, table);
    if let Ok(execution) = &result {
        metrics.select_path(CvPathKind::Native);
        metrics.select_backend(CvBackendKind::ScalarSpecialized);
        metrics.select_parallelism(
            if execution.used_rayon() {
                CvParallelismKind::Rayon
            } else {
                CvParallelismKind::Serial
            },
            execution.worker_threads(),
        );
        let pixels = luma_frame_bytes(descriptor.width, descriptor.height);
        metrics.record_pixels(pixels, pixels);
        metrics.record_io_bytes(pixels, pixels);
        metrics.record_scratch_high_water(0);
        metrics.record_retained_buffer_high_water(retained_bytes);
    }
    metrics.finish(timer);
    result.map(|_| ())
}
