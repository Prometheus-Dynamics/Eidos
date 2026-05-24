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

impl CvInstrumentedOp for ContourFinder {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::ContourFinder
    }

    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        Self::supported_paths()
    }

    fn metrics_level(&self) -> CvMetricsLevel {
        self.metrics.level()
    }

    fn set_metrics_level(&mut self, level: CvMetricsLevel) {
        self.metrics.set_level(level);
    }

    fn path_policy(&self) -> CvPathPolicy {
        self.metrics.path_policy()
    }

    fn set_path_policy(&mut self, policy: CvPathPolicy) {
        self.metrics.set_path_policy(policy);
    }

    fn metrics(&self) -> &CvOperationMetrics {
        self.metrics.metrics()
    }

    fn reset_metrics(&mut self) {
        self.metrics.reset();
    }
}
