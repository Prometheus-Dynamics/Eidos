pub(crate) fn adaptive_mean_threshold_luma_row_compact_runs_mask_u16<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    radius: usize,
    vertical_count: u32,
    offset: i16,
    polarity: ThresholdPolarity,
    runs: &mut CompactRunImage,
    mask_row: &mut [u8],
) {
    const NO_RUN: usize = usize::MAX;
    let width = width.min(mask_row.len());
    let invert = polarity == ThresholdPolarity::BinaryInv;
    let mut run_start = NO_RUN;

    let left_end = width.min(radius);
    for x in 0..left_end {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, radius, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        let foreground = (thresholded != 0) ^ invert;
        if foreground {
            mask_row[x] = 255;
            if run_start == NO_RUN {
                run_start = x;
            }
        } else {
            mask_row[x] = 0;
            if run_start != NO_RUN {
                runs.push_run_reserved(RowRun {
                    start_x: run_start as u16,
                    end_x: x as u16,
                });
                run_start = NO_RUN;
            }
        }
    }

    if width > radius.saturating_mul(2) {
        let full_width = radius.saturating_mul(2).saturating_add(1);
        let count = (full_width as u32).saturating_mul(vertical_count).max(1);
        let half_count = count / 2;
        let interior_end = width - radius;
        #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
        let mut x = if STRIDE == 1 || STRIDE == 2 {
            match radius {
                5 => {
                    super::neon::adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_u16::<
                        5,
                    >(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        &mut run_start,
                        runs,
                        mask_row,
                    )
                }
                6 => {
                    super::neon::adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_u16::<
                        6,
                    >(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        &mut run_start,
                        runs,
                        mask_row,
                    )
                }
                7 => {
                    super::neon::adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_u16::<
                        7,
                    >(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        &mut run_start,
                        runs,
                        mask_row,
                    )
                }
                _ => radius,
            }
        } else {
            radius
        };
        #[cfg(not(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))))]
        let mut x = radius;
        if x < interior_end {
            let mut window_sum = column_sums[x - radius..=x + radius]
                .iter()
                .copied()
                .map(u32::from)
                .sum::<u32>();
            if interior_end.saturating_sub(x) <= 16 {
                while x < interior_end {
                    let thresholded = rounded_mean_threshold_value(
                        src_data[x * STRIDE],
                        window_sum,
                        count,
                        offset,
                    );
                    let foreground = (thresholded != 0) ^ invert;
                    if foreground {
                        mask_row[x] = 255;
                        if run_start == NO_RUN {
                            run_start = x;
                        }
                    } else {
                        mask_row[x] = 0;
                        if run_start != NO_RUN {
                            runs.push_run_reserved(RowRun {
                                start_x: run_start as u16,
                                end_x: x as u16,
                            });
                            run_start = NO_RUN;
                        }
                    }
                    if x + 1 < interior_end {
                        window_sum = window_sum
                            .saturating_sub(u32::from(column_sums[x - radius]))
                            .saturating_add(u32::from(column_sums[x + radius + 1]));
                    }
                    x += 1;
                }
            } else {
                let upper_table = rounded_threshold_upper_table(count, offset);
                while x < interior_end {
                    let thresholded = rounded_mean_threshold_value_with_table(
                        src_data[x * STRIDE],
                        window_sum,
                        half_count,
                        &upper_table,
                    );
                    let foreground = (thresholded != 0) ^ invert;
                    if foreground {
                        mask_row[x] = 255;
                        if run_start == NO_RUN {
                            run_start = x;
                        }
                    } else {
                        mask_row[x] = 0;
                        if run_start != NO_RUN {
                            runs.push_run_reserved(RowRun {
                                start_x: run_start as u16,
                                end_x: x as u16,
                            });
                            run_start = NO_RUN;
                        }
                    }
                    if x + 1 < interior_end {
                        window_sum = window_sum
                            .saturating_sub(u32::from(column_sums[x - radius]))
                            .saturating_add(u32::from(column_sums[x + radius + 1]));
                    }
                    x += 1;
                }
            }
        }
    }

    let right_start = if width > radius.saturating_mul(2) {
        width - radius
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, radius, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        let foreground = (thresholded != 0) ^ invert;
        if foreground {
            mask_row[x] = 255;
            if run_start == NO_RUN {
                run_start = x;
            }
        } else {
            mask_row[x] = 0;
            if run_start != NO_RUN {
                runs.push_run_reserved(RowRun {
                    start_x: run_start as u16,
                    end_x: x as u16,
                });
                run_start = NO_RUN;
            }
        }
    }
    if run_start != NO_RUN {
        runs.push_run_reserved(RowRun {
            start_x: run_start as u16,
            end_x: width as u16,
        });
    }
}

