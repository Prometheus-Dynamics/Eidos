use super::*;
pub(crate) use crate::types::ResizeLinearIndex;
#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn resize_roi_nearest(
    src_rows: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    roi: crate::RectI,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let roi_w = roi.width as usize;
    let roi_h = roi.height as usize;
    crate::helpers::for_each_work_row(dst, crate::helpers::RowWork::Kernel, |dy, dst_row| {
        let sy = roi.y as usize + dy.saturating_mul(roi_h) / dst_height;
        let src_row = src_rows.row(sy).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "ROI resize source row is outside frame data",
        })?;
        for dx in 0..dst_width {
            let sx = roi.x as usize + dx.saturating_mul(roi_w) / dst_width;
            copy_pixel(src_row.data(), dst_row, sx, dx, bpp, "resize")?;
        }
        Ok(())
    })
}

pub(crate) fn resize_roi_linear(
    src_rows: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    roi: crate::RectI,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let roi_w = roi.width as usize;
    let roi_h = roi.height as usize;
    crate::helpers::for_each_work_row(dst, crate::helpers::RowWork::Kernel, |dy, dst_row| {
        let fy = ((dy as f32 + 0.5) * roi_h as f32 / dst_height as f32 - 0.5)
            .clamp(0.0, (roi_h - 1) as f32);
        let y0 = roi.y as usize + fy.floor() as usize;
        let y1 = (y0 + 1).min(roi.bottom() as usize - 1);
        let wy = fy - fy.floor();
        let row0 = src_rows.row(y0).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "linear ROI resize source row is outside frame data",
        })?;
        let row1 = src_rows.row(y1).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "linear ROI resize source row is outside frame data",
        })?;
        for dx in 0..dst_width {
            let fx = ((dx as f32 + 0.5) * roi_w as f32 / dst_width as f32 - 0.5)
                .clamp(0.0, (roi_w - 1) as f32);
            let x0 = roi.x as usize + fx.floor() as usize;
            let x1 = (x0 + 1).min(roi.right() as usize - 1);
            let wx = fx - fx.floor();
            for channel in 0..bpp {
                let p00 = row0.data()[x0 * bpp + channel] as f32;
                let p10 = row0.data()[x1 * bpp + channel] as f32;
                let p01 = row1.data()[x0 * bpp + channel] as f32;
                let p11 = row1.data()[x1 * bpp + channel] as f32;
                let top = p00 + (p10 - p00) * wx;
                let bottom = p01 + (p11 - p01) * wx;
                dst_row[dx * bpp + channel] =
                    (top + (bottom - top) * wy).round().clamp(0.0, 255.0) as u8;
            }
        }
        Ok(())
    })
}
pub(crate) fn resize_linear(
    src_rows: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    x_indices: &[ResizeLinearIndex],
    y_indices: &[ResizeLinearIndex],
    bpp: usize,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    crate::helpers::for_each_work_row(dst, crate::helpers::RowWork::Kernel, |dy, dst_row| {
        let y = y_indices[dy];
        let row0 = src_rows
            .row(y.first_index())
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "linear resize source row is outside frame data",
            })?;
        let row1 = src_rows
            .row(y.second_index())
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "linear resize source row is outside frame data",
            })?;
        match bpp {
            1 => resize_linear_row_u8(row0.data(), row1.data(), dst_row, x_indices, y.weight),
            3 => resize_linear_row::<3>(row0.data(), row1.data(), dst_row, x_indices, y.weight),
            4 => resize_linear_row::<4>(row0.data(), row1.data(), dst_row, x_indices, y.weight),
            _ => resize_linear_row_dynamic(
                row0.data(),
                row1.data(),
                dst_row,
                x_indices,
                y.weight,
                bpp,
            ),
        }
        Ok(())
    })
}

#[inline]
fn resize_linear_row_u8(
    row0: &[u8],
    row1: &[u8],
    dst_row: &mut [u8],
    x_indices: &[ResizeLinearIndex],
    wy: u32,
) {
    for (output, x) in dst_row.iter_mut().zip(x_indices.iter().copied()) {
        *output = bilinear_u8_wide(
            row0[x.first_index()],
            row0[x.second_index()],
            row1[x.first_index()],
            row1[x.second_index()],
            x.weight,
            wy,
        );
    }
}

