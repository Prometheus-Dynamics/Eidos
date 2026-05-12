use super::*;
use crate::filters::downscale_kernel::downscale_mask_rows;

impl MaskDownscale {
    pub fn new(config: MaskDownscaleConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> MaskDownscaleConfig {
        self.config
    }

    pub fn apply(&mut self, args: MaskDownscaleArgs<'_>) -> EidosResult<()> {
        validate_mask_dst(args.src)?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        let factor = self.config.factor.max(1) as usize;
        let src_rows = args.src.as_frame().visible_rows(0)?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        let expected_w = (src_rows.row_bytes() / factor).max(1);
        let expected_h = (src_rows.len() / factor).max(1);
        if dst_rows.row_bytes() != expected_w || dst_rows.len() != expected_h {
            return Err(EidosError::IncompatibleFrames {
                reason: "downscale destination dimensions do not match source/factor",
            });
        }
        downscale_mask_rows(src_rows, &mut dst_rows, factor)
    }
}
