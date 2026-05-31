#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

use crate::ThresholdPolarity;
use crate::types::{BinaryRun, CompactRunImage, RowRun};
use std::arch::aarch64::{
    int16x8_t, uint8x16_t, uint16x4_t, uint16x8_t, uint32x4_t, vaddq_s16, vaddq_u16, vaddq_u32,
    vaddvq_u16, vandq_u8, vandq_u16, vbicq_u8, vceqq_u8, vcgeq_u16, vcgeq_u32, vcgtq_u8, vcgtq_u16,
    vcgtq_u32, vcombine_u8, vcombine_u16, vdupq_n_s16, vdupq_n_u8, vdupq_n_u16, vdupq_n_u32,
    vextq_s16, vextq_u16, vget_high_u8, vget_high_u16, vget_lane_u64, vget_low_u8, vget_low_u16,
    vgetq_lane_s16, vld1_u8, vld1q_u8, vld1q_u16, vld1q_u32, vld2q_u8, vmlal_n_u16, vmovl_u8,
    vmovl_u16, vmull_u16, vmulq_u16, vmulq_u32, vorrq_u8, vqmovn_u16, vqmovn_u32,
    vreinterpret_u64_u8, vreinterpretq_s16_u16, vreinterpretq_u16_s16, vreinterpretq_u16_u8,
    vshlq_n_u16, vshrn_n_u16, vst1_u8, vst1q_u8, vst1q_u16, vst1q_u32, vsubl_high_u8, vsubl_u8,
    vsubq_s16, vsubq_u16, vsubq_u32,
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

pub(crate) fn adaptive_mean_radius3_offset_threshold_row_runs_shrn_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    width: usize,
    y: u32,
    offset: i16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut Vec<BinaryRun>,
) -> usize {
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return 3;
    };
    let len = width.min(column_sums.len()).min(if src_stride == 0 {
        0
    } else {
        src_data.len() / src_stride
    });
    unsafe {
        match src_stride {
            1 => adaptive_mean_radius3_offset_threshold_row_runs_shrn_stride1_neon(
                src_data,
                column_sums,
                len,
                y,
                offset,
                polarity,
                run_start,
                runs,
            ),
            2 => adaptive_mean_radius3_offset_threshold_row_runs_shrn_stride2_neon(
                src_data,
                column_sums,
                len,
                y,
                offset,
                polarity,
                run_start,
                runs,
            ),
            _ => 3,
        }
    }
}

pub(crate) fn adaptive_mean_radius3_dark_bright_threshold_row_runs_shrn_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    width: usize,
    y: u32,
    dark_offset: i16,
    bright_offset: i16,
    dark_run_start: &mut usize,
    bright_run_start: &mut usize,
    dark_runs: &mut Vec<BinaryRun>,
    bright_runs: &mut Vec<BinaryRun>,
) -> usize {
    let Ok(dark_offset) = u16::try_from(dark_offset.saturating_add(1)) else {
        return 3;
    };
    let bright_adjust = bright_offset.saturating_add(1);
    let bright_delta = bright_adjust.unsigned_abs();
    let bright_negative = bright_adjust < 0;
    let len = width.min(column_sums.len()).min(if src_stride == 0 {
        0
    } else {
        src_data.len() / src_stride
    });
    unsafe {
        match src_stride {
            1 => adaptive_mean_radius3_dark_bright_threshold_row_runs_shrn_stride1_neon(
                src_data,
                column_sums,
                len,
                y,
                dark_offset,
                bright_delta,
                bright_negative,
                dark_run_start,
                bright_run_start,
                dark_runs,
                bright_runs,
            ),
            2 => adaptive_mean_radius3_dark_bright_threshold_row_runs_shrn_stride2_neon(
                src_data,
                column_sums,
                len,
                y,
                dark_offset,
                bright_delta,
                bright_negative,
                dark_run_start,
                bright_run_start,
                dark_runs,
                bright_runs,
            ),
            _ => 3,
        }
    }
}

pub(crate) fn adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return 3;
    };
    let len = width.min(column_sums.len()).min(if src_stride == 0 {
        0
    } else {
        src_data.len() / src_stride
    });
    unsafe {
        match src_stride {
            1 => adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_stride1_neon(
                src_data,
                column_sums,
                len,
                offset,
                polarity,
                run_start,
                runs,
            ),
            2 => adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_stride2_neon(
                src_data,
                column_sums,
                len,
                offset,
                polarity,
                run_start,
                runs,
            ),
            _ => 3,
        }
    }
}

pub(crate) fn adaptive_mean_box_offset_threshold_row_compact_runs_shrn_u16<const RADIUS: usize>(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    if !(4..=7).contains(&RADIUS) {
        return RADIUS.min(width);
    }
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return RADIUS.min(width);
    };
    let len = width.min(column_sums.len()).min(if src_stride == 0 {
        0
    } else {
        src_data.len() / src_stride
    });
    unsafe {
        match src_stride {
            1 => adaptive_mean_box_offset_threshold_row_compact_runs_shrn_stride1_neon::<RADIUS>(
                src_data,
                column_sums,
                len,
                offset,
                polarity,
                run_start,
                runs,
            ),
            2 => adaptive_mean_box_offset_threshold_row_compact_runs_shrn_stride2_neon::<RADIUS>(
                src_data,
                column_sums,
                len,
                offset,
                polarity,
                run_start,
                runs,
            ),
            _ => RADIUS.min(width),
        }
    }
}

