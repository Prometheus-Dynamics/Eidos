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
        #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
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
        #[cfg(not(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))))]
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
        #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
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
        #[cfg(not(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))))]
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

/// One row of the radius-3 adaptive mean threshold, cut straight into
/// foreground runs. The NEON and x86 row kernels take the 16-pixel blocks
/// of the interior when they apply; every other pixel (the whole row in the
/// portable build) goes through [`radius3_row_bits_into_runs`], which
/// builds the foreground of up to 64 pixels at a time without a branch per
/// pixel and cuts the runs from the bits. Both give each pixel the value of
/// [`rounded_mean_threshold_value`] over its clamped 7 x `vertical_count`
/// window, so the runs are the same whatever covers which pixel.
#[inline(always)]
pub(crate) fn adaptive_mean_radius3_threshold_luma_row_compact_runs_u16<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    vertical_count: u32,
    offset: i16,
    polarity: ThresholdPolarity,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    let mut run_start = NO_RUN;
    #[allow(unused_mut)]
    let mut x = 0usize;
    #[cfg(any(
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    ))]
    if width > 6 && vertical_count == 7 && matches!(offset, 2..=10) {
        const RADIUS: usize = 3;
        // The left edge first, so the kernel continues its runs.
        radius3_row_bits_into_runs::<STRIDE>(
            src_data,
            column_sums,
            width,
            vertical_count,
            offset,
            polarity,
            0,
            RADIUS,
            &mut run_start,
            runs,
        );
        #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
        {
            // On 32-bit ARM the bit route below (its armv7 interior and pack
            // kernels) retires fewer instructions than this kernel through
            // the intrinsics shim (qemu count, two tracked frames: 12.0 M
            // against 15.7 M for the radius-3 rows), so armv7 leaves the
            // whole row to it.
            x = if !cfg!(target_arch = "arm") && (STRIDE == 1 || STRIDE == 2) {
                super::neon::adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_u16(
                    src_data,
                    STRIDE,
                    column_sums,
                    width,
                    offset,
                    polarity,
                    &mut run_start,
                    runs,
                    RADIUS,
                )
            } else {
                RADIUS
            };
        }
        #[cfg(all(
            not(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))),
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        {
            x = if STRIDE == 1 {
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
        }
    }
    radius3_row_bits_into_runs::<STRIDE>(
        src_data,
        column_sums,
        width,
        vertical_count,
        offset,
        polarity,
        x,
        width,
        &mut run_start,
        runs,
    );
    if run_start != NO_RUN {
        runs.push_run_reserved(RowRun {
            start_x: run_start as u16,
            end_x: width as u16,
        });
    }
}

