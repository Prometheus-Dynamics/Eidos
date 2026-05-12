use super::baseline::*;
use super::*;

impl WatershedPrep {
    pub fn new(config: WatershedPrepConfig) -> Self {
        Self {
            config,
            distance: DistanceTransform::new(),
        }
    }

    pub fn config(&self) -> WatershedPrepConfig {
        self.config
    }

    pub fn algorithm(&self) -> crate::WatershedPrepAlgorithm {
        self.config.algorithm
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.distance.scratch_diagnostics()
    }

    pub fn apply(&mut self, args: DistanceTransformArgs<'_>) -> EidosResult<()> {
        match self.config.algorithm {
            crate::WatershedPrepAlgorithm::ExactL2FelzenszwalbHuttenlocherThreshold => {
                l2_distance_threshold_seeds(
                    args.src,
                    args.dst,
                    self.config.min_seed_distance,
                    &mut self.distance.scratch,
                )
            }
        }
    }
}
