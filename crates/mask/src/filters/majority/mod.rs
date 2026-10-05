use super::baseline::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl MajorityFilter {
    pub fn new(config: NeighborhoodConfig) -> Self {
        Self {
            config,
            integral: Vec::new(),
            output: Vec::new(),
            copy: eidos_frame::derived_luma::DerivedLumaPlane::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskMajorityFilter),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MAJORITY_FILTER_PATHS
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        let (config, integral, output) = (self.config, &mut self.integral, &mut self.output);
        let copy = &mut self.copy;
        measure_in_place_mask_executor(&mut self.metrics, args.mask, |mask| {
            neighborhood_run(mask, config, true, integral, output, copy)
        })
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.integral
            .capacity()
            .saturating_mul(core::mem::size_of::<u32>())
            .saturating_add(self.output.capacity())
            .saturating_add(self.copy.capacity_bytes())
    }
}

eidos_core::impl_cv_instrumented_op!(MajorityFilter, CvOperationId::MaskMajorityFilter);

impl SparsePruner {
    pub fn new(config: NeighborhoodConfig) -> Self {
        Self {
            config,
            integral: Vec::new(),
            output: Vec::new(),
            copy: eidos_frame::derived_luma::DerivedLumaPlane::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskSparsePruner),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        SPARSE_PRUNER_PATHS
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        let (config, integral, output) = (self.config, &mut self.integral, &mut self.output);
        let copy = &mut self.copy;
        measure_in_place_mask_executor(&mut self.metrics, args.mask, |mask| {
            neighborhood_run(mask, config, false, integral, output, copy)
        })
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.integral
            .capacity()
            .saturating_mul(core::mem::size_of::<u32>())
            .saturating_add(self.output.capacity())
            .saturating_add(self.copy.capacity_bytes())
    }
}

eidos_core::impl_cv_instrumented_op!(SparsePruner, CvOperationId::MaskSparsePruner);

const MAJORITY_FILTER_PATHS: &[CvPathDeclaration] =
    &CvPathDeclaration::native_for(CvOperationId::MaskMajorityFilter, crate::MASK_FORMATS, 9, 1);
const SPARSE_PRUNER_PATHS: &[CvPathDeclaration] =
    &CvPathDeclaration::native_for(CvOperationId::MaskSparsePruner, crate::MASK_FORMATS, 9, 1);

/// Runs the neighborhood kernel and returns the backend that wrote the
/// mask: radius 1 runs its interior columns on the vector layer; larger
/// radii use a scalar integral-image pass.
fn neighborhood_run(
    mask: &mut MaskFrame,
    config: NeighborhoodConfig,
    majority: bool,
    integral: &mut Vec<u32>,
    output: &mut Vec<u8>,
    copy: &mut eidos_frame::derived_luma::DerivedLumaPlane,
) -> EidosResult<(CvBackendKind, eidos_frame::row_execution::ExecutionSummary)> {
    let (result, backend) = eidos_frame::backend_tally::tally(CvBackendKind::Scalar, || {
        neighborhood_mask(mask, config, majority, integral, output, copy)
    });
    result.map(|executor| (backend, executor))
}
