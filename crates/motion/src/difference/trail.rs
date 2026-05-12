use super::*;
use crate::difference::baseline::validate_heatmap_r8;
impl MotionTrail {
    pub fn new(config: MotionTrailConfig) -> Self {
        Self { config }
    }

    pub fn apply(&mut self, args: MotionTrailArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.mask.as_frame(), args.heatmap.as_frame())?;
        validate_motion_dst(args.mask)?;
        validate_heatmap_r8(args.heatmap)?;
        validate_writable(args.heatmap.as_frame_mut())?;
        let mask_rows = args.mask.as_frame().visible_rows(0)?;
        let mut heat_rows = args.heatmap.as_frame_mut().visible_rows_mut(0)?;
        let mut result = Ok(());
        heat_rows.for_each_row_mut(|y, mut heat_row| {
            if result.is_err() {
                return;
            }
            let Some(mask_row) = mask_rows.row(y) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "motion trail mask row is outside data",
                });
                return;
            };
            for (x, value) in heat_row
                .data()
                .iter_mut()
                .enumerate()
                .take(mask_rows.row_bytes())
            {
                if mask_row.data()[x] != 0 {
                    *value = value.saturating_add(self.config.active_increment);
                } else {
                    *value = value.saturating_sub(self.config.inactive_decay);
                }
            }
        });
        result
    }
}
