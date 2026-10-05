use super::*;

impl ApplyLut {
    pub fn new(table: [u8; 256]) -> Self {
        Self {
            table,
            metrics: CvMetricsState::new(CvOperationId::FilterApplyLut),
        }
    }

    pub fn table(&self) -> &[u8; 256] {
        &self.table
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        0
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        core::mem::size_of_val(&self.table)
    }

    pub fn apply(&mut self, args: LutArgs<'_>) -> EidosResult<()> {
        let retained_bytes = self.retained_capacity_bytes();
        run_luma_lut_operation(&mut self.metrics, args.frame, &self.table, retained_bytes)
    }
}

const APPLY_LUT_PATHS: [CvPathDeclaration; 2] =
    in_place_luma_paths(CvOperationId::FilterApplyLut, 1, false);

eidos_core::impl_cv_instrumented_op!(
    ApplyLut,
    CvOperationId::FilterApplyLut,
    paths = &APPLY_LUT_PATHS
);
