use super::baseline::*;

impl MajorityFilter {
    pub fn new(config: NeighborhoodConfig) -> Self {
        Self {
            config,
            integral: Vec::new(),
            output: Vec::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskMajorityFilter),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MAJORITY_FILTER_PATHS
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        let (config, integral, output) = (self.config, &mut self.integral, &mut self.output);
        measure_in_place_mask(&mut self.metrics, args.mask, |mask| {
            neighborhood_mask(mask, config, true, integral, output)?;
            Ok(neighborhood_backend(config))
        })
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.integral
            .capacity()
            .saturating_mul(std::mem::size_of::<u32>())
            .saturating_add(self.output.capacity())
    }
}

eidos_core::impl_cv_instrumented_op!(MajorityFilter, CvOperationId::MaskMajorityFilter);

impl SparsePruner {
    pub fn new(config: NeighborhoodConfig) -> Self {
        Self {
            config,
            integral: Vec::new(),
            output: Vec::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskSparsePruner),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        SPARSE_PRUNER_PATHS
    }

    pub fn apply(&mut self, args: MaskInPlaceArgs<'_>) -> EidosResult<()> {
        let (config, integral, output) = (self.config, &mut self.integral, &mut self.output);
        measure_in_place_mask(&mut self.metrics, args.mask, |mask| {
            neighborhood_mask(mask, config, false, integral, output)?;
            Ok(neighborhood_backend(config))
        })
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.integral
            .capacity()
            .saturating_mul(std::mem::size_of::<u32>())
            .saturating_add(self.output.capacity())
    }
}

eidos_core::impl_cv_instrumented_op!(SparsePruner, CvOperationId::MaskSparsePruner);

const MAJORITY_FILTER_PATHS: &[CvPathDeclaration] =
    &CvPathDeclaration::native_for(CvOperationId::MaskMajorityFilter, crate::MASK_FORMATS, 9, 1);
const SPARSE_PRUNER_PATHS: &[CvPathDeclaration] =
    &CvPathDeclaration::native_for(CvOperationId::MaskSparsePruner, crate::MASK_FORMATS, 9, 1);

/// Both neighborhood kernels are scalar: a dedicated two-row ring at
/// radius 1 and a generic integral-image pass above it.
fn neighborhood_backend(config: NeighborhoodConfig) -> CvBackendKind {
    if config.radius == 1 {
        CvBackendKind::ScalarSpecialized
    } else {
        CvBackendKind::Scalar
    }
}
