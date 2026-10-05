use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl GammaCorrection {
    pub fn new(config: GammaConfig) -> Self {
        let mut op = Self {
            config,
            table: [0; 256],
            metrics: CvMetricsState::new(CvOperationId::FilterGammaCorrection),
        };
        op.rebuild_table();
        op
    }

    pub fn config(&self) -> GammaConfig {
        self.config
    }

    pub fn set_config(&mut self, config: GammaConfig) {
        if self.config != config {
            self.config = config;
            self.rebuild_table();
        }
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        0
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        core::mem::size_of_val(&self.table)
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let retained_bytes = self.retained_capacity_bytes();
        run_luma_lut_operation(&mut self.metrics, args.frame, &self.table, retained_bytes)
    }

    fn rebuild_table(&mut self) {
        let gamma = self.config.gamma.max(0.001);
        let inv = 1.0 / gamma;
        for (i, value) in self.table.iter_mut().enumerate() {
            *value = (((i as f32 / 255.0).powf(inv) * 255.0).round()).clamp(0.0, 255.0) as u8;
        }
    }
}

const GAMMA_CORRECTION_PATHS: [CvPathDeclaration; 2] =
    in_place_luma_paths(CvOperationId::FilterGammaCorrection, 1, false);

eidos_core::impl_cv_instrumented_op!(
    GammaCorrection,
    CvOperationId::FilterGammaCorrection,
    paths = &GAMMA_CORRECTION_PATHS
);
