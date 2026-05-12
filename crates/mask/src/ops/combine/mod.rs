use super::*;
use crate::ops::baseline::combine_rows;
impl MaskCombine {
    pub fn new(op: MaskCombineOp) -> Self {
        Self { op }
    }

    pub fn op(&self) -> MaskCombineOp {
        self.op
    }

    pub fn apply(&mut self, args: MaskCombineArgs<'_>) -> EidosResult<()> {
        validate_mask_dst(args.lhs)?;
        validate_mask_dst(args.rhs)?;
        validate_mask_dst(args.dst)?;
        validate_same_dimensions(args.lhs.as_frame(), args.rhs.as_frame())?;
        validate_same_dimensions(args.lhs.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.lhs.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.rhs.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let lhs_rows = args.lhs.as_frame().visible_rows(0)?;
        let rhs_rows = args.rhs.as_frame().visible_rows(0)?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        combine_rows(self.op, lhs_rows, rhs_rows, &mut dst_rows)
    }
}
