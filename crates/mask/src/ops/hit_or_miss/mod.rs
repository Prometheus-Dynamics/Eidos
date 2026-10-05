use super::*;
use crate::ops::baseline::{hit_or_miss_offsets, hit_or_miss_rows};
use crate::telemetry::MeasureNoted as _;
#[allow(unused_imports)]
use eidos_core::prelude::*;
impl HitOrMissKernel {
    pub fn new(
        width: usize,
        height: usize,
        anchor_x: usize,
        anchor_y: usize,
        values: Vec<HitOrMissValue>,
    ) -> Self {
        Self {
            width,
            height,
            anchor_x,
            anchor_y,
            values,
        }
    }
}

impl HitOrMiss {
    pub fn new(kernel: HitOrMissKernel) -> Self {
        let offsets = hit_or_miss_offsets(&kernel);
        Self {
            kernel,
            offsets,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskHitOrMiss),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        HIT_OR_MISS_PATHS
    }

    pub fn kernel(&self) -> &HitOrMissKernel {
        &self.kernel
    }

    pub fn apply(&mut self, args: HitOrMissArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.as_frame().descriptor();
        let (kernel, offsets) = (&self.kernel, &self.offsets);
        self.metrics.measure_noted(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions::from(&descriptor),
            || {
                validate_mask_dst(args.src)?;
                validate_mask_dst(args.dst)?;
                validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
                validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
                validate_writable(args.dst.as_frame_mut())?;
                // Centered 3x3 interiors run on the vector layer; other
                // kernels and the one-pixel border stay scalar.
                let (result, backend) =
                    eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
                        hit_or_miss_rows(args.src, args.dst, kernel, offsets)
                    });
                let executor = eidos_frame::row_execution::ExecutionSummary::from(result?);
                let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
                let reads = pixels.saturating_mul(offsets.len() as u64);
                let run = executor
                    .on(CvRun::new(CvPathKind::Native, backend))
                    .with_pixels(pixels, pixels)
                    .with_io_bytes(reads, pixels);
                Ok(((), run))
            },
        )
    }
}

eidos_core::impl_cv_instrumented_op!(HitOrMiss, CvOperationId::MaskHitOrMiss);

const HIT_OR_MISS_PATHS: &[CvPathDeclaration] =
    &CvPathDeclaration::native_for(CvOperationId::MaskHitOrMiss, crate::MASK_FORMATS, 9, 1);
