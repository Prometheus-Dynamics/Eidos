pub(crate) use super::*;
use crate::lanes::{clamped_triple_ring_bytes, for_each_clamped_row_triple};
pub(crate) use crate::{
    ConvolutionConfig, ConvolveLuma, ConvolveLumaF32, EidosResult, F32KernelConfig, F32KernelPlan,
    FrameToFrameArgs, KernelNormalization,
};
pub(crate) use eidos_core::EidosError;
pub(crate) use eidos_frame::{
    LumaPolicy, LumaRow, LumaRows, LumaSourceKind, PackedChannels, luma_source,
    validate_no_alias_if_required, validate_same_dimensions, validate_writable,
};

pub(crate) use crate::validation::validate_luma_dst;
pub(crate) use eidos_sampling::sample_luma;

impl ConvolveLuma {
    pub fn new(config: ConvolutionConfig) -> Self {
        Self {
            config,
            luma_ring: Vec::new(),
            luma_tags: Vec::new(),
            derived_luma: eidos_frame::derived_luma::DerivedLumaPlane::new(),
            metrics: CvMetricsState::new(CvOperationId::FilterConvolveLuma),
        }
    }

    pub fn config(&self) -> ConvolutionConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.luma_ring
            .capacity()
            .saturating_add(self.luma_tags.capacity() * std::mem::size_of::<usize>())
            .saturating_add(self.derived_luma.capacity_bytes())
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        CONVOLVE_LUMA_PATHS
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self
            .metrics
            .begin(descriptor.fourcc, output_format, dimensions, None);
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        validate_kernel(self.config)?;

        let kernel = luma_filter_kernel(descriptor.fourcc, output_format)?;
        if self.path_policy() == CvPathPolicy::RequireNative && !kernel.path_kind.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, kernel.path_kind);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-filter::convolve_luma".to_owned(),
                reason: "selected convolution path is not native".to_owned(),
            });
        }
        self.metrics.select_path(kernel.path_kind);

        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        // Under Rayon, derived luma the serial ring route would read is
        // decoded once so the native route runs in parallel.
        let decoded = self.derived_luma.decode_if(
            uses_i16_luma_ring(self.config, src_rows.kind()),
            src_rows,
            CONVOLUTION_DERIVED_DECODE_HINT,
        )?;
        let src_rows = self.derived_luma.rows_or(src_rows)?;
        let uses_luma_ring = uses_i16_luma_ring(self.config, src_rows.kind());
        let selected_backend = convolution_i16_backend(
            self.config,
            src_rows.kind(),
            src_rows.width(),
            uses_luma_ring,
        );
        let work_hint = CONVOLUTION_WORK_HINT;
        let dst_shape = args.dst.as_frame().plane_shape(0)?;
        if src_rows.len() != dst_shape.height || src_rows.width() != dst_shape.row_bytes {
            self.metrics.finish(timer);
            return Err(EidosError::IncompatibleFrames {
                reason: "convolution source luma shape and destination luma shape differ",
            });
        }

        let (result, execution) = if uses_luma_ring {
            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            (
                convolve_rows(
                    self.config,
                    src_rows,
                    &mut dst_rows,
                    &mut self.luma_ring,
                    &mut self.luma_tags,
                ),
                None,
            )
        } else {
            match row_execution::for_each_visible_row_mut_with_hint(
                args.dst.as_frame_mut(),
                0,
                work_hint,
                |y, dst| convolve_i16_row(self.config, src_rows, y, dst),
            ) {
                Ok(report) => (Ok(()), Some(report)),
                Err(err) => (Err(err), None),
            }
        };
        if result.is_ok() {
            let scratch_bytes = self.scratch_capacity_bytes();
            record_convolution_metrics(
                &mut self.metrics,
                descriptor.fourcc,
                descriptor.width,
                descriptor.height,
                selected_backend,
                decoded,
                execution,
                scratch_bytes,
            );
        }
        self.metrics.finish(timer);
        result
    }
}

impl F32KernelPlan {
    pub fn new(config: F32KernelConfig) -> EidosResult<Self> {
        validate_f32_kernel(&config)?;
        Ok(Self { config })
    }

    pub fn config(&self) -> &F32KernelConfig {
        &self.config
    }

    pub(crate) fn evaluator(&self) -> F32KernelEvaluator<'_> {
        F32KernelEvaluator::new(&self.config)
    }
}

impl ConvolveLumaF32 {
    pub fn new(plan: F32KernelPlan) -> Self {
        Self {
            plan,
            luma_ring: Vec::new(),
            luma_tags: Vec::new(),
            derived_luma: eidos_frame::derived_luma::DerivedLumaPlane::new(),
            rings: eidos_frame::worker_scratch::WorkerScratchPool::new(),
            metrics: CvMetricsState::new(CvOperationId::FilterConvolveLumaF32),
        }
    }

