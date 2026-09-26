use super::*;
use crate::BitMaskImage;
use crate::ops::baseline::{
    MorphologyExecutionReport, PackedRectMode, allocate_temp_like, grayscale_morphology_rect3x3,
    kernel_offsets_into, morphology_gradient_rect3x3, morphology_kernel_single,
    morphology_open_rect3x3_streaming, morphology_rect_packed_gradient,
    morphology_rect_packed_pass, morphology_rect_separable_bytes, morphology_rect_separable_single,
    morphology_rect_van_herk_gil_werman_single, morphology_single, subtract_packed_masks,
};

impl Morphology {
    pub fn new(config: MorphologyConfig) -> Self {
        Self {
            config,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskMorphology),
            temp_a: None,
            temp_b: None,
            packed_src: BitMaskImage::default(),
            packed_a: BitMaskImage::default(),
            packed_b: BitMaskImage::default(),
            row_ring: Vec::new(),
            kernel_offsets: Vec::new(),
            kernel_offsets_source: None,
        }
    }

    pub fn config(&self) -> MorphologyConfig {
        self.config
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MORPHOLOGY_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        retained_mask_capacity_bytes(self.temp_a.as_ref())
            .saturating_add(retained_mask_capacity_bytes(self.temp_b.as_ref()))
            .saturating_add(self.packed_src.retained_bytes())
            .saturating_add(self.packed_a.retained_bytes())
            .saturating_add(self.packed_b.retained_bytes())
            .saturating_add(self.row_ring.capacity())
            .saturating_add(
                self.kernel_offsets
                    .capacity()
                    .saturating_mul(std::mem::size_of::<(isize, isize)>()),
            )
    }

    pub fn apply_kernel(
        &mut self,
        args: MorphologyArgs<'_>,
        config: &MorphologyKernelConfig,
    ) -> EidosResult<()> {
        let descriptor = args.src.as_frame().descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let timer = self.metrics.begin(
            descriptor.fourcc,
            output_format,
            CvDimensions {
                width: descriptor.width,
                height: descriptor.height,
            },
            None,
        );
        validate_morphology_args(args.src, args.dst)?;
        self.refresh_kernel_offsets(&config.kernel)?;
        self.metrics.select_path(CvPathKind::Native);
        self.metrics.select_backend(morphology_backend(
            matches!(config.kernel, MorphologyKernel::Rect { radius: 1 }),
            descriptor.width as usize,
            descriptor.height as usize,
        ));

        let result = match config.kernel {
            MorphologyKernel::Rect { radius } => self.apply_rect_op(args, config.op, radius),
            _ => self.apply_configurable_kernel(args, config.op),
        };
        if let Ok(report) = result.as_ref() {
            self.record_success(descriptor.width, descriptor.height, *report);
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }

    fn apply_configurable_kernel(
        &mut self,
        args: MorphologyArgs<'_>,
        op: MorphologyOp,
    ) -> EidosResult<MorphologyExecutionReport> {
        let mut report = MorphologyExecutionReport::default();
        match op {
            MorphologyOp::Erode => {
                report.observe(morphology_kernel_single(
                    args.src,
                    args.dst,
                    &self.kernel_offsets,
                    false,
                )?);
            }
            MorphologyOp::Dilate => {
                report.observe(morphology_kernel_single(
                    args.src,
                    args.dst,
                    &self.kernel_offsets,
                    true,
                )?);
            }
            MorphologyOp::Open => {
                let tmp = reusable_temp_like(&mut self.temp_a, args.src)?;
                report.observe(morphology_kernel_single(
                    args.src,
                    tmp,
                    &self.kernel_offsets,
                    false,
                )?);
                report.observe(morphology_kernel_single(
                    tmp,
                    args.dst,
                    &self.kernel_offsets,
                    true,
                )?);
            }
            MorphologyOp::Close => {
                let tmp = reusable_temp_like(&mut self.temp_a, args.src)?;
                report.observe(morphology_kernel_single(
                    args.src,
                    tmp,
                    &self.kernel_offsets,
                    true,
                )?);
                report.observe(morphology_kernel_single(
                    tmp,
                    args.dst,
                    &self.kernel_offsets,
                    false,
                )?);
            }
            MorphologyOp::Gradient => {
                let eroded = reusable_temp_like(&mut self.temp_a, args.src)?;
                let dilated = reusable_temp_like(&mut self.temp_b, args.src)?;
                report.observe(morphology_kernel_single(
                    args.src,
                    eroded,
                    &self.kernel_offsets,
                    false,
                )?);
                report.observe(morphology_kernel_single(
                    args.src,
                    dilated,
                    &self.kernel_offsets,
                    true,
                )?);
                report.observe(combine_masks(
                    MaskCombineOp::Subtract,
                    dilated,
                    eroded,
                    args.dst,
                )?);
            }
            MorphologyOp::TopHat => {
                let eroded = reusable_temp_like(&mut self.temp_a, args.src)?;
                let opened = reusable_temp_like(&mut self.temp_b, args.src)?;
                report.observe(morphology_kernel_single(
                    args.src,
                    eroded,
                    &self.kernel_offsets,
                    false,
                )?);
                report.observe(morphology_kernel_single(
                    eroded,
                    opened,
                    &self.kernel_offsets,
                    true,
                )?);
                report.observe(combine_masks(
                    MaskCombineOp::Subtract,
                    args.src,
                    opened,
                    args.dst,
                )?);
            }
            MorphologyOp::BlackHat => {
                let dilated = reusable_temp_like(&mut self.temp_a, args.src)?;
                let closed = reusable_temp_like(&mut self.temp_b, args.src)?;
                report.observe(morphology_kernel_single(
                    args.src,
                    dilated,
                    &self.kernel_offsets,
                    true,
                )?);
                report.observe(morphology_kernel_single(
                    dilated,
                    closed,
                    &self.kernel_offsets,
                    false,
                )?);
                report.observe(combine_masks(
                    MaskCombineOp::Subtract,
                    closed,
                    args.src,
                    args.dst,
                )?);
            }
        }
        Ok(report)
    }

    fn refresh_kernel_offsets(&mut self, kernel: &MorphologyKernel) -> EidosResult<()> {
        if self.kernel_offsets_source.as_ref() != Some(kernel) {
            kernel_offsets_into(kernel, &mut self.kernel_offsets)?;
            self.kernel_offsets_source = Some(kernel.clone());
        }
        Ok(())
    }

    pub fn apply(&mut self, args: MorphologyArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.as_frame().descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let timer = self.metrics.begin(
            descriptor.fourcc,
            output_format,
            CvDimensions {
                width: descriptor.width,
                height: descriptor.height,
            },
            None,
        );
        validate_morphology_args(args.src, args.dst)?;
        self.metrics.select_path(CvPathKind::Native);
        self.metrics.select_backend(morphology_backend(
            self.config.radius == 1,
            descriptor.width as usize,
            descriptor.height as usize,
        ));

        let result = self.apply_rect_op(args, self.config.op, self.config.radius);
        if let Ok(report) = result.as_ref() {
            self.record_success(descriptor.width, descriptor.height, *report);
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }

    fn apply_rect_op(
        &mut self,
        args: MorphologyArgs<'_>,
        op: MorphologyOp,
        radius: usize,
    ) -> EidosResult<MorphologyExecutionReport> {
        if should_use_packed_rect(args.src, radius) {
            // Single rect erode/dilate passes replace the scalar packed route
            // with a separable byte min/max that the compiler vectorizes,
            // avoiding the bit pack/unpack cost. Profiles with explicit
            // vector routes keep them.
            if matches!(op, MorphologyOp::Erode | MorphologyOp::Dilate) {
                return morphology_rect_separable_bytes(
                    args.src,
                    args.dst,
                    radius,
                    matches!(op, MorphologyOp::Dilate),
                );
            }
            return self.apply_packed_rect_op(args, op, radius);
        }

        let mut report = MorphologyExecutionReport::default();
        match op {
            MorphologyOp::Erode | MorphologyOp::Dilate => {
                let dilate = matches!(op, MorphologyOp::Dilate);
                if radius > 1 {
                    let tmp = reusable_temp_like(&mut self.temp_a, args.src)?;
                    report.observe(morphology_rect_pass(
                        args.src,
                        tmp,
                        args.dst,
                        radius,
                        dilate,
                        &mut self.row_ring,
                    )?);
                } else {
                    report.observe(morphology_single(args.src, args.dst, radius, dilate)?);
                }
            }
            MorphologyOp::Open => {
                if radius == 1 && !should_materialize_parallel_open(args.src) {
                    report.observe(morphology_open_rect3x3_streaming(
                        args.src,
                        args.dst,
                        &mut self.row_ring,
                    )?);
                } else {
                    let eroded = reusable_temp_like(&mut self.temp_a, args.src)?;
                    let scratch = reusable_temp_like(&mut self.temp_b, args.src)?;
                    report.observe(morphology_rect_pass(
                        args.src,
                        scratch,
                        eroded,
                        radius,
                        false,
                        &mut self.row_ring,
                    )?);
                    report.observe(morphology_rect_pass(
                        eroded,
                        scratch,
                        args.dst,
                        radius,
                        true,
                        &mut self.row_ring,
                    )?);
                }
            }
            MorphologyOp::Close => {
                if radius > 1 {
                    let dilated = reusable_temp_like(&mut self.temp_a, args.src)?;
                    let scratch = reusable_temp_like(&mut self.temp_b, args.src)?;
                    report.observe(morphology_rect_pass(
                        args.src,
                        scratch,
                        dilated,
                        radius,
                        true,
                        &mut self.row_ring,
                    )?);
                    report.observe(morphology_rect_pass(
                        dilated,
                        scratch,
                        args.dst,
                        radius,
                        false,
                        &mut self.row_ring,
                    )?);
                } else {
                    let tmp = reusable_temp_like(&mut self.temp_a, args.src)?;
                    report.observe(morphology_single(args.src, tmp, radius, true)?);
                    report.observe(morphology_single(tmp, args.dst, radius, false)?);
                }
            }
            MorphologyOp::Gradient => {
                if radius == 1 {
                    report.observe(morphology_gradient_rect3x3(args.src, args.dst)?);
                } else {
                    let eroded = reusable_temp_like(&mut self.temp_a, args.src)?;
                    let dilated = reusable_temp_like(&mut self.temp_b, args.src)?;
                    report.observe(morphology_rect_pass(
                        args.src,
                        args.dst,
                        eroded,
                        radius,
                        false,
                        &mut self.row_ring,
                    )?);
                    report.observe(morphology_rect_pass(
                        args.src,
                        args.dst,
                        dilated,
                        radius,
                        true,
                        &mut self.row_ring,
                    )?);
                    report.observe(combine_masks(
                        MaskCombineOp::Subtract,
                        dilated,
                        eroded,
                        args.dst,
                    )?);
                }
            }
            MorphologyOp::TopHat => {
                let eroded = reusable_temp_like(&mut self.temp_a, args.src)?;
                let opened = reusable_temp_like(&mut self.temp_b, args.src)?;
                if radius > 1 {
                    report.observe(morphology_rect_pass(
                        args.src,
                        args.dst,
                        eroded,
                        radius,
                        false,
                        &mut self.row_ring,
                    )?);
                    report.observe(morphology_rect_pass(
                        eroded,
                        args.dst,
                        opened,
                        radius,
                        true,
                        &mut self.row_ring,
                    )?);
                } else {
                    report.observe(morphology_single(args.src, eroded, radius, false)?);
                    report.observe(morphology_single(eroded, opened, radius, true)?);
                }
                report.observe(combine_masks(
                    MaskCombineOp::Subtract,
                    args.src,
                    opened,
                    args.dst,
                )?);
            }
            MorphologyOp::BlackHat => {
                let dilated = reusable_temp_like(&mut self.temp_a, args.src)?;
                let closed = reusable_temp_like(&mut self.temp_b, args.src)?;
                if radius > 1 {
                    report.observe(morphology_rect_pass(
                        args.src,
                        args.dst,
                        dilated,
                        radius,
                        true,
                        &mut self.row_ring,
                    )?);
                    report.observe(morphology_rect_pass(
                        dilated,
                        args.dst,
                        closed,
                        radius,
                        false,
                        &mut self.row_ring,
                    )?);
                } else {
                    report.observe(morphology_single(args.src, dilated, radius, true)?);
                    report.observe(morphology_single(dilated, closed, radius, false)?);
                }
                report.observe(combine_masks(
                    MaskCombineOp::Subtract,
                    closed,
                    args.src,
                    args.dst,
                )?);
            }
        }
        Ok(report)
    }

    fn apply_packed_rect_op(
        &mut self,
        args: MorphologyArgs<'_>,
        op: MorphologyOp,
        radius: usize,
    ) -> EidosResult<MorphologyExecutionReport> {
        self.packed_src.rebuild_from_mask(args.src)?;
        let mut report = MorphologyExecutionReport::default();
        let result_in_a = match op {
            MorphologyOp::Erode => {
                report.observe(morphology_rect_packed_pass(
                    &self.packed_src,
                    &mut self.packed_a,
                    radius,
                    PackedRectMode::Erode,
                )?);
                true
            }
            MorphologyOp::Dilate => {
                report.observe(morphology_rect_packed_pass(
                    &self.packed_src,
                    &mut self.packed_a,
                    radius,
                    PackedRectMode::Dilate,
                )?);
                true
            }
            MorphologyOp::Open => {
                report.observe(morphology_rect_packed_pass(
                    &self.packed_src,
                    &mut self.packed_a,
                    radius,
                    PackedRectMode::Erode,
                )?);
                report.observe(morphology_rect_packed_pass(
                    &self.packed_a,
                    &mut self.packed_b,
                    radius,
                    PackedRectMode::Dilate,
                )?);
                false
            }
            MorphologyOp::Close => {
                report.observe(morphology_rect_packed_pass(
                    &self.packed_src,
                    &mut self.packed_a,
                    radius,
                    PackedRectMode::Dilate,
                )?);
                report.observe(morphology_rect_packed_pass(
                    &self.packed_a,
                    &mut self.packed_b,
                    radius,
                    PackedRectMode::Erode,
                )?);
                false
            }
            MorphologyOp::Gradient => {
                report.observe(morphology_rect_packed_gradient(
                    &self.packed_src,
                    &mut self.packed_a,
                    radius,
                )?);
                true
            }
            MorphologyOp::TopHat => {
                report.observe(morphology_rect_packed_pass(
                    &self.packed_src,
                    &mut self.packed_a,
                    radius,
                    PackedRectMode::Erode,
                )?);
                report.observe(morphology_rect_packed_pass(
                    &self.packed_a,
                    &mut self.packed_b,
                    radius,
                    PackedRectMode::Dilate,
                )?);
                report.observe(subtract_packed_masks(
                    &self.packed_src,
                    &self.packed_b,
                    &mut self.packed_a,
                )?);
                true
            }
            MorphologyOp::BlackHat => {
                report.observe(morphology_rect_packed_pass(
                    &self.packed_src,
                    &mut self.packed_a,
                    radius,
                    PackedRectMode::Dilate,
                )?);
                report.observe(morphology_rect_packed_pass(
                    &self.packed_a,
                    &mut self.packed_b,
                    radius,
                    PackedRectMode::Erode,
                )?);
                report.observe(subtract_packed_masks(
                    &self.packed_b,
                    &self.packed_src,
                    &mut self.packed_a,
                )?);
                true
            }
        };

        if result_in_a {
            self.packed_a.write_mask(args.dst)?;
        } else {
            self.packed_b.write_mask(args.dst)?;
        }
        Ok(report)
    }

    fn record_success(&mut self, width: u32, height: u32, report: MorphologyExecutionReport) {
        self.metrics.select_parallelism(
            if report.used_rayon() {
                eidos_core::CvParallelismKind::Rayon
            } else {
                eidos_core::CvParallelismKind::Serial
            },
            report.worker_threads(),
        );
        let pixels = u64::from(width).saturating_mul(u64::from(height));
        self.metrics.record_pixels(pixels, pixels);
        self.metrics.record_io_bytes(pixels, pixels);
        let scratch = self.scratch_capacity_bytes();
        self.metrics.record_scratch_high_water(scratch);
        self.metrics.record_retained_buffer_high_water(scratch);
    }
}

fn morphology_rect_pass(
    src: &MaskFrame,
    scratch: &mut MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
    row_scratch: &mut Vec<u8>,
) -> EidosResult<MorphologyExecutionReport> {
    if radius >= 4 {
        morphology_rect_van_herk_gil_werman_single(src, scratch, dst, radius, dilate, row_scratch)
    } else if radius > 1 {
        morphology_rect_separable_single(src, scratch, dst, radius, dilate)
    } else {
        morphology_single(src, dst, radius, dilate)
    }
}

impl CvInstrumentedOp for Morphology {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::MaskMorphology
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

impl GrayscaleMorphology3x3 {
    pub fn new(config: GrayscaleMorphology3x3Config) -> Self {
        Self {
            config,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskMorphology),
            horizontal_min: Vec::new(),
            horizontal_max: Vec::new(),
        }
    }

    pub fn config(&self) -> GrayscaleMorphology3x3Config {
        self.config
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MORPHOLOGY_PATHS
    }

    /// Capacity retained by the scalar separable row-ring backend.
    ///
    /// Erode and dilate retain three rows, while gradient retains independent
    /// min and max rings. Once an operation has warmed at a given width,
    /// repeated calls at that width do not allocate.
    pub fn scratch_capacity_bytes(&self) -> usize {
        self.horizontal_min
            .capacity()
            .saturating_add(self.horizontal_max.capacity())
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: GrayscaleMorphology3x3Args<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let output_format = args.dst.descriptor().fourcc;
        let timer = self.metrics.begin(
            descriptor.fourcc,
            output_format,
            CvDimensions {
                width: descriptor.width,
                height: descriptor.height,
            },
            None,
        );
        validate_grayscale_morphology_args(args.src, args.dst)?;
        self.metrics.select_path(CvPathKind::Native);
        // The shared grayscale min/max/gradient row kernel is scalar today.
        self.metrics
            .select_backend(CvBackendKind::ScalarSpecialized);
        let result = grayscale_morphology_rect3x3(
            args.src,
            args.dst,
            self.config.op,
            &mut self.horizontal_min,
            &mut self.horizontal_max,
        );
        if let Ok(report) = result.as_ref() {
            self.metrics.select_parallelism(
                if report.used_rayon() {
                    eidos_core::CvParallelismKind::Rayon
                } else {
                    eidos_core::CvParallelismKind::Serial
                },
                report.worker_threads(),
            );
            let pixels = u64::from(descriptor.width).saturating_mul(u64::from(descriptor.height));
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(pixels, pixels);
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }
}

impl CvInstrumentedOp for GrayscaleMorphology3x3 {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::MaskMorphology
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

fn validate_morphology_args(src: &MaskFrame, dst: &mut MaskFrame) -> EidosResult<()> {
    validate_mask_dst(src)?;
    validate_mask_dst(dst)?;
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    validate_no_alias_if_required(src.as_frame(), dst.as_frame())?;
    validate_writable(dst.as_frame_mut())?;
    Ok(())
}

fn validate_grayscale_morphology_args(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<()> {
    validate_readable(src)?;
    if !matches!(
        FrameFormatClass::from_fourcc(src.descriptor().fourcc),
        FrameFormatClass::Luma8
    ) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: src.descriptor().fourcc,
        });
    }
    if !matches!(
        FrameFormatClass::from_fourcc(dst.descriptor().fourcc),
        FrameFormatClass::Luma8
    ) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: dst.descriptor().fourcc,
        });
    }
    validate_same_dimensions(src, dst)?;
    validate_no_alias_if_required(src, dst)?;
    validate_writable(dst)?;
    Ok(())
}

