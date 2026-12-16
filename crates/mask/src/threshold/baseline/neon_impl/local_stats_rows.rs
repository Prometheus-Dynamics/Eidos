#[cfg_attr(target_arch = "arm", allow(unreachable_code))]
pub(crate) fn add_u8_to_u16_row(data: &[u8], stride: usize, column_sums: &mut [u16]) -> usize {
    // The one-block armv7 loops retire about a third of the instructions of
    // these intrinsics through the shim (qemu count, two tracked frames:
    // 0.61 M against 2.17 M), with the same columns and values.
    #[cfg(target_arch = "arm")]
    return super::armv7::add_u8_to_u16_row(data, stride, column_sums);
    if stride == 0 || !eidos_frame::neon_ready() {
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

#[cfg_attr(target_arch = "arm", allow(unreachable_code))]
pub(crate) fn subtract_u8_from_u16_row(
    data: &[u8],
    stride: usize,
    column_sums: &mut [u16],
) -> usize {
    // The one-block armv7 loops retire about a third of the instructions of
    // these intrinsics through the shim (qemu count, two tracked frames:
    // 0.61 M against 2.17 M), with the same columns and values.
    #[cfg(target_arch = "arm")]
    return super::armv7::subtract_u8_from_u16_row(data, stride, column_sums);
    if stride == 0 || !eidos_frame::neon_ready() {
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

#[cfg_attr(target_arch = "arm", allow(unreachable_code))]
pub(crate) fn add_sub_u8_rows_to_u16_row(
    add_data: &[u8],
    sub_data: &[u8],
    stride: usize,
    column_sums: &mut [u16],
) -> usize {
    // The one-block armv7 loops retire about a third of the instructions of
    // these intrinsics through the shim (qemu count, two tracked frames:
    // 0.61 M against 2.17 M), with the same columns and values.
    #[cfg(target_arch = "arm")]
    return super::armv7::add_sub_u8_rows_to_u16_row(add_data, sub_data, stride, column_sums);
    if stride == 0 || !eidos_frame::neon_ready() {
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
    if !eidos_frame::neon_ready() {
        return 0;
    }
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
    if stride == 0 || !eidos_frame::neon_ready() {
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
    if stride == 0 || !eidos_frame::neon_ready() {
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
    if !eidos_frame::neon_ready() {
        return 3;
    }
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
    eidos_frame::backend_tally::note(eidos_frame::NEON_BACKEND, width);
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
    if !eidos_frame::neon_ready() {
        return 3;
    }
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return 3;
    };
    let len = width.min(column_sums.len()).min(if src_stride == 0 {
        0
    } else {
        src_data.len() / src_stride
    });
    eidos_frame::backend_tally::note(eidos_frame::NEON_BACKEND, width);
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
    if !eidos_frame::neon_ready() {
        return 3;
    }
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
    eidos_frame::backend_tally::note(eidos_frame::NEON_BACKEND, width);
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

/// One steady-state radius-3 row with its column-sum update fused in; see
/// [`r3_fused_row_compact_runs`]. The caller checks that NEON is ready,
/// `width >= 80`, `offset` is in `2..=10` and every slice is at least
/// `width` long.
#[cfg(target_arch = "aarch64")]
#[allow(clippy::too_many_arguments)]
pub(crate) fn r3_fused_row_u16(
    src_data: &[u8],
    new_row: &[u8],
    old_row: &[u8],
    column_sums: &mut [u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
    left_edge: impl FnOnce(&[u16], &mut usize, &mut CompactRunImage),
) -> usize {
    let offset = (offset + 1) as u16;
    eidos_frame::backend_tally::note(eidos_frame::NEON_BACKEND, width);
    // SAFETY: the caller checked NEON, `width >= 80`, `offset + 1` in
    // `3..=11` and every slice at least `width` long, as the kernel needs.
    unsafe {
        match polarity {
            ThresholdPolarity::Binary => r3_fused_row_compact_runs::<false>(
                src_data, new_row, old_row, column_sums, width, offset, run_start, runs, left_edge,
            ),
            ThresholdPolarity::BinaryInv => r3_fused_row_compact_runs::<true>(
                src_data, new_row, old_row, column_sums, width, offset, run_start, runs, left_edge,
            ),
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
    start: usize,
) -> usize {
    if !eidos_frame::neon_ready() {
        return 3;
    }
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return 3;
    };
    let len = width.min(column_sums.len()).min(if src_stride == 0 {
        0
    } else {
        src_data.len() / src_stride
    });
    eidos_frame::backend_tally::note(eidos_frame::NEON_BACKEND, width);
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
                start,
            ),
            2 => adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_stride2_neon(
                src_data,
                column_sums,
                len,
                offset,
                polarity,
                run_start,
                runs,
                start,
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
    if !(4..=7).contains(&RADIUS) || !eidos_frame::neon_ready() {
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
    eidos_frame::backend_tally::note(eidos_frame::NEON_BACKEND, width);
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
    if !(8..=31).contains(&RADIUS) || !eidos_frame::neon_ready() {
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
    eidos_frame::backend_tally::note(eidos_frame::NEON_BACKEND, width);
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
    eidos_frame::backend_tally::note(eidos_frame::NEON_BACKEND, width);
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
                if len >= INV_OFFSET_MIN_WIDTH && offset == 9 {
                    adaptive_mean_radius5_add_sub_threshold_row_compact_runs_inv_offset::<9>(
                        src_data,
                        add_data,
                        sub_data,
                        &mut column_sums[..len],
                        len,
                        run_start,
                        runs,
                    )
                } else if len >= INV_OFFSET_MIN_WIDTH && offset == 10 {
                    adaptive_mean_radius5_add_sub_threshold_row_compact_runs_inv_offset::<10>(
                        src_data,
                        add_data,
                        sub_data,
                        &mut column_sums[..len],
                        len,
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
    if !(6..=7).contains(&RADIUS) || !eidos_frame::neon_ready() {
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
    eidos_frame::backend_tally::note(eidos_frame::NEON_BACKEND, width);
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
                if RADIUS == 7 && offset == 4 && len >= INV_OFFSET_MIN_WIDTH {
                    adaptive_mean_radius7_add_sub_threshold_row_compact_runs_inv_offset::<4>(
                        src_data,
                        add_data,
                        sub_data,
                        column_sums,
                        len,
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
    if !(4..=7).contains(&RADIUS) || !eidos_frame::neon_ready() {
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
    eidos_frame::backend_tally::note(eidos_frame::NEON_BACKEND, width);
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
    if !eidos_frame::neon_ready() {
        return 3;
    }
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return 3;
    };
    let len = width.min(column_sums.len()).min(if src_stride == 0 {
        0
    } else {
        src_data.len() / src_stride
    });
    eidos_frame::backend_tally::note(eidos_frame::NEON_BACKEND, width);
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
    if !(4..=7).contains(&RADIUS) || !eidos_frame::neon_ready() {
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
    eidos_frame::backend_tally::note(eidos_frame::NEON_BACKEND, width);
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