    pub fn plan(&self) -> &F32KernelPlan {
        &self.plan
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.luma_ring
            .capacity()
            .saturating_add(self.luma_tags.capacity() * std::mem::size_of::<usize>())
            .saturating_add(self.derived_luma.capacity_bytes())
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        CONVOLVE_LUMA_F32_PATHS
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions::from(&descriptor);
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
                context: "eidos-filter::convolve_luma_f32".to_owned(),
                reason: "selected f32 convolution path is not native".to_owned(),
            });
        }
        self.metrics.select_path(kernel.path_kind);

        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        let evaluator = self.plan.evaluator();
        // Under Rayon, derived luma the serial ring route would read is
        // decoded once so the native route runs in parallel.
        let decoded = self.derived_luma.decode_if(
            uses_f32_luma_ring(evaluator, src_rows.kind()),
            src_rows,
            CONVOLUTION_DERIVED_DECODE_HINT,
        )?;
        let src_rows = self.derived_luma.rows_or(src_rows)?;
        let yuyv_cross_sharpen = yuyv_f32_cross_sharpen(&self.plan.config, src_rows.kind());
        let selected_backend = convolution_f32_backend(
            &self.plan.config,
            src_rows.kind(),
            src_rows.width(),
            yuyv_cross_sharpen,
        );
        let work_hint = CONVOLUTION_WORK_HINT;
        let dst_shape = args.dst.as_frame().plane_shape(0)?;
        if src_rows.len() != dst_shape.height || src_rows.width() != dst_shape.row_bytes {
            self.metrics.finish(timer);
            return Err(EidosError::IncompatibleFrames {
                reason: "f32 convolution source luma shape and destination luma shape differ",
            });
        }

        let uses_luma_ring = uses_f32_luma_ring(evaluator, src_rows.kind());
        let mut transient_scratch = 0;
        let (result, execution) = if yuyv_cross_sharpen {
            // YUYV luma is decoded once per row into a worker-local ring, so
            // the contiguous-luma cross-sharpen kernels write every row.
            let offset = self.plan.config.offset as i32;
            match for_each_clamped_row_triple(
                src_rows,
                args.dst.as_frame_mut(),
                &self.rings,
                |[a, b, c], dst| write_cross_sharpen_luma_row(a, b, c, dst, offset),
            ) {
                Ok(report) => {
                    transient_scratch =
                        clamped_triple_ring_bytes(src_rows).saturating_mul(report.worker_threads());
                    (Ok(()), Some(report))
                }
                Err(err) => (Err(err), None),
            }
        } else if uses_luma_ring {
            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            (
                convolve_f32_rows(
                    evaluator,
                    src_rows,
                    &mut dst_rows,
                    &mut self.luma_ring,
                    &mut self.luma_tags,
                ),
                None,
            )
        } else {
            match row_execution::for_each_visible_row_mut_with_hint(
                args.dst.as_frame_mut(),
                0,
                work_hint,
                |y, dst| convolve_f32_row(evaluator, src_rows, y, dst),
            ) {
                Ok(report) => (Ok(()), Some(report)),
                Err(err) => (Err(err), None),
            }
        };
        if result.is_ok() {
            let scratch_bytes = self.scratch_capacity_bytes() + transient_scratch;
            record_convolution_metrics(
                &mut self.metrics,
                descriptor.fourcc,
                descriptor.width,
                descriptor.height,
                selected_backend,
                decoded,
                execution,
                scratch_bytes,
            );
        }
        self.metrics.finish(timer);
        result
    }
}

fn uses_i16_luma_ring(config: ConvolutionConfig, source: LumaSourceKind) -> bool {
    let is_clamp_3x3 =
        config.border == crate::BorderMode::Clamp && config.width == 3 && config.height == 3;
    is_clamp_3x3
        && (matches!(source, LumaSourceKind::PackedColor(_))
            || (source == LumaSourceKind::Yuyv && is_i16_cross_sharpen(config)))
}

fn uses_f32_luma_ring(evaluator: F32KernelEvaluator<'_>, source: LumaSourceKind) -> bool {
    let config = evaluator.config();
    config.border == crate::BorderMode::Clamp
        && config.width == 3
        && config.height == 3
        && config.anchor_x == 1
        && config.anchor_y == 1
        && (matches!(source, LumaSourceKind::PackedColor(_))
            || (source == LumaSourceKind::Yuyv
                && cfg!(not(feature = "rayon"))
                && evaluator.emboss_offset().is_some()))
}

fn record_convolution_metrics(
    metrics: &mut CvMetricsState,
    input_format: FourCc,
    width: u32,
    height: u32,
    backend: CvBackendKind,
    decoded: row_execution::ExecutionSummary,
    execution: Option<row_execution::RowExecutionReport>,
    scratch_bytes: usize,
) {
    metrics.select_backend(backend);
    let mut executor = decoded;
    if let Some(report) = execution {
        executor.merge(report);
    }
    executor.record_into(metrics);
    let pixels = u64::from(width) * u64::from(height);
    metrics.record_pixels(pixels, pixels);
    metrics.record_io_bytes(
        luma_filter_input_bytes(input_format, width, height),
        luma_filter_output_bytes(width, height),
    );
    metrics.record_scratch_high_water(scratch_bytes);
}