pub(crate) fn adaptive_mean_large_box_offset_threshold_row_compact_runs_u16<const RADIUS: usize>(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
    vertical_count: u32,
) -> usize {
    if !(8..=31).contains(&RADIUS) {
        return RADIUS.min(width);
    }
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return RADIUS.min(width);
    };
    let len = width.min(column_sums.len()).min(if src_stride == 0 {
        0
    } else {
        src_data.len() / src_stride
    });
    unsafe {
        match src_stride {
            1 => adaptive_mean_large_box_offset_threshold_row_compact_runs_neon::<RADIUS, 1>(
                src_data,
                column_sums,
                len,
                offset,
                polarity,
                run_start,
                runs,
                vertical_count,
            ),
            2 => adaptive_mean_large_box_offset_threshold_row_compact_runs_neon::<RADIUS, 2>(
                src_data,
                column_sums,
                len,
                offset,
                polarity,
                run_start,
                runs,
                vertical_count,
            ),
            _ => RADIUS.min(width),
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn adaptive_mean_radius5_add_sub_threshold_row_compact_runs_shrn_u16(
    src_data: &[u8],
    add_data: &[u8],
    sub_data: &[u8],
    src_stride: usize,
    column_sums: &mut [u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return 5.min(width);
    };
    let len = width
        .min(column_sums.len())
        .min(if src_stride == 0 {
            0
        } else {
            src_data.len() / src_stride
        })
        .min(add_data.len())
        .min(sub_data.len());
    unsafe {
        match (src_stride, polarity) {
            (1, ThresholdPolarity::Binary) => {
                adaptive_mean_radius5_add_sub_threshold_row_compact_runs_shrn_stride1_core::<
                    false,
                    false,
                >(
                    src_data,
                    add_data,
                    sub_data,
                    &mut column_sums[..len],
                    len,
                    offset,
                    run_start,
                    runs,
                )
            }
            (1, ThresholdPolarity::BinaryInv) => {
                if len == 1280 && offset == 9 {
                    adaptive_mean_radius5_add_sub_threshold_row_compact_runs_1280_inv_offset::<9>(
                        src_data,
                        add_data,
                        sub_data,
                        &mut column_sums[..len],
                        run_start,
                        runs,
                    )
                } else if len == 1280 && offset == 10 {
                    adaptive_mean_radius5_add_sub_threshold_row_compact_runs_1280_inv_offset::<10>(
                        src_data,
                        add_data,
                        sub_data,
                        &mut column_sums[..len],
                        run_start,
                        runs,
                    )
                } else if offset == 8 {
                    adaptive_mean_radius5_add_sub_threshold_row_compact_runs_shrn_stride1_core::<
                        true,
                        true,
                    >(
                        src_data,
                        add_data,
                        sub_data,
                        &mut column_sums[..len],
                        len,
                        offset,
                        run_start,
                        runs,
                    )
                } else {
                    adaptive_mean_radius5_add_sub_threshold_row_compact_runs_shrn_stride1_core::<
                        true,
                        false,
                    >(
                        src_data,
                        add_data,
                        sub_data,
                        &mut column_sums[..len],
                        len,
                        offset,
                        run_start,
                        runs,
                    )
                }
            }
            _ => 5.min(width),
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn adaptive_mean_box_add_sub_threshold_row_compact_runs_shrn_u16<const RADIUS: usize>(
    src_data: &[u8],
    add_data: &[u8],
    sub_data: &[u8],
    src_stride: usize,
    column_sums: &mut [u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    if !(6..=7).contains(&RADIUS) {
        return RADIUS.min(width);
    }
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return RADIUS.min(width);
    };
    let len = width
        .min(column_sums.len())
        .min(if src_stride == 0 {
            0
        } else {
            src_data.len() / src_stride
        })
        .min(add_data.len())
        .min(sub_data.len());
    unsafe {
        match (src_stride, polarity) {
            (1, ThresholdPolarity::Binary) => {
                adaptive_mean_box_add_sub_threshold_row_compact_runs_shrn_stride1_core::<
                    RADIUS,
                    false,
                >(
                    src_data,
                    add_data,
                    sub_data,
                    column_sums,
                    len,
                    offset,
                    run_start,
                    runs,
                )
            }
            (1, ThresholdPolarity::BinaryInv) => {
                if RADIUS == 7 && offset == 4 && len == 1280 {
                    adaptive_mean_radius7_add_sub_threshold_row_compact_runs_1280_inv_offset4(
                        src_data,
                        add_data,
                        sub_data,
                        column_sums,
                        run_start,
                        runs,
                    )
                } else {
                    adaptive_mean_box_add_sub_threshold_row_compact_runs_shrn_stride1_core::<
                        RADIUS,
                        true,
                    >(
                        src_data,
                        add_data,
                        sub_data,
                        column_sums,
                        len,
                        offset,
                        run_start,
                        runs,
                    )
                }
            }
            _ => RADIUS.min(width),
        }
    }
}

pub(crate) fn adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_u16<
    const RADIUS: usize,
>(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
    mask_row: &mut [u8],
) -> usize {
    if !(4..=7).contains(&RADIUS) {
        return RADIUS.min(width);
    }
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return RADIUS.min(width);
    };
    let len = width
        .min(mask_row.len())
        .min(column_sums.len())
        .min(if src_stride == 0 {
            0
        } else {
            src_data.len() / src_stride
        });
    unsafe {
        match src_stride {
            1 => {
                adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_stride1_neon::<RADIUS>(
                    src_data,
                    column_sums,
                    len,
                    offset,
                    polarity,
                    run_start,
                    runs,
                    mask_row,
                )
            }
            2 => {
                adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_stride2_neon::<RADIUS>(
                    src_data,
                    column_sums,
                    len,
                    offset,
                    polarity,
                    run_start,
                    runs,
                    mask_row,
                )
            }
            _ => RADIUS.min(width),
        }
    }
}

#[inline(always)]
pub(crate) fn adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) -> usize {
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return 3;
    };
    let len = width.min(column_sums.len()).min(if src_stride == 0 {
        0
    } else {
        src_data.len() / src_stride
    });
    unsafe {
        match src_stride {
            1 => adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_stride1_neon(
                src_data,
                column_sums,
                len,
                offset,
                polarity,
                row_words,
            ),
            2 => adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_stride2_neon(
                src_data,
                column_sums,
                len,
                offset,
                polarity,
                row_words,
            ),
            _ => 3,
        }
    }
}

#[inline(always)]
pub(crate) fn adaptive_mean_box_offset_threshold_row_bitmask_shrn_u16<const RADIUS: usize>(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) -> usize {
    if !(4..=7).contains(&RADIUS) {
        return RADIUS.min(width);
    }
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return RADIUS.min(width);
    };
    let len = width.min(column_sums.len()).min(if src_stride == 0 {
        0
    } else {
        src_data.len() / src_stride
    });
    unsafe {
        match src_stride {
            1 => adaptive_mean_box_offset_threshold_row_bitmask_shrn_stride1_neon::<RADIUS>(
                src_data,
                column_sums,
                len,
                offset,
                polarity,
                row_words,
            ),
            2 => adaptive_mean_box_offset_threshold_row_bitmask_shrn_stride2_neon::<RADIUS>(
                src_data,
                column_sums,
                len,
                offset,
                polarity,
                row_words,
            ),
            _ => RADIUS.min(width),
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

unsafe fn add_sub_u8_rows_to_u16_row_stride1_from(
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    start: usize,
    len: usize,
) -> usize {
    let mut x = start.min(len);
    while x + 16 <= len {
        let add = vld1q_u8(add_data.as_ptr().add(x));
        let sub = vld1q_u8(sub_data.as_ptr().add(x));
        add_sub_u8x16_to_u16(add, sub, column_sums, x);
        x += 16;
    }
    while x < len {
        let current = *column_sums.get_unchecked(x);
        *column_sums.get_unchecked_mut(x) = current
            .saturating_add(u16::from(*add_data.get_unchecked(x)))
            .saturating_sub(u16::from(*sub_data.get_unchecked(x)));
        x += 1;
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

unsafe fn adaptive_mean_radius3_offset_threshold_row_runs_shrn_stride1_neon(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    y: u32,
    offset: u16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut Vec<BinaryRun>,
) -> usize {
    match polarity {
        ThresholdPolarity::Binary => {
            adaptive_mean_radius3_offset_threshold_row_runs_shrn_core::<false>(
                |x| vld1q_u8(src_data.as_ptr().add(x)),
                column_sums,
                width,
                y,
                offset,
                run_start,
                runs,
            )
        }
        ThresholdPolarity::BinaryInv => {
            adaptive_mean_radius3_offset_threshold_row_runs_shrn_core::<true>(
                |x| vld1q_u8(src_data.as_ptr().add(x)),
                column_sums,
                width,
                y,
                offset,
                run_start,
                runs,
            )
        }
    }
}

unsafe fn adaptive_mean_radius3_offset_threshold_row_runs_shrn_stride2_neon(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    y: u32,
    offset: u16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut Vec<BinaryRun>,
) -> usize {
    match polarity {
        ThresholdPolarity::Binary => {
            adaptive_mean_radius3_offset_threshold_row_runs_shrn_core::<false>(
                |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
                column_sums,
                width,
                y,
                offset,
                run_start,
                runs,
            )
        }
        ThresholdPolarity::BinaryInv => {
            adaptive_mean_radius3_offset_threshold_row_runs_shrn_core::<true>(
                |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
                column_sums,
                width,
                y,
                offset,
                run_start,
                runs,
            )
        }
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn adaptive_mean_radius3_dark_bright_threshold_row_runs_shrn_stride1_neon(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    y: u32,
    dark_offset: u16,
    bright_delta: u16,
    bright_negative: bool,
    dark_run_start: &mut usize,
    bright_run_start: &mut usize,
    dark_runs: &mut Vec<BinaryRun>,
    bright_runs: &mut Vec<BinaryRun>,
) -> usize {
    adaptive_mean_radius3_dark_bright_threshold_row_runs_shrn_core(
        |x| vld1q_u8(src_data.as_ptr().add(x)),
        column_sums,
        width,
        y,
        dark_offset,
        bright_delta,
        bright_negative,
        dark_run_start,
        bright_run_start,
        dark_runs,
        bright_runs,
    )
}

#[allow(clippy::too_many_arguments)]
unsafe fn adaptive_mean_radius3_dark_bright_threshold_row_runs_shrn_stride2_neon(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    y: u32,
    dark_offset: u16,
    bright_delta: u16,
    bright_negative: bool,
    dark_run_start: &mut usize,
    bright_run_start: &mut usize,
    dark_runs: &mut Vec<BinaryRun>,
    bright_runs: &mut Vec<BinaryRun>,
) -> usize {
    adaptive_mean_radius3_dark_bright_threshold_row_runs_shrn_core(
        |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
        column_sums,
        width,
        y,
        dark_offset,
        bright_delta,
        bright_negative,
        dark_run_start,
        bright_run_start,
        dark_runs,
        bright_runs,
    )
}

unsafe fn adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_stride1_neon(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    match polarity {
        ThresholdPolarity::Binary => {
            adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_core::<false>(
                |x| vld1q_u8(src_data.as_ptr().add(x)),
                column_sums,
                width,
                offset,
                run_start,
                runs,
            )
        }
        ThresholdPolarity::BinaryInv => {
            adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_core::<true>(
                |x| vld1q_u8(src_data.as_ptr().add(x)),
                column_sums,
                width,
                offset,
                run_start,
                runs,
            )
        }
    }
}

unsafe fn adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_stride2_neon(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    match polarity {
        ThresholdPolarity::Binary => {
            adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_core::<false>(
                |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
                column_sums,
                width,
                offset,
                run_start,
                runs,
            )
        }
        ThresholdPolarity::BinaryInv => {
            adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_core::<true>(
                |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
                column_sums,
                width,
                offset,
                run_start,
                runs,
            )
        }
    }
}

unsafe fn adaptive_mean_box_offset_threshold_row_compact_runs_shrn_stride1_neon<
    const RADIUS: usize,
>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    match polarity {
        ThresholdPolarity::Binary => {
            adaptive_mean_box_offset_threshold_row_compact_runs_shrn_core::<RADIUS, false>(
                |x| vld1q_u8(src_data.as_ptr().add(x)),
                column_sums,
                width,
                offset,
                run_start,
                runs,
            )
        }
        ThresholdPolarity::BinaryInv => {
            adaptive_mean_box_offset_threshold_row_compact_runs_shrn_core::<RADIUS, true>(
                |x| vld1q_u8(src_data.as_ptr().add(x)),
                column_sums,
                width,
                offset,
                run_start,
                runs,
            )
        }
    }
}

unsafe fn adaptive_mean_box_offset_threshold_row_compact_runs_shrn_stride2_neon<
    const RADIUS: usize,
>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    match polarity {
        ThresholdPolarity::Binary => {
            adaptive_mean_box_offset_threshold_row_compact_runs_shrn_core::<RADIUS, false>(
                |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
                column_sums,
                width,
                offset,
                run_start,
                runs,
            )
        }
        ThresholdPolarity::BinaryInv => {
            adaptive_mean_box_offset_threshold_row_compact_runs_shrn_core::<RADIUS, true>(
                |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
                column_sums,
                width,
                offset,
                run_start,
                runs,
            )
        }
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn adaptive_mean_large_box_offset_threshold_row_compact_runs_neon<
    const RADIUS: usize,
    const STRIDE: usize,
>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
    vertical_count: u32,
) -> usize {
    match polarity {
        ThresholdPolarity::Binary => {
            adaptive_mean_large_box_offset_threshold_row_compact_runs_core::<RADIUS, STRIDE, false>(
                src_data,
                column_sums,
                width,
                offset,
                run_start,
                runs,
                vertical_count,
            )
        }
        ThresholdPolarity::BinaryInv => {
            adaptive_mean_large_box_offset_threshold_row_compact_runs_core::<RADIUS, STRIDE, true>(
                src_data,
                column_sums,
                width,
                offset,
                run_start,
                runs,
                vertical_count,
            )
        }
    }
}

unsafe fn adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_stride1_neon<
    const RADIUS: usize,
>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
    mask_row: &mut [u8],
) -> usize {
    match polarity {
        ThresholdPolarity::Binary => {
            adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_core::<RADIUS, false>(
                |x| vld1q_u8(src_data.as_ptr().add(x)),
                column_sums,
                width,
                offset,
                run_start,
                runs,
                mask_row,
            )
        }
        ThresholdPolarity::BinaryInv => {
            adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_core::<RADIUS, true>(
                |x| vld1q_u8(src_data.as_ptr().add(x)),
                column_sums,
                width,
                offset,
                run_start,
                runs,
                mask_row,
            )
        }
    }
}

unsafe fn adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_stride2_neon<
    const RADIUS: usize,
>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
    mask_row: &mut [u8],
) -> usize {
    match polarity {
        ThresholdPolarity::Binary => {
            adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_core::<RADIUS, false>(
                |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
                column_sums,
                width,
                offset,
                run_start,
                runs,
                mask_row,
            )
        }
        ThresholdPolarity::BinaryInv => {
            adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_core::<RADIUS, true>(
                |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
                column_sums,
                width,
                offset,
                run_start,
                runs,
                mask_row,
            )
        }
    }
}

#[inline(always)]
unsafe fn adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_stride1_neon(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) -> usize {
    match polarity {
        ThresholdPolarity::Binary => {
            adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_core::<false>(
                |x| vld1q_u8(src_data.as_ptr().add(x)),
                column_sums,
                width,
                offset,
                row_words,
            )
        }
        ThresholdPolarity::BinaryInv => {
            if offset == 6 {
                adaptive_mean_radius3_offset5_threshold_row_bitmask_shrn_stride1_inv_core(
                    src_data,
                    column_sums,
                    width,
                    row_words,
                )
            } else {
                adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_stride1_inv_core(
                    src_data,
                    column_sums,
                    width,
                    offset,
                    row_words,
                )
            }
        }
    }
}

#[inline(always)]
unsafe fn adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_stride2_neon(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) -> usize {
    match polarity {
        ThresholdPolarity::Binary => {
            adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_core::<false>(
                |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
                column_sums,
                width,
                offset,
                row_words,
            )
        }
        ThresholdPolarity::BinaryInv => {
            adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_core::<true>(
                |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
                column_sums,
                width,
                offset,
                row_words,
            )
        }
    }
}

#[inline(always)]
unsafe fn adaptive_mean_box_offset_threshold_row_bitmask_shrn_stride1_neon<const RADIUS: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) -> usize {
    match polarity {
        ThresholdPolarity::Binary => {
            adaptive_mean_box_offset_threshold_row_bitmask_shrn_core::<RADIUS, false>(
                |x| vld1q_u8(src_data.as_ptr().add(x)),
                column_sums,
                width,
                offset,
                row_words,
            )
        }
        ThresholdPolarity::BinaryInv => {
            adaptive_mean_box_offset_threshold_row_bitmask_shrn_core::<RADIUS, true>(
                |x| vld1q_u8(src_data.as_ptr().add(x)),
                column_sums,
                width,
                offset,
                row_words,
            )
        }
    }
}

#[inline(always)]
unsafe fn adaptive_mean_box_offset_threshold_row_bitmask_shrn_stride2_neon<const RADIUS: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) -> usize {
    match polarity {
        ThresholdPolarity::Binary => {
            adaptive_mean_box_offset_threshold_row_bitmask_shrn_core::<RADIUS, false>(
                |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
                column_sums,
                width,
                offset,
                row_words,
            )
        }
        ThresholdPolarity::BinaryInv => {
            adaptive_mean_box_offset_threshold_row_bitmask_shrn_core::<RADIUS, true>(
                |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
                column_sums,
                width,
                offset,
                row_words,
            )
        }
    }
}

unsafe fn adaptive_mean_radius3_offset_threshold_row_runs_shrn_core<const INVERT: bool>(
    mut load_src: impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    width: usize,
    y: u32,
    offset: u16,
    run_start: &mut usize,
    runs: &mut Vec<BinaryRun>,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = vdupq_n_u16(24);
    let offset_term = vdupq_n_u16(offset.saturating_mul(49));
    let mut x = RADIUS;
    while x + 16 <= interior_end {
        let c0 = vld1q_u16(column_sums.as_ptr().add(x - 3));
        let c1 = vld1q_u16(column_sums.as_ptr().add(x + 5));
        let c2 = vld1q_u16(column_sums.as_ptr().add(x + 13));
        let lo_window = sum7_ext_u16(c0, c1);
        let hi_window = sum7_ext_u16(c1, c2);
        let src = load_src(x);
        let src_lo = vaddq_u16(mul_u16_by_49(vmovl_u8(vget_low_u8(src))), offset_term);
        let src_hi = vaddq_u16(mul_u16_by_49(vmovl_u8(vget_high_u8(src))), offset_term);
        let lo_threshold = vaddq_u16(lo_window, half_count);
        let hi_threshold = vaddq_u16(hi_window, half_count);
        let (mask_lo, mask_hi) = if INVERT {
            (
                vcgeq_u16(lo_threshold, src_lo),
                vcgeq_u16(hi_threshold, src_hi),
            )
        } else {
            (
                vcgtq_u16(src_lo, lo_threshold),
                vcgtq_u16(src_hi, hi_threshold),
            )
        };
        let mask = vcombine_u8(vqmovn_u16(mask_lo), vqmovn_u16(mask_hi));
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_runs(nibbles, x, y, run_start, runs);
        x += 16;
    }
    x
}

#[allow(clippy::too_many_arguments)]
unsafe fn adaptive_mean_radius3_dark_bright_threshold_row_runs_shrn_core(
    mut load_src: impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    width: usize,
    y: u32,
    dark_offset: u16,
    bright_delta: u16,
    bright_negative: bool,
    dark_run_start: &mut usize,
    bright_run_start: &mut usize,
    dark_runs: &mut Vec<BinaryRun>,
    bright_runs: &mut Vec<BinaryRun>,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = vdupq_n_u16(24);
    let dark_offset_term = vdupq_n_u16(dark_offset.saturating_mul(49));
    let bright_offset_term = vdupq_n_u16(bright_delta.saturating_mul(49));
    let mut x = RADIUS;
    while x + 16 <= interior_end {
        let c0 = vld1q_u16(column_sums.as_ptr().add(x - 3));
        let c1 = vld1q_u16(column_sums.as_ptr().add(x + 5));
        let c2 = vld1q_u16(column_sums.as_ptr().add(x + 13));
        let lo_window = sum7_ext_u16(c0, c1);
        let hi_window = sum7_ext_u16(c1, c2);
        let threshold_lo = vaddq_u16(lo_window, half_count);
        let threshold_hi = vaddq_u16(hi_window, half_count);

        let src = load_src(x);
        let src_lo = vmovl_u8(vget_low_u8(src));
        let src_hi = vmovl_u8(vget_high_u8(src));

        let pixel49_lo = mul_u16_by_49(src_lo);
        let pixel49_hi = mul_u16_by_49(src_hi);

        let dark_src_lo = vaddq_u16(pixel49_lo, dark_offset_term);
        let dark_src_hi = vaddq_u16(pixel49_hi, dark_offset_term);
        let dark_mask_lo = vcgeq_u16(threshold_lo, dark_src_lo);
        let dark_mask_hi = vcgeq_u16(threshold_hi, dark_src_hi);
        let dark_mask = vcombine_u8(vqmovn_u16(dark_mask_lo), vqmovn_u16(dark_mask_hi));
        let dark_nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(dark_mask), 4)),
            0,
        );
        append_nibble_mask_runs(dark_nibbles, x, y, dark_run_start, dark_runs);

        let (bright_src_lo, bright_src_hi, bright_threshold_lo, bright_threshold_hi) =
            if bright_negative {
                (
                    pixel49_lo,
                    pixel49_hi,
                    vaddq_u16(threshold_lo, bright_offset_term),
                    vaddq_u16(threshold_hi, bright_offset_term),
                )
            } else {
                (
                    vaddq_u16(pixel49_lo, bright_offset_term),
                    vaddq_u16(pixel49_hi, bright_offset_term),
                    threshold_lo,
                    threshold_hi,
                )
            };
        let bright_mask_lo = vcgtq_u16(bright_src_lo, bright_threshold_lo);
        let bright_mask_hi = vcgtq_u16(bright_src_hi, bright_threshold_hi);
        let bright_mask = vcombine_u8(vqmovn_u16(bright_mask_lo), vqmovn_u16(bright_mask_hi));
        let bright_nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(bright_mask), 4)),
            0,
        );
        append_nibble_mask_runs(bright_nibbles, x, y, bright_run_start, bright_runs);
        x += 16;
    }
    x
}

