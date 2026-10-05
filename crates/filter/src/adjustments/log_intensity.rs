use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl LogIntensityCorrection {
    pub fn new(config: LogIntensityConfig) -> Self {
        let mut op = Self {
            config,
            table: [0; 256],
            metrics: CvMetricsState::new(CvOperationId::FilterLogIntensityCorrection),
        };
        op.rebuild_table();
        op
    }

    pub fn config(&self) -> LogIntensityConfig {
        self.config
    }

    pub fn set_config(&mut self, config: LogIntensityConfig) {
        if self.config != config {
            self.config = config;
            self.rebuild_table();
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

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let retained_bytes = self.retained_capacity_bytes();
        run_luma_lut_operation(&mut self.metrics, args.frame, &self.table, retained_bytes)
    }

    fn rebuild_table(&mut self) {
        let gain = self.config.gain.max(0.001);
        let denominator = gain.ln_1p();
        for (i, value) in self.table.iter_mut().enumerate() {
            let normalized = i as f32 / 255.0;
            let mapped = (gain.mul_add(normalized, 1.0).ln() / denominator) * 255.0;
            *value = mapped.round().clamp(0.0, 255.0) as u8;
        }
        self.table[0] = 0;
        self.table[255] = 255;
    }
}

const LOG_INTENSITY_CORRECTION_PATHS: [CvPathDeclaration; 2] =
    in_place_luma_paths(CvOperationId::FilterLogIntensityCorrection, 1, false);

eidos_core::impl_cv_instrumented_op!(
    LogIntensityCorrection,
    CvOperationId::FilterLogIntensityCorrection,
    paths = &LOG_INTENSITY_CORRECTION_PATHS
);
