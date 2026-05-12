use super::*;
use crate::ops::baseline::grayscale_arithmetic_rows;
impl GrayscaleArithmetic {
    pub fn new(config: GrayscaleArithmeticConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> GrayscaleArithmeticConfig {
        self.config
    }

    pub fn apply(&mut self, args: GrayscaleArithmeticArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.lhs, args.rhs)?;
        validate_same_dimensions(args.lhs, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required(args.lhs, args.dst.as_frame())?;
        validate_no_alias_if_required(args.rhs, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let lhs = luma_source(args.lhs, LumaPolicy::PreferNative)?;
        let rhs = luma_source(args.rhs, LumaPolicy::PreferNative)?;
        let lhs_rows = lhs.rows()?;
        let rhs_rows = rhs.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        grayscale_arithmetic_rows(self.config, lhs_rows, rhs_rows, &mut dst_rows)
    }
}
