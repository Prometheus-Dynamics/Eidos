#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn adaptive_mean_radius3_strided_runs_range_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut Vec<BinaryRun>,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    const RADIUS: usize = 3;
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    if row_start >= row_end || height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
    let full_upper_table = rounded_threshold_upper_table(49, config.offset);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = eidos_core::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(RADIUS);
    let mut summed_y_max = row_start
        .saturating_add(RADIUS)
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
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = eidos_core::time::Instant::now();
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
        let threshold_start = eidos_core::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        adaptive_mean_radius3_threshold_luma_row_runs_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            y as u32,
            vertical_count,
            config.offset,
            &full_upper_table,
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
    Ok(())
}

pub(crate) fn adaptive_mean_radius3_strided_dark_bright_runs_range_u16<const STRIDE: usize>(
    dark_config: AdaptiveThresholdConfig,
    bright_offset: i16,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dark_dst: &mut Vec<BinaryRun>,
    bright_dst: &mut Vec<BinaryRun>,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    const RADIUS: usize = 3;
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    if row_start >= row_end || height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
    let dark_full_upper_table = rounded_threshold_upper_table(49, dark_config.offset);
    let bright_full_upper_table = rounded_threshold_upper_table(49, bright_offset);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = eidos_core::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(RADIUS);
    let mut summed_y_max = row_start
        .saturating_add(RADIUS)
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
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = eidos_core::time::Instant::now();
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
        let threshold_start = eidos_core::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        adaptive_mean_radius3_threshold_luma_row_dark_bright_runs_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            y as u32,
            vertical_count,
            dark_config.offset,
            bright_offset,
            &dark_full_upper_table,
            &bright_full_upper_table,
            dark_dst,
            bright_dst,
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

pub(crate) fn adaptive_mean_radius3_strided_compact_runs_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut CompactRunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    const RADIUS: usize = 3;
    let height = src.len();
    let width = src.width();
    dst.reset_dimensions(width as u32, height as u32)?;
    dst.reserve_runs(width.saturating_mul(height).saturating_div(32));
    if height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
    let full_upper_table = rounded_threshold_upper_table(49, config.offset);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = eidos_core::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = RADIUS.min(height.saturating_sub(1));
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
        dst.begin_row(y);
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = eidos_core::time::Instant::now();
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
        let threshold_start = eidos_core::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        adaptive_mean_radius3_threshold_luma_row_compact_runs_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            vertical_count,
            config.offset,
            &full_upper_table,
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

pub(crate) fn adaptive_mean_radius3_strided_compact_runs_range_u16<const STRIDE: usize>(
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
    const RADIUS: usize = 3;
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

    let column_sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
    let full_upper_table = rounded_threshold_upper_table(49, config.offset);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = eidos_core::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(RADIUS);
    let mut summed_y_max = row_start
        .saturating_add(RADIUS)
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
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = eidos_core::time::Instant::now();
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
        let threshold_start = eidos_core::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        adaptive_mean_radius3_threshold_luma_row_compact_runs_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            vertical_count,
            config.offset,
            &full_upper_table,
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

pub(crate) fn adaptive_mean_radius5_strided_compact_runs_range_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut CompactRunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if STRIDE == 1
        && let Some(data) = src.contiguous_data()
    {
        return adaptive_mean_radius5_contiguous_compact_runs_range_u16(
            config,
            polarity,
            data,
            src.width(),
            src.len(),
            row_start,
            row_end,
            dst,
            scratch,
            diagnostics,
        );
    }
    const RADIUS: usize = 5;
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    let band_height = row_end.saturating_sub(row_start);
    dst.reset_dimensions(width as u32, band_height as u32)?;
    dst.reserve_runs(
        width
            .div_ceil(2)
            .saturating_mul(band_height)
            .saturating_add(1),
    );
    if band_height == 0 || height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-radius5-column-sums", width);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = eidos_core::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(RADIUS);
    let mut summed_y_max = row_start
        .saturating_add(RADIUS)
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
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = eidos_core::time::Instant::now();
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            if STRIDE == 1
                && summed_y_min.saturating_add(1) == y_min
                && summed_y_max.saturating_add(1) == y_max
            {
                let old_row = src.row(summed_y_min)?;
                let new_row = src.row(summed_y_max + 1)?;
                let src_row = src.row(y)?;
                summed_y_min += 1;
                summed_y_max += 1;
                let mut run_start = usize::MAX;
                super::neon::adaptive_mean_radius5_add_sub_threshold_row_compact_runs_shrn_u16(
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
        let threshold_start = eidos_core::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        adaptive_mean_radius5_threshold_luma_row_compact_runs_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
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

#[allow(clippy::too_many_arguments)]
#[allow(unsafe_code)]
fn adaptive_mean_radius5_contiguous_compact_runs_range_u16(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src_data: &[u8],
    width: usize,
    height: usize,
    row_start: usize,
    row_end: usize,
    dst: &mut CompactRunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = &diagnostics;
    const RADIUS: usize = 5;
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    let band_height = row_end.saturating_sub(row_start);
    dst.reset_dimensions(width as u32, band_height as u32)?;
    dst.reserve_runs(
        width
            .div_ceil(2)
            .saturating_mul(band_height)
            .saturating_add(1),
    );
    if band_height == 0 || height == 0 {
        return Ok(());
    }

    let row = |y: usize| -> &[u8] {
        debug_assert!(y < height);
        let start = y * width;
        debug_assert!(start + width <= src_data.len());
        unsafe { src_data.get_unchecked(start..start + width) }
    };

    let column_sums = scratch.named_u16s("adaptive-radius5-column-sums", width);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = eidos_core::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(RADIUS);
    let mut summed_y_max = row_start
        .saturating_add(RADIUS)
        .min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        add_strided_row_u16::<1>(row(yy), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in row_start..row_end {
        dst.begin_row(y - row_start);
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = eidos_core::time::Instant::now();
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            if summed_y_min.saturating_add(1) == y_min && summed_y_max.saturating_add(1) == y_max {
                let old_row = row(summed_y_min);
                let new_row = row(summed_y_max + 1);
                let src_row = row(y);
                summed_y_min += 1;
                summed_y_max += 1;
                let mut run_start = usize::MAX;
                super::neon::adaptive_mean_radius5_add_sub_threshold_row_compact_runs_shrn_u16(
                    src_row,
                    new_row,
                    old_row,
                    1,
                    column_sums,
                    width,
                    config.offset,
                    polarity,
                    &mut run_start,
                    dst,
                );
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
            let old_row = row(summed_y_min);
            summed_y_max += 1;
            let new_row = row(summed_y_max);
            add_sub_strided_rows_u16::<1>(new_row, old_row, width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            subtract_strided_row_u16::<1>(row(summed_y_min), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            add_strided_row_u16::<1>(row(summed_y_max), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = eidos_core::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        adaptive_mean_radius5_threshold_luma_row_compact_runs_u16::<1>(
            row(y),
            column_sums,
            width,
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