unsafe fn adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_core<const INVERT: bool>(
    mut load_src: impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    width: usize,
    offset: u16,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = vdupq_n_u16(24);
    let offset_term = vdupq_n_u16(offset.saturating_mul(49));
    let mut x = RADIUS;
    while x + 16 <= interior_end {
        let c0 = vld1q_u16(column_sums.as_ptr().add(x - 3));
        let c1 = vld1q_u16(column_sums.as_ptr().add(x + 5));
        let c2 = vld1q_u16(column_sums.as_ptr().add(x + 13));
        let lo_window = sum7_ext_u16(c0, c1);
        let hi_window = sum7_ext_u16(c1, c2);
        let src = load_src(x);
        let src_lo = vaddq_u16(mul_u16_by_49(vmovl_u8(vget_low_u8(src))), offset_term);
        let src_hi = vaddq_u16(mul_u16_by_49(vmovl_u8(vget_high_u8(src))), offset_term);
        let lo_threshold = vaddq_u16(lo_window, half_count);
        let hi_threshold = vaddq_u16(hi_window, half_count);
        let (mask_lo, mask_hi) = if INVERT {
            (
                vcgeq_u16(lo_threshold, src_lo),
                vcgeq_u16(hi_threshold, src_hi),
            )
        } else {
            (
                vcgtq_u16(src_lo, lo_threshold),
                vcgtq_u16(src_hi, hi_threshold),
            )
        };
        let mask = vcombine_u8(vqmovn_u16(mask_lo), vqmovn_u16(mask_hi));
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, x, run_start, runs);
        x += 16;
    }
    x
}

unsafe fn adaptive_mean_box_offset_threshold_row_compact_runs_shrn_core<
    const RADIUS: usize,
    const INVERT: bool,
>(
    mut load_src: impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    width: usize,
    offset: u16,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    const LANES: usize = 16;
    let full_width = RADIUS * 2 + 1;
    if width <= RADIUS * 2 || !(4..=7).contains(&RADIUS) {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let count = (full_width * full_width) as u16;
    let half_count = vdupq_n_u16(count / 2);
    let count_vec = vdupq_n_u16(count);
    let offset_term = vdupq_n_u16(offset.saturating_mul(count));
    let mut x = RADIUS;
    while x + LANES * 2 <= interior_end {
        let base = x - RADIUS;
        let c0 = vld1q_u16(column_sums.as_ptr().add(base));
        let c1 = vld1q_u16(column_sums.as_ptr().add(base + 8));
        let c2 = vld1q_u16(column_sums.as_ptr().add(base + 16));
        let c3 = vld1q_u16(column_sums.as_ptr().add(base + 24));
        let c4 = vld1q_u16(column_sums.as_ptr().add(base + 32));
        let c5 = vld1q_u16(column_sums.as_ptr().add(base + 40));

        let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
            load_src(x),
            c0,
            c1,
            c2,
            c3,
            half_count,
            count_vec,
            offset_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, x, run_start, runs);

        let next_x = x + LANES;
        let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
            load_src(next_x),
            c2,
            c3,
            c4,
            c5,
            half_count,
            count_vec,
            offset_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);

        x += LANES * 2;
    }
    while x + LANES <= interior_end {
        let base = x - RADIUS;
        let c0 = vld1q_u16(column_sums.as_ptr().add(base));
        let c1 = vld1q_u16(column_sums.as_ptr().add(base + 8));
        let c2 = vld1q_u16(column_sums.as_ptr().add(base + 16));
        let c3 = vld1q_u16(column_sums.as_ptr().add(base + 24));
        let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
            load_src(x),
            c0,
            c1,
            c2,
            c3,
            half_count,
            count_vec,
            offset_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, x, run_start, runs);
        x += LANES;
    }
    x
}

#[allow(clippy::too_many_arguments)]
unsafe fn adaptive_mean_large_box_offset_threshold_row_compact_runs_core<
    const RADIUS: usize,
    const STRIDE: usize,
    const INVERT: bool,
>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
    vertical_count: u32,
) -> usize {
    const LANES: usize = 4;
    let full_width = RADIUS * 2 + 1;
    if width <= RADIUS * 2 || !(8..=31).contains(&RADIUS) {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let count = (full_width as u32).saturating_mul(vertical_count).max(1);
    let half_count = vdupq_n_u32(count / 2);
    let offset_term = vdupq_n_u32(u32::from(offset).saturating_mul(count));
    let count_u16 = count as u16;

    let mut x = RADIUS;
    if x + LANES > interior_end {
        return x;
    }
    let mut window_sum = sum_u16_window_u32(column_sums.as_ptr().add(x - RADIUS), full_width);
    let mut src_scratch = [0u8; 8];
    let mut windows = [0u32; LANES];
    let mut masks = [0u32; LANES];

    while x + LANES <= interior_end {
        let mut lane_window = window_sum;
        for lane in 0..LANES {
            windows[lane] = lane_window;
            if lane + 1 < LANES || x + LANES < interior_end {
                let px = x + lane;
                lane_window = lane_window
                    .saturating_sub(u32::from(*column_sums.get_unchecked(px - RADIUS)))
                    .saturating_add(u32::from(*column_sums.get_unchecked(px + RADIUS + 1)));
            }
        }
        window_sum = lane_window;

        let src4 = if STRIDE == 1 {
            vget_low_u16(vmovl_u8(vld1_u8(src_data.as_ptr().add(x))))
        } else {
            for lane in 0..LANES {
                src_scratch[lane] = *src_data.get_unchecked((x + lane) * STRIDE);
            }
            vget_low_u16(vmovl_u8(vld1_u8(src_scratch.as_ptr())))
        };

        let window_vec = vld1q_u32(windows.as_ptr());
        let threshold_vec = vaddq_u32(window_vec, half_count);
        let src_vec = vmlal_n_u16(offset_term, src4, count_u16);
        let mask_vec = if INVERT {
            vcgeq_u32(threshold_vec, src_vec)
        } else {
            vcgtq_u32(src_vec, threshold_vec)
        };
        vst1q_u32(masks.as_mut_ptr(), mask_vec);
        for lane in 0..LANES {
            append_scalar_foreground_compact_run(masks[lane] != 0, x + lane, run_start, runs);
        }
        x += LANES;
    }
    x
}

#[inline(always)]
unsafe fn adaptive_mean_radius5_add_sub_threshold_row_compact_runs_1280_inv_offset<
    const OFFSET: u16,
>(
    src_data: &[u8],
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    const WIDTH: usize = 1280;
    const RADIUS: usize = 5;
    const LANES: usize = 16;
    debug_assert!(src_data.len() >= WIDTH);
    debug_assert!(add_data.len() >= WIDTH);
    debug_assert!(sub_data.len() >= WIDTH);
    debug_assert!(column_sums.len() >= WIDTH);

    let (mut carry0, mut carry1) =
        add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, 0);
    vst1q_u16(column_sums.as_mut_ptr(), carry0);
    vst1q_u16(column_sums.as_mut_ptr().add(8), carry1);

    for edge_x in 0..RADIUS {
        let foreground = radius5_edge_foreground::<true>(src_data, column_sums, edge_x, OFFSET);
        append_scalar_foreground_compact_run_gap1(foreground, edge_x, run_start, runs);
    }

    let offset_minus_half_term = vdupq_n_u16(OFFSET * 121 - 60);
    let interior_end = WIDTH - RADIUS;
    let mut x = RADIUS;
    let mut window0 = radius5_window0_sum_u16(column_sums, 0);
    let bit_weights = neon_mask_bit_weights_u16();

    while x + LANES * 8 <= interior_end {
        let base = x - RADIUS;
        let c0 = carry0;
        let c1 = carry1;
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);
        let (c6, c7) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 48);
        let (c8, c9) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 64);
        let (c10, c11) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 80);
        let (c12, c13) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 96);
        let (c14, c15) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 112);
        let (c16, c17) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 128);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 32), c4);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 40), c5);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 48), c6);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 56), c7);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 64), c8);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 72), c9);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 80), c10);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 88), c11);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 96), c12);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 104), c13);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 112), c14);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 120), c15);

        let (bits0, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(x)),
            window0,
            c0,
            c1,
            c2,
            c3,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES;
        let (bits1, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c2,
            c3,
            c4,
            c5,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 2;
        let (bits2, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c4,
            c5,
            c6,
            c7,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 3;
        let (bits3, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c6,
            c7,
            c8,
            c9,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 4;
        let (bits4, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c8,
            c9,
            c10,
            c11,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 5;
        let (bits5, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c10,
            c11,
            c12,
            c13,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 6;
        let (bits6, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c12,
            c13,
            c14,
            c15,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 7;
        let (bits7, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c14,
            c15,
            c16,
            c17,
            offset_minus_half_term,
            bit_weights,
        );
        append_bits64_compact_runs(
            bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48),
            x,
            run_start,
            runs,
        );
        append_bits64_compact_runs(
            bits4 | (bits5 << 16) | (bits6 << 32) | (bits7 << 48),
            x + 64,
            run_start,
            runs,
        );
        window0 = next_window0;

        carry0 = c16;
        carry1 = c17;
        x += LANES * 8;
    }

    while x + LANES * 4 <= interior_end {
        let base = x - RADIUS;
        let c0 = carry0;
        let c1 = carry1;
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);
        let (c6, c7) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 48);
        let (c8, c9) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 64);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 32), c4);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 40), c5);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 48), c6);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 56), c7);

        let (bits0, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(x)),
            window0,
            c0,
            c1,
            c2,
            c3,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES;
        let (bits1, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c2,
            c3,
            c4,
            c5,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 2;
        let (bits2, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c4,
            c5,
            c6,
            c7,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 3;
        let (bits3, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c6,
            c7,
            c8,
            c9,
            offset_minus_half_term,
            bit_weights,
        );
        append_bits64_compact_runs(
            bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48),
            x,
            run_start,
            runs,
        );
        window0 = next_window0;

        carry0 = c8;
        carry1 = c9;
        x += LANES * 4;
    }

    while x + LANES * 2 <= interior_end {
        let base = x - RADIUS;
        let c0 = carry0;
        let c1 = carry1;
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);

        let (bits0, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(x)),
            window0,
            c0,
            c1,
            c2,
            c3,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES;
        let (bits1, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c2,
            c3,
            c4,
            c5,
            offset_minus_half_term,
            bit_weights,
        );
        append_two_bits16_compact_runs_gap1(bits0, bits1, x, run_start, runs);
        window0 = next_window0;

        carry0 = c4;
        carry1 = c5;
        x += LANES * 2;
    }

    if x + LANES <= interior_end {
        let base = x - RADIUS;
        let c0 = carry0;
        let c1 = carry1;
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);

        let (bits, _) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(x)),
            window0,
            c0,
            c1,
            c2,
            c3,
            offset_minus_half_term,
            bit_weights,
        );
        append_bits64_compact_runs_gap1(bits, x, run_start, runs);
        x += LANES;
    }

    while x < interior_end {
        let window_sum = radius5_interior_window_sum(column_sums, x);
        let foreground =
            radius5_foreground::<true>(*src_data.get_unchecked(x), window_sum, 121, OFFSET);
        append_scalar_foreground_compact_run_gap1(foreground, x, run_start, runs);
        x += 1;
    }
    for edge_x in interior_end..WIDTH {
        let foreground = radius5_edge_foreground::<true>(src_data, column_sums, edge_x, OFFSET);
        append_scalar_foreground_compact_run_gap1(foreground, edge_x, run_start, runs);
    }
    if *run_start != usize::MAX {
        push_compact_run_reserved_gap1(
            runs,
            RowRun {
                start_x: *run_start as u16,
                end_x: WIDTH as u16,
            },
        );
        *run_start = usize::MAX;
    }
    WIDTH
}

