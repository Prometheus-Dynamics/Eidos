#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

use crate::ThresholdPolarity;
use std::arch::aarch64::{
    uint8x16_t, uint16x4_t, uint16x8_t, uint32x4_t, vaddq_u16, vaddq_u32, vandq_u8, vbicq_u8,
    vbslq_u8, vceqq_u8, vcgtq_u8, vcgtq_u16, vcgtq_u32, vcombine_u8, vcombine_u16,
    vdupq_n_u8, vdupq_n_u16, vdupq_n_u32, vget_high_u8, vget_high_u16, vget_low_u8,
    vget_low_u16, vld1q_u8, vld1q_u16, vld1q_u32, vld2q_u8, vmlal_n_u16, vmovl_u8,
    vmovl_u16, vmull_u16, vmulq_u32, vorrq_u8, vqmovn_u16, vqmovn_u32, vshlq_n_u16,
    vst1_u8, vst1q_u8, vst1q_u16, vst1q_u32, vsubq_u16, vsubq_u32,
};

pub(crate) fn add_u8_to_u16_row(data: &[u8], stride: usize, column_sums: &mut [u16]) -> usize {
    if stride == 0 {
        return 0;
    }
    let len = column_sums.len().min(data.len() / stride);
    unsafe {
        match stride {
            1 => add_u8_to_u16_row_stride1_neon(data, column_sums, len),
            2 => add_u8_to_u16_row_stride2_neon(data, column_sums, len),
            _ => 0,
        }
    }
}

pub(crate) fn subtract_u8_from_u16_row(
    data: &[u8],
    stride: usize,
    column_sums: &mut [u16],
) -> usize {
    if stride == 0 {
        return 0;
    }
    let len = column_sums.len().min(data.len() / stride);
    unsafe {
        match stride {
            1 => subtract_u8_from_u16_row_stride1_neon(data, column_sums, len),
            2 => subtract_u8_from_u16_row_stride2_neon(data, column_sums, len),
            _ => 0,
        }
    }
}

pub(crate) fn add_sub_u8_rows_to_u16_row(
    add_data: &[u8],
    sub_data: &[u8],
    stride: usize,
    column_sums: &mut [u16],
) -> usize {
    if stride == 0 {
        return 0;
    }
    let len = column_sums
        .len()
        .min(add_data.len() / stride)
        .min(sub_data.len() / stride);
    unsafe {
        match stride {
            1 => add_sub_u8_rows_to_u16_row_stride1_neon(add_data, sub_data, column_sums, len),
            2 => add_sub_u8_rows_to_u16_row_stride2_neon(add_data, sub_data, column_sums, len),
            _ => 0,
        }
    }
}

pub(crate) fn gaussian_radius3_vertical_u16(
    rows: [&[u8]; 7],
    column_sums: &mut [u16],
    width: usize,
) -> usize {
    let len = rows
        .iter()
        .fold(width.min(column_sums.len()), |len, row| len.min(row.len()));
    unsafe { gaussian_radius3_vertical_u16_neon(rows, column_sums, len) }
}

pub(crate) fn add_local_stats_radius3_row(
    data: &[u8],
    stride: usize,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    width: usize,
) -> usize {
    if stride == 0 {
        return 0;
    }
    let len = width
        .min(column_sums.len())
        .min(column_squared_sums.len())
        .min(data.len() / stride);
    unsafe {
        match stride {
            1 => add_local_stats_radius3_row_stride1_neon(
                data,
                column_sums,
                column_squared_sums,
                len,
            ),
            2 => add_local_stats_radius3_row_stride2_neon(
                data,
                column_sums,
                column_squared_sums,
                len,
            ),
            _ => 0,
        }
    }
}

pub(crate) fn subtract_local_stats_radius3_row(
    data: &[u8],
    stride: usize,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    width: usize,
) -> usize {
    if stride == 0 {
        return 0;
    }
    let len = width
        .min(column_sums.len())
        .min(column_squared_sums.len())
        .min(data.len() / stride);
    unsafe {
        match stride {
            1 => subtract_local_stats_radius3_row_stride1_neon(
                data,
                column_sums,
                column_squared_sums,
                len,
            ),
            2 => subtract_local_stats_radius3_row_stride2_neon(
                data,
                column_sums,
                column_squared_sums,
                len,
            ),
            _ => 0,
        }
    }
}