/// One steady-state radius-3 row with its column-sum update
/// fused in (`column_sums += new_row - old_row`, then the row as
/// [`adaptive_mean_radius3_threshold_luma_row_compact_runs_u16`] with a
/// window of seven rows). Returns false, touching nothing, when the fused
/// kernel does not apply.
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[allow(clippy::too_many_arguments)]
pub(crate) fn adaptive_mean_radius3_fused_row_compact_runs_u16(
    src_data: &[u8],
    new_row: &[u8],
    old_row: &[u8],
    column_sums: &mut [u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    runs: &mut CompactRunImage,
) -> bool {
    const NO_RUN: usize = usize::MAX;
    const RADIUS: usize = 3;
    if width < 80
        || !matches!(offset, 2..=10)
        || src_data.len() < width
        || new_row.len() < width
        || old_row.len() < width
        || column_sums.len() < width
        || !eidos_frame::neon_ready()
    {
        return false;
    }
    let mut run_start = NO_RUN;
    let x = super::neon::r3_fused_row_u16(
        src_data,
        new_row,
        old_row,
        &mut column_sums[..width],
        width,
        offset,
        polarity,
        &mut run_start,
        runs,
        |sums, run_start, runs| {
            radius3_row_bits_into_runs::<1>(
                src_data, sums, width, 7, offset, polarity, 0, RADIUS, run_start, runs,
            )
        },
    );
    let column_sums = &column_sums[..width];
    let x = super::neon::adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_u16(
        src_data,
        1,
        column_sums,
        width,
        offset,
        polarity,
        &mut run_start,
        runs,
        x,
    );
    radius3_row_bits_into_runs::<1>(
        src_data, column_sums, width, 7, offset, polarity, x, width, &mut run_start, runs,
    );
    if run_start != NO_RUN {
        runs.push_run_reserved(RowRun {
            start_x: run_start as u16,
            end_x: width as u16,
        });
    }
    true
}

/// One steady-state radius-3 row with its column-sum update fused into the
/// SSE2 row kernel (`super::x86::r3_fused_row_u16`, used without AVX2): the same runs
/// and column sums as the column update followed by
/// [`adaptive_mean_radius3_threshold_luma_row_compact_runs_u16`] with a
/// window of seven rows. Returns false, touching nothing, when it does not
/// apply.
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[allow(clippy::too_many_arguments)]
pub(crate) fn adaptive_mean_radius3_fused_row_compact_runs_x86(
    src_data: &[u8],
    new_row: &[u8],
    old_row: &[u8],
    column_sums: &mut [u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    runs: &mut CompactRunImage,
) -> bool {
    const NO_RUN: usize = usize::MAX;
    const RADIUS: usize = 3;
    if width < 32
        || !matches!(offset, 2..=10)
        || src_data.len() < width
        || new_row.len() < width
        || old_row.len() < width
        || column_sums.len() < width
    {
        return false;
    }
    let mut run_start = NO_RUN;
    let Some(x) = super::x86::r3_fused_row_u16(
        src_data,
        new_row,
        old_row,
        &mut column_sums[..width],
        width,
        offset,
        polarity,
        &mut run_start,
        runs,
        |sums, run_start, runs| {
            radius3_row_bits_into_runs::<1>(
                src_data, sums, width, 7, offset, polarity, 0, RADIUS, run_start, runs,
            )
        },
    ) else {
        return false;
    };
    radius3_row_bits_into_runs::<1>(
        src_data, &column_sums[..width], width, 7, offset, polarity, x, width, &mut run_start, runs,
    );
    if run_start != NO_RUN {
        runs.push_run_reserved(RowRun {
            start_x: run_start as u16,
            end_x: width as u16,
        });
    }
    true
}

/// One steady-state radius-3 row with its column-sum update fused into the
/// interior kernel (RVV: [`super::rvv::radius3_fused_interior_bytes`];
/// armv7 NEON: [`super::armv7::radius3_fused_interior_bytes`]): the same
/// runs and column sums as the column update followed by
/// [`adaptive_mean_radius3_threshold_luma_row_compact_runs_u16`] with a
/// window of seven rows. Returns false, touching nothing, when it does not
/// apply.
#[cfg(any(
    all(feature = "rvv", target_arch = "riscv64"),
    all(feature = "neon", target_arch = "arm", target_os = "linux")
))]
#[allow(clippy::too_many_arguments)]
pub(crate) fn adaptive_mean_radius3_fused_row_compact_runs_bytes(
    src_data: &[u8],
    new_row: &[u8],
    old_row: &[u8],
    column_sums: &mut [u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    runs: &mut CompactRunImage,
) -> bool {
    const NO_RUN: usize = usize::MAX;
    const RADIUS: usize = 3;
    const CHUNK: usize = 256;
    #[cfg(target_arch = "riscv64")]
    let (ready, backend) = (eidos_frame::rvv::available(), eidos_core::CvBackendKind::Rvv);
    #[cfg(target_arch = "arm")]
    let (ready, backend) = (eidos_frame::armv7::available(), eidos_core::CvBackendKind::NeonArmv7);
    if width < 16
        || !matches!(offset, 2..=10)
        || src_data.len() < width
        || new_row.len() < width
        || old_row.len() < width
        || column_sums.len() < width
        || !ready
    {
        return false;
    }
    let column_sums = &mut column_sums[..width];
    let update = |sums: &mut [u16], from: usize, to: usize| {
        for j in from..to {
            sums[j] = sums[j]
                .wrapping_add(u16::from(new_row[j]))
                .wrapping_sub(u16::from(old_row[j]));
        }
    };
    // Columns `..updated` are updated: the left edge needs six, each chunk
    // at least those left of its first pixel + 3 and at most those left of
    // its first pixel + 5 (exactly + 3 for RVV), and leaves at least those
    // left of its end + 3.
    update(column_sums, 0, 2 * RADIUS);
    let mut updated = 2 * RADIUS;
    let mut run_start = NO_RUN;
    radius3_row_bits_into_runs::<1>(
        src_data, column_sums, width, 7, offset, polarity, 0, RADIUS, &mut run_start, runs,
    );
    eidos_frame::backend_tally::note(backend, width - 2 * RADIUS);
    // As in `radius3_row_bits_into_runs`: count 49, half 24, and the row
    // constant `(offset + 1) * 49` (positive for these offsets) raises the
    // threshold.
    let invert = u8::from(polarity == ThresholdPolarity::BinaryInv);
    let raise = (offset as u16 + 1) * 49;
    let interior_end = width - RADIUS;
    let mut bytes = [0u8; CHUNK];
    let mut x = RADIUS;
    while x < interior_end {
        let end = (x + CHUNK).min(interior_end);
        let n = end - x;
        #[cfg(target_arch = "riscv64")]
        let done = {
            let ok = super::rvv::radius3_fused_interior_bytes(
                &src_data[x..],
                &new_row[x + RADIUS..],
                &old_row[x + RADIUS..],
                &mut column_sums[x - RADIUS..],
                49,
                24,
                raise,
                0,
                invert,
                &mut bytes[..n],
            );
            debug_assert!(ok, "V was checked above");
            debug_assert_eq!(updated, x + RADIUS);
            updated = end + RADIUS;
            n
        };
        #[cfg(target_arch = "arm")]
        let done = {
            // The kernel finds eight columns updated from `x - 3`.
            let start = (x + RADIUS + 2).min(width);
            update(column_sums, updated, start);
            updated = updated.max(start);
            let done = if updated == x + RADIUS + 2 && x + RADIUS + 2 + (n & !7) <= width {
                super::armv7::radius3_fused_interior_bytes(
                    &src_data[x..],
                    &new_row[x + RADIUS + 2..],
                    &old_row[x + RADIUS + 2..],
                    &mut column_sums[x - RADIUS..],
                    49,
                    24,
                    raise,
                    invert,
                    &mut bytes[..n],
                )
            } else {
                0
            };
            updated += done;
            update(column_sums, updated, end + RADIUS);
            updated = updated.max(end + RADIUS);
            done
        };
        for k in done..n {
            let px = x + k;
            let window: u16 = column_sums[px - RADIUS..=px + RADIUS].iter().sum::<u16>() + 24;
            let threshold = (u16::from(src_data[px]) * 49).saturating_add(raise);
            bytes[k] = u8::from(window < threshold) ^ invert;
        }
        let groups = n.div_ceil(64);
        let mut words = [0u64; CHUNK / 64];
        pack_groups(&bytes, groups, &mut words);
        for (word, bits) in words[..groups].iter().enumerate() {
            let base = x + word * 64;
            crate::types::append_bit_runs(*bits, (end - base).min(64), base, &mut run_start, runs);
        }
        x = end;
    }
    radius3_row_bits_into_runs::<1>(
        src_data, column_sums, width, 7, offset, polarity, interior_end, width, &mut run_start, runs,
    );
    if run_start != NO_RUN {
        runs.push_run_reserved(RowRun {
            start_x: run_start as u16,
            end_x: width as u16,
        });
    }
    true
}

/// Pixels `from..to` of a radius-3 threshold row, as foreground runs that
/// continue the run open in `run_start`.
///
/// Each pixel is foreground exactly when [`rounded_mean_threshold_value`]
/// (or its lookup-table form) makes it so over its clamped window:
/// `window + count / 2 < (value + offset + 1) * count`, false when
/// `value + offset < 0`. A few pixels (the edge columns next to a vector
/// kernel) are computed one by one into a word; longer spans get a 0/1
/// byte per pixel, the interior ones from the full 7-column window in a
/// loop without branches that the compiler vectorises, and the bytes are
/// packed 64 at a time into words whose runs are cut from the bits.
#[allow(clippy::too_many_arguments)]
#[inline(never)]
pub(crate) fn radius3_row_bits_into_runs<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    vertical_count: u32,
    offset: i16,
    polarity: ThresholdPolarity,
    from: usize,
    to: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const RADIUS: usize = 3;
    const FULL_WIDTH: u32 = 7;
    /// Pixels per byte buffer, a whole number of words (320 = 5 × 64 covers
    /// a full 320-px 720p/960p quarter-res strip row in a single chunk).
    const CHUNK: usize = 320;
    let to = to.min(width);
    if from >= to {
        return;
    }
    // The bit route is scalar code (its interior and packing on armv7 NEON
    // when present): report its pixels so the operation's backend is
    // recorded rather than left unreported.
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    let backend = if eidos_frame::armv7::available() {
        eidos_core::CvBackendKind::NeonArmv7
    } else {
        eidos_core::CvBackendKind::ScalarSpecialized
    };
    #[cfg(not(all(feature = "neon", target_arch = "arm", target_os = "linux")))]
    let backend = eidos_core::CvBackendKind::ScalarSpecialized;
    eidos_frame::backend_tally::note(backend, to - from);
    let invert = u8::from(polarity == ThresholdPolarity::BinaryInv);
    let (interior_start, interior_end) = if width > RADIUS * 2 {
        (RADIUS, width - RADIUS)
    } else {
        (0, 0)
    };
    // Any pixel, from its clamped window (the edge columns' rule, which the
    // interior's full window also satisfies).
    let pixel = |x: usize| {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        u8::from(thresholded != 0) ^ invert
    };
    if to - from <= 8 {
        // A short span (the edge columns beside a vector kernel): the
        // first pixel's clamped window is summed whole, and each next one
        // slides it, adding the column entering on the right and removing
        // the one leaving on the left when they exist. The sums and counts
        // are those of `radius3_box_edge_window_u16`, term for term (a
        // column past the end of `column_sums` adds nothing there too).
        let last = width - 1;
        let (x_min, x_max) = (from.saturating_sub(RADIUS), (from + RADIUS).min(last));
        let present = column_sums.len().min(x_max + 1);
        let mut window_sum: u32 = column_sums[x_min.min(present)..present]
            .iter()
            .map(|&v| u32::from(v))
            .sum();
        let mut horizontal = (x_max - x_min + 1) as u32;
        let mut bits = 0u64;
        for x in from..to {
            if x > from {
                if x + RADIUS <= last {
                    window_sum += column_sums.get(x + RADIUS).map_or(0, |&v| u32::from(v));
                    horizontal += 1;
                }
                if x > RADIUS {
                    window_sum -= column_sums.get(x - RADIUS - 1).map_or(0, |&v| u32::from(v));
                    horizontal -= 1;
                }
            }
            let thresholded = rounded_mean_threshold_value(
                src_data[x * STRIDE],
                window_sum,
                horizontal.saturating_mul(vertical_count).max(1),
                offset,
            );
            bits |= u64::from(u8::from(thresholded != 0) ^ invert) << (x - from);
        }
        crate::types::append_bit_runs(bits, to - from, from, run_start, runs);
        return;
    }
    // `count <= 49`, so every window sum plus `count / 2` and every
    // `value * count` fits a `u16`. The threshold `(value + offset + 1) *
    // count` is `value * count` moved by the row constant `(offset + 1) *
    // count` and clamped to `0 ..= u16::MAX`: below zero no pixel passes,
    // above `u16::MAX` every pixel does, as without the clamp.
    let count = FULL_WIDTH.saturating_mul(vertical_count).max(1);
    let half = (count / 2) as u16;
    let shift = (i32::from(offset) + 1) * count as i32;
    let (raise, lower) = if shift >= 0 {
        (shift.min(i32::from(u16::MAX)) as u16, 0)
    } else {
        (0, (-shift).min(i32::from(u16::MAX)) as u16)
    };
    let count = count as u16;
    #[cfg(all(
        target_pointer_width = "32",
        not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
    ))]
    if STRIDE == 1 {
        let middle_start = from.max(interior_start).min(to);
        let middle_end = to.min(interior_end).max(middle_start);
        if middle_start > from {
            let mut bits = 0u32;
            for px in from..middle_start {
                bits |= u32::from(pixel(px)) << (px - from);
            }
            let len = middle_start - from;
            runs.with_reserved_row(len / 2 + 2, |writer| {
                *run_start = append_bit_runs_u32(bits, len, from, *run_start, writer);
            });
        }
        if middle_end > middle_start {
            let sums = &column_sums[middle_start - RADIUS..middle_end + RADIUS];
            let src = &src_data[middle_start..middle_end];
            let adj_shift = i32::from(raise) - i32::from(lower);
            if invert != 0 {
                radius_interior_sliding_to_runs_core::<true>(
                    7,
                    src,
                    sums,
                    i32::from(count),
                    i32::from(half),
                    adj_shift,
                    middle_start,
                    run_start,
                    runs,
                );
            } else {
                radius_interior_sliding_to_runs_core::<false>(
                    7,
                    src,
                    sums,
                    i32::from(count),
                    i32::from(half),
                    adj_shift,
                    middle_start,
                    run_start,
                    runs,
                );
            }
        }
        if to > middle_end {
            let mut bits = 0u32;
            for px in middle_end..to {
                bits |= u32::from(pixel(px)) << (px - middle_end);
            }
            let len = to - middle_end;
            runs.with_reserved_row(len / 2 + 2, |writer| {
                *run_start = append_bit_runs_u32(bits, len, middle_end, *run_start, writer);
            });
        }
        return;
    }
    if to - from <= 64 {
        let mut bytes = [0u8; 64];
        let middle_start = from.max(interior_start).min(to);
        let middle_end = to.min(interior_end).max(middle_start);
        for px in from..middle_start {
            bytes[px - from] = pixel(px);
        }
        if middle_end > middle_start {
            let sums = &column_sums[middle_start - RADIUS..middle_end + RADIUS];
            let src = &src_data[middle_start * STRIDE..];
            let out = &mut bytes[middle_start - from..middle_end - from];
            radius3_interior_bytes::<STRIDE>(src, sums, count, half, raise, lower, invert, out);
        }
        for px in middle_end..to {
            bytes[px - from] = pixel(px);
        }
        let mut word = [0u64; 1];
        pack_groups(&bytes, 1, &mut word);
        crate::types::append_bit_runs(word[0], to - from, from, run_start, runs);
        return;
    }
    let mut bytes = [0u8; CHUNK];
    let mut x = from;
    while x < to {
        let end = (x + CHUNK).min(to);
        let middle_start = x.max(interior_start).min(end);
        let middle_end = end.min(interior_end).max(middle_start);
        for px in x..middle_start {
            bytes[px - x] = pixel(px);
        }
        if middle_end > middle_start {
            let sums = &column_sums[middle_start - RADIUS..middle_end + RADIUS];
            let src = &src_data[middle_start * STRIDE..];
            let out = &mut bytes[middle_start - x..middle_end - x];
            radius3_interior_bytes::<STRIDE>(src, sums, count, half, raise, lower, invert, out);
        }
        for px in middle_end..end {
            bytes[px - x] = pixel(px);
        }
        // Bytes past `end` in the last word are stale 0/1 values of an
        // earlier span; `append_bit_runs` drops their lanes.
        let groups = (end - x).div_ceil(64);
        let mut words = [0u64; CHUNK / 64];
        pack_groups(&bytes, groups, &mut words);
        for (word, bits) in words[..groups].iter().enumerate() {
            let base = x + word * 64;
            let lanes = (end - base).min(64);
            crate::types::append_bit_runs(*bits, lanes, base, run_start, runs);
        }
        x = end;
    }
}