#[inline(always)]
unsafe fn adaptive_mean_radius7_add_sub_threshold_row_compact_runs_1280_inv_offset4(
    src_data: &[u8],
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    const WIDTH: usize = 1280;
    const RADIUS: usize = 7;
    const LANES: usize = 16;
    const OFFSET: u16 = 4;
    debug_assert!(src_data.len() >= WIDTH);
    debug_assert!(add_data.len() >= WIDTH);
    debug_assert!(sub_data.len() >= WIDTH);
    debug_assert!(column_sums.len() >= WIDTH);

    add_sub_u8_rows_to_u16_row_stride1_from(add_data, sub_data, column_sums, 0, LANES);

    for edge_x in 0..RADIUS {
        let foreground = box_edge_foreground::<RADIUS, true>(src_data, column_sums, edge_x, OFFSET);
        append_scalar_foreground_compact_run(foreground, edge_x, run_start, runs);
    }

    let offset_minus_half_term = vdupq_n_u16(OFFSET * 225 - 112);
    let interior_end = WIDTH - RADIUS;
    let mut x = RADIUS;
    let mut carry0 = vld1q_u16(column_sums.as_ptr());
    let mut carry1 = vld1q_u16(column_sums.as_ptr().add(8));
    let mut window0 = radius7_window0_sum_u16(column_sums, 0);
    let bit_weights = neon_mask_bit_weights_u16();

    while x + LANES * 8 <= interior_end {
        let base = x - RADIUS;
        let c0 = carry0;
        let c1 = carry1;
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);
        let (c6, c7) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 48);
        let (c8, c9) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 64);
        let (c10, c11) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 80);
        let (c12, c13) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 96);
        let (c14, c15) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 112);
        let (c16, c17) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 128);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 32), c4);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 40), c5);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 48), c6);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 56), c7);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 64), c8);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 72), c9);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 80), c10);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 88), c11);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 96), c12);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 104), c13);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 112), c14);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 120), c15);

        let (bits0, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(x)),
            window0,
            c0,
            c1,
            c2,
            c3,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES;
        let (bits1, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c2,
            c3,
            c4,
            c5,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 2;
        let (bits2, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c4,
            c5,
            c6,
            c7,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 3;
        let (bits3, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c6,
            c7,
            c8,
            c9,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 4;
        let (bits4, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c8,
            c9,
            c10,
            c11,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 5;
        let (bits5, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c10,
            c11,
            c12,
            c13,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 6;
        let (bits6, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c12,
            c13,
            c14,
            c15,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 7;
        let (bits7, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c14,
            c15,
            c16,
            c17,
            offset_minus_half_term,
            bit_weights,
        );
        append_bits64_compact_runs(
            bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48),
            x,
            run_start,
            runs,
        );
        append_bits64_compact_runs(
            bits4 | (bits5 << 16) | (bits6 << 32) | (bits7 << 48),
            x + 64,
            run_start,
            runs,
        );
        window0 = next_window0;

        carry0 = c16;
        carry1 = c17;
        x += LANES * 8;
    }

    while x + LANES * 4 <= interior_end {
        let base = x - RADIUS;
        let c0 = carry0;
        let c1 = carry1;
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);
        let (c6, c7) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 48);
        let (c8, c9) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 64);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 32), c4);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 40), c5);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 48), c6);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 56), c7);

        let (bits0, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(x)),
            window0,
            c0,
            c1,
            c2,
            c3,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES;
        let (bits1, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c2,
            c3,
            c4,
            c5,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 2;
        let (bits2, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c4,
            c5,
            c6,
            c7,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 3;
        let (bits3, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c6,
            c7,
            c8,
            c9,
            offset_minus_half_term,
            bit_weights,
        );
        append_bits64_compact_runs(
            bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48),
            x,
            run_start,
            runs,
        );
        window0 = next_window0;

        carry0 = c8;
        carry1 = c9;
        x += LANES * 4;
    }

    while x + LANES * 2 <= interior_end {
        let base = x - RADIUS;
        let c0 = carry0;
        let c1 = carry1;
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);

        let (bits0, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(x)),
            window0,
            c0,
            c1,
            c2,
            c3,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES;
        let (bits1, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c2,
            c3,
            c4,
            c5,
            offset_minus_half_term,
            bit_weights,
        );
        append_bits_compact_runs_len(bits0 | (bits1 << 16), 32, x, run_start, runs);
        window0 = next_window0;

        carry0 = c4;
        carry1 = c5;
        x += LANES * 2;
    }

    if x + LANES <= interior_end {
        let base = x - RADIUS;
        let c0 = carry0;
        let c1 = carry1;
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);

        let (bits, _) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(x)),
            window0,
            c0,
            c1,
            c2,
            c3,
            offset_minus_half_term,
            bit_weights,
        );
        append_bits_compact_runs_len(bits, 16, x, run_start, runs);
        x += LANES;
    }

    while x < interior_end {
        let window_sum = box_interior_window_sum::<RADIUS>(column_sums, x);
        let foreground =
            box_foreground::<RADIUS, true>(*src_data.get_unchecked(x), window_sum, 225, OFFSET);
        append_scalar_foreground_compact_run(foreground, x, run_start, runs);
        x += 1;
    }
    for edge_x in interior_end..WIDTH {
        let foreground = box_edge_foreground::<RADIUS, true>(src_data, column_sums, edge_x, OFFSET);
        append_scalar_foreground_compact_run(foreground, edge_x, run_start, runs);
    }
    if *run_start != usize::MAX {
        push_compact_run_reserved(
            runs,
            RowRun {
                start_x: *run_start as u16,
                end_x: WIDTH as u16,
            },
        );
        *run_start = usize::MAX;
    }
    WIDTH
}

#[inline(always)]
unsafe fn adaptive_mean_radius5_add_sub_threshold_row_compact_runs_shrn_stride1_core<
    const INVERT: bool,
    const FAST_INV_OFFSET8: bool,
>(
    src_data: &[u8],
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    width: usize,
    offset: u16,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    const RADIUS: usize = 5;
    const LANES: usize = 16;
    if width <= RADIUS * 2 {
        add_sub_u8_rows_to_u16_row_stride1_from(add_data, sub_data, column_sums, 0, width);
        return RADIUS.min(width);
    }

    let first_update_end = width.min(LANES);
    add_sub_u8_rows_to_u16_row_stride1_from(add_data, sub_data, column_sums, 0, first_update_end);

    let left_end = width.min(RADIUS);
    for edge_x in 0..left_end {
        let foreground = radius5_edge_foreground::<INVERT>(src_data, column_sums, edge_x, offset);
        append_scalar_foreground_compact_run(foreground, edge_x, run_start, runs);
    }

    let interior_end = width - RADIUS;
    let count = 121u16;
    let half_count = vdupq_n_u16(count / 2);
    let count_vec = vdupq_n_u16(count);
    let offset_term = vdupq_n_u16(offset.saturating_mul(count));
    let offset_minus_half_term =
        vdupq_n_u16(offset.saturating_mul(count).saturating_sub(count / 2));
    let mut x = RADIUS;
    let mut carry0 = vdupq_n_u16(0);
    let mut carry1 = vdupq_n_u16(0);
    let mut carry0_valid = false;
    let mut carry1_valid = false;
    if width >= 8 {
        carry0 = vld1q_u16(column_sums.as_ptr());
        carry0_valid = true;
    }
    if width >= 16 {
        carry1 = vld1q_u16(column_sums.as_ptr().add(8));
        carry1_valid = true;
    }
    let mut next_unstored = 0usize;
    let mut vector_block_seen = false;

    while x + LANES * 4 <= interior_end {
        let base = x - RADIUS;
        debug_assert_eq!(base, next_unstored);
        vector_block_seen = true;
        let c0 = if carry0_valid {
            carry0
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base)
        };
        let c1 = if carry1_valid {
            carry1
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base + 8)
        };
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);
        let (c6, c7) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 48);
        let (c8, c9) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 64);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 32), c4);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 40), c5);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 48), c6);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 56), c7);
        next_unstored = base + 64;

        let mask = adaptive_mean_radius5_mask_from_windows::<INVERT, FAST_INV_OFFSET8>(
            vld1q_u8(src_data.as_ptr().add(x)),
            c0,
            c1,
            c2,
            c3,
            half_count,
            count_vec,
            offset_term,
            offset_minus_half_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, x, run_start, runs);

        let next_x = x + LANES;
        let mask = adaptive_mean_radius5_mask_from_windows::<INVERT, FAST_INV_OFFSET8>(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            c2,
            c3,
            c4,
            c5,
            half_count,
            count_vec,
            offset_term,
            offset_minus_half_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);

        let next_x = x + LANES * 2;
        let mask = adaptive_mean_radius5_mask_from_windows::<INVERT, FAST_INV_OFFSET8>(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            c4,
            c5,
            c6,
            c7,
            half_count,
            count_vec,
            offset_term,
            offset_minus_half_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);

        let next_x = x + LANES * 3;
        let mask = adaptive_mean_radius5_mask_from_windows::<INVERT, FAST_INV_OFFSET8>(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            c6,
            c7,
            c8,
            c9,
            half_count,
            count_vec,
            offset_term,
            offset_minus_half_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);

        carry0 = c8;
        carry1 = c9;
        carry0_valid = true;
        carry1_valid = true;
        x += LANES * 4;
    }

    while x + LANES * 2 <= interior_end {
        let base = x - RADIUS;
        debug_assert_eq!(base, next_unstored);
        vector_block_seen = true;
        let c0 = if carry0_valid {
            carry0
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base)
        };
        let c1 = if carry1_valid {
            carry1
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base + 8)
        };
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        next_unstored = base + 32;

        let mask = adaptive_mean_radius5_mask_from_windows::<INVERT, FAST_INV_OFFSET8>(
            vld1q_u8(src_data.as_ptr().add(x)),
            c0,
            c1,
            c2,
            c3,
            half_count,
            count_vec,
            offset_term,
            offset_minus_half_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, x, run_start, runs);

        let next_x = x + LANES;
        let mask = adaptive_mean_radius5_mask_from_windows::<INVERT, FAST_INV_OFFSET8>(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            c2,
            c3,
            c4,
            c5,
            half_count,
            count_vec,
            offset_term,
            offset_minus_half_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);

        carry0 = c4;
        carry1 = c5;
        carry0_valid = true;
        carry1_valid = true;
        x += LANES * 2;
    }

    if x + LANES <= interior_end && x + 27 <= width {
        let base = x - RADIUS;
        debug_assert_eq!(base, next_unstored);
        vector_block_seen = true;
        let c0 = if carry0_valid {
            carry0_valid = false;
            carry0
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base)
        };
        let c1 = if carry1_valid {
            carry1_valid = false;
            carry1
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base + 8)
        };
        let c2 = add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base + 16);
        let c3 = add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base + 24);
        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        next_unstored = base + 32;

        let mask = adaptive_mean_radius5_mask_from_windows::<INVERT, FAST_INV_OFFSET8>(
            vld1q_u8(src_data.as_ptr().add(x)),
            c0,
            c1,
            c2,
            c3,
            half_count,
            count_vec,
            offset_term,
            offset_minus_half_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, x, run_start, runs);
        x += LANES;
    }

    if carry0_valid {
        vst1q_u16(column_sums.as_mut_ptr().add(next_unstored), carry0);
        next_unstored += 8;
    }
    if carry1_valid {
        vst1q_u16(column_sums.as_mut_ptr().add(next_unstored), carry1);
        next_unstored += 8;
    }
    if !vector_block_seen {
        next_unstored = first_update_end;
    }
    add_sub_u8_rows_to_u16_row_stride1_from(add_data, sub_data, column_sums, next_unstored, width);

    while x < interior_end {
        let window_sum = radius5_interior_window_sum(column_sums, x);
        let foreground =
            radius5_foreground::<INVERT>(*src_data.get_unchecked(x), window_sum, 121, offset);
        append_scalar_foreground_compact_run(foreground, x, run_start, runs);
        x += 1;
    }
    for edge_x in interior_end..width {
        let foreground = radius5_edge_foreground::<INVERT>(src_data, column_sums, edge_x, offset);
        append_scalar_foreground_compact_run(foreground, edge_x, run_start, runs);
    }
    if *run_start != usize::MAX {
        push_compact_run_reserved(
            runs,
            RowRun {
                start_x: *run_start as u16,
                end_x: width as u16,
            },
        );
        *run_start = usize::MAX;
    }
    width
}

#[inline(always)]
unsafe fn adaptive_mean_box_add_sub_threshold_row_compact_runs_shrn_stride1_core<
    const RADIUS: usize,
    const INVERT: bool,
