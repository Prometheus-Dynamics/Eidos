use super::*;
use crate::blur::baseline::speckle_rows;
impl SpeckleDenoise {
    pub fn new(config: SpeckleDenoiseConfig) -> Self {
        Self {
            config,
            window: Vec::new(),
        }
    }

    pub fn config(&self) -> SpeckleDenoiseConfig {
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
                reason: "speckle denoise source luma shape and destination luma shape differ",
            });
        }
        speckle_rows(self.config, src_rows, &mut dst_rows, &mut self.window)
    }
}