/// The interior bytes of [`radius3_row_bits_into_runs`]: `out[k]` is 1 when
/// pixel `k` of `src` passes its 7-column window (`sums` holds the
/// `out.len() + 6` column sums), XOR `invert`. The RVV kernel computes the
/// same bytes for stride 1 when V is present, and the armv7 NEON kernel the
/// leading multiple of 8 bytes for stride 1 and 2.
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn radius3_interior_bytes<const STRIDE: usize>(
    src: &[u8],
    sums: &[u16],
    count: u16,
    half: u16,
    raise: u16,
    lower: u16,
    invert: u8,
    out: &mut [u8],
) {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    {
        if STRIDE == 1
            && super::rvv::radius3_interior_bytes(src, sums, count, half, raise, lower, invert, out)
        {
            return;
        }
    }
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    let done =
        super::armv7::radius3_interior_bytes(src, STRIDE, sums, count, half, raise, lower, invert, out);
    #[cfg(not(all(feature = "neon", target_arch = "arm", target_os = "linux")))]
    let done = 0usize;
    #[cfg(all(
        target_pointer_width = "32",
        not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
    ))]
    {
        radius3_interior_bytes_sliding32::<STRIDE>(
            src,
            sums,
            count,
            half,
            raise,
            lower,
            invert,
            &mut out[done..],
        );
        return;
    }
    #[allow(unreachable_code)]
    {
        let n = out.len();
        let (c0, c1, c2, c3) = (
            &sums[..n],
            &sums[1..n + 1],
            &sums[2..n + 2],
            &sums[3..n + 3],
        );
        let (c4, c5, c6) = (&sums[4..n + 4], &sums[5..n + 5], &sums[6..n + 6]);
        if lower == 0 {
            for k in done..n {
                let window = c0[k] + c1[k] + c2[k] + c3[k] + c4[k] + c5[k] + c6[k] + half;
                let threshold = (u16::from(src[k * STRIDE]) * count).saturating_add(raise);
                out[k] = u8::from(window < threshold) ^ invert;
            }
        } else {
            for k in done..n {
                let window = c0[k] + c1[k] + c2[k] + c3[k] + c4[k] + c5[k] + c6[k] + half;
                let threshold = (u16::from(src[k * STRIDE]) * count)
                    .saturating_add(raise)
                    .saturating_sub(lower);
                out[k] = u8::from(window < threshold) ^ invert;
            }
        }
    }
}

/// 32-bit scalar sliding-window interior kernel for radius-3 adaptive mean:
/// 2 `u16` loads + 2 adds per pixel (instead of 7 loads + 7 adds) and zero
/// saturating arithmetic (valid because `window <= 12_519 < u16::MAX` and
/// at most one of `raise`/`lower` is non-zero).
#[cfg(any(
    all(
        target_pointer_width = "32",
        not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
    ),
    test
))]
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn radius3_interior_bytes_sliding32<const STRIDE: usize>(
    src: &[u8],
    sums: &[u16],
    count: u16,
    half: u16,
    raise: u16,
    lower: u16,
    invert: u8,
    out: &mut [u8],
) {
    let n = out.len();
    if n == 0 {
        return;
    }
    let count_i32 = i32::from(count);
    let mut adj_window = i32::from(sums[0])
        + i32::from(sums[1])
        + i32::from(sums[2])
        + i32::from(sums[3])
        + i32::from(sums[4])
        + i32::from(sums[5])
        + i32::from(sums[6])
        + i32::from(half)
        - (i32::from(raise) - i32::from(lower));
    let last = n - 1;
    let leave = &sums[..last];
    let enter = &sums[7..7 + last];
    for k in 0..last {
        let threshold = i32::from(src[k * STRIDE]) * count_i32;
        out[k] = u8::from(adj_window < threshold) ^ invert;
        adj_window += i32::from(enter[k]) - i32::from(leave[k]);
    }
    let threshold = i32::from(src[last * STRIDE]) * count_i32;
    out[last] = u8::from(adj_window < threshold) ^ invert;
}

/// Fused single-pass sliding-window interior threshold directly into
/// `CompactRunImage` runs via 32-bit word accumulation (shared by radius-3
/// `WINDOW_W = 7` and radius-5 `WINDOW_W = 11` on 32-bit targets).
///
/// Eliminates intermediate byte buffers, byte-to-bit packing, LUT lookups,
/// saturating arithmetic, and 64-bit word shifts; fast-skips uniform background
/// (`word == 0`) and uniform foreground (`word == u32::MAX`) 32-pixel spans in
/// a single branch. Bit-exact to the rounded-mean threshold rule.
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn radius_interior_sliding_to_runs<
    const WINDOW_W: usize,
    const INVERT: bool,
    const FIXED_COUNT: i32,
>(
    src: &[u8],
    sums: &[u16],
    count: i32,
    half: i32,
    adj_shift: i32,
    base_x: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    let count_i32 = if FIXED_COUNT != 0 { FIXED_COUNT } else { count };
    radius_interior_sliding_to_runs_core::<INVERT>(
        WINDOW_W, src, sums, count_i32, half, adj_shift, base_x, run_start, runs,
    );
}

