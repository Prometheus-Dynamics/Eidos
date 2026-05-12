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
            let mut out_chunks = dst.chunks_exact_mut(8);
            for ((top, bottom), out) in row0
                .chunks_exact(16)
                .zip(row1.chunks_exact(16))
                .zip(&mut out_chunks)
            {
                let sum0 = u16::from(top[0])
                    + u16::from(top[1])
                    + u16::from(bottom[0])
                    + u16::from(bottom[1]);
                let sum1 = u16::from(top[2])
                    + u16::from(top[3])
                    + u16::from(bottom[2])
                    + u16::from(bottom[3]);
                let sum2 = u16::from(top[4])
                    + u16::from(top[5])
                    + u16::from(bottom[4])
                    + u16::from(bottom[5]);
                let sum3 = u16::from(top[6])
                    + u16::from(top[7])
                    + u16::from(bottom[6])
                    + u16::from(bottom[7]);
                let sum4 = u16::from(top[8])
                    + u16::from(top[9])
                    + u16::from(bottom[8])
                    + u16::from(bottom[9]);
                let sum5 = u16::from(top[10])
                    + u16::from(top[11])
                    + u16::from(bottom[10])
                    + u16::from(bottom[11]);
                let sum6 = u16::from(top[12])
                    + u16::from(top[13])
                    + u16::from(bottom[12])
                    + u16::from(bottom[13]);
                let sum7 = u16::from(top[14])
                    + u16::from(top[15])
                    + u16::from(bottom[14])
                    + u16::from(bottom[15]);
                out[0] = (sum0 >> 2) as u8;
                out[1] = (sum1 >> 2) as u8;
                out[2] = (sum2 >> 2) as u8;
                out[3] = (sum3 >> 2) as u8;
                out[4] = (sum4 >> 2) as u8;
                out[5] = (sum5 >> 2) as u8;
                out[6] = (sum6 >> 2) as u8;
                out[7] = (sum7 >> 2) as u8;
            }
            let processed = dst_width - (dst_width % 8);
            for (index, out) in out_chunks.into_remainder().iter_mut().enumerate() {
                let sx = (processed + index) * 2;
                let sum = u16::from(row0[sx])
                    + u16::from(row0[sx + 1])
                    + u16::from(row1[sx])
                    + u16::from(row1[sx + 1]);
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
