use super::baseline::*;
use super::*;

impl DistanceTransform {
    pub fn new() -> Self {
        Self {
            scratch: Scratch::new(),
        }
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn apply(&mut self, args: DistanceTransformArgs<'_>) -> EidosResult<()> {
        distance_transform_l1(args.src, args.dst, &mut self.scratch)
    }

    pub fn apply_metric(
        &mut self,
        metric: DistanceMetric,
        args: DistanceTransformArgs<'_>,
    ) -> EidosResult<()> {
        match metric {
            DistanceMetric::L1 => distance_transform_l1(args.src, args.dst, &mut self.scratch),
            DistanceMetric::Chessboard => {
                distance_transform_chessboard(args.src, args.dst, &mut self.scratch)
            }
            DistanceMetric::L2 => distance_transform_l2(args.src, args.dst, &mut self.scratch),
        }
    }

    pub fn label_policy(&self) -> DistanceLabelPolicy {
        DistanceLabelPolicy::NotProduced
    }
}

impl Default for DistanceTransform {
    fn default() -> Self {
        Self::new()
    }
}