#[allow(dead_code)]
pub(crate) fn adaptive_mean_radius3_offset5_threshold_row_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
) -> usize {
    adaptive_mean_radius3_offset_threshold_row_u16(
        src_data,
        src_stride,
        column_sums,
        dst_data,
        width,
        5,
        ThresholdPolarity::Binary,
    )
}

pub(crate) fn adaptive_mean_radius3_offset_threshold_row_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
) -> usize {
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return 3;
    };
    let len = width
        .min(dst_data.len())
        .min(column_sums.len())
        .min(if src_stride == 0 {
            0
        } else {
            src_data.len() / src_stride
        });
    unsafe {
        match src_stride {
            1 => adaptive_mean_radius3_offset5_threshold_row_u16_stride1_neon(
                src_data,
                column_sums,
                dst_data,
                len,
                offset,
                polarity,
            ),
            2 => adaptive_mean_radius3_offset5_threshold_row_u16_stride2_neon(
                src_data,
                column_sums,
                dst_data,
                len,
                offset,
                polarity,
            ),
            _ => 3,
        }
    }
}

pub(crate) fn adaptive_gaussian_radius3_offset5_threshold_row_u16(
    src_data: &[u8],
    src_stride: usize,
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    row3: &[u16],
    row4: &[u16],
    row5: &[u16],
    row6: &[u16],
    dst_data: &mut [u8],
    width: usize,
) -> usize {
    if src_stride != 1 {
        return 3;
    }
    let len = width
        .min(src_data.len())
        .min(row0.len())
        .min(row1.len())
        .min(row2.len())
        .min(row3.len())
        .min(row4.len())
        .min(row5.len())
        .min(row6.len())
        .min(dst_data.len());
    unsafe {
        adaptive_gaussian_radius3_offset5_threshold_row_u16_neon(
            src_data, row0, row1, row2, row3, row4, row5, row6, dst_data, len,
        )
    }
}

pub(crate) fn classify_hysteresis_native_row(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
) -> usize {
    let len = data.len().min(state.len());
    unsafe { classify_hysteresis_native_row_neon(data, low, high, state, len) }
}

pub(crate) fn classify_hysteresis_strided2_row(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
) -> usize {
    let len = state.len().min(data.len() / 2);
    unsafe { classify_hysteresis_strided2_row_neon(data, low, high, state, len) }
}

pub(crate) fn finalize_hysteresis_state_row(state: &mut [u8]) -> usize {
    unsafe { finalize_hysteresis_state_row_neon(state) }
}

unsafe fn add_u8_to_u16_row_stride1_neon(
    data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let values = vld1q_u8(data.as_ptr().add(x));
        add_u8x16_to_u16(values, column_sums, x);
        x += 16;
    }
    x
}

unsafe fn add_u8_to_u16_row_stride2_neon(
    data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let values = vld2q_u8(data.as_ptr().add(x * 2)).0;
        add_u8x16_to_u16(values, column_sums, x);
        x += 16;
    }
    x
}

unsafe fn subtract_u8_from_u16_row_stride1_neon(
    data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let values = vld1q_u8(data.as_ptr().add(x));
        subtract_u8x16_from_u16(values, column_sums, x);
        x += 16;
    }
    x
}

unsafe fn subtract_u8_from_u16_row_stride2_neon(
    data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let values = vld2q_u8(data.as_ptr().add(x * 2)).0;
        subtract_u8x16_from_u16(values, column_sums, x);
        x += 16;
    }
    x
}

unsafe fn add_sub_u8_rows_to_u16_row_stride1_neon(
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let add = vld1q_u8(add_data.as_ptr().add(x));
        let sub = vld1q_u8(sub_data.as_ptr().add(x));
        add_sub_u8x16_to_u16(add, sub, column_sums, x);
        x += 16;
    }
    x
}

unsafe fn add_sub_u8_rows_to_u16_row_stride2_neon(
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let add = vld2q_u8(add_data.as_ptr().add(x * 2)).0;
        let sub = vld2q_u8(sub_data.as_ptr().add(x * 2)).0;
        add_sub_u8x16_to_u16(add, sub, column_sums, x);
        x += 16;
    }
    x
}