#[inline]
fn resize_linear_row<const BPP: usize>(
    row0: &[u8],
    row1: &[u8],
    dst_row: &mut [u8],
    x_indices: &[ResizeLinearIndex],
    wy: u32,
) {
    for (dst_pixel, x) in dst_row.chunks_exact_mut(BPP).zip(x_indices.iter().copied()) {
        let first = x.first_index() * BPP;
        let second = x.second_index() * BPP;
        let row0_first = &row0[first..first + BPP];
        let row0_second = &row0[second..second + BPP];
        let row1_first = &row1[first..first + BPP];
        let row1_second = &row1[second..second + BPP];
        for channel in 0..BPP {
            dst_pixel[channel] = bilinear_u8(
                row0_first[channel],
                row0_second[channel],
                row1_first[channel],
                row1_second[channel],
                x.weight,
                wy,
            );
        }
    }
}

#[inline]
fn resize_linear_row_dynamic(
    row0: &[u8],
    row1: &[u8],
    dst_row: &mut [u8],
    x_indices: &[ResizeLinearIndex],
    wy: u32,
    bpp: usize,
) {
    for (dst_pixel, x) in dst_row.chunks_exact_mut(bpp).zip(x_indices.iter().copied()) {
        let first = x.first_index() * bpp;
        let second = x.second_index() * bpp;
        for channel in 0..bpp {
            dst_pixel[channel] = bilinear_u8(
                row0[first + channel],
                row0[second + channel],
                row1[first + channel],
                row1[second + channel],
                x.weight,
                wy,
            );
        }
    }
}

#[inline(always)]
fn bilinear_u8(p00: u8, p10: u8, p01: u8, p11: u8, wx: u32, wy: u32) -> u8 {
    const ROUND: i64 = 1 << 31;

    let wx = wx as i32;
    let p00 = i32::from(p00);
    let p10 = i32::from(p10);
    let p01 = i32::from(p01);
    let p11 = i32::from(p11);
    let top = (p00 << 16) + (p10 - p00) * wx;
    let bottom = (p01 << 16) + (p11 - p01) * wx;
    let weighted = (i64::from(top) << 16) + i64::from(bottom - top) * i64::from(wy) + ROUND;
    (weighted >> 32) as u8
}

#[inline(always)]
fn bilinear_u8_wide(p00: u8, p10: u8, p01: u8, p11: u8, wx: u32, wy: u32) -> u8 {
    const SCALE: i64 = 1 << 16;
    const ROUND: i64 = 1 << 31;

    let wx = i64::from(wx);
    let wy = i64::from(wy);
    let p00 = i64::from(p00);
    let p10 = i64::from(p10);
    let p01 = i64::from(p01);
    let p11 = i64::from(p11);
    let top = p00 * SCALE + (p10 - p00) * wx;
    let bottom = p01 * SCALE + (p11 - p01) * wx;
    let weighted = top * SCALE + (bottom - top) * wy + ROUND;
    (weighted >> 32) as u8
}

pub(crate) fn build_linear_indices(
    indices: &mut Vec<ResizeLinearIndex>,
    src_len: usize,
    dst_len: usize,
) {
    indices.clear();
    indices.reserve(dst_len);
    for d in 0..dst_len {
        let f = ((d as f64 + 0.5) * src_len as f64 / dst_len as f64 - 0.5)
            .clamp(0.0, (src_len - 1) as f64);
        let first = f.floor() as usize;
        indices.push(ResizeLinearIndex {
            first: first as u32,
            weight: ((f - first as f64) * 65_536.0).round().clamp(0.0, 65_536.0) as u32,
        });
    }
}

