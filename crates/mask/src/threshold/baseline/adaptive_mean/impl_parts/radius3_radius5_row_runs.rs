#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn adaptive_mean_radius3_threshold_luma_row_runs_u16<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    y: u32,
    vertical_count: u32,
    offset: i16,
    full_upper_table: &[u32; 256],
    polarity: ThresholdPolarity,
    runs: &mut Vec<BinaryRun>,
) {
    const RADIUS: usize = 3;
    const FULL_WIDTH: u32 = 7;
    const NO_RUN: usize = usize::MAX;
    let invert = polarity == ThresholdPolarity::BinaryInv;
    let mut run_start = NO_RUN;

    let left_end = width.min(RADIUS);
    for x in 0..left_end {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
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
            runs.push(BinaryRun {
                y,
                start_x: run_start as u32,
                end_x: x as u32,
            });
            run_start = NO_RUN;
        }
    }
    if width > RADIUS * 2 {
        let mut window_sum = column_sums[..FULL_WIDTH as usize]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let count = FULL_WIDTH.saturating_mul(vertical_count).max(1);
        let row_upper_table;
        let upper_table = if count == 49 {
            full_upper_table
        } else {
            row_upper_table = rounded_threshold_upper_table(count, offset);
            &row_upper_table
        };
        let half_count = count / 2;
        let interior_end = width - RADIUS;
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let mut x =
            if (STRIDE == 1 || STRIDE == 2) && vertical_count == 7 && matches!(offset, 2..=10) {
                super::neon::adaptive_mean_radius3_offset_threshold_row_runs_shrn_u16(
                    src_data,
                    STRIDE,
                    column_sums,
                    width,
                    y,
                    offset,
                    polarity,
                    &mut run_start,
                    runs,
                )
            } else {
                RADIUS
            };
        #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
        let mut x = RADIUS;
        if x > RADIUS && x < interior_end {
            window_sum = column_sums[x - RADIUS..=x + RADIUS]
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
            let foreground = (thresholded != 0) ^ invert;
            if foreground {
                if run_start == NO_RUN {
                    run_start = x;
                }
            } else if run_start != NO_RUN {
                runs.push(BinaryRun {
                    y,
                    start_x: run_start as u32,
                    end_x: x as u32,
                });
                run_start = NO_RUN;
            }
            if x + 1 < interior_end {
                window_sum = window_sum
                    .saturating_sub(u32::from(column_sums[x - RADIUS]))
                    .saturating_add(u32::from(column_sums[x + RADIUS + 1]));
            }
            x += 1;
        }
    }
    let right_start = if width > RADIUS * 2 {
        width - RADIUS
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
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
            runs.push(BinaryRun {
                y,
                start_x: run_start as u32,
                end_x: x as u32,
            });
            run_start = NO_RUN;
        }
    }
    if run_start != NO_RUN {
        runs.push(BinaryRun {
            y,
            start_x: run_start as u32,
            end_x: width as u32,
        });
    }
}