unsafe fn gaussian_radius3_vertical_u16_neon(
    rows: [&[u8]; 7],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let r0 = vld1q_u8(rows[0].as_ptr().add(x));
        let r1 = vld1q_u8(rows[1].as_ptr().add(x));
        let r2 = vld1q_u8(rows[2].as_ptr().add(x));
        let r3 = vld1q_u8(rows[3].as_ptr().add(x));
        let r4 = vld1q_u8(rows[4].as_ptr().add(x));
        let r5 = vld1q_u8(rows[5].as_ptr().add(x));
        let r6 = vld1q_u8(rows[6].as_ptr().add(x));
        vst1q_u16(
            column_sums.as_mut_ptr().add(x),
            gaussian_radius3_vertical_half_u16(
                vmovl_u8(vget_low_u8(r0)),
                vmovl_u8(vget_low_u8(r1)),
                vmovl_u8(vget_low_u8(r2)),
                vmovl_u8(vget_low_u8(r3)),
                vmovl_u8(vget_low_u8(r4)),
                vmovl_u8(vget_low_u8(r5)),
                vmovl_u8(vget_low_u8(r6)),
            ),
        );
        vst1q_u16(
            column_sums.as_mut_ptr().add(x + 8),
            gaussian_radius3_vertical_half_u16(
                vmovl_u8(vget_high_u8(r0)),
                vmovl_u8(vget_high_u8(r1)),
                vmovl_u8(vget_high_u8(r2)),
                vmovl_u8(vget_high_u8(r3)),
                vmovl_u8(vget_high_u8(r4)),
                vmovl_u8(vget_high_u8(r5)),
                vmovl_u8(vget_high_u8(r6)),
            ),
        );
        x += 16;
    }
    x
}

unsafe fn add_local_stats_radius3_row_stride1_neon(
    data: &[u8],
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    len: usize,
) -> usize {
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        add_local_stats_u8x16(
            vld1q_u8(data.as_ptr().add(x)),
            column_sums,
            column_squared_sums,
            x,
        );
        x += 16;
    }
    x
}

unsafe fn add_local_stats_radius3_row_stride2_neon(
    data: &[u8],
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    len: usize,
) -> usize {
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        add_local_stats_u8x16(
            vld2q_u8(data.as_ptr().add(x * 2)).0,
            column_sums,
            column_squared_sums,
            x,
        );
        x += 16;
    }
    x
}

unsafe fn subtract_local_stats_radius3_row_stride1_neon(
    data: &[u8],
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    len: usize,
) -> usize {
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        subtract_local_stats_u8x16(
            vld1q_u8(data.as_ptr().add(x)),
            column_sums,
            column_squared_sums,
            x,
        );
        x += 16;
    }
    x
}

unsafe fn subtract_local_stats_radius3_row_stride2_neon(
    data: &[u8],
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    len: usize,
) -> usize {
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        subtract_local_stats_u8x16(
            vld2q_u8(data.as_ptr().add(x * 2)).0,
            column_sums,
            column_squared_sums,
            x,
        );
        x += 16;
    }
    x
}

unsafe fn adaptive_mean_radius3_offset5_threshold_row_u16_stride1_neon(
    src_data: &[u8],
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
) -> usize {
    adaptive_mean_radius3_offset5_threshold_row_u16_core(
        |x| vld1q_u8(src_data.as_ptr().add(x)),
        column_sums,
        dst_data,
        width,
        offset,
        polarity,
    )
}

unsafe fn adaptive_mean_radius3_offset5_threshold_row_u16_stride2_neon(
    src_data: &[u8],
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
) -> usize {
    adaptive_mean_radius3_offset5_threshold_row_u16_core(
        |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
        column_sums,
        dst_data,
        width,
        offset,
        polarity,
    )
}