/// Shared 32-bit MCU interior sliding-window threshold-to-runs kernel for both
/// radius-3 (`window_w == 7`) and radius-5 (`window_w == 11`) rows.
///
/// Aligns `src` to a 4-byte boundary and sweeps all aligned 4-pixel `u32`
/// words up to `src.len() - 1` in chunks of up to 8 words (`32` px) using
/// native aligned `lw` loads and branchless full/empty-chunk run merging,
/// collapsing 8 monomorphizations into 2 shared `#[inline(never)]` kernels.
#[cfg(any(
    all(
        target_pointer_width = "32",
        not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
    ),
    test
))]
#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn radius_interior_sliding_to_runs_core<const INVERT: bool>(
    window_w: usize,
    src: &[u8],
    sums: &[u16],
    count_i32: i32,
    half: i32,
    adj_shift: i32,
    base_x: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    let n = src.len();
    if n == 0 || sums.len() < window_w.saturating_add(n - 1) {
        return;
    }
    let mut adj_window = half - adj_shift + i32::from(INVERT);
    for &s in &sums[..window_w] {
        adj_window += i32::from(s);
    }

    let last = n - 1;
    let mut pos = 0usize;
    let mut cur_run = *run_start;
    runs.with_reserved_row(n / 2 + 2, |writer| {
        let align_rem = (4 - ((src.as_ptr() as usize) & 3)) & 3;
        if last >= align_rem + 4 {
            if align_rem > 0 {
                let mut prefix_word = 0u32;
                for b in 0..align_rem {
                    let threshold = i32::from(src[b]) * count_i32;
                    let fg = if INVERT {
                        threshold < adj_window
                    } else {
                        adj_window < threshold
                    };
                    prefix_word |= u32::from(fg) << b;
                    adj_window += i32::from(sums[window_w + b]) - i32::from(sums[b]);
                }
                cur_run = append_bit_runs_u32(prefix_word, align_rem, base_x, cur_run, writer);
                pos = align_rem;
            }
            let mut rem_words = (last - pos) / 4;
            #[allow(unsafe_code)]
            // SAFETY: `pos == align_rem` makes `src.as_ptr().add(pos)` 4-byte
            // aligned; `pos + rem_words * 4 <= last < n == src.len()`, and
            // `window_w + pos + rem_words * 4 <= window_w + last <= sums.len()`.
            unsafe {
                let mut sp = src.as_ptr().add(pos).cast::<u32>();
                let mut lp = sums.as_ptr().add(pos);
                let mut ep = sums.as_ptr().add(pos + window_w);
                while rem_words > 0 {
                    let chunk_words = rem_words.min(8);
                    let mut word = 0u32;
                    let mut shift = 0u32;
                    for _ in 0..chunk_words {
                        let sw = u32::from_le(*sp);
                        sp = sp.add(1);
                        let p0 = (sw & 0xFF) as i32;
                        let p1 = ((sw >> 8) & 0xFF) as i32;
                        let p2 = ((sw >> 16) & 0xFF) as i32;
                        let p3 = (sw >> 24) as i32;

                        let fg0 = if INVERT {
                            p0 * count_i32 < adj_window
                        } else {
                            adj_window < p0 * count_i32
                        };
                        adj_window += i32::from(*ep) - i32::from(*lp);

                        let fg1 = if INVERT {
                            p1 * count_i32 < adj_window
                        } else {
                            adj_window < p1 * count_i32
                        };
                        adj_window += i32::from(*ep.add(1)) - i32::from(*lp.add(1));

                        let fg2 = if INVERT {
                            p2 * count_i32 < adj_window
                        } else {
                            adj_window < p2 * count_i32
                        };
                        adj_window += i32::from(*ep.add(2)) - i32::from(*lp.add(2));

                        let fg3 = if INVERT {
                            p3 * count_i32 < adj_window
                        } else {
                            adj_window < p3 * count_i32
                        };
                        adj_window += i32::from(*ep.add(3)) - i32::from(*lp.add(3));

                        lp = lp.add(4);
                        ep = ep.add(4);
                        let nib = u32::from(fg0)
                            | (u32::from(fg1) << 1)
                            | (u32::from(fg2) << 2)
                            | (u32::from(fg3) << 3);
                        word |= nib << shift;
                        shift += 4;
                    }
                    let chunk_bits = chunk_words * 4;
                    let full_mask = u32::MAX >> (32 - chunk_bits);
                    let x = base_x + pos;
                    if word == 0 {
                        if cur_run != NO_RUN {
                            writer.push(crate::types::RowRun {
                                start_x: cur_run as u16,
                                end_x: x as u16,
                            });
                            cur_run = NO_RUN;
                        }
                    } else if word == full_mask {
                        if cur_run == NO_RUN {
                            cur_run = x;
                        }
                    } else {
                        cur_run = append_bit_runs_u32(word, chunk_bits, x, cur_run, writer);
                    }
                    pos += chunk_bits;
                    rem_words -= chunk_words;
                }
            }
        }

        let rem = n - pos;
        let mut word = 0u32;
        for b in 0..(rem - 1) {
            let k = pos + b;
            let threshold = i32::from(src[k]) * count_i32;
            let fg = if INVERT {
                threshold < adj_window
            } else {
                adj_window < threshold
            };
            word |= u32::from(fg) << b;
            adj_window += i32::from(sums[window_w + k]) - i32::from(sums[k]);
        }
        let last_threshold = i32::from(src[last]) * count_i32;
        let last_fg = if INVERT {
            last_threshold < adj_window
        } else {
            adj_window < last_threshold
        };
        word |= u32::from(last_fg) << (rem - 1);
        cur_run = append_bit_runs_u32(word, rem, base_x + pos, cur_run, writer);
    });
    *run_start = cur_run;
}

/// Single-pass 32-bit MCU steady-state radius-3 row kernel (`vertical_count == 7`,
/// `STRIDE == 1`, `width > 6`): updates `column_sums[x] += new_row[x] - old_row[x]`
/// on the fly as the 7-column sliding window advances, cutting `column_sums`
/// memory traffic in half on scalar 32-bit MCUs without blocking auto-vectorization
/// on wider SIMD targets.
#[cfg(any(
    all(
        target_pointer_width = "32",
        not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
    ),
    test
))]
#[allow(clippy::too_many_arguments)]
pub(crate) fn adaptive_mean_radius3_fused_row_compact_runs_scalar(
    src_data: &[u8],
    new_row: &[u8],
    old_row: &[u8],
    column_sums: &mut [u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    runs: &mut CompactRunImage,
) {
    const RADIUS: usize = 3;
    const WINDOW_W: usize = 7;
    const COUNT: i32 = 49;
    const HALF: i32 = 24;
    const NO_RUN: usize = usize::MAX;

    if width <= RADIUS * 2
        || src_data.len() < width
        || new_row.len() < width
        || old_row.len() < width
        || column_sums.len() < width
    {
        return;
    }

    eidos_frame::backend_tally::note(eidos_core::CvBackendKind::ScalarSpecialized, width);

    // 1. Update the initial 7 column sums and emit left edge columns `0..3`.
    let column_sums = &mut column_sums[..width];
    let new_row = &new_row[..width];
    let old_row = &old_row[..width];
    let src_data = &src_data[..width];
    for ((cs, &nr), &or) in column_sums[..WINDOW_W]
        .iter_mut()
        .zip(&new_row[..WINDOW_W])
        .zip(&old_row[..WINDOW_W])
    {
        *cs = cs.wrapping_add(u16::from(nr)).wrapping_sub(u16::from(or));
    }
    let invert = polarity == ThresholdPolarity::BinaryInv;
    let invert_u8 = u8::from(invert);
    let mut left_bits = 0u32;
    for (x, &src_px) in src_data[..RADIUS].iter().enumerate() {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
        let thresholded =
            rounded_mean_threshold_value(src_px, window_sum, horizontal_count * 7, offset);
        left_bits |= u32::from(u8::from(thresholded != 0) ^ invert_u8) << x;
    }

    runs.with_reserved_row(width / 2 + 2, |writer| {
        let mut run_start = append_bit_runs_u32(left_bits, RADIUS, 0, NO_RUN, writer);

        // 2. Fused interior sweep (`3..width - 3`): updates `column_sums[x + 4]`
        //    as each column enters the 7-wide sliding window.
        let adj_shift = (i32::from(offset) + 1) * COUNT;
        let mut adj_window = HALF - adj_shift;
        for &s in &column_sums[..WINDOW_W] {
            adj_window += i32::from(s);
        }
        run_start = if invert {
            radius3_fused_interior_scalar::<true>(
                src_data,
                new_row,
                old_row,
                column_sums,
                width,
                adj_window,
                run_start,
                writer,
            )
        } else {
            radius3_fused_interior_scalar_binary(
                src_data,
                new_row,
                old_row,
                column_sums,
                width,
                adj_window,
                run_start,
                writer,
            )
        };

        // 3. Emit right edge columns `width - 3..width` using the updated sums.
        let interior_end = width - RADIUS;
        let mut right_bits = 0u32;
        for (i, &src_px) in src_data[interior_end..width].iter().enumerate() {
            let x = interior_end + i;
            let (window_sum, horizontal_count) =
                radius3_box_edge_window_u16(column_sums, width, x);
            let thresholded =
                rounded_mean_threshold_value(src_px, window_sum, horizontal_count * 7, offset);
            right_bits |= u32::from(u8::from(thresholded != 0) ^ invert_u8) << i;
        }
        run_start = append_bit_runs_u32(right_bits, RADIUS, interior_end, run_start, writer);
        if run_start != NO_RUN {
            writer.push(crate::types::RowRun {
                start_x: run_start as u16,
                end_x: width as u16,
            });
        }
    });
}

#[cfg(any(
    all(
        target_pointer_width = "32",
        not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
    ),
    test
))]
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn radius3_fused_interior_scalar_binary(
    src: &[u8],
    new_row: &[u8],
    old_row: &[u8],
    column_sums: &mut [u16],
    width: usize,
    adj_window: i32,
    run_start: usize,
    writer: &mut crate::types::ReservedRowRuns<'_>,
) -> usize {
    radius3_fused_interior_scalar::<false>(
        src,
        new_row,
        old_row,
        column_sums,
        width,
        adj_window,
        run_start,
        writer,
    )
}

