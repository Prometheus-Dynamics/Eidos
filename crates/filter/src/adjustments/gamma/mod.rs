use super::*;

impl GammaCorrection {
    pub fn new(config: GammaConfig) -> Self {
        let mut op = Self {
            config,
            table: [0; 256],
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

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        validate_luma_dst(args.frame)?;
        validate_writable(args.frame.as_frame_mut())?;
        let width = args.frame.as_frame().plane_shape(0)?.width;
        let mut rows = args.frame.as_frame_mut().visible_rows_mut(0)?;
        rows.for_each_row_mut(|_, mut row| {
            for value in row.data().iter_mut().take(width) {
                *value = self.table[*value as usize];
            }
        });
        Ok(())
    }

    fn rebuild_table(&mut self) {
        let gamma = self.config.gamma.max(0.001);
        let inv = 1.0 / gamma;
        for (i, value) in self.table.iter_mut().enumerate() {
            *value = (((i as f32 / 255.0).powf(inv) * 255.0).round()).clamp(0.0, 255.0) as u8;
        }
    }
}