pub(crate) fn adaptive_mean_threshold_luma_row_bitmask_u16<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    radius: usize,
    vertical_count: u32,
    offset: i16,
    full_upper_table: &[u32; 256],
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) {
    row_words.fill(0);
    let invert = polarity == ThresholdPolarity::BinaryInv;
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    let neon_offset_fits = {
        let adjusted = i32::from(offset).saturating_add(1);
        adjusted >= 0
            && (adjusted as u32)
                .saturating_mul((radius.saturating_mul(2).saturating_add(1) as u32).pow(2))
                <= u32::from(u16::MAX)
    };

    let left_end = width.min(radius);
    for x in 0..left_end {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, radius, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        if (thresholded != 0) ^ invert {
            set_threshold_bit(row_words, x);
        }
    }
    if width > radius.saturating_mul(2) {
        let full_width = radius.saturating_mul(2).saturating_add(1);
        let mut window_sum = column_sums[..full_width]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let count = (full_width as u32).saturating_mul(vertical_count).max(1);
        let row_upper_table;
        let full_count = (full_width as u32).saturating_mul(full_width as u32);
        let upper_table = if count == full_count {
            full_upper_table
        } else {
            row_upper_table = rounded_threshold_upper_table(count, offset);
            &row_upper_table
        };
        let half_count = count / 2;
        let interior_end = width - radius;
        #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
        let mut x = if STRIDE == 1 || STRIDE == 2 {
            match radius {
                3 if vertical_count == 7 && neon_offset_fits => {
                    super::neon::adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_u16(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        row_words,
                    )
                }
                5 if vertical_count == 11 && neon_offset_fits => {
                    super::neon::adaptive_mean_box_offset_threshold_row_bitmask_shrn_u16::<5>(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        row_words,
                    )
                }
                6 if vertical_count == 13 && neon_offset_fits => {
                    super::neon::adaptive_mean_box_offset_threshold_row_bitmask_shrn_u16::<6>(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        row_words,
                    )
                }
                7 if vertical_count == 15 && neon_offset_fits => {
                    super::neon::adaptive_mean_box_offset_threshold_row_bitmask_shrn_u16::<7>(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        row_words,
                    )
                }
                _ => radius,
            }
        } else {
            radius
        };
        #[cfg(all(
            not(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))),
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        let mut x = if STRIDE == 1 && radius == 3 && vertical_count == 7 && matches!(offset, 2..=10)
        {
            super::x86::adaptive_mean_radius3_offset_threshold_row_bitmask_u16(
                src_data,
                STRIDE,
                column_sums,
                width,
                offset,
                polarity,
                row_words,
            )
        } else {
            radius
        };
        #[cfg(not(any(
            all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
            all(
                not(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))),
                feature = "x86",
                any(target_arch = "x86", target_arch = "x86_64")
            )
        )))]
        let mut x = radius;
        if x > radius && x < interior_end {
            window_sum = column_sums[x - radius..=x + radius]
                .iter()
                .copied()
                .map(u32::from)
                .sum::<u32>();
        }
        while x < interior_end {
            let thresholded = rounded_mean_threshold_value_with_table(
                src_data[x * STRIDE],
                window_sum,
                half_count,
                upper_table,
            );
            if (thresholded != 0) ^ invert {
                set_threshold_bit(row_words, x);
            }
            if x + 1 < interior_end {
                window_sum = window_sum
                    .saturating_sub(u32::from(column_sums[x - radius]))
                    .saturating_add(u32::from(column_sums[x + radius + 1]));
            }
            x += 1;
        }
    }
    let right_start = if width > radius.saturating_mul(2) {
        width - radius
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, radius, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        if (thresholded != 0) ^ invert {
            set_threshold_bit(row_words, x);
        }
    }
}

#[inline(always)]
fn set_threshold_bit(row_words: &mut [u64], x: usize) {
    row_words[x >> 6] |= 1u64 << (x & 63);
}