#[cfg(any(
    all(
        target_pointer_width = "32",
        not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
    ),
    test
))]
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn radius3_fused_interior_scalar_unaligned<const INVERT: bool>(
    src: &[u8],
    new_row: &[u8],
    old_row: &[u8],
    column_sums: &mut [u16],
    last: usize,
    mut adj_window: i32,
    mut run_start: usize,
    runs: &mut crate::types::ReservedRowRuns<'_>,
) -> (usize, i32, usize) {
    const RADIUS: usize = 3;
    const WINDOW_W: usize = 7;
    const COUNT: i32 = 49;
    const NO_RUN: usize = usize::MAX;

    let chunks = last / 32;
    let total = chunks * 32;
    let mut pos = 0usize;
    if let (Some(src_sl), Some(new_sl), Some(old_sl)) = (
        src.get(..total),
        new_row.get(WINDOW_W..WINDOW_W + total),
        old_row.get(WINDOW_W..WINDOW_W + total),
    ) {
        for ((s_chunk, n_chunk), o_chunk) in src_sl
            .chunks_exact(32)
            .zip(new_sl.chunks_exact(32))
            .zip(old_sl.chunks_exact(32))
        {
            let mut word = 0u32;
            for b in 0..32 {
                let threshold = i32::from(s_chunk[b]) * COUNT;
                let fg = if INVERT {
                    threshold < adj_window
                } else {
                    adj_window < threshold
                };
                word |= u32::from(fg) << b;
                let leave_val = column_sums[pos + b];
                let enter_idx = pos + b + WINDOW_W;
                let enter_val = column_sums[enter_idx]
                    .wrapping_add(u16::from(n_chunk[b]))
                    .wrapping_sub(u16::from(o_chunk[b]));
                column_sums[enter_idx] = enter_val;
                adj_window += i32::from(enter_val) - i32::from(leave_val);
            }
            let x = RADIUS + pos;
            if word == 0 {
                if run_start != NO_RUN {
                    runs.push(crate::types::RowRun {
                        start_x: run_start as u16,
                        end_x: x as u16,
                    });
                    run_start = NO_RUN;
                }
            } else if word == u32::MAX {
                if run_start == NO_RUN {
                    run_start = x;
                }
            } else {
                run_start = append_bit_runs_u32(word, 32, x, run_start, runs);
            }
            pos += 32;
        }
    }
    (pos, adj_window, run_start)
}

#[cfg(any(
    all(
        target_pointer_width = "32",
        not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
    ),
    test
))]
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn radius3_fused_interior_scalar<const INVERT: bool>(
    src_data: &[u8],
    new_row: &[u8],
    old_row: &[u8],
    column_sums: &mut [u16],
    width: usize,
    mut adj_window: i32,
    mut run_start: usize,
    runs: &mut crate::types::ReservedRowRuns<'_>,
) -> usize {
    const RADIUS: usize = 3;
    const WINDOW_W: usize = 7;
    const COUNT: i32 = 49;
    const MASK_EVEN: u32 = 0x00ff_00ff;
    const NO_RUN: usize = usize::MAX;

    // For `INVERT` (`adj_window >= threshold`), bias `adj_window` by +1 so the
    // integer comparison becomes `threshold < adj_window` (single `slt`, zero
    // `xori` per pixel on RV32).
    if INVERT {
        adj_window += 1;
    }

    let n = width - 2 * RADIUS;
    let last = n - 1;
    let src = &src_data[RADIUS..RADIUS + n];
    let mut pos = 0usize;

    // Fast path when `src_data`, `new_row`, `old_row`, and `column_sums` are
    // all 4-byte aligned and there is at least one 4-pixel word starting at
    // `x = 4` (`pos = 1`): emit pixel `x = 3` (`pos = 0`) so `src_data[4..]`,
    // `new_row[8..]`, `old_row[8..]`, `column_sums[2..]`, and `column_sums[8..]`
    // are all 4-byte aligned, then sweep ALL aligned 4-pixel words up to `last`
    // in chunks of up to 8 words (32 px), eliminating the 8..24-pixel scalar
    // tail on every row of 80/160/320/640-wide slices.
    if last >= 5
        && (src_data.as_ptr() as usize) & 3 == 0
        && (new_row.as_ptr() as usize) & 3 == 0
        && (old_row.as_ptr() as usize) & 3 == 0
        && (column_sums.as_ptr() as usize) & 3 == 0
    {
        let s0 = i32::from(src[0]) * COUNT;
        let fg0 = if INVERT {
            s0 < adj_window
        } else {
            adj_window < s0
        };
        run_start = append_bit_runs_u32(u32::from(fg0), 1, RADIUS, run_start, runs);
        let leave0 = column_sums[0];
        let enter0 = column_sums[WINDOW_W]
            .wrapping_add(u16::from(new_row[WINDOW_W]))
            .wrapping_sub(u16::from(old_row[WINDOW_W]));
        column_sums[WINDOW_W] = enter0;
        adj_window += i32::from(enter0) - i32::from(leave0);
        pos = 1;

        let total_words = (last - 1) / 4;
        let aligned_bytes = total_words * 4;
        if aligned_bytes > 0
            && src_data.len() >= 4 + aligned_bytes
            && new_row.len() >= 8 + aligned_bytes
            && old_row.len() >= 8 + aligned_bytes
            && column_sums.len() >= 1 + aligned_bytes + WINDOW_W
        {
            let cs_base_ptr = column_sums.as_mut_ptr();
            #[allow(unsafe_code)]
            // SAFETY:
            // - `src_data`, `new_row`, `old_row`, and `column_sums` are 4-byte
            //   aligned, offsets `4` and `8` are multiples of 4, and all lengths
            //   cover `aligned_bytes = total_words * 4` (verified above).
            // - `enter_ptr` starts at `u16` index `8` (byte offset 16, 4-byte
            //   aligned) and advances by 2 `u32` (4 `u16`) per word, reaching at
            //   most `aligned_bytes + 7 < column_sums.len()`.
            // - `leave_ptr` starts at `u16` index `2` (byte offset 4, 4-byte
            //   aligned) and reads `(base+1..=base+4)`, strictly disjoint from
            //   `enter_ptr` `(base+7..=base+10)` within every step.
            unsafe {
                let mut s_ptr = src_data.as_ptr().add(4).cast::<u32>();
                let mut n_ptr = new_row.as_ptr().add(8).cast::<u32>();
                let mut o_ptr = old_row.as_ptr().add(8).cast::<u32>();
                let mut enter_ptr = cs_base_ptr.add(1 + WINDOW_W).cast::<u32>();
                let mut leave_ptr = cs_base_ptr.add(2).cast::<u32>();
                let mut l0 = i32::from(cs_base_ptr.add(1).read());
                let mut rem_words = total_words;
                while rem_words > 0 {
                    let chunk_words = rem_words.min(8);
                    let chunk_bits = chunk_words * 4;
                    let mut word = 0u32;
                    for w in 0..chunk_words {
                        let sv = u32::from_le(s_ptr.read());
                        let nv = u32::from_le(n_ptr.read());
                        let ov = u32::from_le(o_ptr.read());
                        s_ptr = s_ptr.add(1);
                        n_ptr = n_ptr.add(1);
                        o_ptr = o_ptr.add(1);

                        let c01 = u32::from_le(enter_ptr.read());
                        let n01 = (nv & 0x0000_00ff) | ((nv & 0x0000_ff00) << 8);
                        let o01 = (ov & 0x0000_00ff) | ((ov & 0x0000_ff00) << 8);
                        let e01 = c01.wrapping_sub(o01).wrapping_add(n01);
                        enter_ptr.write(e01.to_le());

                        let c23 = u32::from_le(enter_ptr.add(1).read());
                        let n23 = ((nv >> 16) & 0x0000_00ff) | ((nv >> 8) & 0x00ff_0000);
                        let o23 = ((ov >> 16) & 0x0000_00ff) | ((ov >> 8) & 0x00ff_0000);
                        let e23 = c23.wrapping_sub(o23).wrapping_add(n23);
                        enter_ptr.add(1).write(e23.to_le());
                        enter_ptr = enter_ptr.add(2);

                        let l12 = u32::from_le(leave_ptr.read());
                        let l34 = u32::from_le(leave_ptr.add(1).read());
                        leave_ptr = leave_ptr.add(2);

                        // 255 * 49 = 12,495 <= 0xFFFF -> two pixels × 49 per `mul`
                        // with zero cross-lane carry.
                        let sv_even = (sv & MASK_EVEN).wrapping_mul(COUNT as u32);
                        let sv_odd = ((sv >> 8) & MASK_EVEN).wrapping_mul(COUNT as u32);

                        let s0 = (sv_even & 0xffff) as i32;
                        let fg0 = if INVERT { s0 < adj_window } else { adj_window < s0 };
                        adj_window += (e01 & 0xffff) as i32 - l0;

                        let s1 = (sv_odd & 0xffff) as i32;
                        let fg1 = if INVERT { s1 < adj_window } else { adj_window < s1 };
                        adj_window += (e01 >> 16) as i32 - (l12 & 0xffff) as i32;

                        let s2 = (sv_even >> 16) as i32;
                        let fg2 = if INVERT { s2 < adj_window } else { adj_window < s2 };
                        adj_window += (e23 & 0xffff) as i32 - (l12 >> 16) as i32;

                        let s3 = (sv_odd >> 16) as i32;
                        let fg3 = if INVERT { s3 < adj_window } else { adj_window < s3 };
                        adj_window += (e23 >> 16) as i32 - (l34 & 0xffff) as i32;
                        l0 = (l34 >> 16) as i32;

                        let nib = u32::from(fg0)
                            | (u32::from(fg1) << 1)
                            | (u32::from(fg2) << 2)
                            | (u32::from(fg3) << 3);
                        word |= nib << (w * 4);
                    }
                    let x = RADIUS + pos;
                    let full_mask = u32::MAX >> (32 - chunk_bits);
                    if word == 0 {
                        if run_start != NO_RUN {
                            runs.push(crate::types::RowRun {
                                start_x: run_start as u16,
                                end_x: x as u16,
                            });
                            run_start = NO_RUN;
                        }
                    } else if word == full_mask {
                        if run_start == NO_RUN {
                            run_start = x;
                        }
                    } else {
                        run_start = append_bit_runs_u32(word, chunk_bits, x, run_start, runs);
                    }
                    pos += chunk_bits;
                    rem_words -= chunk_words;
                }
            }
        }
    } else if last >= 32 {
        let (done, adj, rs) = radius3_fused_interior_scalar_unaligned::<INVERT>(
            src,
            new_row,
            old_row,
            column_sums,
            last,
            adj_window,
            run_start,
            runs,
        );
        pos = done;
        adj_window = adj;
        run_start = rs;
    }

    let rem = n - pos;
    let mut word = 0u32;
    if pos < last
        && let (Some(rem_src), Some(rem_new), Some(rem_old)) = (
            src.get(pos..last),
            new_row.get(pos + WINDOW_W..last + WINDOW_W),
            old_row.get(pos + WINDOW_W..last + WINDOW_W),
        )
        && last + WINDOW_W <= column_sums.len()
    {
        for (b, ((&src_px, &nr), &or)) in rem_src
            .iter()
            .zip(rem_new.iter())
            .zip(rem_old.iter())
            .enumerate()
        {
            let k = pos + b;
            let threshold = i32::from(src_px) * COUNT;
            let fg = if INVERT {
                threshold < adj_window
            } else {
                adj_window < threshold
            };
            word |= u32::from(fg) << b;
            let leave_val = column_sums[k];
            let enter_idx = k + WINDOW_W;
            let enter_val = column_sums[enter_idx]
                .wrapping_add(u16::from(nr))
                .wrapping_sub(u16::from(or));
            column_sums[enter_idx] = enter_val;
            adj_window += i32::from(enter_val) - i32::from(leave_val);
        }
    }
    let last_threshold = i32::from(src[last]) * COUNT;
    let last_fg = if INVERT {
        last_threshold < adj_window
    } else {
        adj_window < last_threshold
    };
    word |= u32::from(last_fg) << (rem - 1);
    append_bit_runs_u32(word, rem, RADIUS + pos, run_start, runs)
}

