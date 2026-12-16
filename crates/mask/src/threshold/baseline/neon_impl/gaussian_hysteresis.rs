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
    if src_stride != 1 || !eidos_frame::neon_ready() {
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
    eidos_frame::backend_tally::note(eidos_frame::NEON_BACKEND, width);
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
    if !eidos_frame::neon_ready() {
        return 0;
    }
    let len = data.len().min(state.len());
    unsafe { classify_hysteresis_native_row_neon(data, low, high, state, len) }
}

pub(crate) fn classify_hysteresis_strided2_row(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
) -> usize {
    if !eidos_frame::neon_ready() {
        return 0;
    }
    let len = state.len().min(data.len() / 2);
    unsafe { classify_hysteresis_strided2_row_neon(data, low, high, state, len) }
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

/// Software prefetch distance of the row entering the window, in bytes. The
/// row leaving it is still cached; the entering one is a new stream each row,
/// which the A76's hardware prefetcher picks up late. One prefetch per 64
/// columns, about a row of a 1280x800 frame's half level ahead: on a CM5 core
/// the half-level adaptive mask goes from 0.276 to 0.267 ms (640 to 2560
/// bytes ahead measured alike).
#[cfg(target_arch = "aarch64")]
const ADD_ROW_PREFETCH: usize = 1024;

unsafe fn add_sub_u8_rows_to_u16_row_stride1_neon(
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        #[cfg(target_arch = "aarch64")]
        if x & 63 == 0 {
            // A hint only: an address past the row or the buffer does not fault.
            core::arch::asm!(
                "prfm pldl1keep, [{0}]",
                in(reg) add_data.as_ptr().wrapping_add(x + ADD_ROW_PREFETCH),
                options(nostack, readonly, preserves_flags),
            );
        }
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
    start: usize,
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
                start,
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
                start,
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
    start: usize,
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
                start,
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
                start,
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
