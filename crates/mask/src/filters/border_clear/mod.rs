use super::baseline::*;
use crate::types::BorderClearState;

impl BorderClear {
    pub fn new() -> Self {
        Self {
            scratch: Scratch::new(),
            state: BorderClearState,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskBorderClear),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        BORDER_CLEAR_PATHS
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.scratch
            .diagnostics()
            .peak_capacity_bytes
            .saturating_add(self.state.scratch_capacity_bytes())
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        let (scratch, state) = (&mut self.scratch, &mut self.state);
        measure_in_place_mask(&mut self.metrics, args.mask, |mask| {
            // Border flood with scalar SWAR span fills.
            clear_border_components(mask, scratch, state)?;
            Ok(CvBackendKind::ScalarSpecialized)
        })
    }
}

eidos_core::impl_cv_instrumented_op!(BorderClear, CvOperationId::MaskBorderClear);

const BORDER_CLEAR_PATHS: &[CvPathDeclaration] =
    &in_place_mask_paths(CvOperationId::MaskBorderClear);

impl Default for BorderClear {
    fn default() -> Self {
        Self::new()
    }
}
