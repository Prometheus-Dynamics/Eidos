use super::*;
use crate::difference::baseline::validate_heatmap_r8;
impl HeatMapFade {
    pub fn new(config: HeatMapFadeConfig) -> Self {
        Self { config }
    }

    pub fn apply(&mut self, args: HeatMapFadeArgs<'_>) -> EidosResult<()> {
        validate_heatmap_r8(args.heatmap)?;
        validate_writable(args.heatmap.as_frame_mut())?;
        let mut rows = args.heatmap.as_frame_mut().visible_rows_mut(0)?;
        rows.for_each_row_mut(|_, mut row| {
            for value in row.data() {
                *value = value.saturating_sub(self.config.decay);
            }
        });
        Ok(())
    }
}
