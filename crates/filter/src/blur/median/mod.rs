use super::*;
use crate::blur::baseline::{
    DerivedLuma3x3Scratch, median_3x3_backend, median_blur_cached_derived_3x3_row,
    median_blur_independent_row, median_blur_rows,
};
use eidos_frame::row_execution;
use std::time::Instant;

luma_filter_paths!(
    MEDIAN_BLUR_PATHS,
    median_blur_path,
    CvOperationId::FilterMedianBlur
);

impl MedianBlur {
    pub fn new(config: BlurConfig) -> Self {
        Self {
            config,
            window: Vec::new(),
            luma_ring: Vec::new(),
            luma_tags: Vec::new(),
            metrics: CvMetricsState::new(CvOperationId::FilterMedianBlur),
        }
    }

    pub fn config(&self) -> BlurConfig {
        self.config
    }

    pub fn scratch_capacity_pixels(&self) -> usize {
        self.window
            .capacity()
            .saturating_add(self.luma_ring.capacity())
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.scratch_capacity_pixels().saturating_add(
            self.luma_tags
                .capacity()
                .saturating_mul(std::mem::size_of::<usize>()),
        )
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MEDIAN_BLUR_PATHS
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
                context: "eidos-filter::median_blur".to_owned(),
                reason: "selected median blur path is not native".to_owned(),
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
                reason: "median blur source luma shape and destination luma shape differ",
            });
        }
        if self.config.radius == 1 && self.config.border == BorderMode::Clamp {
            self.window.reserve(9);
        }

        let row_start = Instant::now();
        let cached_yuyv = self.config.radius == 1
            && self.config.border == BorderMode::Clamp
            && src_rows.kind() == LumaSourceKind::Yuyv;
        let packed = matches!(src_rows.kind(), LumaSourceKind::PackedColor(_));
        let cached_derived_fixed = matches!(self.config.radius, 2 | 3)
            && self.config.border == BorderMode::Clamp
            && matches!(
                src_rows.kind(),
                LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
            );
        #[cfg(not(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon")))]
        let retained_scalar_3x3 =
            self.config.radius == 1 && self.config.border == BorderMode::Clamp;
        #[cfg(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon"))]
        let retained_scalar_3x3 = false;
        #[cfg(not(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon")))]
        let retained_scalar_5x5 =
            self.config.radius == 2 && self.config.border == BorderMode::Clamp;
        #[cfg(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon"))]
        let retained_scalar_5x5 = false;
        #[cfg(not(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon")))]
        let contiguous_scalar_5x5 = if retained_scalar_5x5
            && matches!(
                src_rows.kind(),
                LumaSourceKind::Native | LumaSourceKind::Nv12
            ) {
            match (
                src_rows.contiguous_data(),
                args.dst
                    .as_frame_mut()
                    .try_as_contiguous_visible_plane_mut(0)?,
            ) {
                (Some(src), Some(dst)) => Some(
                    crate::blur::baseline::median_blur_rows_5x5_clamp_scalar_columns_native_contiguous(
                        src,
                        dst,
                        src_rows.width(),
                        src_rows.len(),
                        &mut self.window,
                    ),
                ),
                _ => None,
            }
        } else {
            None
        };
        #[cfg(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon"))]
        let contiguous_scalar_5x5: Option<EidosResult<()>> = None;
        #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
        let backend_plan =
            if crate::blur::baseline::median_5x5_pair_route_applies(self.config, src_rows.kind())
                && src_rows.len() >= 2
            {
                eidos_frame::row_kernels::Median5x5RowPairPlan::detect(src_rows.width())
            } else {
                None
            };
        #[cfg(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon"))]
        let paired_5x5 =
            if crate::blur::baseline::median_5x5_pair_route_applies(self.config, src_rows.kind()) {
                let width = src_rows.width();
                let source = src_rows.kind();
                let scratch_bytes =
                    crate::blur::baseline::Median5x5PairScratch::required_capacity_bytes(
                        width, source,
                    );
                Some(
                    match row_execution::for_each_visible_row_pair_mut_with_state(
                        args.dst.as_frame_mut(),
                        0,
                        || crate::blur::baseline::Median5x5PairScratch::new(width, source),
                        |scratch, y, first_dst, second_dst| {
                            crate::blur::baseline::median_adjacent_rows_5x5(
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
                    },
                )
            } else {
                None
            };
        #[cfg(not(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon")))]
        let paired_5x5: Option<(
            EidosResult<()>,
            Option<row_execution::RowExecutionReport>,
            usize,
        )> = None;
        let (result, execution, transient_scratch_per_worker) = if let Some(result) =
            contiguous_scalar_5x5
        {
            (result, None, 0)
        } else if let Some(paired) = paired_5x5 {
            paired
        } else if packed || retained_scalar_3x3 || retained_scalar_5x5 || cached_derived_fixed {
            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            (
                median_blur_rows(
                    self.config,
                    src_rows,
                    &mut dst_rows,
                    &mut self.window,
                    &mut self.luma_ring,
                    &mut self.luma_tags,
                ),
                None,
                0,
            )
        } else if cached_yuyv {
            let width = src_rows.width();
            let scratch_bytes = width
                .saturating_mul(3)
                .saturating_add(3usize.saturating_mul(std::mem::size_of::<usize>()));
            match row_execution::for_each_visible_row_mut_with_state(
                args.dst.as_frame_mut(),
                0,
                || DerivedLuma3x3Scratch::new(width),
                |scratch, y, dst| median_blur_cached_derived_3x3_row(src_rows, y, dst, scratch),
            ) {
                Ok(report) => (Ok(()), Some(report), scratch_bytes),
                Err(err) => (Err(err), None, scratch_bytes),
            }
        } else {
            match row_execution::for_each_visible_row_mut(args.dst.as_frame_mut(), 0, |y, dst| {
                median_blur_independent_row(self.config, src_rows, y, dst)
            }) {
                Ok(report) => (Ok(()), Some(report), 0),
                Err(err) => (Err(err), None, 0),
            }
        };
        if result.is_ok() {
            self.metrics
                .record_stage_timing(2, row_start.elapsed().as_nanos());
            #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
            let backend = backend_plan.map_or_else(
                || median_blur_backend(self.config, src_rows.kind(), src_rows.width()),
                median_5x5_backend_kind,
            );
            #[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
            let backend = median_blur_backend(self.config, src_rows.kind(), src_rows.width());
            self.metrics.select_backend(backend);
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
                self.scratch_capacity_bytes()
                    .saturating_add(transient_scratch),
            );
        }
        self.metrics.finish(timer);
        result
    }
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
fn median_5x5_backend_kind(plan: eidos_frame::row_kernels::Median5x5RowPairPlan) -> CvBackendKind {
    use eidos_frame::row_kernels::Median5x5RowPairBackend;

    match plan.backend() {
        Median5x5RowPairBackend::X86Sse2 => CvBackendKind::X86Sse2,
        Median5x5RowPairBackend::X86Avx2 => CvBackendKind::X86Avx2,
        Median5x5RowPairBackend::Neon => CvBackendKind::Neon,
        Median5x5RowPairBackend::PortableSimd => CvBackendKind::PortableSimd,
    }
}

fn median_blur_backend(config: BlurConfig, source: LumaSourceKind, width: usize) -> CvBackendKind {
    if config.radius == 1
        && config.border == BorderMode::Clamp
        && matches!(
            source,
            LumaSourceKind::Native
                | LumaSourceKind::Nv12
                | LumaSourceKind::Yuyv
                | LumaSourceKind::PackedColor(_)
        )
    {
        return median_3x3_backend(width);
    }
    CvBackendKind::ScalarSpecialized
}

impl CvInstrumentedOp for MedianBlur {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::FilterMedianBlur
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
