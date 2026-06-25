pub(crate) fn adaptive_mean_strided_compact_runs_range_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut CompactRunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    let radius = config.radius;
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    let band_height = row_end.saturating_sub(row_start);
    dst.reset_dimensions(width as u32, band_height as u32)?;
    dst.reserve_runs(width.saturating_mul(band_height).saturating_div(32));
    if band_height == 0 || height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-generic-column-sums", width);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = std::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(radius);
    let mut summed_y_max = row_start
        .saturating_add(radius)
        .min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in row_start..row_end {
        dst.begin_row(y - row_start);
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = std::time::Instant::now();
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            if STRIDE == 1
                && (radius == 6 || radius == 7)
                && summed_y_min.saturating_add(1) == y_min
                && summed_y_max.saturating_add(1) == y_max
            {
                let old_row = src.row(summed_y_min)?;
                let new_row = src.row(summed_y_max + 1)?;
                let src_row = src.row(y)?;
                summed_y_min += 1;
                summed_y_max += 1;
                let mut run_start = usize::MAX;
                match radius {
                    6 => {
                        super::neon::adaptive_mean_box_add_sub_threshold_row_compact_runs_shrn_u16::<
                            6,
                        >(
                            src_row.data(),
                            new_row.data(),
                            old_row.data(),
                            STRIDE,
                            column_sums,
                            width,
                            config.offset,
                            polarity,
                            &mut run_start,
                            dst,
                        );
                    }
                    7 => {
                        super::neon::adaptive_mean_box_add_sub_threshold_row_compact_runs_shrn_u16::<
                            7,
                        >(
                            src_row.data(),
                            new_row.data(),
                            old_row.data(),
                            STRIDE,
                            column_sums,
                            width,
                            config.offset,
                            polarity,
                            &mut run_start,
                            dst,
                        );
                    }
                    _ => unreachable!("radius is checked above"),
                }
                #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
                {
                    diagnostics.column_update_ns = diagnostics
                        .column_update_ns
                        .saturating_add(column_update_start.elapsed().as_nanos());
                    diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
                }
                continue;
            }
        }
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_row = src.row(summed_y_min)?;
            summed_y_max += 1;
            let new_row = src.row(summed_y_max)?;
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let src_row = src.row(summed_y_min)?;
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = src.row(summed_y_max)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        let src_row = src.row(y)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = std::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        adaptive_mean_threshold_luma_row_compact_runs_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            radius,
            vertical_count,
            config.offset,
            polarity,
            dst,
        );
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    dst.finish_rows();
    Ok(())
}

pub(crate) fn adaptive_mean_strided_compact_runs_mask_range_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut CompactRunImage,
    mask_rows: &mut [u8],
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    let radius = config.radius;
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    let band_height = row_end.saturating_sub(row_start);
    if mask_rows.len() < width.saturating_mul(band_height) {
        return Err(EidosError::IncompatibleFrames {
            reason: "compact run mask sidecar is smaller than row band",
        });
    }
    dst.reset_dimensions(width as u32, band_height as u32)?;
    dst.reserve_runs(width.saturating_mul(band_height).saturating_div(32));
    if band_height == 0 || height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-generic-column-sums", width);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = std::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(radius);
    let mut summed_y_max = row_start
        .saturating_add(radius)
        .min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in row_start..row_end {
        let local_y = y - row_start;
        dst.begin_row(local_y);
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = std::time::Instant::now();
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_row = src.row(summed_y_min)?;
            summed_y_max += 1;
            let new_row = src.row(summed_y_max)?;
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let src_row = src.row(summed_y_min)?;
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = src.row(summed_y_max)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        let src_row = src.row(y)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = std::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        let mask_row = &mut mask_rows[local_y * width..local_y * width + width];
        adaptive_mean_threshold_luma_row_compact_runs_mask_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            radius,
            vertical_count,
            config.offset,
            polarity,
            dst,
            mask_row,
        );
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    dst.finish_rows();
    Ok(())
}

pub(crate) fn adaptive_mean_strided_bitmask_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut BitMaskImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    let radius = config.radius;
    let height = src.len();
    let width = src.width();
    dst.reset_dimensions_for_overwrite(width as u32, height as u32);
    if height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-bitmask-column-sums", width);
    let full_width = radius.saturating_mul(2).saturating_add(1);
    let full_count = (full_width as u32).saturating_mul(full_width as u32).max(1);
    let full_upper_table = rounded_threshold_upper_table(full_count, config.offset);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = std::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = radius.min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in 0..height {
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = std::time::Instant::now();
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_row = src.row(summed_y_min)?;
            summed_y_max += 1;
            let new_row = src.row(summed_y_max)?;
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let src_row = src.row(summed_y_min)?;
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = src.row(summed_y_max)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        let src_row = src.row(y)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = std::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        let row_words = dst.row_words_mut(y);
        adaptive_mean_threshold_luma_row_bitmask_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            radius,
            vertical_count,
            config.offset,
            &full_upper_table,
            polarity,
            row_words,
        );
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    Ok(())
}

pub(crate) fn adaptive_mean_threshold_bitmask_range(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut BitMaskImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return adaptive_mean_strided_bitmask_range_u16::<1>(
            config,
            polarity,
            src,
            row_start,
            row_end,
            dst,
            scratch,
            diagnostics,
        );
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return adaptive_mean_strided_bitmask_range_u16::<2>(
            config,
            polarity,
            src,
            row_start,
            row_end,
            dst,
            scratch,
            diagnostics,
        );
    }
    Err(EidosError::IncompatibleFrames {
        reason: "adaptive mean bitmask range output currently requires native, NV12, or YUYV luma",
    })
}

