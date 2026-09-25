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
            let dst = &mut dst_row.data()[..dst_width];
            let source = |index: usize| {
                mask_rows[index]
                    .row(y)
                    .map(|row| &row.data()[..dst_width])
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "merge-mask row is outside mask data",
                    })
            };
            // One vectorizable pass writes the first pair; any further masks
            // are ORed in place.
            let merged = (|| -> EidosResult<()> {
                match mask_rows.len() {
                    0 => dst.fill(0),
                    1 => dst.copy_from_slice(source(0)?),
                    count => {
                        let (first, second) = (source(0)?, source(1)?);
                        for ((value, &a), &b) in dst.iter_mut().zip(first).zip(second) {
                            *value = a | b;
                        }
                        for index in 2..count {
                            for (value, &mask) in dst.iter_mut().zip(source(index)?) {
                                *value |= mask;
                            }
                        }
                    }
                }
                Ok(())
            })();
            if let Err(err) = merged {
                result = Err(err);
            }
        });
        result
    }
}