#[cfg(any(
    all(
        target_pointer_width = "32",
        not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
    ),
    test
))]
#[allow(clippy::manual_isolate_lowest_one)]
#[inline(always)]
fn ctz32_nonzero(x: u32) -> usize {
    #[cfg(all(target_arch = "riscv32", not(target_feature = "zbb")))]
    {
        const DEBRUIJN: [u8; 32] = [
            0, 1, 28, 2, 29, 14, 24, 3, 30, 22, 20, 15, 25, 17, 4, 8, 31, 27, 13, 23, 21, 19, 16,
            7, 26, 12, 18, 6, 11, 5, 10, 9,
        ];
        let idx = (x.isolate_lowest_one().wrapping_mul(0x077C_B531)) >> 27;
        usize::from(DEBRUIJN[idx as usize])
    }
    #[cfg(not(all(target_arch = "riscv32", not(target_feature = "zbb"))))]
    {
        x.trailing_zeros() as usize
    }
}

#[cfg(any(
    all(
        target_pointer_width = "32",
        not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
    ),
    test
))]
#[inline]
fn append_bit_runs_u32(
    bits: u32,
    lanes: usize,
    base_x: usize,
    run_start: usize,
    runs: &mut crate::types::ReservedRowRuns<'_>,
) -> usize {
    const NO_RUN: usize = usize::MAX;
    if lanes == 0 {
        return run_start;
    }
    let lane_mask = if lanes >= 32 {
        u32::MAX
    } else {
        (1u32 << lanes) - 1
    };
    let bits = bits & lane_mask;
    let open = run_start != NO_RUN;
    let mut flips = (bits ^ ((bits << 1) | u32::from(open))) & lane_mask;
    let mut start = run_start;
    if open {
        if flips == 0 {
            return start;
        }
        let end_x = base_x + ctz32_nonzero(flips);
        runs.push(crate::types::RowRun {
            start_x: start as u16,
            end_x: end_x as u16,
        });
        flips &= flips - 1;
        start = NO_RUN;
    }
    while flips != 0 {
        let s = base_x + ctz32_nonzero(flips);
        flips &= flips - 1;
        if flips == 0 {
            return s;
        }
        let e = base_x + ctz32_nonzero(flips);
        flips &= flips - 1;
        runs.push(crate::types::RowRun {
            start_x: s as u16,
            end_x: e as u16,
        });
    }
    start
}

/// Packs the first `groups` 64-byte groups of `bytes` into `words`, one word
/// per group. The RVV kernel does all of them with mask stores when V is
/// present, the armv7 NEON kernel with shifts and pairwise adds; otherwise
/// each group goes through [`pack_bytes_to_bits`].
#[inline(always)]
fn pack_groups(bytes: &[u8], groups: usize, words: &mut [u64]) {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    {
        if super::rvv::pack_bytes_to_words(&bytes[..groups * 64], &mut words[..groups]) {
            return;
        }
    }
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    {
        if super::armv7::pack_bytes_to_words(&bytes[..groups * 64], &mut words[..groups]) {
            return;
        }
    }
    for (word, group) in bytes.chunks_exact(64).take(groups).enumerate() {
        words[word] = pack_bytes_to_bits(group);
    }
}

/// Bit `i` set when byte `i` of `bytes` is 1 (every byte is 0 or 1).
#[inline(always)]
fn pack_bytes_to_bits(bytes: &[u8]) -> u64 {
    #[cfg(target_pointer_width = "32")]
    {
        return pack_bytes_to_bits_u32(bytes);
    }
    #[allow(unreachable_code)]
    {
        let mut bits = 0u64;
        for (k, chunk) in bytes.chunks_exact(8).take(8).enumerate() {
            let word = u64::from_le_bytes(chunk.try_into().expect("an 8-byte chunk"));
            // Byte `i`'s low bit lands on bit `56 + i`; the eight products
            // never overlap and nothing carries into the top byte.
            bits |= (word.wrapping_mul(0x0102_0408_1020_4080) >> 56) << (8 * k);
        }
        bits
    }
}