pub(crate) fn adaptive_mean_radius3_threshold_luma_row(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u32],
    dst_data: &mut [u8],
    width: usize,
    vertical_count: u32,
    offset: i16,
    polarity: ThresholdPolarity,
) {
    const RADIUS: usize = 3;
    const FULL_WIDTH: u32 = 7;
    if width == 0 {
        return;
    }
    let left_end = width.min(RADIUS);
    for x in 0..left_end {
        let (window_sum, horizontal_count) = radius3_box_edge_window(column_sums, width, x);
        dst_data[x] = mean_threshold_value(
            src_data[x * src_stride],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
            polarity,
        );
    }
    if width > RADIUS * 2 {
        let mut window_sum = column_sums[..FULL_WIDTH as usize]
            .iter()
            .copied()
            .sum::<u32>();
        let count = FULL_WIDTH.saturating_mul(vertical_count).max(1);
        let upper_table = rounded_threshold_upper_table(count, offset);
        let half_count = count / 2;
        let interior_end = width - RADIUS;
        for x in RADIUS..interior_end {
            dst_data[x] = threshold_polarity_value(
                rounded_mean_threshold_value_with_table(
                    src_data[x * src_stride],
                    window_sum,
                    half_count,
                    &upper_table,
                ),
                polarity,
            );
            if x + 1 < interior_end {
                window_sum = window_sum
                    .saturating_sub(column_sums[x - RADIUS])
                    .saturating_add(column_sums[x + RADIUS + 1]);
            }
        }
    }
    let right_start = if width > RADIUS * 2 {
        width - RADIUS
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) = radius3_box_edge_window(column_sums, width, x);
        dst_data[x] = mean_threshold_value(
            src_data[x * src_stride],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
            polarity,
        );
    }
}

/// Thresholds interior columns `radius..dst.len()` against a sliding
/// full-width window whose initial sum covers columns `0..=2 * radius`.
///
/// `upper == 0` encodes "never on" and fails the unsigned compare, so the
/// rule is branch-free. Zipped slices remove per-pixel bounds checks, and the
/// window never drops below the column it releases, so updates need no
/// saturation.
#[inline]
fn threshold_interior_row<T: Copy + Into<u32>>(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[T],
    dst: &mut [u8],
    radius: usize,
    mut window_sum: u32,
    half_count: u32,
    upper_table: &[u32; 256],
    polarity: ThresholdPolarity,
) {
    let interior = dst.len() - radius;
    let full_width = 2 * radius + 1;
    let invert = threshold_polarity_value(0, polarity);
    let emit = |window_sum: u32, value: u8| {
        let on = window_sum + half_count < upper_table[usize::from(value)];
        0u8.wrapping_sub(u8::from(on)) ^ invert
    };
    let mut pixels = dst[radius..]
        .iter_mut()
        .zip(src_data[radius * src_stride..].iter().step_by(src_stride));
    // `updates` is one shorter and leads the zip, so exhausting it does not
    // consume the final pixel.
    let updates = column_sums[full_width..full_width + interior - 1]
        .iter()
        .zip(&column_sums[..interior - 1]);
    for ((&entering, &leaving), (out, &value)) in updates.zip(pixels.by_ref()) {
        *out = emit(window_sum, value);
        window_sum = window_sum + entering.into() - leaving.into();
    }
    if let Some((out, &value)) = pixels.next() {
        *out = emit(window_sum, value);
    }
}

pub(crate) fn adaptive_mean_threshold_luma_row(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u32],
    dst_data: &mut [u8],
    width: usize,
    radius: usize,
    vertical_count: u32,
    offset: i16,
    polarity: ThresholdPolarity,
) {
    if width == 0 {
        return;
    }
    let left_end = width.min(radius);
    for x in 0..left_end {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window(column_sums, width, radius, x);
        dst_data[x] = mean_threshold_value(
            src_data[x * src_stride],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
            polarity,
        );
    }
    if width > radius.saturating_mul(2) {
        let full_width = radius.saturating_mul(2).saturating_add(1);
        let window_sum = column_sums[..full_width].iter().copied().sum::<u32>();
        let count = (full_width as u32).saturating_mul(vertical_count).max(1);
        let upper_table = rounded_threshold_upper_table(count, offset);
        let half_count = count / 2;
        let interior_end = width - radius;
        threshold_interior_row(
            src_data,
            src_stride,
            column_sums,
            &mut dst_data[..interior_end],
            radius,
            window_sum,
            half_count,
            &upper_table,
            polarity,
        );
    }
    let right_start = if width > radius.saturating_mul(2) {
        width - radius
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window(column_sums, width, radius, x);
        dst_data[x] = mean_threshold_value(
            src_data[x * src_stride],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
            polarity,
        );
    }
}