pub(crate) fn adaptive_mean_radius3_threshold_luma_row_dark_bright_runs_u16<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    y: u32,
    vertical_count: u32,
    dark_offset: i16,
    bright_offset: i16,
    dark_full_upper_table: &[u32; 256],
    bright_full_upper_table: &[u32; 256],
    dark_runs: &mut Vec<BinaryRun>,
    bright_runs: &mut Vec<BinaryRun>,
) {
    const RADIUS: usize = 3;
    const FULL_WIDTH: u32 = 7;
    const NO_RUN: usize = usize::MAX;
    let mut dark_run_start = NO_RUN;
    let mut bright_run_start = NO_RUN;

    macro_rules! push_dark {
        ($end_x:expr) => {
            if dark_run_start != NO_RUN {
                dark_runs.push(BinaryRun {
                    y,
                    start_x: dark_run_start as u32,
                    end_x: $end_x as u32,
                });
                dark_run_start = NO_RUN;
            }
        };
    }
    macro_rules! push_bright {
        ($end_x:expr) => {
            if bright_run_start != NO_RUN {
                bright_runs.push(BinaryRun {
                    y,
                    start_x: bright_run_start as u32,
                    end_x: $end_x as u32,
                });
                bright_run_start = NO_RUN;
            }
        };
    }

    let left_end = width.min(RADIUS);
    for x in 0..left_end {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
        let count = horizontal_count.saturating_mul(vertical_count).max(1);
        let pixel = src_data[x * STRIDE];
        let dark_thresholded = rounded_mean_threshold_value(pixel, window_sum, count, dark_offset);
        let bright_thresholded =
            rounded_mean_threshold_value(pixel, window_sum, count, bright_offset);
        if dark_thresholded == 0 {
            if dark_run_start == NO_RUN {
                dark_run_start = x;
            }
        } else {
            push_dark!(x);
        }
        if bright_thresholded != 0 {
            if bright_run_start == NO_RUN {
                bright_run_start = x;
            }
        } else {
            push_bright!(x);
        }
    }
    if width > RADIUS * 2 {
        let mut window_sum = column_sums[..FULL_WIDTH as usize]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let count = FULL_WIDTH.saturating_mul(vertical_count).max(1);
        let dark_row_upper_table;
        let dark_upper_table = if count == 49 {
            dark_full_upper_table
        } else {
            dark_row_upper_table = rounded_threshold_upper_table(count, dark_offset);
            &dark_row_upper_table
        };
        let bright_row_upper_table;
        let bright_upper_table = if count == 49 {
            bright_full_upper_table
        } else {
            bright_row_upper_table = rounded_threshold_upper_table(count, bright_offset);
            &bright_row_upper_table
        };
        let half_count = count / 2;
        let interior_end = width - RADIUS;
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let mut x = if (STRIDE == 1 || STRIDE == 2) && vertical_count == 7 {
            super::neon::adaptive_mean_radius3_dark_bright_threshold_row_runs_shrn_u16(
                src_data,
                STRIDE,
                column_sums,
                width,
                y,
                dark_offset,
                bright_offset,
                &mut dark_run_start,
                &mut bright_run_start,
                dark_runs,
                bright_runs,
            )
        } else {
            RADIUS
        };
        #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
        let mut x = RADIUS;
        if x > RADIUS && x < interior_end {
            window_sum = column_sums[x - RADIUS..=x + RADIUS]
                .iter()
                .copied()
                .map(u32::from)
                .sum::<u32>();
        }
        while x < interior_end {
            let pixel = src_data[x * STRIDE];
            let dark_thresholded = rounded_mean_threshold_value_with_table(
                pixel,
                window_sum,
                half_count,
                dark_upper_table,
            );
            let bright_thresholded = rounded_mean_threshold_value_with_table(
                pixel,
                window_sum,
                half_count,
                bright_upper_table,
            );
            if dark_thresholded == 0 {
                if dark_run_start == NO_RUN {
                    dark_run_start = x;
                }
            } else {
                push_dark!(x);
            }
            if bright_thresholded != 0 {
                if bright_run_start == NO_RUN {
                    bright_run_start = x;
                }
            } else {
                push_bright!(x);
            }
            if x + 1 < interior_end {
                window_sum = window_sum
                    .saturating_sub(u32::from(column_sums[x - RADIUS]))
                    .saturating_add(u32::from(column_sums[x + RADIUS + 1]));
            }
            x += 1;
        }
    }
    let right_start = if width > RADIUS * 2 {
        width - RADIUS
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
        let count = horizontal_count.saturating_mul(vertical_count).max(1);
        let pixel = src_data[x * STRIDE];
        let dark_thresholded = rounded_mean_threshold_value(pixel, window_sum, count, dark_offset);
        let bright_thresholded =
            rounded_mean_threshold_value(pixel, window_sum, count, bright_offset);
        if dark_thresholded == 0 {
            if dark_run_start == NO_RUN {
                dark_run_start = x;
            }
        } else {
            push_dark!(x);
        }
        if bright_thresholded != 0 {
            if bright_run_start == NO_RUN {
                bright_run_start = x;
            }
        } else {
            push_bright!(x);
        }
    }
    if dark_run_start != NO_RUN {
        dark_runs.push(BinaryRun {
            y,
            start_x: dark_run_start as u32,
            end_x: width as u32,
        });
    }
    if bright_run_start != NO_RUN {
        bright_runs.push(BinaryRun {
            y,
            start_x: bright_run_start as u32,
            end_x: width as u32,
        });
    }
}