unsafe fn adaptive_mean_radius3_offset5_threshold_row_u16_core(
    mut load_src: impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = vdupq_n_u16(24);
    let offset_term = vdupq_n_u16(offset.saturating_mul(49));
    let true_value = match polarity {
        ThresholdPolarity::Binary => 0xff,
        ThresholdPolarity::BinaryInv => 0x00,
    };
    let false_value = match polarity {
        ThresholdPolarity::Binary => 0x00,
        ThresholdPolarity::BinaryInv => 0xff,
    };
    let true_value = vdupq_n_u8(true_value);
    let false_value = vdupq_n_u8(false_value);
    let mut x = RADIUS;
    while x + 16 <= interior_end {
        let c0 = vld1q_u16(column_sums.as_ptr().add(x - 3));
        let c1 = vld1q_u16(column_sums.as_ptr().add(x - 2));
        let c2 = vld1q_u16(column_sums.as_ptr().add(x - 1));
        let c3 = vld1q_u16(column_sums.as_ptr().add(x));
        let c4 = vld1q_u16(column_sums.as_ptr().add(x + 1));
        let c5 = vld1q_u16(column_sums.as_ptr().add(x + 2));
        let c6 = vld1q_u16(column_sums.as_ptr().add(x + 3));
        let lo_window = sum7_u16(c0, c1, c2, c3, c4, c5, c6);
        let c0 = vld1q_u16(column_sums.as_ptr().add(x + 5));
        let c1 = vld1q_u16(column_sums.as_ptr().add(x + 6));
        let c2 = vld1q_u16(column_sums.as_ptr().add(x + 7));
        let c3 = vld1q_u16(column_sums.as_ptr().add(x + 8));
        let c4 = vld1q_u16(column_sums.as_ptr().add(x + 9));
        let c5 = vld1q_u16(column_sums.as_ptr().add(x + 10));
        let c6 = vld1q_u16(column_sums.as_ptr().add(x + 11));
        let hi_window = sum7_u16(c0, c1, c2, c3, c4, c5, c6);
        let src = load_src(x);
        let src_lo = vaddq_u16(mul_u16_by_49(vmovl_u8(vget_low_u8(src))), offset_term);
        let src_hi = vaddq_u16(mul_u16_by_49(vmovl_u8(vget_high_u8(src))), offset_term);
        let mask_lo = vcgtq_u16(src_lo, vaddq_u16(lo_window, half_count));
        let mask_hi = vcgtq_u16(src_hi, vaddq_u16(hi_window, half_count));
        let mask = vcombine_u8(vqmovn_u16(mask_lo), vqmovn_u16(mask_hi));
        vst1q_u8(
            dst_data.as_mut_ptr().add(x),
            vbslq_u8(mask, true_value, false_value),
        );
        x += 16;
    }
    x
}

unsafe fn adaptive_gaussian_radius3_offset5_threshold_row_u16_neon(
    src_data: &[u8],
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    row3: &[u16],
    row4: &[u16],
    row5: &[u16],
    row6: &[u16],
    dst_data: &mut [u8],
    width: usize,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = vdupq_n_u32(2048);
    let offset_term = vdupq_n_u32(24_576);
    let full_weight = vdupq_n_u32(4096);
    let mut x = RADIUS;
    while x + 8 <= interior_end {
        let window0 = weighted_radius3_sum_u16x4(row0, row1, row2, row3, row4, row5, row6, x);
        let window1 = weighted_radius3_sum_u16x4(row0, row1, row2, row3, row4, row5, row6, x + 4);
        let src = vld1q_u8(src_data.as_ptr().add(x));
        let src_lo = vmovl_u16(vget_low_u16(vmovl_u8(vget_low_u8(src))));
        let src_hi = vmovl_u16(vget_high_u16(vmovl_u8(vget_low_u8(src))));
        let upper0 = vaddq_u32(vmulq_u32(src_lo, full_weight), offset_term);
        let upper1 = vaddq_u32(vmulq_u32(src_hi, full_weight), offset_term);
        let mask0 = vcgtq_u32(upper0, vaddq_u32(window0, half_count));
        let mask1 = vcgtq_u32(upper1, vaddq_u32(window1, half_count));
        vst1_u8(
            dst_data.as_mut_ptr().add(x),
            vqmovn_u16(vcombine_u16(vqmovn_u32(mask0), vqmovn_u32(mask1))),
        );
        x += 8;
    }
    x
}

unsafe fn classify_hysteresis_native_row_neon(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
    len: usize,
) -> usize {
    let mut x = 0usize;
    let one = vdupq_n_u8(1);
    let two = vdupq_n_u8(2);
    let low_cutoff = vdupq_n_u8(low.wrapping_sub(1));
    let high_cutoff = vdupq_n_u8(high.wrapping_sub(1));
    while x + 16 <= len {
        let values = vld1q_u8(data.as_ptr().add(x));
        let high_mask = if high == 0 {
            vdupq_n_u8(255)
        } else {
            vcgtq_u8(values, high_cutoff)
        };
        let low_mask = if low == 0 {
            vdupq_n_u8(255)
        } else {
            vcgtq_u8(values, low_cutoff)
        };
        let weak = vandq_u8(vbicq_u8(low_mask, high_mask), one);
        let strong = vandq_u8(high_mask, two);
        vst1q_u8(state.as_mut_ptr().add(x), vorrq_u8(weak, strong));
        x += 16;
    }
    x
}

