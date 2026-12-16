use super::*;
use crate::BitMaskImage;
use crate::ops::baseline::{
    MAX_FUSED_RADIUS, PackedRectMode, RectScratch, allocate_temp_like,
    grayscale_morphology_rect3x3, kernel_offsets_into, morphology_kernel_single,
    morphology_rect_fused, morphology_rect_packed_gradient, morphology_rect_packed_pass,
    morphology_rect_van_herk_gil_werman_single, morphology_single, subtract_packed_masks,
};
use eidos_core::FrameRef;
#[allow(unused_imports)]
use eidos_core::prelude::*;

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
            separable_rows: eidos_frame::worker_scratch::WorkerScratchPool::new(),
        }
    }

    pub fn config(&self) -> MorphologyConfig {
        self.config
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MORPHOLOGY_PATHS
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        retained_mask_capacity_bytes(self.temp_a.as_ref())
            .saturating_add(retained_mask_capacity_bytes(self.temp_b.as_ref()))
            .saturating_add(self.packed_src.retained_bytes())
            .saturating_add(self.packed_a.retained_bytes())
            .saturating_add(self.packed_b.retained_bytes())
            .saturating_add(self.row_ring.capacity())
            .saturating_add(
                self.separable_rows
                    .retained_bytes(RectScratch::capacity_bytes),
            )
            .saturating_add(
                self.kernel_offsets
                    .capacity()
                    .saturating_mul(core::mem::size_of::<(isize, isize)>()),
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
            CvDimensions::from(&descriptor),
            None,
        );
        validate_morphology_args(args.src, args.dst)?;
        self.refresh_kernel_offsets(&config.kernel)?;
        self.metrics.select_path(CvPathKind::Native);
        // The fused rows note their backend; the packed and per-pixel
        // routes are scalar.
        let (result, backend) = crate::telemetry::tally_route(
            CvBackendKind::ScalarSpecialized,
            crate::telemetry::pixel_count(descriptor.width, descriptor.height),
            || match config.kernel {
                MorphologyKernel::Rect { radius } => self.apply_rect_op(args, config.op, radius),
                _ => self.apply_configurable_kernel(args, config.op),
            },
        );
        self.metrics.select_backend(backend);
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
    ) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
        let mut report = eidos_frame::row_execution::ExecutionSummary::default();
        match op {
            MorphologyOp::Erode => {
                report.merge(morphology_kernel_single(
                    args.src,
                    args.dst,
                    &self.kernel_offsets,
                    false,
                )?);
            }
            MorphologyOp::Dilate => {
                report.merge(morphology_kernel_single(
                    args.src,
                    args.dst,
                    &self.kernel_offsets,
                    true,
                )?);
            }
            MorphologyOp::Open => {
                let tmp = reusable_temp_like(&mut self.temp_a, args.src)?;
                report.merge(morphology_kernel_single(
                    args.src,
                    tmp,
                    &self.kernel_offsets,
                    false,
                )?);
                report.merge(morphology_kernel_single(
                    tmp,
                    args.dst,
                    &self.kernel_offsets,
                    true,
                )?);
            }
            MorphologyOp::Close => {
                let tmp = reusable_temp_like(&mut self.temp_a, args.src)?;
                report.merge(morphology_kernel_single(
                    args.src,
                    tmp,
                    &self.kernel_offsets,
                    true,
                )?);
                report.merge(morphology_kernel_single(
                    tmp,
                    args.dst,
                    &self.kernel_offsets,
                    false,
                )?);
            }
            MorphologyOp::Gradient => {
                let eroded = reusable_temp_like(&mut self.temp_a, args.src)?;
                let dilated = reusable_temp_like(&mut self.temp_b, args.src)?;
                report.merge(morphology_kernel_single(
                    args.src,
                    eroded,
                    &self.kernel_offsets,
                    false,
                )?);
                report.merge(morphology_kernel_single(
                    args.src,
                    dilated,
                    &self.kernel_offsets,
                    true,
                )?);
                report.merge(combine_masks(
                    MaskCombineOp::Subtract,
                    dilated,
                    eroded,
                    args.dst,
                )?);
            }
            MorphologyOp::TopHat => {
                let eroded = reusable_temp_like(&mut self.temp_a, args.src)?;
                let opened = reusable_temp_like(&mut self.temp_b, args.src)?;
                report.merge(morphology_kernel_single(
                    args.src,
                    eroded,
                    &self.kernel_offsets,
                    false,
                )?);
                report.merge(morphology_kernel_single(
                    eroded,
                    opened,
                    &self.kernel_offsets,
                    true,
                )?);
                report.merge(combine_masks(
                    MaskCombineOp::Subtract,
                    args.src,
                    opened,
                    args.dst,
                )?);
            }
            MorphologyOp::BlackHat => {
                let dilated = reusable_temp_like(&mut self.temp_a, args.src)?;
                let closed = reusable_temp_like(&mut self.temp_b, args.src)?;
                report.merge(morphology_kernel_single(
                    args.src,
                    dilated,
                    &self.kernel_offsets,
                    true,
                )?);
                report.merge(morphology_kernel_single(
                    dilated,
                    closed,
                    &self.kernel_offsets,
                    false,
                )?);
                report.merge(combine_masks(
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
            CvDimensions::from(&descriptor),
            None,
        );
        validate_morphology_args(args.src, args.dst)?;
        self.metrics.select_path(CvPathKind::Native);
        // The fused rows note their backend; the packed and per-pixel
        // routes are scalar.
        let (op, radius) = (self.config.op, self.config.radius);
        let (result, backend) = crate::telemetry::tally_route(
            CvBackendKind::ScalarSpecialized,
            crate::telemetry::pixel_count(descriptor.width, descriptor.height),
            || self.apply_rect_op(args, op, radius),
        );
        self.metrics.select_backend(backend);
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
    ) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
        if should_use_packed_rect(args.src, radius, op) {
            return self.apply_packed_rect_op(args, op, radius);
        }
        if (1..=MAX_FUSED_RADIUS).contains(&radius) {
            return morphology_rect_fused(args.src, args.dst, radius, op, &self.separable_rows);
        }

        // Radius 0 and radii past the fused rows run one full pass per stage.
        let mut report = eidos_frame::row_execution::ExecutionSummary::default();
        let (first_dilate, second_dilate) = match op {
            MorphologyOp::Erode | MorphologyOp::Dilate => {
                let tmp = reusable_temp_like(&mut self.temp_a, args.src)?;
                report.merge(morphology_rect_pass(
                    args.src,
                    tmp,
                    args.dst,
                    radius,
                    op == MorphologyOp::Dilate,
                    &mut self.row_ring,
                )?);
                return Ok(report);
            }
            MorphologyOp::Gradient => {
                let eroded = reusable_temp_like(&mut self.temp_a, args.src)?;
                let dilated = reusable_temp_like(&mut self.temp_b, args.src)?;
                report.merge(morphology_rect_pass(
                    args.src,
                    args.dst,
                    eroded,
                    radius,
                    false,
                    &mut self.row_ring,
                )?);
                report.merge(morphology_rect_pass(
                    args.src,
                    args.dst,
                    dilated,
                    radius,
                    true,
                    &mut self.row_ring,
                )?);
                report.merge(combine_masks(
                    MaskCombineOp::Subtract,
                    dilated,
                    eroded,
                    args.dst,
                )?);
                return Ok(report);
            }
            MorphologyOp::Open | MorphologyOp::TopHat => (false, true),
            MorphologyOp::Close | MorphologyOp::BlackHat => (true, false),
        };
        let first = reusable_temp_like(&mut self.temp_a, args.src)?;
        report.merge(morphology_rect_pass(
            args.src,
            args.dst,
            first,
            radius,
            first_dilate,
            &mut self.row_ring,
        )?);
        let second = reusable_temp_like(&mut self.temp_b, args.src)?;
        if matches!(op, MorphologyOp::Open | MorphologyOp::Close) {
            report.merge(morphology_rect_pass(
                first,
                second,
                args.dst,
                radius,
                second_dilate,
                &mut self.row_ring,
            )?);
            return Ok(report);
        }
        report.merge(morphology_rect_pass(
            first,
            args.dst,
            second,
            radius,
            second_dilate,
            &mut self.row_ring,
        )?);
        let (lhs, rhs) = if op == MorphologyOp::TopHat {
            (args.src, &*second)
        } else {
            (&*second, args.src)
        };
        report.merge(combine_masks(MaskCombineOp::Subtract, lhs, rhs, args.dst)?);
        Ok(report)
    }

    fn apply_packed_rect_op(
        &mut self,
        args: MorphologyArgs<'_>,
        op: MorphologyOp,
        radius: usize,
    ) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
        self.packed_src.rebuild_from_mask(args.src)?;
        let mut report = eidos_frame::row_execution::ExecutionSummary::default();
        let result_in_a = match op {
            MorphologyOp::Erode => {
                report.merge(morphology_rect_packed_pass(
                    &self.packed_src,
                    &mut self.packed_a,
                    radius,
                    PackedRectMode::Erode,
                )?);
                true
            }
            MorphologyOp::Dilate => {
                report.merge(morphology_rect_packed_pass(
                    &self.packed_src,
                    &mut self.packed_a,
                    radius,
                    PackedRectMode::Dilate,
                )?);
                true
            }
            MorphologyOp::Open => {
                report.merge(morphology_rect_packed_pass(
                    &self.packed_src,
                    &mut self.packed_a,
                    radius,
                    PackedRectMode::Erode,
                )?);
                report.merge(morphology_rect_packed_pass(
                    &self.packed_a,
                    &mut self.packed_b,
                    radius,
                    PackedRectMode::Dilate,
                )?);
                false
            }
            MorphologyOp::Close => {
                report.merge(morphology_rect_packed_pass(
                    &self.packed_src,
                    &mut self.packed_a,
                    radius,
                    PackedRectMode::Dilate,
                )?);
                report.merge(morphology_rect_packed_pass(
                    &self.packed_a,
                    &mut self.packed_b,
                    radius,
                    PackedRectMode::Erode,
                )?);
                false
            }
            MorphologyOp::Gradient => {
                report.merge(morphology_rect_packed_gradient(
                    &self.packed_src,
                    &mut self.packed_a,
                    radius,
                )?);
                true
            }
            MorphologyOp::TopHat => {
                report.merge(morphology_rect_packed_pass(
                    &self.packed_src,
                    &mut self.packed_a,
                    radius,
                    PackedRectMode::Erode,
                )?);
                report.merge(morphology_rect_packed_pass(
                    &self.packed_a,
                    &mut self.packed_b,
                    radius,
                    PackedRectMode::Dilate,
                )?);
                report.merge(subtract_packed_masks(
                    &self.packed_src,
                    &self.packed_b,
                    &mut self.packed_a,
                )?);
                true
            }
            MorphologyOp::BlackHat => {
                report.merge(morphology_rect_packed_pass(
                    &self.packed_src,
                    &mut self.packed_a,
                    radius,
                    PackedRectMode::Dilate,
                )?);
                report.merge(morphology_rect_packed_pass(
                    &self.packed_a,
                    &mut self.packed_b,
                    radius,
                    PackedRectMode::Erode,
                )?);
                report.merge(subtract_packed_masks(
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

    fn record_success(
        &mut self,
        width: u32,
        height: u32,
        report: eidos_frame::row_execution::ExecutionSummary,
    ) {
        report.record_into(&mut self.metrics);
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
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    // Radii 1..=MAX_FUSED_RADIUS take the fused rows before reaching here.
    if radius > MAX_FUSED_RADIUS {
        morphology_rect_van_herk_gil_werman_single(src, scratch, dst, radius, dilate, row_scratch)
    } else {
        morphology_single(src, dst, radius, dilate)
    }
}

eidos_core::impl_cv_instrumented_op!(Morphology, CvOperationId::MaskMorphology);

impl GrayscaleMorphology3x3 {
    pub fn new(config: GrayscaleMorphology3x3Config) -> Self {
        Self {
            config,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskMorphology),
            rows: crate::ops::baseline::RectScratchPool::new(),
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
        self.rows.retained_bytes(RectScratch::capacity_bytes)
    }

    pub fn apply(&mut self, args: GrayscaleMorphology3x3Args<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let output_format = args.dst.descriptor().fourcc;
        let timer = self.metrics.begin(
            descriptor.fourcc,
            output_format,
            CvDimensions::from(&descriptor),
            None,
        );
        validate_grayscale_morphology_args(args.src, args.dst)?;
        self.metrics.select_path(CvPathKind::Native);
        // The shared grayscale min/max/gradient row kernel is scalar today.
        let (result, backend) = crate::telemetry::tally_route(
            CvBackendKind::ScalarSpecialized,
            crate::telemetry::pixel_count(descriptor.width, descriptor.height),
            || grayscale_morphology_rect3x3(args.src, args.dst, self.config.op, &self.rows),
        );
        self.metrics.select_backend(backend);
        if let Ok(report) = result.as_ref() {
            report.record_into(&mut self.metrics);
            let pixels = u64::from(descriptor.width).saturating_mul(u64::from(descriptor.height));
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(pixels, pixels);
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }
}

eidos_core::impl_cv_instrumented_op!(GrayscaleMorphology3x3, CvOperationId::MaskMorphology);

fn validate_morphology_args(src: &MaskFrame, dst: &mut MaskFrame) -> EidosResult<()> {
    validate_mask_dst(src)?;
    validate_mask_dst(dst)?;
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    validate_no_alias_if_required(src.as_frame(), dst.as_frame())?;
    validate_writable(dst.as_frame_mut())?;
    Ok(())
}

fn validate_grayscale_morphology_args(
    src: FrameRef<'_>,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<()> {
    validate_readable_ref(src)?;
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
    validate_same_dimensions_ref(src, &*dst)?;
    validate_no_alias_if_required_ref(src, dst)?;
    validate_writable(dst)?;
    Ok(())
}

fn combine_masks(
    op: MaskCombineOp,
    lhs: &MaskFrame,
    rhs: &MaskFrame,
    dst: &mut MaskFrame,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let mut combine = MaskCombine::new(op);
    combine.apply(MaskCombineArgs { lhs, rhs, dst })?;
    let metrics = combine.metrics();
    let mut report = eidos_frame::row_execution::ExecutionSummary::default();
    report.merge(
        eidos_frame::row_execution::ExecutionSummary::from_parallelism(
            metrics.selected_parallelism,
            usize::from(metrics.worker_threads),
        ),
    );
    Ok(report)
}

/// Whether a rect op keeps the bit-packed rows: compound ops (open, close,
/// top-hat, black-hat) of radius 1 and 2 and radius-2 gradients on the
/// portable arrays, where the fused byte rows took 1.05-1.09x (radius 1)
/// and 1.15-1.25x (radius 2) the time of the packed rows at 1920x1080.
/// Erode, dilate and the radius-1 gradient ran faster fused, as does every
/// op on the other backends.
fn should_use_packed_rect(src: &MaskFrame, radius: usize, op: MorphologyOp) -> bool {
    const MIN_PACKED_WIDTH: usize = 64;
    const MIN_PACKED_PIXELS: usize = 16 * 1024;

    let packed_op = match op {
        MorphologyOp::Erode | MorphologyOp::Dilate => false,
        MorphologyOp::Gradient => radius == 2,
        _ => true,
    };
    if !(1..=2).contains(&radius)
        || !packed_op
        || crate::luma_vector::selected_backend() != CvBackendKind::ScalarSpecialized
    {
        return false;
    }
    let descriptor = src.as_frame().descriptor();
    let width = descriptor.width as usize;
    let height = descriptor.height as usize;
    // The packed rows are serial; where the executor would run the frame on
    // Rayon, the fused rows' parallel bands win instead.
    width >= MIN_PACKED_WIDTH
        && width.saturating_mul(height) >= MIN_PACKED_PIXELS
        && !eidos_frame::row_execution::auto_prefers_rayon(height, width.saturating_mul(height))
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
