use super::*;
use crate::ops::baseline::{copy_mask_rows, fill_mask_rows, sparse_apply_mask_rows};
#[derive(Default)]
pub struct InvertMask;

impl InvertMask {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: InvertMaskArgs<'_>) -> EidosResult<()> {
        validate_mask_dst(args.mask)?;
        validate_writable(args.mask.as_frame_mut())?;
        let mut rows = args.mask.as_frame_mut().visible_rows_mut(0)?;
        rows.for_each_row_mut(|_, mut row| {
            let data = row.data();
            for byte in data {
                *byte = 255u8.saturating_sub(*byte);
            }
        });
        Ok(())
    }
}

impl MaskCopy {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: MaskCopyArgs<'_>) -> EidosResult<()> {
        validate_mask_dst(args.src)?;
        validate_mask_dst(args.dst)?;
        validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        copy_mask_rows(args.src, args.dst, args.roi)
    }
}

impl MaskFill {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: MaskFillArgs<'_>) -> EidosResult<()> {
        validate_mask_dst(args.mask)?;
        validate_writable(args.mask.as_frame_mut())?;
        fill_mask_rows(args.mask, args.value, args.roi)
    }
}

impl MaskSparseApply {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: MaskSparseApplyArgs<'_>) -> EidosResult<u32> {
        validate_mask_dst(args.src)?;
        validate_mask_dst(args.dst)?;
        validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        sparse_apply_mask_rows(args.src, args.dst, args.value)
    }
}
