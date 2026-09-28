use super::*;
use eidos_frame::row_execution::{
    self, RowExecutionPolicy, RowExecutionReport, RowExecutionWorkHint,
};

/// Downscales `src` into `dst` on the row executor and returns its report;
/// the rows note their backend. The destination is `factor^2` times smaller
/// than what the rows read, so Rayon is chosen from the source's size.
pub(super) fn downscale_mask_rows(
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    factor: usize,
) -> EidosResult<RowExecutionReport> {
    let src_width = src.row_bytes();
    let src_height = src.len();
    let policy = if row_execution::auto_prefers_rayon_with_hint(
        src_height,
        src_width.saturating_mul(src_height),
        RowExecutionWorkHint::BandwidthBound,
    ) {
        RowExecutionPolicy::Rayon
    } else {
        RowExecutionPolicy::Serial
    };
    let dst_shape = dst.plane_shape(0)?;
    let (dst_width, dst_height) = (dst_shape.row_bytes, dst_shape.height);
    let full_blocks =
        dst_width.saturating_mul(2) <= src_width && dst_height.saturating_mul(2) <= src_height;
    let row = |y: usize| {
        src.row(y)
            .map(|row| row.data())
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "downscale source row is outside mask data",
            })
    };
    row_execution::for_each_visible_row_mut_with_policy(dst, 0, policy, |dy, dst| {
        let dst = &mut dst[..dst_width];
        if factor != 2 {
            for (dx, dst_pixel) in dst.iter_mut().enumerate() {
                let (sx0, sy0) = (dx * factor, dy * factor);
                let mut sum = 0u32;
                let mut count = 0u32;
                for sy in sy0..(sy0 + factor).min(src_height) {
                    let src_row = row(sy)?;
                    for sx in sx0..(sx0 + factor).min(src_width) {
                        sum += u32::from(src_row[sx]);
                        count += 1;
                    }
                }
                *dst_pixel = sum.checked_div(count).unwrap_or(0) as u8;
            }
            eidos_frame::backend_tally::note(CvBackendKind::Scalar, dst_width);
            return Ok(());
        }
        let sy = dy * 2;
        let row0 = row(sy)?;
        if sy + 1 >= src_height {
            if full_blocks {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "downscale source row is outside mask data",
                });
            }
            for (dx, dst_pixel) in dst.iter_mut().enumerate() {
                let sx = dx * 2;
                let mut sum = u32::from(row0[sx]);
                let mut count = 1u32;
                if sx + 1 < src_width {
                    sum += u32::from(row0[sx + 1]);
                    count += 1;
                }
                *dst_pixel = (sum / count) as u8;
            }
            eidos_frame::backend_tally::note(CvBackendKind::Scalar, dst_width);
            return Ok(());
        }
        let row1 = row(sy + 1)?;
        if full_blocks {
            let backend = eidos_frame::downscale_2x2_u8_row_with_backend(row0, row1, dst);
            eidos_frame::backend_tally::note(backend, dst_width);
            return Ok(());
        }
        for (dx, dst_pixel) in dst.iter_mut().enumerate() {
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
            *dst_pixel = (sum / count) as u8;
        }
        eidos_frame::backend_tally::note(CvBackendKind::Scalar, dst_width);
        Ok(())
    })
}