pub(crate) fn resize_area_downscale(
    src_rows: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    src_width: usize,
    src_height: usize,
    dst_height: usize,
    dst_width: usize,
    bpp: usize,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    if !src_width.is_multiple_of(dst_width) || !src_height.is_multiple_of(dst_height) {
        return Err(EidosError::IncompatibleFrames {
            reason: "area resize requires integer downscale ratios",
        });
    }
    let scale_x = src_width / dst_width;
    let scale_y = src_height / dst_height;
    let area = (scale_x * scale_y) as u32;
    crate::helpers::for_each_work_row(dst, crate::helpers::RowWork::Kernel, |dy, dst_row| {
        for dx in 0..dst_width {
            let mut sums = [0u32; 4];
            for oy in 0..scale_y {
                let src_row =
                    src_rows
                        .row(dy * scale_y + oy)
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "area resize source row is outside frame data",
                        })?;
                for ox in 0..scale_x {
                    let start = ((dx * scale_x) + ox) * bpp;
                    for (channel, sum) in sums.iter_mut().enumerate().take(bpp) {
                        *sum += src_row.data()[start + channel] as u32;
                    }
                }
            }
            let dst_start = dx * bpp;
            for (channel, sum) in sums.iter().enumerate().take(bpp) {
                dst_row[dst_start + channel] = ((*sum + (area / 2)) / area) as u8;
            }
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::{
        ResizeLinearIndex, bilinear_u8, bilinear_u8_wide, build_linear_indices, resize_linear_row,
    };

    #[test]
    fn compact_linear_indices_preserve_every_semantically_used_neighbor() {
        assert_eq!(core::mem::size_of::<ResizeLinearIndex>(), 8);
        let mut indices = Vec::new();
        for src_len in 1usize..=97 {
            for dst_len in 1usize..=101 {
                build_linear_indices(&mut indices, src_len, dst_len);
                assert_eq!(indices.len(), dst_len);
                for (destination, index) in indices.iter().copied().enumerate() {
                    let f = ((destination as f64 + 0.5) * src_len as f64 / dst_len as f64 - 0.5)
                        .clamp(0.0, (src_len - 1) as f64);
                    let old_first = f.floor() as usize;
                    let old_second = (old_first + 1).min(src_len - 1);
                    assert_eq!(index.first_index(), old_first);
                    assert!(index.second_index() < src_len);
                    if index.weight != 0 {
                        assert_eq!(index.second_index(), old_second);
                    }
                }
            }
        }
    }

    fn bilinear_u8_reference(p00: u8, p10: u8, p01: u8, p11: u8, wx: u32, wy: u32) -> u8 {
        const SCALE: u64 = 1 << 16;
        const ROUND: u64 = 1 << 31;

        let wx = u64::from(wx);
        let wy = u64::from(wy);
        let top = u64::from(p00) * (SCALE - wx) + u64::from(p10) * wx;
        let bottom = u64::from(p01) * (SCALE - wx) + u64::from(p11) * wx;
        ((top * (SCALE - wy) + bottom * wy + ROUND) >> 32) as u8
    }

    #[test]
    fn three_multiply_bilinear_matches_the_eight_multiply_expression() {
        const PIXELS: [u8; 8] = [0, 1, 2, 63, 127, 128, 254, 255];
        const WEIGHTS: [u32; 9] = [0, 1, 12_345, 32_767, 32_768, 32_769, 54_321, 65_535, 65_536];

        for p00 in PIXELS {
            for p10 in PIXELS {
                for p01 in PIXELS {
                    for p11 in PIXELS {
                        for wx in WEIGHTS {
                            for wy in WEIGHTS {
                                assert_eq!(
                                    bilinear_u8(p00, p10, p01, p11, wx, wy),
                                    bilinear_u8_reference(p00, p10, p01, p11, wx, wy),
                                    "pixels=({p00},{p10},{p01},{p11}) weights=({wx},{wy})"
                                );
                                assert_eq!(
                                    bilinear_u8_wide(p00, p10, p01, p11, wx, wy),
                                    bilinear_u8_reference(p00, p10, p01, p11, wx, wy),
                                    "wide pixels=({p00},{p10},{p01},{p11}) weights=({wx},{wy})"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn specialized_linear_rows_match_reference_for_all_supported_pixel_widths() {
        let indices = [
            ResizeLinearIndex {
                first: 0,
                weight: 0,
            },
            ResizeLinearIndex {
                first: 1,
                weight: 12_345,
            },
            ResizeLinearIndex {
                first: 3,
                weight: 32_768,
            },
            ResizeLinearIndex {
                first: 5,
                weight: 65_535,
            },
            ResizeLinearIndex {
                first: 6,
                weight: 65_536,
            },
        ];
        let wy = 43_210;

        for bpp in [1usize, 3, 4] {
            let row0 = (0..8 * bpp)
                .map(|index| (index * 37 + 11) as u8)
                .collect::<Vec<_>>();
            let row1 = (0..8 * bpp)
                .map(|index| (index * 19 + 173) as u8)
                .collect::<Vec<_>>();
            let mut actual = vec![0u8; indices.len() * bpp];
            match bpp {
                1 => resize_linear_row::<1>(&row0, &row1, &mut actual, &indices, wy),
                3 => resize_linear_row::<3>(&row0, &row1, &mut actual, &indices, wy),
                4 => resize_linear_row::<4>(&row0, &row1, &mut actual, &indices, wy),
                _ => unreachable!(),
            }

            let mut expected = vec![0u8; indices.len() * bpp];
            for (output, x) in expected.chunks_exact_mut(bpp).zip(indices) {
                for channel in 0..bpp {
                    output[channel] = bilinear_u8_reference(
                        row0[x.first_index() * bpp + channel],
                        row0[x.second_index() * bpp + channel],
                        row1[x.first_index() * bpp + channel],
                        row1[x.second_index() * bpp + channel],
                        x.weight,
                        wy,
                    );
                }
            }
            assert_eq!(actual, expected, "bytes per pixel {bpp}");
        }
    }
}