fn convolution_i16_backend(
    config: ConvolutionConfig,
    source: LumaSourceKind,
    width: usize,
    luma_ring_active: bool,
) -> CvBackendKind {
    if config.border == crate::BorderMode::Clamp && is_i16_cross_sharpen(config) {
        cross_sharpen_backend(source, width, config.offset, luma_ring_active)
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

/// Whether a YUYV source runs the f32 cross sharpen through a decoded-luma
/// ring: a clamp 3x3 cross sharpen, whose row kernel reads contiguous luma.
fn yuyv_f32_cross_sharpen(config: &F32KernelConfig, source: LumaSourceKind) -> bool {
    source == LumaSourceKind::Yuyv
        && config.border == crate::BorderMode::Clamp
        && config.width == 3
        && config.height == 3
        && config.anchor_x == 1
        && config.anchor_y == 1
        && is_f32_cross_sharpen(config)
}

fn convolution_f32_backend(
    config: &F32KernelConfig,
    source: LumaSourceKind,
    width: usize,
    luma_ring_active: bool,
) -> CvBackendKind {
    if config.border == crate::BorderMode::Clamp && is_f32_cross_sharpen(config) {
        cross_sharpen_backend(source, width, config.offset as i32, luma_ring_active)
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

/// Work hint of the derived-luma decode ahead of the parallel convolution
/// routes. On the CM5 at 1080p the decode plus Rayon rows ran at 0.47-0.75x
/// of the serial ring for the packed and YUYV sharpen and emboss.
pub(crate) const CONVOLUTION_DERIVED_DECODE_HINT: eidos_frame::row_execution::RowExecutionWorkHint =
    eidos_frame::row_execution::RowExecutionWorkHint::LightNative;

/// Work hint of the native convolution rows. The NEON rows are not gated:
/// on the CM5 at 1080p the 3x3 cross sharpen ran 1.37x faster on Rayon than
/// serial and the f32 emboss tied.
pub(crate) const CONVOLUTION_WORK_HINT: eidos_frame::row_execution::RowExecutionWorkHint =
    eidos_frame::row_execution::RowExecutionWorkHint::ComputeHeavy;

fn cross_sharpen_backend(
    source: LumaSourceKind,
    _width: usize,
    offset: i32,
    luma_ring_active: bool,
) -> CvBackendKind {
    let supported_source = matches!(
        source,
        LumaSourceKind::Native | LumaSourceKind::Nv12 | LumaSourceKind::PackedColor(_)
    ) || (source == LumaSourceKind::Yuyv && luma_ring_active);
    if !supported_source || !(-31_747..=31_492).contains(&offset) {
        return CvBackendKind::ScalarSpecialized;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if _width >= 10 && eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon)
    {
        return CvBackendKind::Neon;
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if _width >= 10 && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return CvBackendKind::X86Sse2;
    }
    #[cfg(all(
        feature = "simd",
        not(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        ))
    ))]
    if _width >= 18 && eidos_frame::row_kernels::simd::is_preferred_u8_backend() {
        return CvBackendKind::PortableSimd;
    }
    CvBackendKind::ScalarSpecialized
}

eidos_core::impl_cv_instrumented_op!(ConvolveLuma, CvOperationId::FilterConvolveLuma);
eidos_core::impl_cv_instrumented_op!(ConvolveLumaF32, CvOperationId::FilterConvolveLumaF32);

pub(crate) fn validate_kernel(config: ConvolutionConfig) -> EidosResult<()> {
    if config.width == 0
        || config.height == 0
        || config.kernel.len() != config.width * config.height
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "convolution kernel dimensions must match kernel data",
        });
    }
    if config.width.is_multiple_of(2) || config.height.is_multiple_of(2) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "convolution kernel dimensions must be odd",
        });
    }
    if config.normalization == KernelNormalization::Sum {
        let sum: i32 = config.kernel.iter().map(|value| *value as i32).sum();
        if sum == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "sum-normalized convolution kernel must have non-zero sum",
            });
        }
    } else if config.divisor == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "convolution divisor must be non-zero",
        });
    }
    Ok(())
}

pub(crate) fn validate_f32_kernel(config: &F32KernelConfig) -> EidosResult<()> {
    if config.width == 0
        || config.height == 0
        || config.anchor_x >= config.width
        || config.anchor_y >= config.height
        || config.kernel.len() != config.width.saturating_mul(config.height)
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "f32 convolution kernel dimensions must match kernel data and anchor",
        });
    }
    if !config.scale.is_finite() || !config.offset.is_finite() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "f32 convolution scale and offset must be finite",
        });
    }
    if config.kernel.iter().any(|value| !value.is_finite()) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "f32 convolution kernel values must be finite",
        });
    }
    Ok(())
}