pub(crate) fn adaptive_mean_threshold_luma_row_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    radius: usize,
    vertical_count: u32,
    offset: i16,
    polarity: ThresholdPolarity,
) {
    if width == 0 {
        return;
    }
    let left_end = width.min(radius);
    for x in 0..left_end {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, radius, x);
        dst_data[x] = mean_threshold_value(
            src_data[x * src_stride],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
            polarity,
        );
    }
    if width > radius.saturating_mul(2) {
        let full_width = radius.saturating_mul(2).saturating_add(1);
        let window_sum = column_sums[..full_width]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let count = (full_width as u32).saturating_mul(vertical_count).max(1);
        let upper_table = rounded_threshold_upper_table(count, offset);
        let half_count = count / 2;
        let interior_end = width - radius;
        threshold_interior_row(
            src_data,
            src_stride,
            column_sums,
            &mut dst_data[..interior_end],
            radius,
            window_sum,
            half_count,
            &upper_table,
            polarity,
        );
    }
    let right_start = if width > radius.saturating_mul(2) {
        width - radius
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, radius, x);
        dst_data[x] = mean_threshold_value(
            src_data[x * src_stride],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
            polarity,
        );
    }
}

pub(crate) fn radius3_box_edge_window_u16(
    column_sums: &[u16],
    width: usize,
    x: usize,
) -> (u32, u32) {
    let x_min = x.saturating_sub(3);
    let x_max = x.saturating_add(3).min(width.saturating_sub(1));
    let mut sum = 0u32;
    for value in column_sums.iter().take(x_max + 1).skip(x_min) {
        sum += u32::from(*value);
    }
    (sum, x_max.saturating_sub(x_min).saturating_add(1) as u32)
}

pub(crate) fn radius3_box_edge_window(column_sums: &[u32], width: usize, x: usize) -> (u32, u32) {
    let x_min = x.saturating_sub(3);
    let x_max = x.saturating_add(3).min(width.saturating_sub(1));
    let mut sum = 0u32;
    for value in column_sums.iter().take(x_max + 1).skip(x_min) {
        sum = sum.saturating_add(*value);
    }
    (sum, x_max.saturating_sub(x_min).saturating_add(1) as u32)
}

pub(crate) fn adaptive_box_edge_window(
    column_sums: &[u32],
    width: usize,
    radius: usize,
    x: usize,
) -> (u32, u32) {
    let x_min = x.saturating_sub(radius);
    let x_max = x.saturating_add(radius).min(width.saturating_sub(1));
    let mut sum = 0u32;
    for value in column_sums.iter().take(x_max + 1).skip(x_min) {
        sum = sum.saturating_add(*value);
    }
    (sum, x_max.saturating_sub(x_min).saturating_add(1) as u32)
}

pub(crate) fn adaptive_box_edge_window_u16(
    column_sums: &[u16],
    width: usize,
    radius: usize,
    x: usize,
) -> (u32, u32) {
    let x_min = x.saturating_sub(radius);
    let x_max = x.saturating_add(radius).min(width.saturating_sub(1));
    let mut sum = 0u32;
    for value in column_sums.iter().take(x_max + 1).skip(x_min) {
        sum += u32::from(*value);
    }
    (sum, x_max.saturating_sub(x_min).saturating_add(1) as u32)
}

#[inline(always)]
pub(crate) fn adaptive_mean_radius_fits_u16(radius: usize) -> bool {
    radius <= 128
}

#[inline]
pub(crate) fn mean_threshold_value(
    value: u8,
    window_sum: u32,
    count: u32,
    offset: i16,
    polarity: ThresholdPolarity,
) -> u8 {
    threshold_polarity_value(
        rounded_mean_threshold_value(value, window_sum, count, offset),
        polarity,
    )
}

#[inline]
pub(crate) fn threshold_polarity_value(value: u8, polarity: ThresholdPolarity) -> u8 {
    match polarity {
        ThresholdPolarity::Binary => value,
        ThresholdPolarity::BinaryInv => !value,
    }
}