fn combine_masks(
    op: MaskCombineOp,
    lhs: &MaskFrame,
    rhs: &MaskFrame,
    dst: &mut MaskFrame,
) -> EidosResult<MorphologyExecutionReport> {
    let mut combine = MaskCombine::new(op);
    combine.apply(MaskCombineArgs { lhs, rhs, dst })?;
    let metrics = combine.metrics();
    let mut report = MorphologyExecutionReport::default();
    report.observe_parallelism(
        metrics.selected_parallelism,
        usize::from(metrics.worker_threads),
    );
    Ok(report)
}

fn morphology_backend(accelerated_rect3x3: bool, width: usize, height: usize) -> CvBackendKind {
    if !accelerated_rect3x3 || width < 18 || height < 3 {
        return CvBackendKind::ScalarSpecialized;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
        return CvBackendKind::Neon;
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return CvBackendKind::X86Sse2;
    }
    #[cfg(all(
        feature = "simd",
        not(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        ))
    ))]
    if eidos_frame::row_kernels::simd::is_preferred_u8_backend() {
        return CvBackendKind::PortableSimd;
    }
    CvBackendKind::ScalarSpecialized
}

fn should_materialize_parallel_open(src: &MaskFrame) -> bool {
    let descriptor = src.as_frame().descriptor();
    let width = descriptor.width as usize;
    let height = descriptor.height as usize;
    let backend = morphology_backend(true, width, height);
    let work_hint = if matches!(backend, CvBackendKind::Neon | CvBackendKind::PortableSimd) {
        eidos_frame::row_execution::RowExecutionWorkHint::LightNative
    } else {
        eidos_frame::row_execution::RowExecutionWorkHint::ComputeHeavy
    };
    eidos_frame::row_execution::auto_prefers_rayon_with_hint(
        height,
        width.saturating_mul(height),
        work_hint,
    )
}