>(
    src_data: &[u8],
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    width: usize,
    offset: u16,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    const LANES: usize = 16;
    if width <= RADIUS * 2 {
        add_sub_u8_rows_to_u16_row_stride1_from(add_data, sub_data, column_sums, 0, width);
        return RADIUS.min(width);
    }

    let first_update_end = width.min(LANES);
    add_sub_u8_rows_to_u16_row_stride1_from(add_data, sub_data, column_sums, 0, first_update_end);

    let left_end = width.min(RADIUS);
    for edge_x in 0..left_end {
        let foreground =
            box_edge_foreground::<RADIUS, INVERT>(src_data, column_sums, edge_x, offset);
        append_scalar_foreground_compact_run(foreground, edge_x, run_start, runs);
    }

    let interior_end = width - RADIUS;
    let full_width = RADIUS * 2 + 1;
    let count = (full_width * full_width) as u16;
    let half_count = vdupq_n_u16(count / 2);
    let count_vec = vdupq_n_u16(count);
    let offset_term = vdupq_n_u16(offset.saturating_mul(count));
    let use_bits64_emitter = RADIUS == 7 && INVERT && offset == 4;
    let bit_weights = neon_mask_bit_weights_u16();
    let mut x = RADIUS;
    let mut carry0 = vdupq_n_u16(0);
    let mut carry1 = vdupq_n_u16(0);
    let mut carry0_valid = false;
    let mut carry1_valid = false;
    if width >= 8 {
        carry0 = vld1q_u16(column_sums.as_ptr());
        carry0_valid = true;
    }
    if width >= 16 {
        carry1 = vld1q_u16(column_sums.as_ptr().add(8));
        carry1_valid = true;
    }
    let mut next_unstored = 0usize;
    let mut vector_block_seen = false;

    while x + LANES * 4 <= interior_end {
        let base = x - RADIUS;
        debug_assert_eq!(base, next_unstored);
        vector_block_seen = true;
        let c0 = if carry0_valid {
            carry0
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base)
        };
        let c1 = if carry1_valid {
            carry1
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base + 8)
        };
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);
        let (c6, c7) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 48);
        let (c8, c9) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 64);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 32), c4);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 40), c5);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 48), c6);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 56), c7);
        next_unstored = base + 64;

        if use_bits64_emitter {
            let bits0 = adaptive_mean_box_offset_bits_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(x)),
                c0,
                c1,
                c2,
                c3,
                half_count,
                count_vec,
                offset_term,
                bit_weights,
            );
            let next_x = x + LANES;
            let bits1 = adaptive_mean_box_offset_bits_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(next_x)),
                c2,
                c3,
                c4,
                c5,
                half_count,
                count_vec,
                offset_term,
                bit_weights,
            );
            let next_x = x + LANES * 2;
            let bits2 = adaptive_mean_box_offset_bits_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(next_x)),
                c4,
                c5,
                c6,
                c7,
                half_count,
                count_vec,
                offset_term,
                bit_weights,
            );
            let next_x = x + LANES * 3;
            let bits3 = adaptive_mean_box_offset_bits_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(next_x)),
                c6,
                c7,
                c8,
                c9,
                half_count,
                count_vec,
                offset_term,
                bit_weights,
            );
            append_bits64_compact_runs(
                bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48),
                x,
                run_start,
                runs,
            );
        } else {
            let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(x)),
                c0,
                c1,
                c2,
                c3,
                half_count,
                count_vec,
                offset_term,
            );
            let nibbles = vget_lane_u64(
                vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
                0,
            );
            append_nibble_mask_compact_runs(nibbles, x, run_start, runs);

            let next_x = x + LANES;
            let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(next_x)),
                c2,
                c3,
                c4,
                c5,
                half_count,
                count_vec,
                offset_term,
            );
            let nibbles = vget_lane_u64(
                vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
                0,
            );
            append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);

            let next_x = x + LANES * 2;
            let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(next_x)),
                c4,
                c5,
                c6,
                c7,
                half_count,
                count_vec,
                offset_term,
            );
            let nibbles = vget_lane_u64(
                vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
                0,
            );
            append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);

            let next_x = x + LANES * 3;
            let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(next_x)),
                c6,
                c7,
                c8,
                c9,
                half_count,
                count_vec,
                offset_term,
            );
            let nibbles = vget_lane_u64(
                vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
                0,
            );
            append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);
        }

        carry0 = c8;
        carry1 = c9;
        carry0_valid = true;
        carry1_valid = true;
        x += LANES * 4;
    }

    while x + LANES * 2 <= interior_end {
        let base = x - RADIUS;
        debug_assert_eq!(base, next_unstored);
        vector_block_seen = true;
        let c0 = if carry0_valid {
            carry0
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base)
        };
        let c1 = if carry1_valid {
            carry1
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base + 8)
        };
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        next_unstored = base + 32;

        if use_bits64_emitter {
            let bits0 = adaptive_mean_box_offset_bits_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(x)),
                c0,
                c1,
                c2,
                c3,
                half_count,
                count_vec,
                offset_term,
                bit_weights,
            );
            let next_x = x + LANES;
            let bits1 = adaptive_mean_box_offset_bits_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(next_x)),
                c2,
                c3,
                c4,
                c5,
                half_count,
                count_vec,
                offset_term,
                bit_weights,
            );
            append_bits_compact_runs_len(bits0 | (bits1 << 16), 32, x, run_start, runs);
        } else {
            let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(x)),
                c0,
                c1,
                c2,
                c3,
                half_count,
                count_vec,
                offset_term,
            );
            let nibbles = vget_lane_u64(
                vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
                0,
            );
            append_nibble_mask_compact_runs(nibbles, x, run_start, runs);

            let next_x = x + LANES;
            let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(next_x)),
                c2,
                c3,
                c4,
                c5,
                half_count,
                count_vec,
                offset_term,
            );
            let nibbles = vget_lane_u64(
                vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
                0,
            );
            append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);
        }

        carry0 = c4;
        carry1 = c5;
        carry0_valid = true;
        carry1_valid = true;
        x += LANES * 2;
    }

    if x + LANES <= interior_end && x + 27 <= width {
        let base = x - RADIUS;
        debug_assert_eq!(base, next_unstored);
        vector_block_seen = true;
        let c0 = if carry0_valid {
            carry0_valid = false;
            carry0
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base)
        };
        let c1 = if carry1_valid {
            carry1_valid = false;
            carry1
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base + 8)
        };
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        next_unstored = base + 32;

        if use_bits64_emitter {
            let bits = adaptive_mean_box_offset_bits_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(x)),
                c0,
                c1,
                c2,
                c3,
                half_count,
                count_vec,
                offset_term,
                bit_weights,
            );
            append_bits_compact_runs_len(bits, 16, x, run_start, runs);
        } else {
            let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(x)),
                c0,
                c1,
                c2,
                c3,
                half_count,
                count_vec,
                offset_term,
            );
            let nibbles = vget_lane_u64(
                vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
                0,
            );
            append_nibble_mask_compact_runs(nibbles, x, run_start, runs);
        }
        x += LANES;
    }

    if carry0_valid {
        vst1q_u16(column_sums.as_mut_ptr().add(next_unstored), carry0);
        next_unstored += 8;
    }
    if carry1_valid {
        vst1q_u16(column_sums.as_mut_ptr().add(next_unstored), carry1);
        next_unstored += 8;
    }
    if !vector_block_seen {
        next_unstored = first_update_end;
    }
    add_sub_u8_rows_to_u16_row_stride1_from(add_data, sub_data, column_sums, next_unstored, width);

    while x < interior_end {
        let window_sum = box_interior_window_sum::<RADIUS>(column_sums, x);
        let foreground = box_foreground::<RADIUS, INVERT>(
            *src_data.get_unchecked(x),
            window_sum,
            (full_width * full_width) as u32,
            offset,
        );
        append_scalar_foreground_compact_run(foreground, x, run_start, runs);
        x += 1;
    }
    for edge_x in interior_end..width {
        let foreground =
            box_edge_foreground::<RADIUS, INVERT>(src_data, column_sums, edge_x, offset);
        append_scalar_foreground_compact_run(foreground, edge_x, run_start, runs);
    }
    if *run_start != usize::MAX {
        push_compact_run_reserved(
            runs,
            RowRun {
                start_x: *run_start as u16,
                end_x: width as u16,
            },
        );
        *run_start = usize::MAX;
    }
    width
}

#[inline(always)]
unsafe fn radius5_interior_window_sum(column_sums: &[u16], x: usize) -> u32 {
    let start = x - 5;
    let mut sum = 0u32;
    let mut i = 0usize;
    while i < 11 {
        sum += u32::from(*column_sums.get_unchecked(start + i));
        i += 1;
    }
    sum
}

#[inline(always)]
unsafe fn box_interior_window_sum<const RADIUS: usize>(column_sums: &[u16], x: usize) -> u32 {
    let start = x - RADIUS;
    let count = RADIUS * 2 + 1;
    let mut sum = 0u32;
    let mut i = 0usize;
    while i < count {
        sum += u32::from(*column_sums.get_unchecked(start + i));
        i += 1;
    }
    sum
}

#[inline(always)]
unsafe fn radius5_edge_foreground<const INVERT: bool>(
    src_data: &[u8],
    column_sums: &[u16],
    x: usize,
    offset: u16,
) -> bool {
    let start = x.saturating_sub(5);
    let end = x.saturating_add(5).min(column_sums.len().saturating_sub(1));
    let mut sum = 0u32;
    let mut i = start;
    while i <= end {
        sum += u32::from(*column_sums.get_unchecked(i));
        i += 1;
    }
    let count = ((end - start + 1) * 11) as u32;
    radius5_foreground::<INVERT>(*src_data.get_unchecked(x), sum, count, offset)
}

#[inline(always)]
unsafe fn box_edge_foreground<const RADIUS: usize, const INVERT: bool>(
    src_data: &[u8],
    column_sums: &[u16],
    x: usize,
    offset: u16,
) -> bool {
    let start = x.saturating_sub(RADIUS);
    let end = x
        .saturating_add(RADIUS)
        .min(column_sums.len().saturating_sub(1));
    let mut sum = 0u32;
    let mut i = start;
    while i <= end {
        sum += u32::from(*column_sums.get_unchecked(i));
        i += 1;
    }
    let full_height = RADIUS * 2 + 1;
    let count = ((end - start + 1) * full_height) as u32;
    box_foreground::<RADIUS, INVERT>(*src_data.get_unchecked(x), sum, count, offset)
}

#[inline(always)]
fn radius5_foreground<const INVERT: bool>(
    src: u8,
    window_sum: u32,
    count: u32,
    offset: u16,
) -> bool {
    let src_term = u32::from(src)
        .saturating_mul(count)
        .saturating_add(u32::from(offset).saturating_mul(count));
    let threshold = window_sum.saturating_add(count / 2);
    if INVERT {
        threshold >= src_term
    } else {
        src_term > threshold
    }
}

#[inline(always)]
fn box_foreground<const RADIUS: usize, const INVERT: bool>(
    src: u8,
    window_sum: u32,
    count: u32,
    offset: u16,
) -> bool {
    let _ = RADIUS;
    let src_term = u32::from(src)
        .saturating_mul(count)
        .saturating_add(u32::from(offset).saturating_mul(count));
    let threshold = window_sum.saturating_add(count / 2);
    if INVERT {
        threshold >= src_term
    } else {
        src_term > threshold
    }
}

#[inline(always)]
fn append_scalar_foreground_compact_run(
    foreground: bool,
    x: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    if foreground {
        if *run_start == NO_RUN {
            *run_start = x;
        }
    } else if *run_start != NO_RUN {
        push_compact_run_reserved(
            runs,
            RowRun {
                start_x: *run_start as u16,
                end_x: x as u16,
            },
        );
        *run_start = NO_RUN;
    }
}

#[inline(always)]
fn append_scalar_foreground_compact_run_gap1(
    foreground: bool,
    x: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    if foreground {
        if *run_start == NO_RUN {
            *run_start = x;
        }
    } else if *run_start != NO_RUN {
        push_compact_run_reserved_gap1(
            runs,
            RowRun {
                start_x: *run_start as u16,
                end_x: x as u16,
            },
        );
        *run_start = NO_RUN;
    }
}

#[inline(always)]
unsafe fn sum_u16_window_u32(ptr: *const u16, len: usize) -> u32 {
    let mut sum = 0u32;
    for index in 0..len {
        sum += u32::from(*ptr.add(index));
    }
    sum
}

unsafe fn adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_core<
    const RADIUS: usize,
    const INVERT: bool,
>(
    mut load_src: impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    width: usize,
    offset: u16,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
    mask_row: &mut [u8],
) -> usize {
    const LANES: usize = 16;
    let full_width = RADIUS * 2 + 1;
    if width <= RADIUS * 2 || !(4..=7).contains(&RADIUS) {
        return RADIUS.min(width);
    }
    let interior_end = width.min(mask_row.len()).saturating_sub(RADIUS);
    let count = (full_width * full_width) as u16;
    let half_count = vdupq_n_u16(count / 2);
    let count_vec = vdupq_n_u16(count);
    let offset_term = vdupq_n_u16(offset.saturating_mul(count));
    let mut x = RADIUS;
    while x + LANES * 2 <= interior_end {
        let base = x - RADIUS;
        let c0 = vld1q_u16(column_sums.as_ptr().add(base));
        let c1 = vld1q_u16(column_sums.as_ptr().add(base + 8));
        let c2 = vld1q_u16(column_sums.as_ptr().add(base + 16));
        let c3 = vld1q_u16(column_sums.as_ptr().add(base + 24));
        let c4 = vld1q_u16(column_sums.as_ptr().add(base + 32));
        let c5 = vld1q_u16(column_sums.as_ptr().add(base + 40));

        let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
            load_src(x),
            c0,
            c1,
            c2,
            c3,
            half_count,
            count_vec,
            offset_term,
        );
        vst1q_u8(mask_row.as_mut_ptr().add(x), mask);
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, x, run_start, runs);

        let next_x = x + LANES;
        let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
            load_src(next_x),
            c2,
            c3,
            c4,
            c5,
            half_count,
            count_vec,
            offset_term,
        );
        vst1q_u8(mask_row.as_mut_ptr().add(next_x), mask);
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);

        x += LANES * 2;
    }
    while x + LANES <= interior_end {
        let base = x - RADIUS;
        let c0 = vld1q_u16(column_sums.as_ptr().add(base));
        let c1 = vld1q_u16(column_sums.as_ptr().add(base + 8));
        let c2 = vld1q_u16(column_sums.as_ptr().add(base + 16));
        let c3 = vld1q_u16(column_sums.as_ptr().add(base + 24));
        let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
            load_src(x),
            c0,
            c1,
            c2,
            c3,
            half_count,
            count_vec,
            offset_term,
        );
        vst1q_u8(mask_row.as_mut_ptr().add(x), mask);
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, x, run_start, runs);
        x += LANES;
    }
    x
}

#[inline(always)]
unsafe fn adaptive_mean_radius5_mask_from_windows<
    const INVERT: bool,
    const FAST_INV_OFFSET8: bool,
>(
    src: uint8x16_t,
    c0: uint16x8_t,
    c1: uint16x8_t,
    c2: uint16x8_t,
    c3: uint16x8_t,
    half_count: uint16x8_t,
    count_vec: uint16x8_t,
    offset_term: uint16x8_t,
    offset_minus_half_term: uint16x8_t,
) -> uint8x16_t {
    if FAST_INV_OFFSET8 {
        debug_assert!(INVERT);
        let lo_window = sum11_ext_u16(c0, c1, c2);
        let hi_window = sum11_ext_u16(c1, c2, c3);
        let src_lo = vaddq_u16(
            mul_u16_by_box_count::<5>(vmovl_u8(vget_low_u8(src)), count_vec),
            offset_minus_half_term,
        );
        let src_hi = vaddq_u16(
            mul_u16_by_box_count::<5>(vmovl_u8(vget_high_u8(src)), count_vec),
            offset_minus_half_term,
        );
        return vcombine_u8(
            vqmovn_u16(vcgeq_u16(lo_window, src_lo)),
            vqmovn_u16(vcgeq_u16(hi_window, src_hi)),
        );
    }
    adaptive_mean_box_offset_mask_from_windows::<5, INVERT>(
        src,
        c0,
        c1,
        c2,
        c3,
        half_count,
        count_vec,
        offset_term,
    )
}