unsafe fn classify_hysteresis_strided2_row_neon(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
    len: usize,
) -> usize {
    let mut x = 0usize;
    let one = vdupq_n_u8(1);
    let two = vdupq_n_u8(2);
    let low_cutoff = vdupq_n_u8(low.wrapping_sub(1));
    let high_cutoff = vdupq_n_u8(high.wrapping_sub(1));
    while x + 16 <= len {
        let values = vld2q_u8(data.as_ptr().add(x * 2)).0;
        let high_mask = if high == 0 {
            vdupq_n_u8(255)
        } else {
            vcgtq_u8(values, high_cutoff)
        };
        let low_mask = if low == 0 {
            vdupq_n_u8(255)
        } else {
            vcgtq_u8(values, low_cutoff)
        };
        let weak = vandq_u8(vbicq_u8(low_mask, high_mask), one);
        let strong = vandq_u8(high_mask, two);
        vst1q_u8(state.as_mut_ptr().add(x), vorrq_u8(weak, strong));
        x += 16;
    }
    x
}

unsafe fn finalize_hysteresis_state_row_neon(state: &mut [u8]) -> usize {
    let strong = vdupq_n_u8(2);
    let mut x = 0usize;
    while x + 16 <= state.len() {
        let values = vld1q_u8(state.as_ptr().add(x));
        vst1q_u8(state.as_mut_ptr().add(x), vceqq_u8(values, strong));
        x += 16;
    }
    x
}

#[inline(always)]
unsafe fn add_u8x16_to_u16(values: uint8x16_t, column_sums: &mut [u16], x: usize) {
    let lo = vmovl_u8(vget_low_u8(values));
    let hi = vmovl_u8(vget_high_u8(values));
    vst1q_u16(
        column_sums.as_mut_ptr().add(x),
        vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x)), lo),
    );
    vst1q_u16(
        column_sums.as_mut_ptr().add(x + 8),
        vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x + 8)), hi),
    );
}

#[inline(always)]
unsafe fn subtract_u8x16_from_u16(values: uint8x16_t, column_sums: &mut [u16], x: usize) {
    let lo = vmovl_u8(vget_low_u8(values));
    let hi = vmovl_u8(vget_high_u8(values));
    vst1q_u16(
        column_sums.as_mut_ptr().add(x),
        vsubq_u16(vld1q_u16(column_sums.as_ptr().add(x)), lo),
    );
    vst1q_u16(
        column_sums.as_mut_ptr().add(x + 8),
        vsubq_u16(vld1q_u16(column_sums.as_ptr().add(x + 8)), hi),
    );
}

#[inline(always)]
unsafe fn add_sub_u8x16_to_u16(
    add_values: uint8x16_t,
    sub_values: uint8x16_t,
    column_sums: &mut [u16],
    x: usize,
) {
    let add_lo = vmovl_u8(vget_low_u8(add_values));
    let add_hi = vmovl_u8(vget_high_u8(add_values));
    let sub_lo = vmovl_u8(vget_low_u8(sub_values));
    let sub_hi = vmovl_u8(vget_high_u8(sub_values));
    vst1q_u16(
        column_sums.as_mut_ptr().add(x),
        vsubq_u16(
            vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x)), add_lo),
            sub_lo,
        ),
    );
    vst1q_u16(
        column_sums.as_mut_ptr().add(x + 8),
        vsubq_u16(
            vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x + 8)), add_hi),
            sub_hi,
        ),
    );
}

#[inline(always)]
unsafe fn add_local_stats_u8x16(
    values: uint8x16_t,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    x: usize,
) {
    let lo = vmovl_u8(vget_low_u8(values));
    let hi = vmovl_u8(vget_high_u8(values));
    add_local_stats_u16x8(lo, column_sums, column_squared_sums, x);
    add_local_stats_u16x8(hi, column_sums, column_squared_sums, x + 8);
}

#[inline(always)]
unsafe fn subtract_local_stats_u8x16(
    values: uint8x16_t,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    x: usize,
) {
    let lo = vmovl_u8(vget_low_u8(values));
    let hi = vmovl_u8(vget_high_u8(values));
    subtract_local_stats_u16x8(lo, column_sums, column_squared_sums, x);
    subtract_local_stats_u16x8(hi, column_sums, column_squared_sums, x + 8);
}

