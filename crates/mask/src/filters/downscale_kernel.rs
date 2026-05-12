use super::*;

pub(super) fn downscale_mask_rows(
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    factor: usize,
) -> EidosResult<()> {
    if factor == 2 {
        return downscale_mask_rows_2x2(src, dst);
    }
    let mut result = Ok(());
    let dst_width = dst.row_bytes();
    dst.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        for dx in 0..dst_width {
            let sx0 = dx * factor;
            let sy0 = dy * factor;
            let mut sum = 0u32;
            let mut count = 0u32;
            for sy in sy0..(sy0 + factor).min(src.len()) {
                let Some(src_row) = src.row(sy) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "downscale source row is outside mask data",
                    });
                    return;
                };
                for sx in sx0..(sx0 + factor).min(src.row_bytes()) {
                    sum += src_row.data()[sx] as u32;
                    count += 1;
                }
            }
            dst_row.data()[dx] = if count == 0 { 0 } else { (sum / count) as u8 };
        }
    });
    result
}

fn downscale_mask_rows_2x2(
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    let src_width = src.row_bytes();
    let src_height = src.len();
    let dst_width = dst.row_bytes();
    let dst_height = dst.len();
    let full_blocks =
        dst_width.saturating_mul(2) <= src_width && dst_height.saturating_mul(2) <= src_height;
    dst.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        let sy = dy * 2;
        let Some(row0) = src.row(sy) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "downscale source row is outside mask data",
            });
            return;
        };
        let Some(row1) = src.row(sy + 1) else {
            if full_blocks || sy + 1 < src_height {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "downscale source row is outside mask data",
                });
                return;
            }
            let row0 = row0.data();
            for dx in 0..dst_width {
                let sx = dx * 2;
                let mut sum = u32::from(row0[sx]);
                let mut count = 1u32;
                if sx + 1 < src_width {
                    sum += u32::from(row0[sx + 1]);
                    count += 1;
                }
                dst_row.data()[dx] = (sum / count) as u8;
            }
            return;
        };
        let row0 = row0.data();
        let row1 = row1.data();
        let dst = dst_row.data();
        if full_blocks {
            for ((top, bottom), out) in row0
                .chunks_exact(2)
                .zip(row1.chunks_exact(2))
                .zip(dst.iter_mut())
                .take(dst_width)
            {
                let sum = u16::from(top[0])
                    + u16::from(top[1])
                    + u16::from(bottom[0])
                    + u16::from(bottom[1]);
                *out = (sum >> 2) as u8;
            }
            return;
        }
        for dx in 0..dst_width {
            let sx = dx * 2;
            let mut sum = u32::from(row0[sx]);
            let mut count = 1u32;
            if sx + 1 < src_width {
                sum += u32::from(row0[sx + 1]);
                count += 1;
            }
            sum += u32::from(row1[sx]);
            count += 1;
            if sx + 1 < src_width {
                sum += u32::from(row1[sx + 1]);
                count += 1;
            }
            dst[dx] = (sum / count) as u8;
        }
    });
    result
}
