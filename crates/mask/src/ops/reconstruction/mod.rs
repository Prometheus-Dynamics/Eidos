use super::*;
use crate::ops::baseline::reconstruct_mask_rows;
use crate::telemetry::MeasureNoted as _;
use crate::telemetry::{mask_run, pixel_count};
#[allow(unused_imports)]
use eidos_core::prelude::*;
impl MorphologicalReconstruction {
    pub fn new(connectivity: crate::Connectivity) -> Self {
        Self {
            connectivity,
            current: Vec::new(),
            queue: Vec::new(),
            metrics: eidos_core::CvMetricsState::new(
                CvOperationId::MaskMorphologicalReconstruction,
            ),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        RECONSTRUCTION_PATHS
    }

    pub fn connectivity(&self) -> crate::Connectivity {
        self.connectivity
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.current.capacity().saturating_add(
            self.queue
                .capacity()
                .saturating_mul(core::mem::size_of::<u32>()),
        )
    }

    pub fn apply(&mut self, args: MorphologicalReconstructionArgs<'_>) -> EidosResult<()> {
        let descriptor = args.marker.as_frame().descriptor();
        let (connectivity, current, queue) =
            (self.connectivity, &mut self.current, &mut self.queue);
        self.metrics.measure_noted(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions::from(&descriptor),
            || {
                validate_mask_dst(args.marker)?;
                validate_mask_dst(args.mask)?;
                validate_mask_dst(args.dst)?;
                validate_same_dimensions(args.marker.as_frame(), args.mask.as_frame())?;
                validate_same_dimensions(args.marker.as_frame(), args.dst.as_frame())?;
                validate_no_alias_if_required(args.marker.as_frame(), args.dst.as_frame())?;
                validate_no_alias_if_required(args.mask.as_frame(), args.dst.as_frame())?;
                validate_writable(args.dst.as_frame_mut())?;
                reconstruct_mask_rows(
                    args.marker,
                    args.mask,
                    args.dst,
                    connectivity,
                    current,
                    queue,
                )?;
                // Scalar seed pass and breadth-first propagation.
                let pixels = pixel_count(descriptor.width, descriptor.height);
                let run = mask_run(CvBackendKind::ScalarSpecialized, pixels, pixels)
                    .with_io_bytes(pixels.saturating_mul(2), pixels);
                Ok(((), run))
            },
        )
    }
}

eidos_core::impl_cv_instrumented_op!(
    MorphologicalReconstruction,
    CvOperationId::MaskMorphologicalReconstruction
);

const RECONSTRUCTION_PATHS: &[CvPathDeclaration] = &CvPathDeclaration::native_for(
    CvOperationId::MaskMorphologicalReconstruction,
    crate::MASK_FORMATS,
    2,
    1,
);
