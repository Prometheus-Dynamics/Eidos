use super::*;
use crate::blur::baseline::local_filter_rows;
impl LocalFilter {
    pub fn new(config: LocalFilterConfig) -> Self {
        Self {
            config,
            window: Vec::new(),
        }
    }

    pub fn config(&self) -> LocalFilterConfig {
        self.config
    }

    pub fn scratch_capacity_pixels(&self) -> usize {
        self.window.capacity()
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if src_rows.len() != dst_rows.len() || src_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "local filter source luma shape and destination luma shape differ",
            });
        }
        local_filter_rows(self.config, src_rows, &mut dst_rows, &mut self.window)
    }
}
