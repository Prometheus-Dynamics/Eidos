pub(crate) fn adaptive_mean_threshold_luma_row_compact_runs_u16<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    radius: usize,
    vertical_count: u32,
    offset: i16,
    polarity: ThresholdPolarity,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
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
            if run_start == NO_RUN {
                run_start = x;
            }
        } else if run_start != NO_RUN {
            runs.push_run_reserved(RowRun {
                start_x: run_start as u16,
                end_x: x as u16,
            });
            run_start = NO_RUN;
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
                5 if vertical_count == 11 => {
                    super::neon::adaptive_mean_box_offset_threshold_row_compact_runs_shrn_u16::<5>(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        &mut run_start,
                        runs,
                    )
                }
                6 if vertical_count == 13 => {
                    super::neon::adaptive_mean_box_offset_threshold_row_compact_runs_shrn_u16::<6>(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        &mut run_start,
                        runs,
                    )
                }
                7 if vertical_count == 15 => {
                    super::neon::adaptive_mean_box_offset_threshold_row_compact_runs_shrn_u16::<7>(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        &mut run_start,
                        runs,
                    )
                }
                8..=31 => match radius {
                    8 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            8,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    9 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            9,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    10 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            10,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    11 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            11,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    12 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            12,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    13 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            13,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    14 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            14,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    15 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            15,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    16 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            16,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    17 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            17,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    18 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            18,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    19 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            19,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    20 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            20,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    21 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            21,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    22 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            22,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    23 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            23,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    24 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            24,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    25 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            25,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    26 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            26,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    27 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            27,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    28 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            28,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    29 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            29,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    30 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            30,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    31 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            31,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    _ => radius,
                },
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
        let mut x = if STRIDE == 1 {
            match radius {
                5 if vertical_count == 11 => super::x86::adaptive_mean_box_offset_threshold_row_compact_runs_u16::<5>(
                    src_data,
                    STRIDE,
                    column_sums,
                    width,
                    offset,
                    polarity,
                    &mut run_start,
                    runs,
                ),
                6 if vertical_count == 13 => super::x86::adaptive_mean_box_offset_threshold_row_compact_runs_u16::<6>(
                    src_data,
                    STRIDE,
                    column_sums,
                    width,
                    offset,
                    polarity,
                    &mut run_start,
                    runs,
                ),
                7 if vertical_count == 15 => super::x86::adaptive_mean_box_offset_threshold_row_compact_runs_u16::<7>(
                    src_data,
                    STRIDE,
                    column_sums,
                    width,
                    offset,
                    polarity,
                    &mut run_start,
                    runs,
                ),
                _ => radius,
            }
        } else {
            radius
        };
        #[cfg(not(any(
            all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        )))]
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
                        if run_start == NO_RUN {
                            run_start = x;
                        }
                    } else if run_start != NO_RUN {
                        runs.push_run_reserved(RowRun {
                            start_x: run_start as u16,
                            end_x: x as u16,
                        });
                        run_start = NO_RUN;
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
                        if run_start == NO_RUN {
                            run_start = x;
                        }
                    } else if run_start != NO_RUN {
                        runs.push_run_reserved(RowRun {
                            start_x: run_start as u16,
                            end_x: x as u16,
                        });
                        run_start = NO_RUN;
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
            if run_start == NO_RUN {
                run_start = x;
            }
        } else if run_start != NO_RUN {
            runs.push_run_reserved(RowRun {
                start_x: run_start as u16,
                end_x: x as u16,
            });
            run_start = NO_RUN;
        }
    }
    if run_start != NO_RUN {
        runs.push_run_reserved(RowRun {
            start_x: run_start as u16,
            end_x: width as u16,
        });
    }
}

