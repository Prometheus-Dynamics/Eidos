use super::*;
use crate::blur::baseline::{
    median_3x3_backend, median_blur_cached_derived_3x3_row, median_blur_independent_row,
    median_blur_rows,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::time::Instant;
use eidos_frame::row_execution;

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
            derived_luma: eidos_frame::derived_luma::DerivedLumaPlane::new(),
            #[cfg(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon"))]
            pair_pool: eidos_frame::worker_scratch::WorkerScratchPool::new(),
            derived_pool: eidos_frame::worker_scratch::WorkerScratchPool::new(),
            color_planes: Default::default(),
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
        self.scratch_capacity_pixels()
            .saturating_add(
                self.luma_tags
                    .capacity()
                    .saturating_mul(core::mem::size_of::<usize>()),
            )
            .saturating_add(self.derived_luma.capacity_bytes())
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MEDIAN_BLUR_PATHS
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        if crate::border_pad::uses_padded_source(self.config.border) {
            let (border, pad) = (self.config.border, self.config.radius as usize);
            return crate::border_pad::apply_padded(border, pad, args, |args| {
                let saved = core::mem::replace(&mut self.config.border, BorderMode::Clamp);
                let result = self.apply(args);
                self.config.border = saved;
                result
            });
        }
        let descriptor = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self
            .metrics
            .begin(descriptor.fourcc, output_format, dimensions, None);
        validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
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
        let src = luma_source_ref(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        // Under Rayon, derived luma the median would stream serially through
        // a ring is decoded once so the native route runs in parallel; the
        // 5x5 pair and YUYV 3x3 routes already run derived rows in parallel.
        let parallel_derived = self.config.border == BorderMode::Clamp
            && (self.config.radius == 2
                || (self.config.radius == 1 && src_rows.kind() == LumaSourceKind::Yuyv));
        let hint = crate::blur::window_derived_decode_hint(self.config.radius);
        let decoded = self
            .derived_luma
            .decode_if(!parallel_derived, &src_rows, hint)?;
        let src_rows = self.derived_luma.rows_or(src_rows)?;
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
                LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_)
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
                (Some(src), Some(mut dst)) => Some(
                    crate::blur::baseline::median_blur_rows_5x5_clamp_scalar_columns_native_contiguous(
                        src,
                        dst.data(),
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
                        crate::scratch_pool::task_scratch(&self.pair_pool, (width, source)),
                        |scratch, y, first_dst, second_dst| {
                            crate::blur::baseline::median_adjacent_rows_5x5(
                                &src_rows,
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
        // A tight serial native 3x3 frame runs every row in one vector
        // dispatch, sparing the per-row setup.
        let contiguous_vector_3x3 = if self.config.radius == 1
            && self.config.border == BorderMode::Clamp
            && matches!(
                src_rows.kind(),
                LumaSourceKind::Native | LumaSourceKind::Nv12
            )
            && src_rows.width() >= 2
            && crate::blur::baseline::median_3x3_vector_route()
            && !row_execution::auto_prefers_rayon(
                src_rows.len(),
                src_rows.width().saturating_mul(src_rows.len()),
            ) {
            match (
                src_rows.contiguous_data(),
                args.dst
                    .as_frame_mut()
                    .try_as_contiguous_visible_plane_mut(0)?,
            ) {
                (Some(src), Some(mut dst)) => {
                    crate::blur::baseline::median_3x3_frame_vector(
                        src,
                        dst.data(),
                        src_rows.width(),
                    );
                    Some(Ok(()))
                }
                _ => None,
            }
        } else {
            None
        };
        let (result, execution, transient_scratch_per_worker) = if let Some(result) =
            contiguous_vector_3x3
        {
            (result, None, 0)
        } else if let Some(result) = contiguous_scalar_5x5 {
            (result, None, 0)
        } else if let Some(paired) = paired_5x5 {
            paired
        } else if packed || retained_scalar_3x3 || retained_scalar_5x5 || cached_derived_fixed {
            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            (
                median_blur_rows(
                    self.config,
                    &src_rows,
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
                .saturating_add(3usize.saturating_mul(core::mem::size_of::<usize>()));
            match row_execution::for_each_visible_row_mut_with_state(
                args.dst.as_frame_mut(),
                0,
                crate::scratch_pool::task_scratch(&self.derived_pool, width),
                |scratch, y, dst| median_blur_cached_derived_3x3_row(&src_rows, y, dst, scratch),
            ) {
                Ok(report) => (Ok(()), Some(report), scratch_bytes),
                Err(err) => (Err(err), None, scratch_bytes),
            }
        } else {
            match row_execution::for_each_visible_row_mut(args.dst.as_frame_mut(), 0, |y, dst| {
                median_blur_independent_row(self.config, &src_rows, y, dst)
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
            // The median rows do not note; the route label covers every pixel.
            crate::backend::note_route_pixels(
                backend,
                u64::from(descriptor.width) * u64::from(descriptor.height),
            );
            self.metrics.select_backend(backend);
            let mut executor = decoded;
            if let Some(report) = execution {
                executor.merge(report);
            }
            executor.record_into(&mut self.metrics);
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
        Median5x5RowPairBackend::Neon => eidos_frame::NEON_BACKEND,
        Median5x5RowPairBackend::Rvv => CvBackendKind::Rvv,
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
                | LumaSourceKind::Uyvy
                | LumaSourceKind::PackedColor(_)
        )
    {
        return median_3x3_backend(width);
    }
    CvBackendKind::ScalarSpecialized
}

eidos_core::impl_cv_instrumented_op!(MedianBlur, CvOperationId::FilterMedianBlur);
