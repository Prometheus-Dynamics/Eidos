use super::baseline::*;
use crate::telemetry::{luma_input_bytes, luma_path_kind, luma_to_mask_paths, pixel_count};
use eidos_frame::row_execution::{self, ExecutionSummary};

impl GradientGate {
    pub fn new(config: GradientGateConfig) -> Self {
        let radius = config.radius;
        Self {
            config,
            gray_mask: None,
            gradient: None,
            morphology: Morphology::new(MorphologyConfig {
                op: MorphologyOp::Gradient,
                radius,
            }),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskGradientGate),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        GRADIENT_GATE_PATHS
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        retained_mask_capacity_bytes(self.gray_mask.as_ref())
            .saturating_add(retained_mask_capacity_bytes(self.gradient.as_ref()))
            .saturating_add(self.morphology.scratch_capacity_bytes())
    }

    pub fn apply(&mut self, args: GradientGateArgs<'_>) -> EidosResult<()> {
        let gray = args.gray.descriptor();
        let mask_descriptor = args.mask.as_frame().descriptor();
        let config = &self.config;
        let (gray_mask_slot, gradient_slot, morphology) = (
            &mut self.gray_mask,
            &mut self.gradient,
            &mut self.morphology,
        );
        self.metrics.measure_noted(
            gray.fourcc,
            mask_descriptor.fourcc,
            CvDimensions::from(&gray),
            || {
                let pixels = pixel_count(mask_descriptor.width, mask_descriptor.height);
                if config.radius == 0 || config.min_gradient == 0 {
                    return Ok(((), CvRun::new(CvPathKind::Native, CvBackendKind::Scalar)));
                }
                validate_mask_dst(args.mask)?;
                validate_same_dimensions_ref(args.gray, args.mask.as_frame())?;
                validate_writable(args.mask.as_frame_mut())?;
                if config.radius == 1 {
                    // A radius-1 gradient of the constant luma mask is known
                    // without reading `gray`: clear the interior of each row.
                    let executor =
                        gate_mask_by_radius1_constant_gradient(args.mask, config.min_gradient)?;
                    let run = executor
                        .on(CvRun::new(
                            CvPathKind::Native,
                            CvBackendKind::ScalarSpecialized,
                        ))
                        .with_pixels(pixels, pixels)
                        .with_io_bytes(pixels, pixels);
                    return Ok(((), run));
                }
                let gray_mask = reusable_mask_like(args.mask, gray_mask_slot)?;
                ThresholdLuma::new(ThresholdConfig { level: 0 }).apply(ThresholdArgs {
                    src: args.gray,
                    dst: gray_mask,
                })?;
                let gradient = reusable_mask_like(args.mask, gradient_slot)?;
                morphology.apply(MorphologyArgs {
                    src: gray_mask,
                    dst: gradient,
                })?;
                let backend = gate_mask_by_gradient(args.mask, gradient, config.min_gradient)?;
                // The gradient morphology may run on Rayon; report its executor.
                let morphology_metrics = morphology.metrics();
                let run = CvRun::new(luma_path_kind(gray.fourcc), backend)
                    .with_parallelism(
                        morphology_metrics.selected_parallelism,
                        usize::from(morphology_metrics.worker_threads),
                    )
                    .with_pixels(pixels, pixels)
                    .with_io_bytes(
                        luma_input_bytes(gray.fourcc, gray.width, gray.height)
                            .saturating_add(pixels),
                        pixels,
                    );
                Ok(((), run))
            },
        )
    }
}

eidos_core::impl_cv_instrumented_op!(GradientGate, CvOperationId::MaskGradientGate);

const GRADIENT_GATE_PATHS: &[CvPathDeclaration] =
    &luma_to_mask_paths(CvOperationId::MaskGradientGate);

fn reusable_mask_like<'a>(
    src: &MaskFrame,
    slot: &'a mut Option<MaskFrame>,
) -> EidosResult<&'a mut MaskFrame> {
    let src_descriptor = src.as_frame().descriptor();
    let reuse = slot
        .as_ref()
        .map(|mask| {
            let descriptor = mask.as_frame().descriptor();
            descriptor.width == src_descriptor.width
                && descriptor.height == src_descriptor.height
                && descriptor.fourcc == src_descriptor.fourcc
        })
        .unwrap_or(false);
    if !reuse {
        *slot = Some(allocate_mask_like(eidos_frame::AllocateMaskLike {
            src: src.as_frame().into(),
            timestamp: src.as_frame().timestamp_ns(),
            stride_alignment: None,
            plane_alignment: None,
        })?);
    }
    let mask = slot.as_mut().ok_or(EidosError::InvalidFrameDescriptor {
        reason: "gradient gate work mask was not allocated",
    })?;
    let mut entry = *mask.as_frame().entry();
    entry.timestamp_ns = src.as_frame().timestamp_ns();
    mask.as_frame_mut()
        .set_entry(entry)
        .map_err(|_| EidosError::FrameNotWritable {
            mutability: eidos_core::FrameMutability::ReadOnly,
        })?;
    Ok(mask)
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

fn gate_mask_by_radius1_constant_gradient(
    mask: &mut MaskFrame,
    min_gradient: u8,
) -> EidosResult<ExecutionSummary> {
    if min_gradient == 0 {
        return Ok(ExecutionSummary::serial());
    }
    let shape = mask.as_frame().plane_shape(0)?;
    let (width, height) = (shape.width, shape.height);
    let report = row_execution::for_each_visible_row_mut_with_hint(
        mask.as_frame_mut(),
        0,
        // Not gated like the other mask pixel passes: the CM5 ran this 1.2x
        // faster on Rayon than serial at 1080p.
        eidos_frame::row_execution::RowExecutionWorkHint::Balanced,
        |y, row| {
            if width >= 3 && y != 0 && y + 1 != height {
                // The row fills of the mask fill op, which note their
                // backend (x86 and NEON stores; elsewhere the memset).
                let backend = eidos_frame::fill_u8_row_with_backend(width - 2, &mut row[1..], 0);
                eidos_frame::backend_tally::note(backend, width - 2);
            }
            Ok(())
        },
    )?;
    Ok(report.into())
}
