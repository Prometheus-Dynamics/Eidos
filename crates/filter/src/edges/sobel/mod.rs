use super::*;

edge_filter_paths!(
    SOBEL_EDGES_PATHS,
    sobel_edges_path,
    CvOperationId::FilterSobelEdges
);

impl SobelEdges {
    pub fn new() -> Self {
        Self {
            edge: EdgeLuma::new_with_operation_id(
                EdgeConfig::sobel(),
                CvOperationId::FilterSobelEdges,
            ),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        SOBEL_EDGES_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: EdgeArgs<'_>) -> EidosResult<()> {
        self.edge.apply(args)
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.edge.scratch_capacity_bytes()
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.edge.retained_capacity_bytes()
    }
}

impl Default for SobelEdges {
    fn default() -> Self {
        Self::new()
    }
}

impl CvInstrumentedOp for SobelEdges {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::FilterSobelEdges
    }

    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        Self::supported_paths()
    }

    fn metrics_level(&self) -> CvMetricsLevel {
        self.edge.metrics_level()
    }

    fn set_metrics_level(&mut self, level: CvMetricsLevel) {
        self.edge.set_metrics_level(level);
    }

    fn path_policy(&self) -> CvPathPolicy {
        self.edge.path_policy()
    }

    fn set_path_policy(&mut self, policy: CvPathPolicy) {
        self.edge.set_path_policy(policy);
    }

    fn metrics(&self) -> &CvOperationMetrics {
        self.edge.metrics()
    }

    fn reset_metrics(&mut self) {
        self.edge.reset_metrics();
    }
}
