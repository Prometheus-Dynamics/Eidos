#[allow(unused_imports)]
use eidos_core::prelude::*;
#[repr(align(4))]
struct AlignedStackSums {
    data: [core::mem::MaybeUninit<u16>; 656],
}

impl AlignedStackSums {
    #[inline(always)]
    fn uninit() -> Self {
        Self {
            data: [core::mem::MaybeUninit::uninit(); 656],
        }
    }

    #[inline(always)]
    #[allow(unsafe_code)]
    fn init_from_row<const STRIDE: usize>(&mut self, row: &[u8], width: usize) -> &mut [u16] {
        debug_assert!(width <= self.data.len());
        if STRIDE == 1 {
            let src_slice = &row[..width];
            let dst_u16 = self.data.as_mut_ptr().cast::<u16>();
            let mut x = 0usize;
            // SAFETY: `self.data` is 4-byte aligned (`#[repr(align(4))]`) with
            // capacity `>= width`; when `src_ptr` is 4-byte aligned, each 4-byte
            // load unpacks cleanly into two 32-bit stores (`[b0, b1]` and
            // `[b2, b3]` in little-endian `u16` pairs).
            #[cfg(target_endian = "little")]
            if (src_slice.as_ptr() as usize & 3) == 0 && width >= 4 {
                let n4 = width & !3;
                let src_u32 = src_slice.as_ptr().cast::<u32>();
                let dst_u32 = dst_u16.cast::<u32>();
                let mut i = 0usize;
                let words = n4 >> 2;
                while i < words {
                    unsafe {
                        let w = *src_u32.add(i);
                        let lo = (w & 0x00ff) | ((w & 0xff00) << 8);
                        let hi = ((w >> 16) & 0x00ff) | ((w >> 8) & 0x00ff_0000);
                        *dst_u32.add(i * 2) = lo;
                        *dst_u32.add(i * 2 + 1) = hi;
                    }
                    i += 1;
                }
                x = n4;
            }
            while x < width {
                // SAFETY: `x < width <= self.data.len()` and `x < src_slice.len()`.
                unsafe {
                    *dst_u16.add(x) = u16::from(*src_slice.get_unchecked(x));
                }
                x += 1;
            }
        } else {
            for (x, dst) in self.data[..width].iter_mut().enumerate() {
                dst.write(u16::from(row[x * STRIDE]));
            }
        }
        // SAFETY: Every element of `self.data[..width]` was just initialized above.
        unsafe { core::slice::from_raw_parts_mut(self.data.as_mut_ptr().cast::<u16>(), width) }
    }
}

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

