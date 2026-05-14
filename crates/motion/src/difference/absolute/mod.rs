use super::*;
use crate::difference::baseline::validate_heatmap_r8;
use crate::difference::baseline::{write_abs_diff_roi_rows, write_abs_diff_rows};
impl AbsoluteDifference {
    pub fn new(luma_policy: eidos_frame::LumaPolicy) -> Self {
        Self { luma_policy }
    }

    pub fn apply(&mut self, args: AbsoluteDifferenceArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.prev, args.current)?;
        validate_same_dimensions(args.prev, args.dst.as_frame())?;
        validate_heatmap_r8(args.dst)?;
        validate_writable(args.dst.as_frame_mut())?;
        let prev = luma_source(args.prev, self.luma_policy)?;
        let current = luma_source(args.current, self.luma_policy)?;
        let prev_rows = prev.rows()?;
        let current_rows = current.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        write_abs_diff_rows(prev_rows, current_rows, &mut dst_rows)
    }

    pub fn apply_roi(&mut self, args: AbsoluteDifferenceRoiArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.prev, args.current)?;
        validate_same_dimensions(args.prev, args.dst.as_frame())?;
        validate_heatmap_r8(args.dst)?;
        validate_writable(args.dst.as_frame_mut())?;
        let prev = luma_source(args.prev, self.luma_policy)?;
        let current = luma_source(args.current, self.luma_policy)?;
        let prev_rows = prev.rows()?;
        let current_rows = current.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        write_abs_diff_roi_rows(prev_rows, current_rows, &mut dst_rows, args.roi)
    }
}
