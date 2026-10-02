use super::baseline::*;

impl HoleFill {
    pub fn new() -> Self {
        Self {
            scratch: Scratch::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskHoleFill),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        HOLE_FILL_PATHS
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        let scratch = &mut self.scratch;
        measure_in_place_mask(&mut self.metrics, args.mask, |mask| {
            // Border flood with scalar SWAR span fills; the output pass runs
            // on the vector layer and notes its backend.
            fill_mask_holes(mask, scratch)?;
            Ok(CvBackendKind::ScalarSpecialized)
        })
    }
}

eidos_core::impl_cv_instrumented_op!(HoleFill, CvOperationId::MaskHoleFill);

const HOLE_FILL_PATHS: &[CvPathDeclaration] = &in_place_mask_paths(CvOperationId::MaskHoleFill);

impl Default for HoleFill {
    fn default() -> Self {
        Self::new()
    }
}
