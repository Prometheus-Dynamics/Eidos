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

    // Stack fast-path for tracked ROIs and MCU full frames (`width <= 512`,
    // covering 320px 480p/720p and 480px 1080p s=2): bypasses `Scratch` lookup.
    let mut stack_sums = [0u16; 512];
    let column_sums: &mut [u16] = if width <= stack_sums.len() {
        &mut stack_sums[..width]
    } else {
        scratch.named_u16s("adaptive-radius3-column-sums", width)
    };
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = eidos_core::time::Instant::now();
    let mut summed_y_min = 0usize;
    let mut summed_y_max = RADIUS.min(height.saturating_sub(1));
    {
        let row0 = src.row(0)?;
        let row0_data = row0.data();
        if STRIDE == 1 {
            for (dst_sum, &px) in column_sums.iter_mut().zip(&row0_data[..width]) {
                *dst_sum = u16::from(px);
            }
        } else {
            for (x, dst_sum) in column_sums.iter_mut().enumerate() {
                *dst_sum = u16::from(row0_data[x * STRIDE]);
            }
        }
    }
    for yy in 1..=summed_y_max {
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
        #[cfg(all(
            target_pointer_width = "32",
            not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
        ))]
        if STRIDE == 1
            && width > RADIUS * 2
            && summed_y_min + 1 == y_min
            && summed_y_max + 1 == y_max
            && y_max - y_min == 2 * RADIUS
        {
            let old_row = src.row(summed_y_min)?;
            let new_row = src.row(y_max)?;
            let src_row = src.row(y)?;
            adaptive_mean_radius3_fused_row_compact_runs_scalar(
                src_row.data(),
                new_row.data(),
                old_row.data(),
                column_sums,
                width,
                config.offset,
                polarity,
                dst,
            );
            summed_y_min = y_min;
            summed_y_max = y_max;
            #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
            {
                diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
            }
            continue;
        }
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

/// Where a top-to-bottom radius-3 pass into compact runs stands: rows
/// `0..next_y` of the destination are finished, and once `started` the
/// column sums hold source rows `summed_y_min..=summed_y_max`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Radius3RunsCursor {
    pub(crate) next_y: usize,
    summed_y_min: usize,
    summed_y_max: usize,
    started: bool,
}