fn should_use_packed_rect(src: &MaskFrame, radius: usize) -> bool {
    const MIN_PACKED_WIDTH: usize = 64;
    const MIN_PACKED_PIXELS: usize = 16 * 1024;

    // Radius 2 has no vector backend, so enabling an optimized feature must
    // not disable its faster packed scalar implementation. Keep the existing
    // radius-1 policy until its packed and accelerated routes are compared
    // independently for each feature profile.
    let supported_in_profile = radius == 2
        || (radius == 1
            && !cfg!(any(
                feature = "rayon",
                feature = "simd",
                feature = "neon",
                feature = "x86"
            )));
    if !supported_in_profile {
        return false;
    }

    let descriptor = src.as_frame().descriptor();
    let width = descriptor.width as usize;
    let height = descriptor.height as usize;
    width >= MIN_PACKED_WIDTH && width.saturating_mul(height) >= MIN_PACKED_PIXELS
}

fn reusable_temp_like<'a>(
    slot: &'a mut Option<MaskFrame>,
    src: &MaskFrame,
) -> EidosResult<&'a mut MaskFrame> {
    let needs_alloc = slot
        .as_ref()
        .map(|temp| {
            let src_desc = src.as_frame().descriptor();
            let temp_desc = temp.as_frame().descriptor();
            src_desc.width != temp_desc.width
                || src_desc.height != temp_desc.height
                || src_desc.fourcc != temp_desc.fourcc
        })
        .unwrap_or(true);
    if needs_alloc {
        *slot = Some(allocate_temp_like(src)?);
    }
    Ok(slot.as_mut().expect("morphology temp allocated"))
}

fn retained_mask_capacity_bytes(mask: Option<&MaskFrame>) -> usize {
    mask.map(|mask| {
        mask.as_frame()
            .planes()
            .into_iter()
            .map(|plane| plane.data().len())
            .sum()
    })
    .unwrap_or(0)
}

const MORPHOLOGY_PATHS: &[CvPathDeclaration] = &[
    morphology_path(FourCc::R8, FourCc::R8),
    morphology_path(FourCc::R8, FourCc::GREY),
    morphology_path(FourCc::GREY, FourCc::R8),
    morphology_path(FourCc::GREY, FourCc::GREY),
];

const fn morphology_path(input: FourCc, output: FourCc) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::MaskMorphology,
        CvPathKind::Native,
        input,
        output,
        1,
        1,
    )
}