#[inline(always)]
unsafe fn adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
    src: uint8x16_t,
    window0: u16,
    c0: uint16x8_t,
    c1: uint16x8_t,
    c2: uint16x8_t,
    c3: uint16x8_t,
    offset_minus_half_term: uint16x8_t,
    bit_weights: uint16x8_t,
) -> (u64, u16) {
    let (lo_window, hi_window, next_window0) =
        radius5_prefix_window_sums_u16(window0, c0, c1, c2, c3);
    let src_lo = vaddq_u16(
        mul_u16_by_121(vmovl_u8(vget_low_u8(src))),
        offset_minus_half_term,
    );
    let src_hi = vaddq_u16(
        mul_u16_by_121(vmovl_u8(vget_high_u8(src))),
        offset_minus_half_term,
    );
    let lo_bits = vaddvq_u16(vandq_u16(vcgeq_u16(lo_window, src_lo), bit_weights)) as u64;
    let hi_bits = vaddvq_u16(vandq_u16(vcgeq_u16(hi_window, src_hi), bit_weights)) as u64;
    (lo_bits | (hi_bits << 8), next_window0)
}

#[inline(always)]
unsafe fn adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
    src: uint8x16_t,
    window0: u16,
    c0: uint16x8_t,
    c1: uint16x8_t,
    c2: uint16x8_t,
    c3: uint16x8_t,
    offset_minus_half_term: uint16x8_t,
    bit_weights: uint16x8_t,
) -> (u64, u16) {
    let (lo_window, hi_window, next_window0) =
        radius7_prefix_window_sums_u16(window0, c0, c1, c2, c3);
    let src_lo = vaddq_u16(
        mul_u16_by_225(vmovl_u8(vget_low_u8(src))),
        offset_minus_half_term,
    );
    let src_hi = vaddq_u16(
        mul_u16_by_225(vmovl_u8(vget_high_u8(src))),
        offset_minus_half_term,
    );
    let lo_bits = vaddvq_u16(vandq_u16(vcgeq_u16(lo_window, src_lo), bit_weights)) as u64;
    let hi_bits = vaddvq_u16(vandq_u16(vcgeq_u16(hi_window, src_hi), bit_weights)) as u64;
    (lo_bits | (hi_bits << 8), next_window0)
}

unsafe fn radius5_prefix_window_sums_u16(
    window0: u16,
    c0: uint16x8_t,
    c1: uint16x8_t,
    c2: uint16x8_t,
    c3: uint16x8_t,
) -> (uint16x8_t, uint16x8_t, u16) {
    let d1_8 = vsubq_s16(
        vreinterpretq_s16_u16(vextq_u16::<3>(c1, c2)),
        vreinterpretq_s16_u16(c0),
    );
    let p1_8 = prefix_sum_i16x8(d1_8);
    let zero = vdupq_n_s16(0);
    let lo_offsets = vextq_s16::<7>(zero, p1_8);

    let d9_16 = vsubq_s16(
        vreinterpretq_s16_u16(vextq_u16::<3>(c2, c3)),
        vreinterpretq_s16_u16(c1),
    );
    let p9_16 = prefix_sum_i16x8(d9_16);
    let p8 = vdupq_n_s16(vgetq_lane_s16::<7>(p1_8));
    let hi_offsets = vaddq_s16(p8, vextq_s16::<7>(zero, p9_16));

    let base = vdupq_n_u16(window0);
    let next_window0 = (window0 as i32
        + vgetq_lane_s16::<7>(p1_8) as i32
        + vgetq_lane_s16::<7>(p9_16) as i32) as u16;
    (
        vaddq_u16(base, vreinterpretq_u16_s16(lo_offsets)),
        vaddq_u16(base, vreinterpretq_u16_s16(hi_offsets)),
        next_window0,
    )
}

unsafe fn radius7_prefix_window_sums_u16(
    window0: u16,
    c0: uint16x8_t,
    c1: uint16x8_t,
    c2: uint16x8_t,
    c3: uint16x8_t,
) -> (uint16x8_t, uint16x8_t, u16) {
    let d1_8 = vsubq_s16(
        vreinterpretq_s16_u16(vextq_u16::<7>(c1, c2)),
        vreinterpretq_s16_u16(c0),
    );
    let p1_8 = prefix_sum_i16x8(d1_8);
    let zero = vdupq_n_s16(0);
    let lo_offsets = vextq_s16::<7>(zero, p1_8);

    let d9_16 = vsubq_s16(
        vreinterpretq_s16_u16(vextq_u16::<7>(c2, c3)),
        vreinterpretq_s16_u16(c1),
    );
    let p9_16 = prefix_sum_i16x8(d9_16);
    let p8 = vdupq_n_s16(vgetq_lane_s16::<7>(p1_8));
    let hi_offsets = vaddq_s16(p8, vextq_s16::<7>(zero, p9_16));

    let base = vdupq_n_u16(window0);
    let next_window0 = (window0 as i32
        + vgetq_lane_s16::<7>(p1_8) as i32
        + vgetq_lane_s16::<7>(p9_16) as i32) as u16;
    (
        vaddq_u16(base, vreinterpretq_u16_s16(lo_offsets)),
        vaddq_u16(base, vreinterpretq_u16_s16(hi_offsets)),
        next_window0,
    )
}

#[inline(always)]
unsafe fn prefix_sum_i16x8(values: int16x8_t) -> int16x8_t {
    let zero = vdupq_n_s16(0);
    let values = vaddq_s16(values, vextq_s16::<7>(zero, values));
    let values = vaddq_s16(values, vextq_s16::<6>(zero, values));
    vaddq_s16(values, vextq_s16::<4>(zero, values))
}

#[inline(always)]
unsafe fn radius5_window0_sum_u16(column_sums: &[u16], base: usize) -> u16 {
    let ptr = column_sums.as_ptr().add(base);
    *ptr.add(0)
        + *ptr.add(1)
        + *ptr.add(2)
        + *ptr.add(3)
        + *ptr.add(4)
        + *ptr.add(5)
        + *ptr.add(6)
        + *ptr.add(7)
        + *ptr.add(8)
        + *ptr.add(9)
        + *ptr.add(10)
}

#[inline(always)]
unsafe fn radius7_window0_sum_u16(column_sums: &[u16], base: usize) -> u16 {
    let ptr = column_sums.as_ptr().add(base);
    *ptr.add(0)
        + *ptr.add(1)
        + *ptr.add(2)
        + *ptr.add(3)
        + *ptr.add(4)
        + *ptr.add(5)
        + *ptr.add(6)
        + *ptr.add(7)
        + *ptr.add(8)
        + *ptr.add(9)
        + *ptr.add(10)
        + *ptr.add(11)
        + *ptr.add(12)
        + *ptr.add(13)
        + *ptr.add(14)
}

#[inline(always)]
unsafe fn adaptive_mean_box_offset_mask_from_windows<const RADIUS: usize, const INVERT: bool>(
    src: uint8x16_t,
    c0: uint16x8_t,
    c1: uint16x8_t,
    c2: uint16x8_t,
    c3: uint16x8_t,
    half_count: uint16x8_t,
    count_vec: uint16x8_t,
    offset_term: uint16x8_t,
) -> uint8x16_t {
    let lo_window = sum_ext_width_u16::<RADIUS>(c0, c1, c2);
    let hi_window = sum_ext_width_u16::<RADIUS>(c1, c2, c3);
    let src_lo = vaddq_u16(
        mul_u16_by_box_count::<RADIUS>(vmovl_u8(vget_low_u8(src)), count_vec),
        offset_term,
    );
    let src_hi = vaddq_u16(
        mul_u16_by_box_count::<RADIUS>(vmovl_u8(vget_high_u8(src)), count_vec),
        offset_term,
    );
    let lo_threshold = vaddq_u16(lo_window, half_count);
    let hi_threshold = vaddq_u16(hi_window, half_count);
    let (mask_lo, mask_hi) = if INVERT {
        (
            vcgeq_u16(lo_threshold, src_lo),
            vcgeq_u16(hi_threshold, src_hi),
        )
    } else {
        (
            vcgtq_u16(src_lo, lo_threshold),
            vcgtq_u16(src_hi, hi_threshold),
        )
    };
    vcombine_u8(vqmovn_u16(mask_lo), vqmovn_u16(mask_hi))
}

#[inline(always)]
unsafe fn adaptive_mean_box_offset_bits_from_windows<const RADIUS: usize, const INVERT: bool>(
    src: uint8x16_t,
    c0: uint16x8_t,
    c1: uint16x8_t,
    c2: uint16x8_t,
    c3: uint16x8_t,
    half_count: uint16x8_t,
    count_vec: uint16x8_t,
    offset_term: uint16x8_t,
    bit_weights: uint16x8_t,
) -> u64 {
    let lo_window = sum_ext_width_u16::<RADIUS>(c0, c1, c2);
    let hi_window = sum_ext_width_u16::<RADIUS>(c1, c2, c3);
    let src_lo = vaddq_u16(
        mul_u16_by_box_count::<RADIUS>(vmovl_u8(vget_low_u8(src)), count_vec),
        offset_term,
    );
    let src_hi = vaddq_u16(
        mul_u16_by_box_count::<RADIUS>(vmovl_u8(vget_high_u8(src)), count_vec),
        offset_term,
    );
    let lo_threshold = vaddq_u16(lo_window, half_count);
    let hi_threshold = vaddq_u16(hi_window, half_count);
    let (mask_lo, mask_hi) = if INVERT {
        (
            vcgeq_u16(lo_threshold, src_lo),
            vcgeq_u16(hi_threshold, src_hi),
        )
    } else {
        (
            vcgtq_u16(src_lo, lo_threshold),
            vcgtq_u16(src_hi, hi_threshold),
        )
    };
    let lo_bits = vaddvq_u16(vandq_u16(mask_lo, bit_weights)) as u64;
    let hi_bits = vaddvq_u16(vandq_u16(mask_hi, bit_weights)) as u64;
    lo_bits | (hi_bits << 8)
}

#[inline(always)]
unsafe fn adaptive_mean_box_offset_threshold_row_bitmask_shrn_core<
    const RADIUS: usize,
    const INVERT: bool,
>(
    mut load_src: impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    width: usize,
    offset: u16,
    row_words: &mut [u64],
) -> usize {
    const LANES: usize = 16;
    let full_width = RADIUS * 2 + 1;
    if width <= RADIUS * 2 || !(4..=7).contains(&RADIUS) {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let count = (full_width * full_width) as u16;
    let half_count = vdupq_n_u16(count / 2);
    let count_vec = vdupq_n_u16(count);
    let offset_term = vdupq_n_u16(offset.saturating_mul(count));
    let mut x = RADIUS;
    let mut carry = 0u64;
    let mut word_index = 0usize;
    let first_word = *row_words.as_ptr();
    while x + 64 <= interior_end {
        let bits0 = adaptive_mean_box_offset_threshold_16_bits::<RADIUS, INVERT>(
            &mut load_src,
            column_sums,
            x,
            count_vec,
            offset_term,
            half_count,
        );
        let bits1 = adaptive_mean_box_offset_threshold_16_bits::<RADIUS, INVERT>(
            &mut load_src,
            column_sums,
            x + 16,
            count_vec,
            offset_term,
            half_count,
        );
        let bits2 = adaptive_mean_box_offset_threshold_16_bits::<RADIUS, INVERT>(
            &mut load_src,
            column_sums,
            x + 32,
            count_vec,
            offset_term,
            half_count,
        );
        let bits3 = adaptive_mean_box_offset_threshold_16_bits::<RADIUS, INVERT>(
            &mut load_src,
            column_sums,
            x + 48,
            count_vec,
            offset_term,
            half_count,
        );
        let bits = bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48);
        let mut word = carry | (bits << RADIUS);
        if word_index == 0 {
            word |= first_word;
        }
        *row_words.as_mut_ptr().add(word_index) = word;
        carry = bits >> (64 - RADIUS);
        word_index += 1;
        x += 64;
    }
    if carry != 0 {
        if word_index == 0 {
            *row_words.as_mut_ptr().add(word_index) |= carry;
        } else {
            *row_words.as_mut_ptr().add(word_index) = carry;
        }
    }
    while x + LANES <= interior_end {
        let bits = adaptive_mean_box_offset_threshold_16_bits::<RADIUS, INVERT>(
            &mut load_src,
            column_sums,
            x,
            count_vec,
            offset_term,
            half_count,
        );
        or_row_bits_unchecked(row_words, x, bits);
        x += LANES;
    }
    x
}

#[inline(always)]
unsafe fn adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_core<const INVERT: bool>(
    mut load_src: impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    width: usize,
    offset: u16,
    row_words: &mut [u64],
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = vdupq_n_u16(24);
    let offset_term = vdupq_n_u16(offset.saturating_mul(49));
    let mut x = RADIUS;
    let mut carry = 0u64;
    let mut word_index = 0usize;
    let first_word = *row_words.as_ptr();
    while x + 64 <= interior_end {
        let bits0 = adaptive_mean_radius3_offset_threshold_16_bits::<INVERT>(
            &mut load_src,
            column_sums,
            x,
            offset_term,
            half_count,
        );
        let bits1 = adaptive_mean_radius3_offset_threshold_16_bits::<INVERT>(
            &mut load_src,
            column_sums,
            x + 16,
            offset_term,
            half_count,
        );
        let bits2 = adaptive_mean_radius3_offset_threshold_16_bits::<INVERT>(
            &mut load_src,
            column_sums,
            x + 32,
            offset_term,
            half_count,
        );
        let bits3 = adaptive_mean_radius3_offset_threshold_16_bits::<INVERT>(
            &mut load_src,
            column_sums,
            x + 48,
            offset_term,
            half_count,
        );
        let bits = bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48);
        let mut word = carry | (bits << RADIUS);
        if word_index == 0 {
            word |= first_word;
        }
        *row_words.as_mut_ptr().add(word_index) = word;
        carry = bits >> (64 - RADIUS);
        word_index += 1;
        x += 64;
    }
    if carry != 0 {
        if word_index == 0 {
            *row_words.as_mut_ptr().add(word_index) |= carry;
        } else {
            *row_words.as_mut_ptr().add(word_index) = carry;
        }
    }
    while x + 16 <= interior_end {
        let bits = adaptive_mean_radius3_offset_threshold_16_bits::<INVERT>(
            &mut load_src,
            column_sums,
            x,
            offset_term,
            half_count,
        );
        or_row_bits_unchecked(row_words, x, bits);
        x += 16;
    }
    x
}