#[inline(always)]
unsafe fn add_local_stats_u16x8(
    values: uint16x8_t,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    x: usize,
) {
    let (sq_lo, sq_hi) = square_u16_to_u32(values);
    vst1q_u16(
        column_sums.as_mut_ptr().add(x),
        vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x)), values),
    );
    vst1q_u32(
        column_squared_sums.as_mut_ptr().add(x),
        vaddq_u32(vld1q_u32(column_squared_sums.as_ptr().add(x)), sq_lo),
    );
    vst1q_u32(
        column_squared_sums.as_mut_ptr().add(x + 4),
        vaddq_u32(vld1q_u32(column_squared_sums.as_ptr().add(x + 4)), sq_hi),
    );
}

#[inline(always)]
unsafe fn subtract_local_stats_u16x8(
    values: uint16x8_t,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    x: usize,
) {
    let (sq_lo, sq_hi) = square_u16_to_u32(values);
    vst1q_u16(
        column_sums.as_mut_ptr().add(x),
        vsubq_u16(vld1q_u16(column_sums.as_ptr().add(x)), values),
    );
    vst1q_u32(
        column_squared_sums.as_mut_ptr().add(x),
        vsubq_u32(vld1q_u32(column_squared_sums.as_ptr().add(x)), sq_lo),
    );
    vst1q_u32(
        column_squared_sums.as_mut_ptr().add(x + 4),
        vsubq_u32(vld1q_u32(column_squared_sums.as_ptr().add(x + 4)), sq_hi),
    );
}

#[inline(always)]
unsafe fn square_u16_to_u32(values: uint16x8_t) -> (uint32x4_t, uint32x4_t) {
    (
        vmull_u16(vget_low_u16(values), vget_low_u16(values)),
        vmull_u16(vget_high_u16(values), vget_high_u16(values)),
    )
}

#[inline(always)]
unsafe fn gaussian_radius3_vertical_half_u16(
    r0: uint16x8_t,
    r1: uint16x8_t,
    r2: uint16x8_t,
    r3: uint16x8_t,
    r4: uint16x8_t,
    r5: uint16x8_t,
    r6: uint16x8_t,
) -> uint16x8_t {
    sum7_u16(
        r0,
        r6,
        mul_u16_by_6(r1),
        mul_u16_by_6(r5),
        mul_u16_by_15(r2),
        mul_u16_by_15(r4),
        mul_u16_by_20(r3),
    )
}

#[inline(always)]
unsafe fn weighted_radius3_sum_u16x4(
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    row3: &[u16],
    row4: &[u16],
    row5: &[u16],
    row6: &[u16],
    x: usize,
) -> uint32x4_t {
    let base = vaddq_u32(
        vmovl_u16(vld1_u16(row0.as_ptr().add(x))),
        vmovl_u16(vld1_u16(row6.as_ptr().add(x))),
    );
    let sum = vaddq_u32(
        base,
        vmlal_n_u16(vdupq_n_u32(0), vld1_u16(row1.as_ptr().add(x)), 6),
    );
    let sum = vaddq_u32(
        sum,
        vmlal_n_u16(vdupq_n_u32(0), vld1_u16(row5.as_ptr().add(x)), 6),
    );
    let sum = vaddq_u32(
        sum,
        vmlal_n_u16(vdupq_n_u32(0), vld1_u16(row2.as_ptr().add(x)), 15),
    );
    let sum = vaddq_u32(
        sum,
        vmlal_n_u16(vdupq_n_u32(0), vld1_u16(row4.as_ptr().add(x)), 15),
    );
    vaddq_u32(
        sum,
        vmlal_n_u16(vdupq_n_u32(0), vld1_u16(row3.as_ptr().add(x)), 20),
    )
}

#[inline(always)]
unsafe fn mul_u16_by_49(value: uint16x8_t) -> uint16x8_t {
    vaddq_u16(
        vaddq_u16(vshlq_n_u16::<5>(value), vshlq_n_u16::<4>(value)),
        value,
    )
}

#[inline(always)]
unsafe fn mul_u16_by_6(value: uint16x8_t) -> uint16x8_t {
    vaddq_u16(vshlq_n_u16::<2>(value), vshlq_n_u16::<1>(value))
}

#[inline(always)]
unsafe fn mul_u16_by_15(value: uint16x8_t) -> uint16x8_t {
    vsubq_u16(vshlq_n_u16::<4>(value), value)
}

#[inline(always)]
unsafe fn mul_u16_by_20(value: uint16x8_t) -> uint16x8_t {
    vaddq_u16(vshlq_n_u16::<4>(value), vshlq_n_u16::<2>(value))
}