/// 32-bit SWAR version of [`pack_bytes_to_bits`]: uses 32-bit single-cycle
/// multiplies (`0x0102_0408`) instead of 64-bit software multiplies on 32-bit MCUs.
#[cfg(any(target_pointer_width = "32", test))]
#[inline(always)]
fn pack_bytes_to_bits_u32(bytes: &[u8]) -> u64 {
    let mut lo = 0u32;
    for (k, chunk) in bytes[..32].chunks_exact(4).enumerate() {
        let word = u32::from_le_bytes(chunk.try_into().expect("a 4-byte chunk"));
        lo |= (word.wrapping_mul(0x0102_0408) >> 24) << (4 * k);
    }
    let mut hi = 0u32;
    for (k, chunk) in bytes[32..64].chunks_exact(4).enumerate() {
        let word = u32::from_le_bytes(chunk.try_into().expect("a 4-byte chunk"));
        hi |= (word.wrapping_mul(0x0102_0408) >> 24) << (4 * k);
    }
    u64::from(lo) | (u64::from(hi) << 32)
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
        // The NEON and x86 kernels take the full 11 x 11 window (`count`
        // 121) and compare `(value + offset + 1) * 121` in signed 16 bits,
        // so they run only on rows with all 11 rows summed and offsets
        // whose largest threshold, 270 * 121, stays below `i16::MAX`; the
        // other rows (the top and bottom five) and offsets take the RVV or
        // scalar route, which follow the rounded mean rule exactly.
        #[cfg(any(
            all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        ))]
        let full_window_kernel_fits = vertical_count == FULL_WIDTH && matches!(offset, -1..=14);
        #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
        let mut x = if (STRIDE == 1 || STRIDE == 2) && full_window_kernel_fits {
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
            not(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))),
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        let mut x = if STRIDE == 1 && full_window_kernel_fits {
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
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        let mut x = if STRIDE == 1 && vertical_count <= FULL_WIDTH {
            radius5_interior_rvv_runs(
                src_data,
                column_sums,
                RADIUS,
                interior_end,
                count,
                offset,
                invert,
                &mut run_start,
                runs,
            )
        } else {
            RADIUS
        };
        #[cfg(not(any(
            all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "rvv", target_arch = "riscv64")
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
            #[cfg(all(
                target_pointer_width = "32",
                not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
            ))]
            if STRIDE == 1 {
                let sums = &column_sums[x - RADIUS..interior_end + RADIUS];
                let src = &src_data[x..interior_end];
                let count_i32 = count as i32;
                let adj_shift = (i32::from(offset) + 1) * count_i32;
                if invert {
                    radius_interior_sliding_to_runs_core::<true>(
                        11,
                        src,
                        sums,
                        count_i32,
                        half_count as i32,
                        adj_shift,
                        x,
                        &mut run_start,
                        runs,
                    );
                } else {
                    radius_interior_sliding_to_runs_core::<false>(
                        11,
                        src,
                        sums,
                        count_i32,
                        half_count as i32,
                        adj_shift,
                        x,
                        &mut run_start,
                        runs,
                    );
                }
                x = interior_end;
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

/// The interior pixels `from..to` (`from >= 5`, `to + 5 <= width`) of a
/// stride-1 radius-5 row on RVV, as foreground runs that continue the run
/// open in `run_start`. The kernel gives each pixel a 0/1 byte from its full
/// 11-column window by the rule of [`radius3_row_bits_into_runs`] (the
/// rounded mean rule with the threshold clamped to `u16`, exact because
/// `count <= 121` keeps every window and `value * count` in range), and the
/// bytes are packed 64 at a time and cut into runs. Returns the first pixel
/// it did not cover: `to`, or `from` without V.
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn radius5_interior_rvv_runs(
    src_data: &[u8],
    column_sums: &[u16],
    from: usize,
    to: usize,
    count: u32,
    offset: i16,
    invert: bool,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    const RADIUS: usize = 5;
    /// Pixels per byte buffer, a whole number of words.
    const CHUNK: usize = 256;
    if from >= to || !eidos_frame::rvv::available() {
        return from;
    }
    eidos_frame::backend_tally::note(eidos_core::CvBackendKind::Rvv, to - from);
    let half = (count / 2) as u16;
    let shift = (i32::from(offset) + 1) * count as i32;
    let (raise, lower) = if shift >= 0 {
        (shift.min(i32::from(u16::MAX)) as u16, 0)
    } else {
        (0, (-shift).min(i32::from(u16::MAX)) as u16)
    };
    let count = count as u16;
    let invert = u8::from(invert);
    let mut bytes = [0u8; CHUNK];
    let mut x = from;
    while x < to {
        let end = (x + CHUNK).min(to);
        let sums = &column_sums[x - RADIUS..end + RADIUS];
        let out = &mut bytes[..end - x];
        if !super::rvv::radius5_interior_bytes(&src_data[x..end], sums, count, half, raise, lower, invert, out) {
            return x;
        }
        // Bytes past `end` in the last word are stale 0/1 values of an
        // earlier span; `append_bit_runs` drops their lanes.
        let groups = (end - x).div_ceil(64);
        let mut words = [0u64; CHUNK / 64];
        pack_groups(&bytes, groups, &mut words);
        for (word, bits) in words[..groups].iter().enumerate() {
            let base = x + word * 64;
            let lanes = (end - base).min(64);
            crate::types::append_bit_runs(*bits, lanes, base, run_start, runs);
        }
        x = end;
    }
    to
}

#[cfg(test)]
mod scalar32_tests {
    use super::*;

    #[test]
    fn radius3_sliding32_and_pack_u32_match_64bit_bit_for_bit() {
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for width in [1usize, 2, 7, 31, 64, 129] {
            let src: Vec<u8> = (0..width).map(|_| next() as u8).collect();
            let sums: Vec<u16> = (0..width + 6).map(|_| (next() % (7 * 255 + 1)) as u16).collect();
            for vertical_count in [4u32, 7] {
                let count = (7 * vertical_count) as u16;
                let half = count / 2;
                for offset in [-260i16, -20, -1, 0, 7, 25, 260] {
                    let shift = (i32::from(offset) + 1) * i32::from(count);
                    let (raise, lower) = if shift >= 0 {
                        (shift.min(i32::from(u16::MAX)) as u16, 0)
                    } else {
                        (0, (-shift).min(i32::from(u16::MAX)) as u16)
                    };
                    for invert in [0u8, 1] {
                        let mut want = vec![0u8; width];
                        let mut got = vec![0u8; width];
                        radius3_interior_bytes::<1>(
                            &src, &sums, count, half, raise, lower, invert, &mut want,
                        );
                        radius3_interior_bytes_sliding32::<1>(
                            &src, &sums, count, half, raise, lower, invert, &mut got,
                        );
                        assert_eq!(
                            got, want,
                            "width={width} vc={vertical_count} offset={offset} invert={invert}"
                        );
                    }
                }
            }
        }
        // Exhaustive bit-packing check on random & corner 64-byte chunks.
        for trial in 0..128 {
            let mut bytes = [0u8; 64];
            for (i, b) in bytes.iter_mut().enumerate() {
                *b = match trial {
                    0 => 0,
                    1 => 1,
                    2 => (i & 1) as u8,
                    3 => ((i + 1) & 1) as u8,
                    _ => (next() & 1) as u8,
                };
            }
            assert_eq!(
                pack_bytes_to_bits_u32(&bytes),
                pack_bytes_to_bits(&bytes),
                "trial={trial}"
            );
        }
    }

    #[test]
    fn column_rows_u16_swar32_matches_scalar_at_max_u16_range() {
        let mut state = 0xD1B5_4A32_D192_ED03u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for width in [0usize, 1, 2, 3, 4, 5, 7, 15, 31, 32, 33, 67] {
            let add: Vec<u8> = (0..width).map(|_| next() as u8).collect();
            let sub: Vec<u8> = (0..width).map(|_| next() as u8).collect();
            // Include boundary values up to `u16::MAX - add[i] + sub[i]` and `sub[i]`.
            let base: Vec<u16> = (0..width)
                .map(|i| match i % 4 {
                    0 => u16::from(sub[i]),
                    1 => u16::MAX - u16::from(add[i]),
                    2 => u16::from(sub[i]) + (next() % 1500) as u16,
                    _ => (u16::MAX - u16::from(add[i])).max(u16::from(sub[i])),
                })
                .collect();

            // ADD only (starting from <= u16::MAX - 255)
            let mut want_add: Vec<u16> = base.iter().map(|&v| v.min(u16::MAX - 255)).collect();
            let mut got_add = want_add.clone();
            for (s, &a) in want_add.iter_mut().zip(&add) {
                *s += u16::from(a);
            }
            super::column_rows_u16_swar32::<true, false>(&mut got_add, &add, &[]);
            assert_eq!(got_add, want_add, "ADD width={width}");

            // SUB only (starting from >= sub[i])
            let mut want_sub = base.clone();
            let mut got_sub = base.clone();
            for (s, &b) in want_sub.iter_mut().zip(&sub) {
                *s -= u16::from(b);
            }
            super::column_rows_u16_swar32::<false, true>(&mut got_sub, &[], &sub);
            assert_eq!(got_sub, want_sub, "SUB width={width}");

            // ADD + SUB (starting from >= sub[i] and <= u16::MAX - add[i] + sub[i])
            let mut want_both = base.clone();
            let mut got_both = base.clone();
            for ((s, &a), &b) in want_both.iter_mut().zip(&add).zip(&sub) {
                *s = *s - u16::from(b) + u16::from(a);
            }
            super::column_rows_u16_swar32::<true, true>(&mut got_both, &add, &sub);
            assert_eq!(got_both, want_both, "ADD+SUB width={width}");
        }
    }

    #[test]
    fn radius3_sliding_to_runs_matches_byte_pack_reference() {
        let mut state = 0x517C_C1B7_2722_0A95u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for width in [1usize, 2, 7, 31, 32, 33, 63, 64, 65, 131] {
            let src: Vec<u8> = (0..width).map(|_| next() as u8).collect();
            let sums: Vec<u16> = (0..width + 6)
                .map(|_| (next() % (7 * 255 + 1)) as u16)
                .collect();
            for vertical_count in [4u32, 7] {
                let count = (7 * vertical_count) as u16;
                let half = count / 2;
                for offset in [-260i16, -7, 0, 7, 260] {
                    let shift = (i32::from(offset) + 1) * i32::from(count);
                    let (raise, lower) = if shift >= 0 {
                        (shift.min(i32::from(u16::MAX)) as u16, 0)
                    } else {
                        (0, (-shift).min(i32::from(u16::MAX)) as u16)
                    };
                    for invert in [0u8, 1] {
                        let mut bytes = vec![0u8; width];
                        radius3_interior_bytes::<1>(
                            &src, &sums, count, half, raise, lower, invert, &mut bytes,
                        );
                        let mut want = CompactRunImage::default();
                        want.reset_dimensions((width + 10) as u32, 1).unwrap();
                        want.begin_row(0);
                        let mut rs = usize::MAX;
                        for (i, &b) in bytes.iter().enumerate() {
                            let x = 3 + i;
                            if b != 0 {
                                if rs == usize::MAX {
                                    rs = x;
                                }
                            } else if rs != usize::MAX {
                                want.push_run_reserved(crate::types::RowRun {
                                    start_x: rs as u16,
                                    end_x: x as u16,
                                });
                                rs = usize::MAX;
                            }
                        }
                        if rs != usize::MAX {
                            want.push_run_reserved(crate::types::RowRun {
                                start_x: rs as u16,
                                end_x: (3 + width) as u16,
                            });
                        }
                        want.finish_rows();

                        let mut got = CompactRunImage::default();
                        got.reset_dimensions((width + 10) as u32, 1).unwrap();
                        got.begin_row(0);
                        let mut rs = usize::MAX;
                        let adj_shift = i32::from(raise) - i32::from(lower);
                        if invert != 0 {
                            if count == 49 {
                                radius_interior_sliding_to_runs::<7, true, 49>(
                                    &src,
                                    &sums,
                                    49,
                                    i32::from(half),
                                    adj_shift,
                                    3,
                                    &mut rs,
                                    &mut got,
                                );
                            } else {
                                radius_interior_sliding_to_runs::<7, true, 0>(
                                    &src,
                                    &sums,
                                    i32::from(count),
                                    i32::from(half),
                                    adj_shift,
                                    3,
                                    &mut rs,
                                    &mut got,
                                );
                            }
                        } else if count == 49 {
                            radius_interior_sliding_to_runs::<7, false, 49>(
                                &src,
                                &sums,
                                49,
                                i32::from(half),
                                adj_shift,
                                3,
                                &mut rs,
                                &mut got,
                            );
                        } else {
                            radius_interior_sliding_to_runs::<7, false, 0>(
                                &src,
                                &sums,
                                i32::from(count),
                                i32::from(half),
                                adj_shift,
                                3,
                                &mut rs,
                                &mut got,
                            );
                        }
                        if rs != usize::MAX {
                            got.push_run_reserved(crate::types::RowRun {
                                start_x: rs as u16,
                                end_x: (3 + width) as u16,
                            });
                        }
                        got.finish_rows();
                        assert_eq!(
                            got, want,
                            "width={width} vc={vertical_count} offset={offset} invert={invert}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn radius5_sliding_to_runs_matches_reference() {
        let mut state = 0x2545_F491_4F6C_DD1Du64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for width in [1usize, 2, 11, 31, 32, 33, 64, 131] {
            let src: Vec<u8> = (0..width).map(|_| next() as u8).collect();
            let sums: Vec<u16> = (0..width + 10)
                .map(|_| (next() % (11 * 255 + 1)) as u16)
                .collect();
            for vertical_count in [6u32, 11] {
                let count = 11 * vertical_count;
                let half = (count / 2) as i32;
                for offset in [-260i16, -15, -1, 0, 7, 15, 260] {
                    let adj_shift = (i32::from(offset) + 1) * count as i32;
                    for invert in [false, true] {
                        let mut want = CompactRunImage::default();
                        want.reset_dimensions((width + 16) as u32, 1).unwrap();
                        want.begin_row(0);
                        let mut rs = usize::MAX;
                        for i in 0..width {
                            let wsum: u32 = sums[i..i + 11].iter().map(|&v| u32::from(v)).sum();
                            let fg =
                                (rounded_mean_threshold_value(src[i], wsum, count, offset) != 0)
                                    ^ invert;
                            let x = 5 + i;
                            if fg {
                                if rs == usize::MAX {
                                    rs = x;
                                }
                            } else if rs != usize::MAX {
                                want.push_run_reserved(crate::types::RowRun {
                                    start_x: rs as u16,
                                    end_x: x as u16,
                                });
                                rs = usize::MAX;
                            }
                        }
                        if rs != usize::MAX {
                            want.push_run_reserved(crate::types::RowRun {
                                start_x: rs as u16,
                                end_x: (5 + width) as u16,
                            });
                        }
                        want.finish_rows();

                        let mut got = CompactRunImage::default();
                        got.reset_dimensions((width + 16) as u32, 1).unwrap();
                        got.begin_row(0);
                        let mut rs = usize::MAX;
                        if invert {
                            if count == 121 {
                                radius_interior_sliding_to_runs::<11, true, 121>(
                                    &src, &sums, 121, half, adj_shift, 5, &mut rs, &mut got,
                                );
                            } else {
                                radius_interior_sliding_to_runs::<11, true, 0>(
                                    &src,
                                    &sums,
                                    count as i32,
                                    half,
                                    adj_shift,
                                    5,
                                    &mut rs,
                                    &mut got,
                                );
                            }
                        } else if count == 121 {
                            radius_interior_sliding_to_runs::<11, false, 121>(
                                &src, &sums, 121, half, adj_shift, 5, &mut rs, &mut got,
                            );
                        } else {
                            radius_interior_sliding_to_runs::<11, false, 0>(
                                &src,
                                &sums,
                                count as i32,
                                half,
                                adj_shift,
                                5,
                                &mut rs,
                                &mut got,
                            );
                        }
                        if rs != usize::MAX {
                            got.push_run_reserved(crate::types::RowRun {
                                start_x: rs as u16,
                                end_x: (5 + width) as u16,
                            });
                        }
                        got.finish_rows();
                        assert_eq!(
                            got, want,
                            "r5 width={width} vc={vertical_count} offset={offset} invert={invert}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn radius3_fused_row_scalar_matches_reference() {
        let mut state = 0x517C_C1B7_2722_0A95u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for width in [7usize, 8, 9, 37, 38, 39, 70, 71, 160, 240, 350] {
            let src: Vec<u8> = (0..width).map(|_| next() as u8).collect();
            let old_row: Vec<u8> = (0..width).map(|_| next() as u8).collect();
            let new_row: Vec<u8> = (0..width).map(|_| next() as u8).collect();
            let base_sums: Vec<u16> = (0..width)
                .map(|x| u16::from(old_row[x]) + (next() % (6 * 255 + 1)) as u16)
                .collect();
            for offset in [-10i16, -1, 0, 3, 7, 15] {
                for polarity in [ThresholdPolarity::Binary, ThresholdPolarity::BinaryInv] {
                    let mut ref_sums = base_sums.clone();
                    for x in 0..width {
                        ref_sums[x] = ref_sums[x]
                            .wrapping_add(u16::from(new_row[x]))
                            .wrapping_sub(u16::from(old_row[x]));
                    }
                    let mut want = CompactRunImage::default();
                    want.reset_dimensions(width as u32, 1).unwrap();
                    want.begin_row(0);
                    adaptive_mean_radius3_threshold_luma_row_compact_runs_u16::<1>(
                        &src,
                        &ref_sums,
                        width,
                        7,
                        offset,
                        polarity,
                        &mut want,
                    );
                    want.finish_rows();

                    let mut got_sums = base_sums.clone();
                    let mut got = CompactRunImage::default();
                    got.reset_dimensions(width as u32, 1).unwrap();
                    got.begin_row(0);
                    adaptive_mean_radius3_fused_row_compact_runs_scalar(
                        &src,
                        &new_row,
                        &old_row,
                        &mut got_sums,
                        width,
                        offset,
                        polarity,
                        &mut got,
                    );
                    got.finish_rows();

                    assert_eq!(
                        got_sums, ref_sums,
                        "sums width={width} offset={offset} polarity={polarity:?}"
                    );
                    assert_eq!(
                        got, want,
                        "runs width={width} offset={offset} polarity={polarity:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn fused_box_downscale_adaptive_mean_matches_unfused_bit_for_bit() {
        use crate::{AdaptiveMeanThreshold, AdaptiveThresholdConfig, ThresholdPolarity};
        use eidos_core::FourCc;
        use eidos_frame::pyramid::{box_downscale_luma, box4_downscale_luma_with_executor};
        use eidos_frame::from_bytes;

        struct WeightedSyncExec(&'static [u32]);
        impl eidos_core::BandExecutor for WeightedSyncExec {
            fn worker_count(&self) -> usize {
                self.0.len()
            }
            fn run_bands<F>(&self, total_rows: usize, f: F)
            where
                F: Fn(usize, core::ops::Range<usize>) + Sync,
            {
                eidos_core::for_each_weighted_band(total_rows, self.0, f);
            }
            fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
            where
                F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
            {
                eidos_core::for_each_weighted_band_mut(total_rows, dst_stride, dst, self.0, f);
            }
        }

        let mut state = 0x51a7_9b3du32;
        let mut next_u8 = || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        };

        for (w, h) in [(160u32, 120u32), (332, 252), (640, 480)] {
            let mut pixels = vec![0u8; (w * h) as usize];
            for p in &mut pixels {
                *p = next_u8();
            }
            for fourcc in [FourCc::R8, FourCc::BGGR] {
                let frame = from_bytes(fourcc, w, h, &pixels).expect("frame");
                for shift in [1u32, 2u32] {
                    let down = if shift == 2 {
                        box4_downscale_luma_with_executor(&frame, 4, &eidos_core::InlineExecutor)
                            .expect("box4")
                    } else {
                        box_downscale_luma(&frame, 4).expect("box2")
                    };
                    for polarity in [ThresholdPolarity::Binary, ThresholdPolarity::BinaryInv] {
                        let cfg = AdaptiveThresholdConfig {
                            radius: 3,
                            offset: 7,
                        };
                        let mut op = AdaptiveMeanThreshold::new(cfg);
                        let mut want = CompactRunImage::default();
                        op.apply_compact_runs_with_polarity(&down, &mut want, polarity)
                            .expect("unfused");

                        for weights in [&[1u32][..], &[1, 1][..], &[5, 3, 1][..]] {
                            let exec = WeightedSyncExec(weights);
                            let mut got = CompactRunImage::default();
                            op.apply_box_downscaled_compact_runs_with_executor(
                                &frame, shift, &mut got, polarity, &exec,
                            )
                            .expect("fused");
                            assert_eq!(
                                got, want,
                                "fused mismatch {w}x{h} {fourcc:?} shift={shift} {polarity:?} weights={weights:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}
