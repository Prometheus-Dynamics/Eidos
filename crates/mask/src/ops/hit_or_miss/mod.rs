use super::*;
use crate::ops::baseline::{hit_or_miss_offsets, hit_or_miss_rows};
impl HitOrMissKernel {
    pub fn new(
        width: usize,
        height: usize,
        anchor_x: usize,
        anchor_y: usize,
        values: Vec<HitOrMissValue>,
    ) -> Self {
        Self {
            width,
            height,
            anchor_x,
            anchor_y,
            values,
        }
    }
}

impl HitOrMiss {
    pub fn new(kernel: HitOrMissKernel) -> Self {
        let offsets = hit_or_miss_offsets(&kernel);
        Self { kernel, offsets }
    }

    pub fn kernel(&self) -> &HitOrMissKernel {
        &self.kernel
    }

    pub fn apply(&mut self, args: HitOrMissArgs<'_>) -> EidosResult<()> {
        validate_mask_dst(args.src)?;
        validate_mask_dst(args.dst)?;
        validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        hit_or_miss_rows(args.src, args.dst, &self.kernel, &self.offsets)
    }
}