#[inline(never)]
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

    // Fast path for native/NV12 single-plane (full or windowed) sources with
    // full interior rows (`height >= 2 * RADIUS + 1`): eliminates 3× per-row
    // `LumaRows::row()` calls, `Result` stack writes, per-row slice bounds
    // panics, and window-bound branches.
    if STRIDE == 1
        && width > RADIUS * 2
        && height > RADIUS * 2
        && let Some((plane_data, plane_stride, _)) = src.strided_source_plane()
        && (height - 1)
            .checked_mul(plane_stride)
            .and_then(|n| n.checked_add(width))
            .is_some_and(|need| need <= plane_data.len())
    {
        let plane_ptr = plane_data.as_ptr();
        #[allow(unsafe_code)]
        // SAFETY: Checked above that `(height - 1) * plane_stride + width <= plane_data.len()`,
        // and every caller offset is `y * plane_stride` with `y < height`.
        let row_at = |off: usize| unsafe { core::slice::from_raw_parts(plane_ptr.add(off), width) };
        let mut stack_sums = AlignedStackSums::uninit();
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_init_start = eidos_core::time::Instant::now();
        let column_sums: &mut [u16] = if width <= stack_sums.data.len() {
            stack_sums.init_from_row::<1>(row_at(0), width)
        } else {
            let sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
            for (dst_sum, &px) in sums.iter_mut().zip(row_at(0)) {
                *dst_sum = u16::from(px);
            }
            sums
        };
        for yy in 1..=RADIUS {
            add_strided_row_u16::<1>(row_at(yy * plane_stride), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_init_ns = diagnostics
                .column_init_ns
                .saturating_add(column_init_start.elapsed().as_nanos());
        }

        // Top border rows `0..=RADIUS`: window grows from `RADIUS + 1` to `2 * RADIUS + 1`.
        for y in 0..=RADIUS {
            dst.begin_row(y);
            if y > 0 {
                add_strided_row_u16::<1>(row_at((y + RADIUS) * plane_stride), width, column_sums);
            }
            adaptive_mean_radius3_threshold_luma_row_compact_runs_u16::<1>(
                row_at(y * plane_stride),
                column_sums,
                width,
                (y + RADIUS + 1) as u32,
                config.offset,
                polarity,
                dst,
            );
            #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
            {
                diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
            }
        }

        // Interior rows `(RADIUS + 1)..(height - RADIUS)`: full 7-row window,
        // subtracting row `y - 4` and adding row `y + 3` on every row.
        let interior_end = height - RADIUS;
        let mut old_off = 0usize;
        let mut cur_off = (RADIUS + 1) * plane_stride;
        let mut new_off = (2 * RADIUS + 1) * plane_stride;
        for y in (RADIUS + 1)..interior_end {
            dst.begin_row(y);
            let old_row = row_at(old_off);
            let cur_row = row_at(cur_off);
            let new_row = row_at(new_off);
            #[cfg(all(
                target_pointer_width = "32",
                not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
            ))]
            {
                adaptive_mean_radius3_fused_row_compact_runs_scalar(
                    cur_row,
                    new_row,
                    old_row,
                    column_sums,
                    width,
                    config.offset,
                    polarity,
                    dst,
                );
            }
            #[cfg(not(all(
                target_pointer_width = "32",
                not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
            )))]
            {
                add_sub_strided_rows_u16::<1>(new_row, old_row, width, column_sums);
                adaptive_mean_radius3_threshold_luma_row_compact_runs_u16::<1>(
                    cur_row,
                    column_sums,
                    width,
                    (2 * RADIUS + 1) as u32,
                    config.offset,
                    polarity,
                    dst,
                );
            }
            old_off += plane_stride;
            cur_off += plane_stride;
            new_off += plane_stride;
            #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
            {
                diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
            }
        }

        // Bottom border rows `(height - RADIUS)..height`: window shrinks from `2 * RADIUS` to `RADIUS + 1`.
        for y in interior_end..height {
            dst.begin_row(y);
            subtract_strided_row_u16::<1>(
                row_at((y - RADIUS - 1) * plane_stride),
                width,
                column_sums,
            );
            adaptive_mean_radius3_threshold_luma_row_compact_runs_u16::<1>(
                row_at(y * plane_stride),
                column_sums,
                width,
                (height - (y - RADIUS)) as u32,
                config.offset,
                polarity,
                dst,
            );
            #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
            {
                diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
            }
        }
        dst.finish_rows();
        return Ok(());
    }

    adaptive_mean_radius3_strided_compact_runs_fallback_u16::<STRIDE>(
        config,
        polarity,
        src,
        dst,
        scratch,
        diagnostics,
    )
}