#[inline(always)]
unsafe fn adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_stride1_inv_core(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    row_words: &mut [u64],
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = vdupq_n_u16(24);
    let offset_term = vdupq_n_u16(offset.saturating_mul(49));
    let mut x = RADIUS;
    let mut carry = 0u64;
    let mut word_index = 0usize;
    let first_word = *row_words.as_ptr();
    while x + 64 <= interior_end {
        let bits0 = adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
            src_data,
            column_sums,
            x,
            offset_term,
            half_count,
        );
        let bits1 = adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
            src_data,
            column_sums,
            x + 16,
            offset_term,
            half_count,
        );
        let bits2 = adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
            src_data,
            column_sums,
            x + 32,
            offset_term,
            half_count,
        );
        let bits3 = adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
            src_data,
            column_sums,
            x + 48,
            offset_term,
            half_count,
        );
        let bits = bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48);
        let mut word = carry | (bits << RADIUS);
        if word_index == 0 {
            word |= first_word;
        }
        *row_words.as_mut_ptr().add(word_index) = word;
        carry = bits >> (64 - RADIUS);
        word_index += 1;
        x += 64;
    }
    if carry != 0 {
        if word_index == 0 {
            *row_words.as_mut_ptr().add(word_index) |= carry;
        } else {
            *row_words.as_mut_ptr().add(word_index) = carry;
        }
    }
    while x + 16 <= interior_end {
        let bits = adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
            src_data,
            column_sums,
            x,
            offset_term,
            half_count,
        );
        or_row_bits_unchecked(row_words, x, bits);
        x += 16;
    }
    x
}

#[inline(always)]
unsafe fn adaptive_mean_radius3_offset5_threshold_row_bitmask_shrn_stride1_inv_core(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    row_words: &mut [u64],
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = vdupq_n_u16(24);
    let offset_term = vdupq_n_u16(294);
    let mut x = RADIUS;
    let mut carry = 0u64;
    let mut word_index = 0usize;
    let first_word = *row_words.as_ptr();
    while x + 64 <= interior_end {
        let bits0 = adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
            src_data,
            column_sums,
            x,
            offset_term,
            half_count,
        );
        let bits1 = adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
            src_data,
            column_sums,
            x + 16,
            offset_term,
            half_count,
        );
        let bits2 = adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
            src_data,
            column_sums,
            x + 32,
            offset_term,
            half_count,
        );
        let bits3 = adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
            src_data,
            column_sums,
            x + 48,
            offset_term,
            half_count,
        );
        let bits = bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48);
        let mut word = carry | (bits << RADIUS);
        if word_index == 0 {
            word |= first_word;
        }
        *row_words.as_mut_ptr().add(word_index) = word;
        carry = bits >> (64 - RADIUS);
        word_index += 1;
        x += 64;
    }
    if carry != 0 {
        if word_index == 0 {
            *row_words.as_mut_ptr().add(word_index) |= carry;
        } else {
            *row_words.as_mut_ptr().add(word_index) = carry;
        }
    }
    while x + 16 <= interior_end {
        let bits = adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
            src_data,
            column_sums,
            x,
            offset_term,
            half_count,
        );
        or_row_bits_unchecked(row_words, x, bits);
        x += 16;
    }
    x
}

#[inline(always)]
unsafe fn adaptive_mean_radius3_offset_threshold_16_bits<const INVERT: bool>(
    load_src: &mut impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    x: usize,
    offset_term: uint16x8_t,
    half_count: uint16x8_t,
) -> u64 {
    let c0 = vld1q_u16(column_sums.as_ptr().add(x - 3));
    let c1 = vld1q_u16(column_sums.as_ptr().add(x + 5));
    let c2 = vld1q_u16(column_sums.as_ptr().add(x + 13));
    let lo_window = sum7_ext_u16(c0, c1);
    let hi_window = sum7_ext_u16(c1, c2);
    let src = load_src(x);
    let src_lo = vaddq_u16(mul_u16_by_49(vmovl_u8(vget_low_u8(src))), offset_term);
    let src_hi = vaddq_u16(mul_u16_by_49(vmovl_u8(vget_high_u8(src))), offset_term);
    let lo_threshold = vaddq_u16(lo_window, half_count);
    let hi_threshold = vaddq_u16(hi_window, half_count);
    let (mask_lo, mask_hi) = if INVERT {
        (
            vcgeq_u16(lo_threshold, src_lo),
            vcgeq_u16(hi_threshold, src_hi),
        )
    } else {
        (
            vcgtq_u16(src_lo, lo_threshold),
            vcgtq_u16(src_hi, hi_threshold),
        )
    };
    let mask = vcombine_u8(vqmovn_u16(mask_lo), vqmovn_u16(mask_hi));
    let nibbles = vget_lane_u64(
        vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
        0,
    );
    nibble_mask_to_bits(nibbles)
}

#[inline(always)]
unsafe fn adaptive_mean_box_offset_threshold_16_bits<const RADIUS: usize, const INVERT: bool>(
    load_src: &mut impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    x: usize,
    count_vec: uint16x8_t,
    offset_term: uint16x8_t,
    half_count: uint16x8_t,
) -> u64 {
    let base = x - RADIUS;
    let c0 = vld1q_u16(column_sums.as_ptr().add(base));
    let c1 = vld1q_u16(column_sums.as_ptr().add(base + 8));
    let c2 = vld1q_u16(column_sums.as_ptr().add(base + 16));
    let c3 = vld1q_u16(column_sums.as_ptr().add(base + 24));
    let lo_window = sum_ext_width_u16::<RADIUS>(c0, c1, c2);
    let hi_window = sum_ext_width_u16::<RADIUS>(c1, c2, c3);
    let src = load_src(x);
    let src_lo = vaddq_u16(
        mul_u16_by_box_count::<RADIUS>(vmovl_u8(vget_low_u8(src)), count_vec),
        offset_term,
    );
    let src_hi = vaddq_u16(
        mul_u16_by_box_count::<RADIUS>(vmovl_u8(vget_high_u8(src)), count_vec),
        offset_term,
    );
    let lo_threshold = vaddq_u16(lo_window, half_count);
    let hi_threshold = vaddq_u16(hi_window, half_count);
    let (mask_lo, mask_hi) = if INVERT {
        (
            vcgeq_u16(lo_threshold, src_lo),
            vcgeq_u16(hi_threshold, src_hi),
        )
    } else {
        (
            vcgtq_u16(src_lo, lo_threshold),
            vcgtq_u16(src_hi, hi_threshold),
        )
    };
    let mask = vcombine_u8(vqmovn_u16(mask_lo), vqmovn_u16(mask_hi));
    let nibbles = vget_lane_u64(
        vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
        0,
    );
    nibble_mask_to_bits(nibbles)
}

#[inline(always)]
unsafe fn adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
    src_data: &[u8],
    column_sums: &[u16],
    x: usize,
    offset_term: uint16x8_t,
    half_count: uint16x8_t,
) -> u64 {
    let c0 = vld1q_u16(column_sums.as_ptr().add(x - 3));
    let c1 = vld1q_u16(column_sums.as_ptr().add(x + 5));
    let c2 = vld1q_u16(column_sums.as_ptr().add(x + 13));
    let lo_window = sum7_ext_u16(c0, c1);
    let hi_window = sum7_ext_u16(c1, c2);
    let src = vld1q_u8(src_data.as_ptr().add(x));
    let src_lo = vaddq_u16(mul_u16_by_49(vmovl_u8(vget_low_u8(src))), offset_term);
    let src_hi = vaddq_u16(mul_u16_by_49(vmovl_u8(vget_high_u8(src))), offset_term);
    let lo_threshold = vaddq_u16(lo_window, half_count);
    let hi_threshold = vaddq_u16(hi_window, half_count);
    let mask = vcombine_u8(
        vqmovn_u16(vcgeq_u16(lo_threshold, src_lo)),
        vqmovn_u16(vcgeq_u16(hi_threshold, src_hi)),
    );
    let nibbles = vget_lane_u64(
        vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
        0,
    );
    nibble_mask_to_bits(nibbles)
}

#[inline(always)]
fn append_nibble_mask_runs(
    nibbles: u64,
    x_start: usize,
    y: u32,
    run_start: &mut usize,
    runs: &mut Vec<BinaryRun>,
) {
    const NO_RUN: usize = usize::MAX;
    const ALL_FOREGROUND_NIBBLES: u64 = 0x0f0f_0f0f_0f0f_0f0f;
    const ALL_FOREGROUND_PACKED_BYTES: u64 = u64::MAX;
    if nibbles == 0 {
        if *run_start != NO_RUN {
            push_binary_run_reserved(
                runs,
                BinaryRun {
                    y,
                    start_x: *run_start as u32,
                    end_x: x_start as u32,
                },
            );
            *run_start = NO_RUN;
        }
        return;
    }
    if nibbles == ALL_FOREGROUND_NIBBLES || nibbles == ALL_FOREGROUND_PACKED_BYTES {
        if *run_start == NO_RUN {
            *run_start = x_start;
        }
        return;
    }
    let mut transitions = nibbles ^ ((nibbles << 4) | if *run_start != NO_RUN { 0xf } else { 0 });
    transitions &= 0x1111_1111_1111_1111;
    let mut in_run = *run_start != NO_RUN;
    while transitions != 0 {
        let bit = transitions.trailing_zeros() as usize;
        let offset = bit >> 2;
        let x = x_start + offset;
        if in_run {
            push_binary_run_reserved(
                runs,
                BinaryRun {
                    y,
                    start_x: *run_start as u32,
                    end_x: x as u32,
                },
            );
            *run_start = NO_RUN;
        } else {
            *run_start = x;
        }
        in_run = !in_run;
        transitions &= transitions - 1;
    }
}

#[inline(always)]
fn append_nibble_mask_compact_runs(
    nibbles: u64,
    x_start: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    const ALL_FOREGROUND_NIBBLES: u64 = 0x0f0f_0f0f_0f0f_0f0f;
    const ALL_FOREGROUND_PACKED_BYTES: u64 = u64::MAX;
    if nibbles == 0 {
        if *run_start != NO_RUN {
            push_compact_run_reserved(
                runs,
                RowRun {
                    start_x: *run_start as u16,
                    end_x: x_start as u16,
                },
            );
            *run_start = NO_RUN;
        }
        return;
    }
    if nibbles == ALL_FOREGROUND_NIBBLES || nibbles == ALL_FOREGROUND_PACKED_BYTES {
        if *run_start == NO_RUN {
            *run_start = x_start;
        }
        return;
    }
    let mut transitions = nibbles ^ ((nibbles << 4) | if *run_start != NO_RUN { 0xf } else { 0 });
    transitions &= 0x1111_1111_1111_1111;
    let mut in_run = *run_start != NO_RUN;
    while transitions != 0 {
        let bit = transitions.trailing_zeros() as usize;
        let offset = bit >> 2;
        let x = x_start + offset;
        if in_run {
            push_compact_run_reserved(
                runs,
                RowRun {
                    start_x: *run_start as u16,
                    end_x: x as u16,
                },
            );
            *run_start = NO_RUN;
        } else {
            *run_start = x;
        }
        in_run = !in_run;
        transitions &= transitions - 1;
    }
}

#[inline(always)]
unsafe fn neon_mask_bit_weights_u16() -> uint16x8_t {
    const BIT_WEIGHTS: [u16; 8] = [1, 2, 4, 8, 16, 32, 64, 128];
    vld1q_u16(BIT_WEIGHTS.as_ptr())
}

#[inline(always)]
fn append_bits64_compact_runs_gap1(
    mut bits: u64,
    x_start: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    if bits == 0 {
        if *run_start != NO_RUN {
            push_compact_run_reserved_gap1(
                runs,
                RowRun {
                    start_x: *run_start as u16,
                    end_x: x_start as u16,
                },
            );
            *run_start = NO_RUN;
        }
        return;
    }
    if bits == u64::MAX {
        if *run_start == NO_RUN {
            *run_start = x_start;
        }
        return;
    }
    bits = close_small_bit_gaps_2(bits);
    let mut local_run_start = *run_start;
    let mut in_run = local_run_start != NO_RUN;
    let mut transitions = bits ^ ((bits << 1) | if in_run { 1 } else { 0 });
    while transitions != 0 {
        let offset = transitions.trailing_zeros() as usize;
        let x = x_start + offset;
        if in_run {
            push_compact_run_reserved_gap1(
                runs,
                RowRun {
                    start_x: local_run_start as u16,
                    end_x: x as u16,
                },
            );
            local_run_start = NO_RUN;
        } else {
            local_run_start = x;
        }
        in_run = !in_run;
        transitions &= transitions - 1;
    }
    *run_start = local_run_start;
}

#[inline(always)]
fn append_two_bits16_compact_runs_gap1(
    bits0: u64,
    bits1: u64,
    x_start: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    let bits0 = close_small_bit_gaps_2(bits0) & 0xffff;
    let bits1 = close_small_bit_gaps_2(bits1) & 0xffff;
    append_bits_compact_runs_gap1_len(bits0 | (bits1 << 16), 32, x_start, run_start, runs);
}