/// Runs the radius-3 pass of
/// [`adaptive_mean_radius3_strided_compact_runs_u16`] over every row whose
/// window lies in source rows `0..rows_ready`, from where `cursor` stands.
/// Row `y` needs source rows up to `y + 3` (the last row at the bottom), so
/// the pass stops three rows short of `rows_ready` until the frame is
/// complete. `dst` was reset to the source size before the first call;
/// `column_sums` (`width` entries) carry over between calls. Each row is
/// the one the whole-frame pass writes: the same column sums and row
/// kernel. The whole-frame pass keeps its own loop, so its code is
/// unchanged.
#[allow(clippy::too_many_arguments)]
pub(crate) fn adaptive_mean_radius3_strided_compact_runs_advance_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    rows_ready: usize,
    cursor: &mut Radius3RunsCursor,
    column_sums: &mut [u16],
    dst: &mut CompactRunImage,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    const RADIUS: usize = 3;
    let height = src.len();
    let width = src.width();
    let rows_ready = rows_ready.min(height);
    if height == 0 || cursor.next_y >= height {
        return Ok(());
    }
    // The window of row `y` ends at this source row.
    let window_end = |y: usize| y.saturating_add(RADIUS).min(height.saturating_sub(1));
    if !cursor.started {
        if window_end(0) >= rows_ready {
            return Ok(());
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_init_start = eidos_core::time::Instant::now();
        column_sums.fill(0);
        cursor.summed_y_min = 0;
        cursor.summed_y_max = RADIUS.min(height.saturating_sub(1));
        for yy in cursor.summed_y_min..=cursor.summed_y_max {
            let src_row = src.row(yy)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        cursor.started = true;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_init_ns = diagnostics
                .column_init_ns
                .saturating_add(column_init_start.elapsed().as_nanos());
        }
    }
    let (mut summed_y_min, mut summed_y_max) = (cursor.summed_y_min, cursor.summed_y_max);
    let mut y = cursor.next_y;
    while y < height && window_end(y) < rows_ready {
        dst.begin_row(y);
        let y_min = y.saturating_sub(RADIUS);
        let y_max = window_end(y);
        // A steady-state row (the window slides down by one full row) fuses
        // its column update into the NEON row kernel, which reads each
        // column sum once; output and column sums are the same as below.
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if STRIDE == 1
            && summed_y_min + 1 == y_min
            && summed_y_max + 1 == y_max
            && y_max - y_min == 2 * RADIUS
        {
            let old_row = src.row(summed_y_min)?;
            let new_row = src.row(y_max)?;
            let src_row = src.row(y)?;
            if adaptive_mean_radius3_fused_row_compact_runs_u16(
                src_row.data(),
                new_row.data(),
                old_row.data(),
                column_sums,
                width,
                config.offset,
                polarity,
                dst,
            ) {
                summed_y_min = y_min;
                summed_y_max = y_max;
                dst.end_row(y);
                y += 1;
                continue;
            }
        }
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        if STRIDE == 1
            && summed_y_min + 1 == y_min
            && summed_y_max + 1 == y_max
            && y_max - y_min == 2 * RADIUS
        {
            let old_row = src.row(summed_y_min)?;
            let new_row = src.row(y_max)?;
            let src_row = src.row(y)?;
            if adaptive_mean_radius3_fused_row_compact_runs_x86(
                src_row.data(),
                new_row.data(),
                old_row.data(),
                column_sums,
                width,
                config.offset,
                polarity,
                dst,
            ) {
                summed_y_min = y_min;
                summed_y_max = y_max;
                dst.end_row(y);
                y += 1;
                continue;
            }
        }
        #[cfg(any(
            all(feature = "rvv", target_arch = "riscv64"),
            all(feature = "neon", target_arch = "arm", target_os = "linux")
        ))]
        if STRIDE == 1
            && summed_y_min + 1 == y_min
            && summed_y_max + 1 == y_max
            && y_max - y_min == 2 * RADIUS
        {
            let old_row = src.row(summed_y_min)?;
            let new_row = src.row(y_max)?;
            let src_row = src.row(y)?;
            if adaptive_mean_radius3_fused_row_compact_runs_bytes(
                src_row.data(),
                new_row.data(),
                old_row.data(),
                column_sums,
                width,
                config.offset,
                polarity,
                dst,
            ) {
                summed_y_min = y_min;
                summed_y_max = y_max;
                dst.end_row(y);
                y += 1;
                continue;
            }
        }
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
            polarity,
            dst,
        );
        dst.end_row(y);
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
        y += 1;
    }
    cursor.summed_y_min = summed_y_min;
    cursor.summed_y_max = summed_y_max;
    cursor.next_y = y;
    if y == height {
        dst.finish_rows();
    }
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

    // Stack fast-path for tracked ROIs and MCU/downscaled frames (`width <= 512`,
    // covering up to 1080p s=2 at 480px): bypasses `Scratch::named_u16s`.
    let mut stack_sums = [0u16; 512];
    let column_sums: &mut [u16] = if width <= stack_sums.len() {
        &mut stack_sums[..width]
    } else {
        scratch.named_u16s("adaptive-radius3-column-sums", width)
    };
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = eidos_core::time::Instant::now();
    let mut summed_y_min = row_start.saturating_sub(RADIUS);
    let mut summed_y_max = row_start
        .saturating_add(RADIUS)
        .min(height.saturating_sub(1));
    // Initialize from first summed row directly instead of zeroing `column_sums`.
    let first_row = src.row(summed_y_min)?;
    let first_data = first_row.data();
    for x in 0..width {
        column_sums[x] = u16::from(first_data[x * STRIDE]);
    }
    for yy in (summed_y_min + 1)..=summed_y_max {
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
        #[cfg(all(
            target_pointer_width = "32",
            not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
        ))]
        if STRIDE == 1
            && width > RADIUS * 2
            && summed_y_min + 1 == y_min
            && summed_y_max + 1 == y_max
            && y_max.saturating_sub(y_min) == RADIUS * 2
        {
            let old_row = src.row(summed_y_min)?;
            summed_y_min = y_min;
            summed_y_max = y_max;
            let new_row = src.row(summed_y_max)?;
            let src_row = src.row(y)?;
            adaptive_mean_radius3_fused_row_compact_runs_scalar(
                src_row.data(),
                new_row.data(),
                old_row.data(),
                column_sums,
                width,
                config.offset,
                polarity,
                dst,
            );
            #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
            {
                diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
            }
            continue;
        }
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
        #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
        {
            if eidos_frame::neon_ready()
                && STRIDE == 1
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
        #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
        {
            if eidos_frame::neon_ready()
                && summed_y_min.saturating_add(1) == y_min
                && summed_y_max.saturating_add(1) == y_max
            {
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

