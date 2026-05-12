use super::*;
impl MergeMasks {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: MergeMasksArgs<'_>) -> EidosResult<()> {
        validate_mask_dst(args.dst)?;
        validate_writable(args.dst.as_frame_mut())?;
        for mask in args.masks {
            validate_mask_dst(mask)?;
            validate_same_dimensions(mask.as_frame(), args.dst.as_frame())?;
        }
        let dst_width = args.dst.as_frame().plane_shape(0)?.width;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        let mask_rows: Vec<_> = args
            .masks
            .iter()
            .map(|mask| mask.as_frame().visible_rows(0))
            .collect::<Result<_, _>>()?;
        let mut result = Ok(());
        dst_rows.for_each_row_mut(|y, mut dst_row| {
            if result.is_err() {
                return;
            }
            for x in 0..dst_width {
                let mut value = 0u8;
                for rows in &mask_rows {
                    let Some(row) = rows.row(y) else {
                        result = Err(EidosError::InvalidFrameDescriptor {
                            reason: "merge-mask row is outside mask data",
                        });
                        return;
                    };
                    value |= row.data()[x];
                }
                dst_row.data()[x] = value;
            }
        });
        result
    }
}