#[cold]
#[inline(never)]
fn adaptive_mean_radius3_strided_compact_runs_fallback_u16<const STRIDE: usize>(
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
    // 4-byte-aligned uninit stack fast-path (`width <= 644`, covering up to
    // 720p s=1 at 640px and 1080p s=2 at 480px): avoids dead zero-fill and
    // `Scratch` lookup while guaranteeing aligned u32 SWAR `column_sums`.
    let mut stack_sums = AlignedStackSums::uninit();
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = eidos_core::time::Instant::now();
    let mut summed_y_min = 0usize;
    let mut summed_y_max = RADIUS.min(height.saturating_sub(1));
    let column_sums: &mut [u16] = {
        let row0 = src.row(0)?;
        let row0_data = row0.data();
        if width <= stack_sums.data.len() {
            stack_sums.init_from_row::<STRIDE>(row0_data, width)
        } else {
            let sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
            if STRIDE == 1 {
                for (dst_sum, &px) in sums.iter_mut().zip(&row0_data[..width]) {
                    *dst_sum = u16::from(px);
                }
            } else {
                for (x, dst_sum) in sums.iter_mut().enumerate() {
                    *dst_sum = u16::from(row0_data[x * STRIDE]);
                }
            }
            sums
        }
    };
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

#[inline(never)]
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

    // 4-byte-aligned uninit stack fast-path (`width <= 644`, covering up to
    // 720p s=1 at 640px and 1080p s=2 at 480px): avoids dead zero-fill and
    // `Scratch` lookup while guaranteeing aligned u32 SWAR `column_sums`.
    let mut stack_sums = AlignedStackSums::uninit();
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = eidos_core::time::Instant::now();
    let mut summed_y_min = row_start.saturating_sub(RADIUS);
    let mut summed_y_max = row_start
        .saturating_add(RADIUS)
        .min(height.saturating_sub(1));
    // Initialize from first summed row directly instead of zeroing `column_sums`.
    let column_sums: &mut [u16] = {
        let first_row = src.row(summed_y_min)?;
        let first_data = first_row.data();
        if width <= stack_sums.data.len() {
            stack_sums.init_from_row::<STRIDE>(first_data, width)
        } else {
            let sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
            for (x, dst_sum) in sums.iter_mut().enumerate() {
                *dst_sum = u16::from(first_data[x * STRIDE]);
            }
            sums
        }
    };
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

/// Fuses 2x2 (`shift == 1`) or 4x4 (`shift == 2`) box downscaling of a luma or
/// raw Bayer8 plane with radius-3 adaptive-mean compact-run extraction over
/// destination rows `row_start..row_end` using an 8-row 4-byte-aligned ring
/// buffer (`ring_u32`).
///
/// Produces bit-for-bit identical [`CompactRunImage`] output to downscaling
/// into a full intermediate frame and thresholding it, while eliminating the
/// intermediate frame write/reload traffic and extra multi-core barrier.
#[allow(clippy::too_many_arguments)]
pub(crate) fn adaptive_mean_radius3_box_downscaled_compact_runs_range(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    fmt: eidos_frame::DirectLumaFormat,
    src_data: &[u8],
    src_stride: usize,
    shift: u32,
    strided_coarse: bool,
    width: usize,
    height: usize,
    row_start: usize,
    row_end: usize,
    ring_u32: &mut Vec<u32>,
    dst: &mut CompactRunImage,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    const RADIUS: usize = 3;
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    let band_height = row_end.saturating_sub(row_start);
    dst.reset_dimensions(width as u32, band_height as u32)?;
    dst.reserve_runs(width.saturating_mul(band_height).saturating_div(32));
    if band_height == 0 || height == 0 || width == 0 {
        return Ok(());
    }

    let row_stride_u32 = width.div_ceil(4);
    let row_stride = row_stride_u32 * 4;
    let ring_words = 8 * row_stride_u32;
    if ring_u32.len() < ring_words {
        ring_u32.resize(ring_words, 0);
    }
    #[allow(unsafe_code)]
    // SAFETY: `u32` -> `u8` slice reinterpretation is valid for all bit patterns
    // and preserves 4-byte alignment at every `slot * row_stride` offset.
    let ring: &mut [u8] = unsafe {
        core::slice::from_raw_parts_mut(ring_u32.as_mut_ptr().cast::<u8>(), ring_words * 4)
    };

    type RowProducerFn =
        fn(eidos_frame::DirectLumaFormat, &[u8], usize, usize, usize, &mut [u8], usize);

    fn produce_box16_coarse(
        fmt: eidos_frame::DirectLumaFormat,
        src_data: &[u8],
        src_stride: usize,
        src_row_bytes: usize,
        y: usize,
        out: &mut [u8],
        width: usize,
    ) {
        let (s0, s1) = match fmt {
            eidos_frame::DirectLumaFormat::Plane1Bpp | eidos_frame::DirectLumaFormat::Bayer8 => {
                let r6 = (y * 16 + 6) * src_stride;
                (r6, r6 + src_stride)
            }
            _ => {
                let r8 = (y * 16 + 8) * src_stride;
                (r8, r8)
            }
        };
        if let (Some(r0), Some(r1)) = (
            src_data.get(s0..s0 + src_row_bytes),
            src_data.get(s1..s1 + src_row_bytes),
        ) {
            eidos_frame::box16_coarse_row_direct(fmt, r0, r1, out, width);
        }
    }

    fn produce_box8_coarse(
        fmt: eidos_frame::DirectLumaFormat,
        src_data: &[u8],
        src_stride: usize,
        src_row_bytes: usize,
        y: usize,
        out: &mut [u8],
        width: usize,
    ) {
        let (s0, s1) = match fmt {
            eidos_frame::DirectLumaFormat::Plane1Bpp | eidos_frame::DirectLumaFormat::Bayer8 => {
                let r2 = (y * 8 + 2) * src_stride;
                (r2, r2 + src_stride)
            }
            _ => {
                let r4 = (y * 8 + 4) * src_stride;
                (r4, r4)
            }
        };
        if let (Some(r0), Some(r1)) = (
            src_data.get(s0..s0 + src_row_bytes),
            src_data.get(s1..s1 + src_row_bytes),
        ) {
            eidos_frame::box8_coarse_row_direct(fmt, r0, r1, out, width);
        }
    }

    fn produce_box4_coarse(
        fmt: eidos_frame::DirectLumaFormat,
        src_data: &[u8],
        src_stride: usize,
        src_row_bytes: usize,
        y: usize,
        out: &mut [u8],
        width: usize,
    ) {
        let (s0, s1) = match fmt {
            eidos_frame::DirectLumaFormat::Plane1Bpp | eidos_frame::DirectLumaFormat::Bayer8 => {
                let r2 = (y * 4 + 2) * src_stride;
                (r2, r2 + src_stride)
            }
            _ => {
                let r2 = (y * 4 + 2) * src_stride;
                (r2, r2)
            }
        };
        if let (Some(r0), Some(r1)) = (
            src_data.get(s0..s0 + src_row_bytes),
            src_data.get(s1..s1 + src_row_bytes),
        ) {
            eidos_frame::box4_coarse_row_direct(fmt, r0, r1, out, width);
        }
    }

    fn produce_box4_full(
        fmt: eidos_frame::DirectLumaFormat,
        src_data: &[u8],
        src_stride: usize,
        src_row_bytes: usize,
        y: usize,
        out: &mut [u8],
        width: usize,
    ) {
        let s0 = (y * 4) * src_stride;
        let s1 = s0 + src_stride;
        let s2 = s1 + src_stride;
        let s3 = s2 + src_stride;
        if let (Some(r0), Some(r1), Some(r2), Some(r3)) = (
            src_data.get(s0..s0 + src_row_bytes),
            src_data.get(s1..s1 + src_row_bytes),
            src_data.get(s2..s2 + src_row_bytes),
            src_data.get(s3..s3 + src_row_bytes),
        ) {
            eidos_frame::box4_row_direct(fmt, r0, r1, r2, r3, out, width);
        }
    }

    fn produce_box2_full(
        fmt: eidos_frame::DirectLumaFormat,
        src_data: &[u8],
        src_stride: usize,
        src_row_bytes: usize,
        y: usize,
        out: &mut [u8],
        width: usize,
    ) {
        let s0 = (y * 2) * src_stride;
        let s1 = s0 + src_stride;
        if let (Some(r0), Some(r1)) = (
            src_data.get(s0..s0 + src_row_bytes),
            src_data.get(s1..s1 + src_row_bytes),
        ) {
            eidos_frame::box2_row_direct(fmt, r0, r1, out, width);
        }
    }

    let src_row_bytes = (width << shift) * fmt.bytes_per_pixel();
    let row_producer: RowProducerFn = if shift == 4 {
        produce_box16_coarse
    } else if shift == 3 {
        produce_box8_coarse
    } else if shift == 2 && strided_coarse {
        produce_box4_coarse
    } else if shift == 2 {
        produce_box4_full
    } else {
        produce_box2_full
    };
    let produce_row = |ring: &mut [u8], y: usize| {
        let slot = (y & 7) * row_stride;
        if let Some(out) = ring.get_mut(slot..slot + width) {
            row_producer(fmt, src_data, src_stride, src_row_bytes, y, out, width);
        }
    };

    let mut stack_sums = AlignedStackSums::uninit();
    let mut summed_y_min = row_start.saturating_sub(RADIUS);
    let mut summed_y_max = row_start
        .saturating_add(RADIUS)
        .min(height.saturating_sub(1));

    produce_row(ring, summed_y_min);
    let first_slot = (summed_y_min & 7) * row_stride;
    let column_sums: &mut [u16] = if width <= stack_sums.data.len() {
        stack_sums.init_from_row::<1>(&ring[first_slot..first_slot + width], width)
    } else {
        let sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
        for (dst_sum, &px) in sums
            .iter_mut()
            .zip(&ring[first_slot..first_slot + width])
        {
            *dst_sum = u16::from(px);
        }
        sums
    };
    for yy in (summed_y_min + 1)..=summed_y_max {
        produce_row(ring, yy);
        let slot = (yy & 7) * row_stride;
        add_strided_row_u16::<1>(&ring[slot..slot + width], width, column_sums);
    }

    for y in row_start..row_end {
        dst.begin_row(y - row_start);
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(
            target_pointer_width = "32",
            not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
        ))]
        if width > RADIUS * 2
            && summed_y_min + 1 == y_min
            && summed_y_max + 1 == y_max
            && y_max.saturating_sub(y_min) == RADIUS * 2
        {
            let old_slot = (summed_y_min & 7) * row_stride;
            summed_y_min = y_min;
            summed_y_max = y_max;
            produce_row(ring, summed_y_max);
            let new_slot = (summed_y_max & 7) * row_stride;
            let src_slot = (y & 7) * row_stride;
            adaptive_mean_radius3_fused_row_compact_runs_scalar(
                &ring[src_slot..src_slot + width],
                &ring[new_slot..new_slot + width],
                &ring[old_slot..old_slot + width],
                column_sums,
                width,
                config.offset,
                polarity,
                dst,
            );
            continue;
        }
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        if width >= 32
            && matches!(config.offset, 2..=10)
            && summed_y_min + 1 == y_min
            && summed_y_max + 1 == y_max
            && y_max.saturating_sub(y_min) == RADIUS * 2
        {
            let old_slot = (summed_y_min & 7) * row_stride;
            let next_max = y_max;
            produce_row(ring, next_max);
            let new_slot = (next_max & 7) * row_stride;
            let src_slot = (y & 7) * row_stride;
            if adaptive_mean_radius3_fused_row_compact_runs_x86(
                &ring[src_slot..src_slot + width],
                &ring[new_slot..new_slot + width],
                &ring[old_slot..old_slot + width],
                column_sums,
                width,
                config.offset,
                polarity,
                dst,
            ) {
                summed_y_min = y_min;
                summed_y_max = y_max;
                continue;
            }
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if width >= 80
            && matches!(config.offset, 2..=10)
            && summed_y_min + 1 == y_min
            && summed_y_max + 1 == y_max
            && y_max.saturating_sub(y_min) == RADIUS * 2
        {
            let old_slot = (summed_y_min & 7) * row_stride;
            let next_max = y_max;
            produce_row(ring, next_max);
            let new_slot = (next_max & 7) * row_stride;
            let src_slot = (y & 7) * row_stride;
            if adaptive_mean_radius3_fused_row_compact_runs_u16(
                &ring[src_slot..src_slot + width],
                &ring[new_slot..new_slot + width],
                &ring[old_slot..old_slot + width],
                column_sums,
                width,
                config.offset,
                polarity,
                dst,
            ) {
                summed_y_min = y_min;
                summed_y_max = y_max;
                continue;
            }
        }
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_slot = (summed_y_min & 7) * row_stride;
            summed_y_max += 1;
            produce_row(ring, summed_y_max);
            let new_slot = (summed_y_max & 7) * row_stride;
            add_sub_strided_rows_u16::<1>(
                &ring[new_slot..new_slot + width],
                &ring[old_slot..old_slot + width],
                width,
                column_sums,
            );
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let old_slot = (summed_y_min & 7) * row_stride;
            subtract_strided_row_u16::<1>(&ring[old_slot..old_slot + width], width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            produce_row(ring, summed_y_max);
            let new_slot = (summed_y_max & 7) * row_stride;
            add_strided_row_u16::<1>(&ring[new_slot..new_slot + width], width, column_sums);
        }
        let src_slot = (y & 7) * row_stride;
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        adaptive_mean_radius3_threshold_luma_row_compact_runs_u16::<1>(
            &ring[src_slot..src_slot + width],
            column_sums,
            width,
            vertical_count,
            config.offset,
            polarity,
            dst,
        );
    }
    dst.finish_rows();
    Ok(())
}

#[inline(never)]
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