#[inline(always)]
unsafe fn sum7_u16(
    a: uint16x8_t,
    b: uint16x8_t,
    c: uint16x8_t,
    d: uint16x8_t,
    e: uint16x8_t,
    f: uint16x8_t,
    g: uint16x8_t,
) -> uint16x8_t {
    vaddq_u16(
        vaddq_u16(vaddq_u16(a, b), vaddq_u16(c, d)),
        vaddq_u16(vaddq_u16(e, f), g),
    )
}

#[inline(always)]
unsafe fn vld1_u16(ptr: *const u16) -> uint16x4_t {
    std::arch::aarch64::vld1_u16(ptr)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(width: usize, stride: usize, seed: usize) -> Vec<u8> {
        let len = width.saturating_mul(stride).saturating_add(stride);
        (0..len)
            .map(|x| ((x * seed + x / 3 * 11 + 7) & 0xff) as u8)
            .collect()
    }

    fn u16_row(width: usize, seed: usize) -> Vec<u16> {
        (0..width)
            .map(|x| ((x * seed + x / 5 * 13 + 19) & 0x3ff) as u16)
            .collect()
    }

    fn u32_row(width: usize, seed: usize) -> Vec<u32> {
        (0..width)
            .map(|x| ((x * seed + x / 7 * 17 + 23) & 0xffff) as u32)
            .collect()
    }

    fn strided_value(data: &[u8], stride: usize, x: usize) -> u8 {
        data[x * stride]
    }

    #[test]
    fn neon_column_sum_rows_match_scalar_tail_widths() {
        for stride in [1, 2] {
            for width in [0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65, 1920] {
                let data = row(width, stride, 29);
                let base = u16_row(width, 5);
                let mut added = base.clone();
                let mut expected_added = base.clone();
                let written = add_u8_to_u16_row(&data, stride, &mut added);
                for x in 0..written {
                    expected_added[x] += u16::from(strided_value(&data, stride, x));
                }
                assert_eq!(added, expected_added, "add stride {stride} width {width}");

                let mut subtracted = added.clone();
                let mut expected_subtracted = added.clone();
                let written = subtract_u8_from_u16_row(&data, stride, &mut subtracted);
                for x in 0..written {
                    expected_subtracted[x] -= u16::from(strided_value(&data, stride, x));
                }
                assert_eq!(
                    subtracted, expected_subtracted,
                    "subtract stride {stride} width {width}"
                );
            }
        }
    }

    #[test]
    fn neon_local_stats_rows_match_scalar_tail_widths() {
        for stride in [1, 2] {
            for width in [0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65, 1920] {
                let data = row(width, stride, 31);
                let base_sums = u16_row(width, 3);
                let base_sq = u32_row(width, 11);
                let mut sums = base_sums.clone();
                let mut sq = base_sq.clone();
                let mut expected_sums = base_sums.clone();
                let mut expected_sq = base_sq.clone();
                let written = add_local_stats_radius3_row(&data, stride, &mut sums, &mut sq, width);
                for x in 0..written {
                    let value = u16::from(strided_value(&data, stride, x));
                    expected_sums[x] += value;
                    expected_sq[x] += u32::from(value * value);
                }
                assert_eq!(
                    sums, expected_sums,
                    "add sums stride {stride} width {width}"
                );
                assert_eq!(sq, expected_sq, "add squares stride {stride} width {width}");

                let written =
                    subtract_local_stats_radius3_row(&data, stride, &mut sums, &mut sq, width);
                for x in 0..written {
                    let value = u16::from(strided_value(&data, stride, x));
                    expected_sums[x] -= value;
                    expected_sq[x] -= u32::from(value * value);
                }
                assert_eq!(
                    sums, expected_sums,
                    "subtract sums stride {stride} width {width}"
                );
                assert_eq!(
                    sq, expected_sq,
                    "subtract squares stride {stride} width {width}"
                );
            }
        }
    }

    #[test]
    fn neon_gaussian_radius3_vertical_row_matches_scalar_tail_widths() {
        for width in [0, 1, 2, 7, 8, 15, 16, 17, 31, 32, 33, 65, 1920] {
            let rows = [
                row(width, 1, 3),
                row(width, 1, 5),
                row(width, 1, 7),
                row(width, 1, 11),
                row(width, 1, 13),
                row(width, 1, 17),
                row(width, 1, 19),
            ];
            let views = [
                rows[0].as_slice(),
                rows[1].as_slice(),
                rows[2].as_slice(),
                rows[3].as_slice(),
                rows[4].as_slice(),
                rows[5].as_slice(),
                rows[6].as_slice(),
            ];
            let mut actual = vec![0; width];
            let written = gaussian_radius3_vertical_u16(views, &mut actual, width);
            let weights = [1u16, 6, 15, 20, 15, 6, 1];
            let mut expected = vec![0; width];
            for x in 0..written {
                expected[x] = weights
                    .iter()
                    .zip(rows.iter())
                    .map(|(weight, row)| weight * u16::from(row[x]))
                    .sum();
            }
            assert_eq!(actual, expected, "width {width}");
        }
    }

    #[test]
    fn neon_adaptive_mean_radius3_row_matches_scalar_prefix() {
        for stride in [1, 2] {
            for width in [0, 1, 2, 6, 7, 8, 15, 16, 17, 31, 32, 33, 65, 1920] {
                let src = row(width, stride, 37);
                let columns = u16_row(width, 41);
                let mut actual = vec![0x7f; width];
                let mut expected = actual.clone();
                let written = adaptive_mean_radius3_offset5_threshold_row_u16(
                    &src,
                    stride,
                    &columns,
                    &mut actual,
                    width,
                );
                for x in 3..written {
                    let window: u16 = columns[x - 3..=x + 3].iter().copied().sum();
                    let source = u16::from(strided_value(&src, stride, x));
                    expected[x] = if source * 49 + 294 > window + 24 {
                        255
                    } else {
                        0
                    };
                }
                assert_eq!(actual, expected, "stride {stride} width {width}");
            }
        }
    }

    #[test]
    fn neon_adaptive_gaussian_radius3_row_matches_scalar_prefix() {
        for width in [0, 1, 2, 6, 7, 8, 15, 16, 17, 31, 32, 33, 65, 1920] {
            let src = row(width, 1, 43);
            let rows = [
                u16_row(width, 3),
                u16_row(width, 5),
                u16_row(width, 7),
                u16_row(width, 11),
                u16_row(width, 13),
                u16_row(width, 17),
                u16_row(width, 19),
            ];
            let mut actual = vec![0x7f; width];
            let mut expected = actual.clone();
            let written = adaptive_gaussian_radius3_offset5_threshold_row_u16(
                &src,
                1,
                &rows[0],
                &rows[1],
                &rows[2],
                &rows[3],
                &rows[4],
                &rows[5],
                &rows[6],
                &mut actual,
                width,
            );
            let weights = [1u32, 6, 15, 20, 15, 6, 1];
            for x in 3..written {
                let window: u32 = weights
                    .iter()
                    .zip(rows.iter())
                    .map(|(weight, row)| weight * u32::from(row[x]))
                    .sum();
                let source = u32::from(src[x]);
                expected[x] = if source * 4096 + 24_576 > window + 2048 {
                    255
                } else {
                    0
                };
            }
            assert_eq!(actual, expected, "width {width}");
        }
    }

    #[test]
    fn neon_hysteresis_classify_and_finalize_match_scalar_prefix() {
        for width in [0, 1, 2, 7, 8, 15, 16, 17, 31, 32, 33, 65, 1920] {
            let data = row(width, 1, 47);
            let mut actual = vec![0x7f; width];
            let mut expected = actual.clone();
            let written = classify_hysteresis_native_row(&data, 73, 151, &mut actual);
            for x in 0..written {
                expected[x] = if data[x] >= 151 {
                    2
                } else if data[x] >= 73 {
                    1
                } else {
                    0
                };
            }
            assert_eq!(actual, expected, "classify width {width}");

            let written = finalize_hysteresis_state_row(&mut actual);
            for value in expected.iter_mut().take(written) {
                *value = if *value == 2 { 255 } else { 0 };
            }
            assert_eq!(actual, expected, "finalize width {width}");

            let yuyv = row(width, 2, 59);
            let mut actual = vec![0x7f; width];
            let mut expected = actual.clone();
            let written = classify_hysteresis_strided2_row(&yuyv, 73, 151, &mut actual);
            for x in 0..written {
                let value = yuyv[x * 2];
                expected[x] = if value >= 151 {
                    2
                } else if value >= 73 {
                    1
                } else {
                    0
                };
            }
            assert_eq!(actual, expected, "strided classify width {width}");
        }
    }
}