pub(crate) fn adaptive_mean_strided_bitmask_range_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut BitMaskImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    let radius = config.radius;
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    let band_height = row_end.saturating_sub(row_start);
    dst.reset_dimensions_for_overwrite(width as u32, band_height as u32);
    if band_height == 0 || height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-bitmask-column-sums", width);
    let full_width = radius.saturating_mul(2).saturating_add(1);
    let full_count = (full_width as u32).saturating_mul(full_width as u32).max(1);
    let full_upper_table = rounded_threshold_upper_table(full_count, config.offset);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = std::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(radius);
    let mut summed_y_max = row_start
        .saturating_add(radius)
        .min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in row_start..row_end {
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = std::time::Instant::now();
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_row = src.row(summed_y_min)?;
            summed_y_max += 1;
            let new_row = src.row(summed_y_max)?;
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let src_row = src.row(summed_y_min)?;
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = src.row(summed_y_max)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        let src_row = src.row(y)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = std::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        let row_words = dst.row_words_mut(y - row_start);
        adaptive_mean_threshold_luma_row_bitmask_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            radius,
            vertical_count,
            config.offset,
            &full_upper_table,
            polarity,
            row_words,
        );
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    Ok(())
}

#[allow(dead_code)]
pub(crate) fn append_mask_row_runs(
    mask_row: &[u8],
    width: usize,
    y: u32,
    runs: &mut Vec<BinaryRun>,
) {
    const NO_RUN: usize = usize::MAX;
    const WORD_BYTES: usize = 8;
    const FULL_WORD: u64 = u64::MAX;

    let mut run_start = NO_RUN;
    let row = &mask_row[..width.min(mask_row.len())];
    let mut x = 0usize;
    let mut chunks = row.chunks_exact(WORD_BYTES);

    for chunk in &mut chunks {
        let word = u64::from_ne_bytes([
            chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7],
        ]);
        if word == 0 {
            if run_start != NO_RUN {
                runs.push(BinaryRun {
                    y,
                    start_x: run_start as u32,
                    end_x: x as u32,
                });
                run_start = NO_RUN;
            }
            x += WORD_BYTES;
            continue;
        }
        if word == FULL_WORD {
            if run_start == NO_RUN {
                run_start = x;
            }
            x += WORD_BYTES;
            continue;
        }
        for value in chunk {
            if *value != 0 {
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
            x += 1;
        }
    }

    for value in chunks.remainder() {
        if *value != 0 {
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
        x += 1;
    }
    if run_start != NO_RUN {
        runs.push(BinaryRun {
            y,
            start_x: run_start as u32,
            end_x: width as u32,
        });
    }
}

pub(crate) fn adaptive_mean_threshold_packed_rows(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    channels: PackedChannels,
    luma_row_ring: &mut Vec<u8>,
    luma_row_tags: &mut Vec<usize>,
    polarity: ThresholdPolarity,
) -> EidosResult<()> {
    if config.radius == 3 {
        return adaptive_mean_radius3_packed_rows_u16(
            config,
            src,
            dst,
            scratch,
            channels,
            luma_row_ring,
            luma_row_tags,
            polarity,
        );
    }
    let height = src.len();
    let width = src.width();
    let radius = config.radius;
    let ring_rows = radius.saturating_mul(2).saturating_add(1).max(1);
    let bpp = channels.bytes_per_pixel();
    let offsets = packed_rgb_offsets(channels);
    luma_row_ring.resize(width.saturating_mul(ring_rows), 0);
    luma_row_tags.clear();
    luma_row_tags.resize(ring_rows, usize::MAX);
    let column_sums = scratch.named_u32s("adaptive-column-sums", width);
    column_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = radius.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            let src_row = ensure_adaptive_mean_packed_luma_row(
                src,
                width,
                yy,
                bpp,
                offsets,
                luma_row_ring,
                luma_row_tags,
            )?;
            add_luma_row(src_row, column_sums);
        }
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        while summed_y_min < y_min {
            let src_row = match ensure_adaptive_mean_packed_luma_row(
                src,
                width,
                summed_y_min,
                bpp,
                offsets,
                luma_row_ring,
                luma_row_tags,
            ) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            subtract_luma_row(src_row, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = match ensure_adaptive_mean_packed_luma_row(
                src,
                width,
                summed_y_max,
                bpp,
                offsets,
                luma_row_ring,
                luma_row_tags,
            ) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            add_luma_row(src_row, column_sums);
        }
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        let src_data = match ensure_adaptive_mean_packed_luma_row(
            src,
            width,
            y,
            bpp,
            offsets,
            luma_row_ring,
            luma_row_tags,
        ) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let dst_data = dst_row.data();
        if radius == 3 {
            adaptive_mean_radius3_threshold_luma_row(
                src_data,
                1,
                column_sums,
                dst_data,
                width,
                vertical_count,
                config.offset,
                polarity,
            );
        } else {
            let mut window_sum = 0u32;
            let mut left = 0usize;
            let mut right = 0usize;
            for x in 0..width {
                let target_right = x.saturating_add(radius).min(width.saturating_sub(1));
                while right <= target_right {
                    window_sum = window_sum.saturating_add(column_sums[right]);
                    right += 1;
                }
                let target_left = x.saturating_sub(radius);
                while left < target_left {
                    window_sum = window_sum.saturating_sub(column_sums[left]);
                    left += 1;
                }
                let horizontal_count = right.saturating_sub(left) as u32;
                let count = horizontal_count.saturating_mul(vertical_count).max(1);
                let mean = ((window_sum + count / 2) / count) as i16;
                let value = src_data[x] as i16;
                dst_data[x] = if value >= mean.saturating_sub(config.offset) {
                    threshold_polarity_value(255, polarity)
                } else {
                    threshold_polarity_value(0, polarity)
                };
            }
        }
    });
    result
}