#[inline(always)]
fn append_bits64_compact_runs(
    bits: u64,
    x_start: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    if bits == 0 {
        if *run_start != NO_RUN {
            push_compact_run_reserved(
                runs,
                RowRun {
                    start_x: *run_start as u16,
                    end_x: x_start as u16,
                },
            );
            *run_start = NO_RUN;
        }
        return;
    }
    if bits == u64::MAX {
        if *run_start == NO_RUN {
            *run_start = x_start;
        }
        return;
    }
    let mut local_run_start = *run_start;
    let mut in_run = local_run_start != NO_RUN;
    let mut transitions = bits ^ ((bits << 1) | if in_run { 1 } else { 0 });
    while transitions != 0 {
        let offset = transitions.trailing_zeros() as usize;
        let x = x_start + offset;
        if in_run {
            push_compact_run_reserved(
                runs,
                RowRun {
                    start_x: local_run_start as u16,
                    end_x: x as u16,
                },
            );
            local_run_start = NO_RUN;
        } else {
            local_run_start = x;
        }
        in_run = !in_run;
        transitions &= transitions - 1;
    }
    *run_start = local_run_start;
}

#[inline(always)]
fn append_bits_compact_runs_gap1_len(
    bits: u64,
    len: usize,
    x_start: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    debug_assert!(len > 0 && len < 64);
    let valid_mask = (1u64 << len) - 1;
    let bits = bits & valid_mask;
    if bits == 0 {
        if *run_start != NO_RUN {
            push_compact_run_reserved_gap1(
                runs,
                RowRun {
                    start_x: *run_start as u16,
                    end_x: x_start as u16,
                },
            );
            *run_start = NO_RUN;
        }
        return;
    }
    if bits == valid_mask {
        if *run_start == NO_RUN {
            *run_start = x_start;
        }
        return;
    }
    let mut local_run_start = *run_start;
    let mut in_run = local_run_start != NO_RUN;
    let mut transitions = (bits ^ ((bits << 1) | if in_run { 1 } else { 0 })) & valid_mask;
    while transitions != 0 {
        let offset = transitions.trailing_zeros() as usize;
        let x = x_start + offset;
        if in_run {
            push_compact_run_reserved_gap1(
                runs,
                RowRun {
                    start_x: local_run_start as u16,
                    end_x: x as u16,
                },
            );
            local_run_start = NO_RUN;
        } else {
            local_run_start = x;
        }
        in_run = !in_run;
        transitions &= transitions - 1;
    }
    *run_start = local_run_start;
}

#[inline(always)]
fn append_bits_compact_runs_len(
    bits: u64,
    len: usize,
    x_start: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    debug_assert!(len > 0 && len < 64);
    let valid_mask = (1u64 << len) - 1;
    let bits = bits & valid_mask;
    if bits == 0 {
        if *run_start != NO_RUN {
            push_compact_run_reserved(
                runs,
                RowRun {
                    start_x: *run_start as u16,
                    end_x: x_start as u16,
                },
            );
            *run_start = NO_RUN;
        }
        return;
    }
    if bits == valid_mask {
        if *run_start == NO_RUN {
            *run_start = x_start;
        }
        return;
    }
    let mut local_run_start = *run_start;
    let mut in_run = local_run_start != NO_RUN;
    let mut transitions = (bits ^ ((bits << 1) | if in_run { 1 } else { 0 })) & valid_mask;
    while transitions != 0 {
        let offset = transitions.trailing_zeros() as usize;
        let x = x_start + offset;
        if in_run {
            push_compact_run_reserved(
                runs,
                RowRun {
                    start_x: local_run_start as u16,
                    end_x: x as u16,
                },
            );
            local_run_start = NO_RUN;
        } else {
            local_run_start = x;
        }
        in_run = !in_run;
        transitions &= transitions - 1;
    }
    *run_start = local_run_start;
}

#[inline(always)]
fn close_small_bit_gaps_2(bits: u64) -> u64 {
    let one_gap = (bits << 1) & (bits >> 1);
    let two_gap_left = (bits << 1) & (bits >> 2);
    let two_gap_right = (bits << 2) & (bits >> 1);
    bits | one_gap | two_gap_left | two_gap_right
}

fn nibble_mask_to_bits(nibbles: u64) -> u64 {
    let mut packed = (nibbles & 0x0101_0101_0101_0101) | ((nibbles >> 3) & 0x0202_0202_0202_0202);
    packed = (packed | (packed >> 6)) & 0x0f0f_0f0f_0f0f_0f0f;
    packed = (packed | (packed >> 12)) & 0x00ff_00ff_00ff_00ff;
    packed = (packed | (packed >> 24)) & 0x0000_ffff_0000_ffff;
    (packed | (packed >> 48)) & 0x0000_0000_0000_ffff
}

#[inline(always)]
unsafe fn or_row_bits_unchecked(row_words: &mut [u64], x: usize, bits: u64) {
    let word_index = x >> 6;
    let shift = x & 63;
    let words = row_words.as_mut_ptr();
    *words.add(word_index) |= bits << shift;
    if shift > 48 {
        *words.add(word_index + 1) |= bits >> (64 - shift);
    }
}

#[inline(always)]
fn push_binary_run_reserved(runs: &mut Vec<BinaryRun>, run: BinaryRun) {
    if runs.len() < runs.capacity() {
        unsafe {
            let len = runs.len();
            runs.as_mut_ptr().add(len).write(run);
            runs.set_len(len + 1);
        }
    } else {
        runs.push(run);
    }
}

#[inline(always)]
fn push_compact_run_reserved(runs: &mut CompactRunImage, run: RowRun) {
    debug_assert!(!run.is_empty());
    debug_assert!(u32::from(run.end_x) <= runs.width);
    if runs.runs.len() < runs.runs.capacity() {
        unsafe {
            let len = runs.runs.len();
            runs.runs.as_mut_ptr().add(len).write(run);
            runs.runs.set_len(len + 1);
        }
    } else {
        runs.runs.push(run);
    }
}

#[inline(always)]
fn push_compact_run_reserved_gap1(runs: &mut CompactRunImage, run: RowRun) {
    const MAX_HORIZONTAL_GAP: u32 = 2;
    debug_assert!(!run.is_empty());
    debug_assert!(u32::from(run.end_x) <= runs.width);
    let len = runs.runs.len();
    if len > runs.current_row_start {
        unsafe {
            let last = runs.runs.get_unchecked_mut(len - 1);
            if u32::from(run.start_x) <= u32::from(last.end_x) + MAX_HORIZONTAL_GAP {
                if run.end_x > last.end_x {
                    last.end_x = run.end_x;
                }
                return;
            }
        }
    }
    if len < runs.runs.capacity() {
        unsafe {
            runs.runs.as_mut_ptr().add(len).write(run);
            runs.runs.set_len(len + 1);
        }
    } else {
        runs.runs.push(run);
    }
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
    let mut x = RADIUS;
    while x + 16 <= interior_end {
        let c0 = vld1q_u16(column_sums.as_ptr().add(x - 3));
        let c1 = vld1q_u16(column_sums.as_ptr().add(x + 5));
        let c2 = vld1q_u16(column_sums.as_ptr().add(x + 13));
        let lo_window = sum7_ext_u16(c0, c1);
        let hi_window = sum7_ext_u16(c1, c2);
        let src = load_src(x);
        let src_lo = vaddq_u16(mul_u16_by_49(vmovl_u8(vget_low_u8(src))), offset_term);
        let src_hi = vaddq_u16(mul_u16_by_49(vmovl_u8(vget_high_u8(src))), offset_term);
        let lo_threshold = vaddq_u16(lo_window, half_count);
        let hi_threshold = vaddq_u16(hi_window, half_count);
        let (mask_lo, mask_hi) = match polarity {
            ThresholdPolarity::Binary => (
                vcgtq_u16(src_lo, lo_threshold),
                vcgtq_u16(src_hi, hi_threshold),
            ),
            ThresholdPolarity::BinaryInv => (
                vcgeq_u16(lo_threshold, src_lo),
                vcgeq_u16(hi_threshold, src_hi),
            ),
        };
        let mask = vcombine_u8(vqmovn_u16(mask_lo), vqmovn_u16(mask_hi));
        vst1q_u8(dst_data.as_mut_ptr().add(x), mask);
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
    let delta_lo = vsubl_u8(vget_low_u8(add_values), vget_low_u8(sub_values));
    let delta_hi = vsubl_high_u8(add_values, sub_values);
    vst1q_u16(
        column_sums.as_mut_ptr().add(x),
        vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x)), delta_lo),
    );
    vst1q_u16(
        column_sums.as_mut_ptr().add(x + 8),
        vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x + 8)), delta_hi),
    );
}

#[inline(always)]
unsafe fn add_sub_u8x8_to_u16_vec(
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &[u16],
    x: usize,
) -> uint16x8_t {
    let add = vld1_u8(add_data.as_ptr().add(x));
    let sub = vld1_u8(sub_data.as_ptr().add(x));
    let delta = vsubl_u8(add, sub);
    vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x)), delta)
}

#[inline(always)]
unsafe fn add_sub_u8x16_to_u16_pair_vec(
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &[u16],
    x: usize,
) -> (uint16x8_t, uint16x8_t) {
    let add = vld1q_u8(add_data.as_ptr().add(x));
    let sub = vld1q_u8(sub_data.as_ptr().add(x));
    let delta_lo = vsubl_u8(vget_low_u8(add), vget_low_u8(sub));
    let delta_hi = vsubl_high_u8(add, sub);
    let lo = vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x)), delta_lo);
    let hi = vaddq_u16(vld1q_u16(column_sums.as_ptr().add(x + 8)), delta_hi);
    (lo, hi)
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
unsafe fn mul_u16_by_121(value: uint16x8_t) -> uint16x8_t {
    vaddq_u16(
        vsubq_u16(vshlq_n_u16::<7>(value), vshlq_n_u16::<3>(value)),
        value,
    )
}

#[inline(always)]
unsafe fn mul_u16_by_225(value: uint16x8_t) -> uint16x8_t {
    vaddq_u16(
        vsubq_u16(vshlq_n_u16::<8>(value), vshlq_n_u16::<5>(value)),
        value,
    )
}

#[inline(always)]
unsafe fn mul_u16_by_box_count<const RADIUS: usize>(
    value: uint16x8_t,
    count_vec: uint16x8_t,
) -> uint16x8_t {
    match RADIUS {
        4 => vaddq_u16(
            vaddq_u16(vshlq_n_u16::<6>(value), vshlq_n_u16::<4>(value)),
            value,
        ),
        5 => vaddq_u16(
            vsubq_u16(vshlq_n_u16::<7>(value), vshlq_n_u16::<3>(value)),
            value,
        ),
        6 => vaddq_u16(
            vaddq_u16(vshlq_n_u16::<7>(value), vshlq_n_u16::<5>(value)),
            vaddq_u16(vshlq_n_u16::<3>(value), value),
        ),
        7 => vaddq_u16(
            vsubq_u16(vshlq_n_u16::<8>(value), vshlq_n_u16::<5>(value)),
            value,
        ),
        _ => vmulq_u16(value, count_vec),
    }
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
unsafe fn sum7_ext_u16(a: uint16x8_t, b: uint16x8_t) -> uint16x8_t {
    sum7_u16(
        a,
        vextq_u16::<1>(a, b),
        vextq_u16::<2>(a, b),
        vextq_u16::<3>(a, b),
        vextq_u16::<4>(a, b),
        vextq_u16::<5>(a, b),
        vextq_u16::<6>(a, b),
    )
}

#[inline(always)]
unsafe fn sum_ext_width_u16<const RADIUS: usize>(
    a: uint16x8_t,
    b: uint16x8_t,
    c: uint16x8_t,
) -> uint16x8_t {
    if RADIUS == 5 {
        return sum11_ext_u16(a, b, c);
    }
    let mut sum = a;
    sum = vaddq_u16(sum, vextq_u16::<1>(a, b));
    sum = vaddq_u16(sum, vextq_u16::<2>(a, b));
    sum = vaddq_u16(sum, vextq_u16::<3>(a, b));
    sum = vaddq_u16(sum, vextq_u16::<4>(a, b));
    sum = vaddq_u16(sum, vextq_u16::<5>(a, b));
    sum = vaddq_u16(sum, vextq_u16::<6>(a, b));
    sum = vaddq_u16(sum, vextq_u16::<7>(a, b));
    sum = vaddq_u16(sum, b);
    if RADIUS >= 4 {
        sum = vaddq_u16(sum, vextq_u16::<1>(b, c));
    }
    if RADIUS >= 5 {
        sum = vaddq_u16(sum, vextq_u16::<2>(b, c));
    }
    if RADIUS >= 6 {
        sum = vaddq_u16(sum, vextq_u16::<3>(b, c));
        sum = vaddq_u16(sum, vextq_u16::<4>(b, c));
    }
    if RADIUS >= 7 {
        sum = vaddq_u16(sum, vextq_u16::<5>(b, c));
        sum = vaddq_u16(sum, vextq_u16::<6>(b, c));
    }
    sum
}

#[inline(always)]
unsafe fn sum11_ext_u16(a: uint16x8_t, b: uint16x8_t, c: uint16x8_t) -> uint16x8_t {
    let s01 = vaddq_u16(a, vextq_u16::<1>(a, b));
    let s23 = vaddq_u16(vextq_u16::<2>(a, b), vextq_u16::<3>(a, b));
    let s45 = vaddq_u16(vextq_u16::<4>(a, b), vextq_u16::<5>(a, b));
    let s67 = vaddq_u16(vextq_u16::<6>(a, b), vextq_u16::<7>(a, b));
    let s89 = vaddq_u16(b, vextq_u16::<1>(b, c));
    let s03 = vaddq_u16(s01, s23);
    let s47 = vaddq_u16(s45, s67);
    let s010 = vaddq_u16(s89, vextq_u16::<2>(b, c));
    vaddq_u16(vaddq_u16(s03, s47), s010)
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
