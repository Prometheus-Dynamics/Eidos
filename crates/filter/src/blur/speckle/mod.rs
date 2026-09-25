use super::*;
use crate::blur::baseline::{
    Speckle3x3PairScratch, speckle_adjacent_rows_3x3, speckle_independent_row, speckle_rows,
};
use eidos_frame::row_execution;
use std::time::Instant;

luma_filter_paths!(
    SPECKLE_DENOISE_PATHS,
    speckle_denoise_path,
    CvOperationId::FilterSpeckleDenoise
);

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
fn speckle_backend_kind(
    plan: eidos_frame::row_kernels::Speckle3x3RowPairInteriorPlan,
) -> CvBackendKind {
    use eidos_frame::row_kernels::Speckle3x3RowPairBackend;

    match plan.backend() {
        Speckle3x3RowPairBackend::X86Sse2 => CvBackendKind::X86Sse2,
        Speckle3x3RowPairBackend::X86Avx2 => CvBackendKind::X86Avx2,
        Speckle3x3RowPairBackend::Neon => CvBackendKind::Neon,
        Speckle3x3RowPairBackend::PortableSimd => CvBackendKind::PortableSimd,
    }
}

impl SpeckleDenoise {
    pub fn new(config: SpeckleDenoiseConfig) -> Self {
        Self {
            config,
            window: Vec::new(),
            metrics: CvMetricsState::new(CvOperationId::FilterSpeckleDenoise),
        }
    }

    pub fn config(&self) -> SpeckleDenoiseConfig {
        self.config
    }

    pub fn scratch_capacity_pixels(&self) -> usize {
        self.window.capacity()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        SPECKLE_DENOISE_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
        let timer = self
            .metrics
            .begin(descriptor.fourcc, output_format, dimensions, None);
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let kernel = luma_filter_kernel(descriptor.fourcc, output_format)?;
        if self.path_policy() == CvPathPolicy::RequireNative && !kernel.path_kind.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, kernel.path_kind);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-filter::speckle_denoise".to_owned(),
                reason: "selected speckle denoise path is not native".to_owned(),
            });
        }
        self.metrics.select_path(kernel.path_kind);

        let luma_start = Instant::now();
        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        self.metrics
            .record_stage_timing(1, luma_start.elapsed().as_nanos());
        let dst_shape = args.dst.as_frame().plane_shape(0)?;
        if src_rows.len() != dst_shape.height || src_rows.width() != dst_shape.row_bytes {
            return Err(EidosError::IncompatibleFrames {
                reason: "speckle denoise source luma shape and destination luma shape differ",
            });
        }
        if self.config.radius == 1 && self.config.border == BorderMode::Clamp {
            self.window.reserve(9);
        }

        let row_start = Instant::now();
        let paired_exact_3x3 = self.config.radius == 1
            && self.config.border == BorderMode::Clamp
            && self.config.threshold != 0
            && matches!(
                src_rows.kind(),
                LumaSourceKind::Native | LumaSourceKind::Nv12 | LumaSourceKind::Yuyv
            );
        let packed = matches!(src_rows.kind(), LumaSourceKind::PackedColor(_));
        #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
        let backend_plan = if paired_exact_3x3 && src_rows.len() >= 2 {
            eidos_frame::row_kernels::Speckle3x3RowPairInteriorPlan::detect(src_rows.width())
        } else {
            None
        };
        let (result, execution, transient_scratch_per_worker) = if packed {
            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            (
                speckle_rows(self.config, src_rows, &mut dst_rows, &mut self.window),
                None,
                0,
            )
        } else if paired_exact_3x3 {
            let width = src_rows.width();
            let source = src_rows.kind();
            let scratch_bytes = Speckle3x3PairScratch::required_capacity_bytes(width, source);
            match row_execution::for_each_visible_row_pair_mut_with_state(
                args.dst.as_frame_mut(),
                0,
                || Speckle3x3PairScratch::new(width, source),
                |scratch, y, first_dst, second_dst| {
                    speckle_adjacent_rows_3x3(
                        self.config,
                        src_rows,
                        y,
                        first_dst,
                        second_dst,
                        scratch,
                        #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
                        backend_plan,
                    )
                },
            ) {
                Ok(report) => (Ok(()), Some(report), scratch_bytes),
                Err(err) => (Err(err), None, scratch_bytes),
            }
        } else {
            match row_execution::for_each_visible_row_mut(args.dst.as_frame_mut(), 0, |y, dst| {
                speckle_independent_row(self.config, src_rows, y, dst)
            }) {
                Ok(report) => (Ok(()), Some(report), 0),
                Err(err) => (Err(err), None, 0),
            }
        };
        if result.is_ok() {
            self.metrics
                .record_stage_timing(2, row_start.elapsed().as_nanos());
            #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
            self.metrics.select_backend(
                backend_plan.map_or(CvBackendKind::ScalarSpecialized, speckle_backend_kind),
            );
            #[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
            self.metrics
                .select_backend(CvBackendKind::ScalarSpecialized);
            self.metrics.select_parallelism(
                if execution.is_some_and(|report| report.used_rayon()) {
                    CvParallelismKind::Rayon
                } else {
                    CvParallelismKind::Serial
                },
                execution.map_or(1, |report| report.worker_threads()),
            );
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                luma_filter_input_bytes(descriptor.fourcc, descriptor.width, descriptor.height),
                luma_filter_output_bytes(descriptor.width, descriptor.height),
            );
            let transient_scratch = transient_scratch_per_worker
                .saturating_mul(execution.map_or(1, |report| report.worker_threads()));
            self.metrics.record_scratch_high_water(
                self.scratch_capacity_pixels()
                    .saturating_add(transient_scratch),
            );
        }
        self.metrics.finish(timer);
        result
    }
}

impl CvInstrumentedOp for SpeckleDenoise {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::FilterSpeckleDenoise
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
