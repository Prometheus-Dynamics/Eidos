pub(crate) use super::*;
use eidos_frame::window_stats::{WindowStatsBuffers, box_window_rows, window_fits};
#[derive(Clone, Copy)]
pub(crate) enum LocalThresholdMode {
    Sauvola,
    Niblack,
}

pub(crate) fn local_stats_threshold(
    args: ThresholdArgs<'_>,
    config: LocalThresholdConfig,
    mode: LocalThresholdMode,
    scratch: &mut Scratch,
    window: &mut WindowStatsBuffers,
) -> EidosResult<()> {
    let source = luma_source_ref(args.src, LumaPolicy::PreferNative)?;
    validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
    validate_mask_dst(args.dst)?;
    validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
    validate_writable(args.dst.as_frame_mut())?;

    let source_rows = source.rows()?;
    let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
    if source_rows.len() != dst_rows.len() || source_rows.width() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "local threshold source luma shape and destination mask shape differ",
        });
    }
    if window_fits(config.radius, source_rows.width(), source_rows.len()) {
        let k_milli = config.k_milli;
        return match mode {
            LocalThresholdMode::Sauvola => box_window_rows(
                LocalStatsRule::<true> { k_milli },
                config.radius,
                &source_rows,
                &mut dst_rows,
                window,
            ),
            LocalThresholdMode::Niblack => box_window_rows(
                LocalStatsRule::<false> { k_milli },
                config.radius,
                &source_rows,
                &mut dst_rows,
                window,
            ),
        };
    }
    local_stats_threshold_rows(config, mode, source_rows, &mut dst_rows, scratch)
}

pub(crate) fn local_stats_threshold_rows(
    config: LocalThresholdConfig,
    mode: LocalThresholdMode,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let radius = config.radius;
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return local_stats_threshold_strided_rows::<1>(config, mode, src, dst, scratch);
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return local_stats_threshold_strided_rows::<2>(config, mode, src, dst, scratch);
    }
    if let LumaSourceKind::PackedColor(channels) = src.kind() {
        return local_stats_threshold_packed_rows(config, mode, src, dst, scratch, channels);
    }
    let pixels = width.saturating_mul(height);
    let (values, column_sums, column_squared_sums) = scratch.local_threshold_buffers(pixels, width);
    column_sums.fill(0);
    column_squared_sums.fill(0);
    for y in 0..height {
        let row = src.row(y)?;
        for x in 0..width {
            values[y * width + x] = row.value(x)?;
        }
    }
    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = radius.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            let row_start = yy * width;
            for x in 0..width {
                let value = values[row_start + x] as u32;
                column_sums[x] = column_sums[x].saturating_add(value);
                column_squared_sums[x] =
                    column_squared_sums[x].saturating_add(u64::from(value.saturating_mul(value)));
            }
        }
    }
    let result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        while summed_y_min < y_min {
            let row_start = summed_y_min * width;
            for x in 0..width {
                let value = values[row_start + x] as u32;
                column_sums[x] = column_sums[x].saturating_sub(value);
                column_squared_sums[x] =
                    column_squared_sums[x].saturating_sub(u64::from(value.saturating_mul(value)));
            }
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let row_start = summed_y_max * width;
            for x in 0..width {
                let value = values[row_start + x] as u32;
                column_sums[x] = column_sums[x].saturating_add(value);
                column_squared_sums[x] =
                    column_squared_sums[x].saturating_add(u64::from(value.saturating_mul(value)));
            }
        }
        if width == 0 {
            return;
        }
        let mut x_min = 0usize;
        let mut x_max = radius.min(width.saturating_sub(1));
        let mut window_sum = 0u32;
        let mut window_squared_sum = 0u64;
        for x in x_min..=x_max {
            window_sum = window_sum.saturating_add(column_sums[x]);
            window_squared_sum = window_squared_sum.saturating_add(column_squared_sums[x]);
        }
        let window_height = (summed_y_max - summed_y_min + 1) as u32;
        for x in 0..width {
            let count = ((x_max - x_min + 1) as u32).saturating_mul(window_height);
            dst_row.data()[x] = local_stats_threshold_value(
                values[y * width + x],
                window_sum,
                window_squared_sum,
                count,
                config.k_milli,
                mode,
            );
            if x + 1 < width {
                let next_x_min = (x + 1).saturating_sub(radius);
                let next_x_max = (x + 1).saturating_add(radius).min(width.saturating_sub(1));
                while x_min < next_x_min {
                    window_sum = window_sum.saturating_sub(column_sums[x_min]);
                    window_squared_sum =
                        window_squared_sum.saturating_sub(column_squared_sums[x_min]);
                    x_min += 1;
                }
                while x_max < next_x_max {
                    x_max += 1;
                    window_sum = window_sum.saturating_add(column_sums[x_max]);
                    window_squared_sum =
                        window_squared_sum.saturating_add(column_squared_sums[x_max]);
                }
            }
        }
    });
    result
}
