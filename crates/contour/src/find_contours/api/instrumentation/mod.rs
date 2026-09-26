use super::*;
impl Default for ContourFinderConfig {
    fn default() -> Self {
        Self {
            external_only: false,
            roi_offset: PointI { x: 0, y: 0 },
            connectivity: ContourConnectivity::Four,
            algorithm: ContourTraceAlgorithm::ConnectedComponentBoundary,
            approximation: ContourApproximationMode::None,
            output_filter: None,
        }
    }
}

impl Default for ContourFinder {
    fn default() -> Self {
        Self::new(ContourFinderConfig::default())
    }
}

eidos_core::impl_cv_instrumented_op!(ContourFinder, CvOperationId::ContourFinder);
