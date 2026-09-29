use super::baseline::*;
use crate::filters::distance_transform::distance_run;
use crate::telemetry::pixel_count;

impl WatershedPrep {
    pub fn new(config: WatershedPrepConfig) -> Self {
        Self {
            config,
            distance: DistanceTransform::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskWatershedPrep),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        WATERSHED_PREP_PATHS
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
        let descriptor = args.src.as_frame().descriptor();
        let (config, scratch, l2) = (
            self.config,
            &mut self.distance.scratch,
            &mut self.distance.l2,
        );
        self.metrics.measure_noted(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions::from(&descriptor),
            || {
                let executor = match config.algorithm {
                    crate::WatershedPrepAlgorithm::ExactL2FelzenszwalbHuttenlocherThreshold => {
                        l2_distance_threshold_seeds(
                            args.src,
                            args.dst,
                            config.min_seed_distance,
                            scratch,
                            l2,
                        )?
                    }
                };
                let pixels = pixel_count(descriptor.width, descriptor.height);
                Ok(((), executor.on(distance_run(pixels))))
            },
        )
    }
}

eidos_core::impl_cv_instrumented_op!(WatershedPrep, CvOperationId::MaskWatershedPrep);

const WATERSHED_PREP_PATHS: &[CvPathDeclaration] =
    &CvPathDeclaration::native_for(CvOperationId::MaskWatershedPrep, crate::MASK_FORMATS, 1, 1);