pub(crate) fn adaptive_mean_radius3_threshold_luma_row_compact_runs_u16<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    vertical_count: u32,
    offset: i16,
    full_upper_table: &[u32; 256],
    polarity: ThresholdPolarity,
    runs: &mut CompactRunImage,
) {
    const RADIUS: usize = 3;
    const FULL_WIDTH: u32 = 7;
    const NO_RUN: usize = usize::MAX;
    let invert = polarity == ThresholdPolarity::BinaryInv;
    let mut run_start = NO_RUN;

    let left_end = width.min(RADIUS);
    for x in 0..left_end {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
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
    if width > RADIUS * 2 {
        let mut window_sum = column_sums[..FULL_WIDTH as usize]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let count = FULL_WIDTH.saturating_mul(vertical_count).max(1);
        let row_upper_table;
        let upper_table = if count == 49 {
            full_upper_table
        } else {
            row_upper_table = rounded_threshold_upper_table(count, offset);
            &row_upper_table
        };
        let half_count = count / 2;
        let interior_end = width - RADIUS;
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let mut x =
            if (STRIDE == 1 || STRIDE == 2) && vertical_count == 7 && matches!(offset, 2..=10) {
                super::neon::adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_u16(
                    src_data,
                    STRIDE,
                    column_sums,
                    width,
                    offset,
                    polarity,
                    &mut run_start,
                    runs,
                )
            } else {
                RADIUS
            };
        #[cfg(all(
            not(all(feature = "neon", target_arch = "aarch64")),
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        let mut x = if STRIDE == 1 && vertical_count == 7 && matches!(offset, 2..=10) {
            super::x86::adaptive_mean_radius3_offset_threshold_row_compact_runs_u16(
                src_data,
                STRIDE,
                column_sums,
                width,
                offset,
                polarity,
                &mut run_start,
                runs,
            )
        } else {
            RADIUS
        };
        #[cfg(not(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        )))]
        let mut x = RADIUS;
        if x > RADIUS && x < interior_end {
            window_sum = column_sums[x - RADIUS..=x + RADIUS]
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
                    .saturating_sub(u32::from(column_sums[x - RADIUS]))
                    .saturating_add(u32::from(column_sums[x + RADIUS + 1]));
            }
            x += 1;
        }
    }
    let right_start = if width > RADIUS * 2 {
        width - RADIUS
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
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

pub(crate) fn adaptive_mean_radius5_threshold_luma_row_compact_runs_u16<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    vertical_count: u32,
    offset: i16,
    polarity: ThresholdPolarity,
    runs: &mut CompactRunImage,
) {
    const RADIUS: usize = 5;
    const FULL_WIDTH: u32 = 11;
    const NO_RUN: usize = usize::MAX;
    let invert = polarity == ThresholdPolarity::BinaryInv;
    let mut run_start = NO_RUN;

    let left_end = width.min(RADIUS);
    for x in 0..left_end {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, RADIUS, x);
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

    if width > RADIUS * 2 {
        let mut window_sum = column_sums[..FULL_WIDTH as usize]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let count = FULL_WIDTH.saturating_mul(vertical_count).max(1);
        let half_count = count / 2;
        let interior_end = width - RADIUS;
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let mut x = if STRIDE == 1 || STRIDE == 2 {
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
        } else {
            RADIUS
        };
        #[cfg(all(
            not(all(feature = "neon", target_arch = "aarch64")),
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        let mut x = if STRIDE == 1 {
            super::x86::adaptive_mean_box_offset_threshold_row_compact_runs_u16::<5>(
                src_data,
                STRIDE,
                column_sums,
                width,
                offset,
                polarity,
                &mut run_start,
                runs,
            )
        } else {
            RADIUS
        };
        #[cfg(not(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        )))]
        let mut x = RADIUS;
        if x > RADIUS && x < interior_end {
            window_sum = column_sums[x - RADIUS..=x + RADIUS]
                .iter()
                .copied()
                .map(u32::from)
                .sum::<u32>();
        }
        if x < interior_end {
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
                        .saturating_sub(u32::from(column_sums[x - RADIUS]))
                        .saturating_add(u32::from(column_sums[x + RADIUS + 1]));
                }
                x += 1;
            }
        }
    }

    let right_start = if width > RADIUS * 2 {
        width - RADIUS
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, RADIUS, x);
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

