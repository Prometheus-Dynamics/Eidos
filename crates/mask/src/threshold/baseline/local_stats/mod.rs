pub(crate) use super::*;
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
) -> EidosResult<()> {
    let source = luma_source(args.src, LumaPolicy::PreferNative)?;
    validate_same_dimensions(args.src, args.dst.as_frame())?;
    validate_mask_dst(args.dst)?;
    validate_no_alias_if_required(args.src, args.dst.as_frame())?;
    validate_writable(args.dst.as_frame_mut())?;

    let source_rows = source.rows()?;
    let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
    if source_rows.len() != dst_rows.len() || source_rows.width() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "local threshold source luma shape and destination mask shape differ",
        });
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
        if radius == 3 {
            return local_stats_threshold_radius3_strided_rows::<1>(
                config, mode, src, dst, scratch,
            );
        }
        return local_stats_threshold_strided_rows::<1>(config, mode, src, dst, scratch);
    }
    if src.kind() == LumaSourceKind::Yuyv {
        if radius == 3 {
            return local_stats_threshold_radius3_strided_rows::<2>(
                config, mode, src, dst, scratch,
            );
        }
        return local_stats_threshold_strided_rows::<2>(config, mode, src, dst, scratch);
    }
    if let LumaSourceKind::PackedColor(channels) = src.kind() {
        if radius == 3 {
            return local_stats_threshold_radius3_packed_rows(
                config, mode, src, dst, scratch, channels,
            );
        }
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

pub(crate) fn local_stats_threshold_radius3_packed_rows(
    config: LocalThresholdConfig,
    mode: LocalThresholdMode,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    channels: PackedChannels,
) -> EidosResult<()> {
    const RADIUS: usize = 3;
    const RING_ROWS: usize = 7;
    let height = src.len();
    let width = src.width();
    let (column_sums, column_squared_sums, luma_row_ring, luma_row_tags) =
        scratch.local_threshold_radius3_buffers_with_luma_ring(width, RING_ROWS);
    column_sums.fill(0);
    column_squared_sums.fill(0);
    luma_row_tags.fill(usize::MAX);
    let bpp = channels.bytes_per_pixel();
    let offsets = packed_rgb_offsets(channels);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = RADIUS.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            let row = ensure_adaptive_mean_packed_luma_row(
                src,
                width,
                yy,
                bpp,
                offsets,
                luma_row_ring,
                luma_row_tags,
            )?;
            add_strided_local_stats_radius3_row::<1>(row, width, column_sums, column_squared_sums);
        }
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        while summed_y_min < y_min {
            let Ok(row) = ensure_adaptive_mean_packed_luma_row(
                src,
                width,
                summed_y_min,
                bpp,
                offsets,
                luma_row_ring,
                luma_row_tags,
            ) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "local threshold source row is outside frame data",
                });
                return;
            };
            subtract_strided_local_stats_radius3_row::<1>(
                row,
                width,
                column_sums,
                column_squared_sums,
            );
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let Ok(row) = ensure_adaptive_mean_packed_luma_row(
                src,
                width,
                summed_y_max,
                bpp,
                offsets,
                luma_row_ring,
                luma_row_tags,
            ) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "local threshold source row is outside frame data",
                });
                return;
            };
            add_strided_local_stats_radius3_row::<1>(row, width, column_sums, column_squared_sums);
        }
        if width == 0 {
            return;
        }
        let Ok(src_row) = ensure_adaptive_mean_packed_luma_row(
            src,
            width,
            y,
            bpp,
            offsets,
            luma_row_ring,
            luma_row_tags,
        ) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "local threshold source row is outside frame data",
            });
            return;
        };
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        local_stats_threshold_radius3_strided_row::<1>(
            src_row,
            column_sums,
            column_squared_sums,
            dst_row.data(),
            width,
            vertical_count,
            config.k_milli,
            mode,
        );
    });
    result
}

pub(crate) fn local_stats_threshold_radius3_strided_rows<const STRIDE: usize>(
    config: LocalThresholdConfig,
    mode: LocalThresholdMode,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    const RADIUS: usize = 3;
    let height = src.len();
    let width = src.width();
    let (column_sums, column_squared_sums) = scratch.local_threshold_radius3_buffers(width);
    column_sums.fill(0);
    column_squared_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = RADIUS.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            let row = src.row(yy)?;
            add_strided_local_stats_radius3_row::<STRIDE>(
                row.data(),
                width,
                column_sums,
                column_squared_sums,
            );
        }
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        while summed_y_min < y_min {
            let Ok(row) = src.row(summed_y_min) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "local threshold source row is outside frame data",
                });
                return;
            };
            subtract_strided_local_stats_radius3_row::<STRIDE>(
                row.data(),
                width,
                column_sums,
                column_squared_sums,
            );
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let Ok(row) = src.row(summed_y_max) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "local threshold source row is outside frame data",
                });
                return;
            };
            add_strided_local_stats_radius3_row::<STRIDE>(
                row.data(),
                width,
                column_sums,
                column_squared_sums,
            );
        }
        if width == 0 {
            return;
        }
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "local threshold source row is outside frame data",
            });
            return;
        };
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        local_stats_threshold_radius3_strided_row::<STRIDE>(
            src_row.data(),
            column_sums,
            column_squared_sums,
            dst_row.data(),
            width,
            vertical_count,
            config.k_milli,
            mode,
        );
    });
    result
}

pub(crate) fn local_stats_threshold_packed_rows(
    config: LocalThresholdConfig,
    mode: LocalThresholdMode,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    channels: PackedChannels,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let radius = config.radius;
    let (_values, column_sums, column_squared_sums) = scratch.local_threshold_buffers(0, width);
    column_sums.fill(0);
    column_squared_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = radius.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            let row = src.row(yy)?;
            add_packed_local_stats_row(
                row.data(),
                channels,
                width,
                column_sums,
                column_squared_sums,
            );
        }
    }
    let bpp = channels.bytes_per_pixel();
    let offsets = packed_rgb_offsets(channels);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        while summed_y_min < y_min {
            let Ok(row) = src.row(summed_y_min) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "local threshold source row is outside frame data",
                });
                return;
            };
            subtract_packed_local_stats_row(
                row.data(),
                channels,
                width,
                column_sums,
                column_squared_sums,
            );
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let Ok(row) = src.row(summed_y_max) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "local threshold source row is outside frame data",
                });
                return;
            };
            add_packed_local_stats_row(
                row.data(),
                channels,
                width,
                column_sums,
                column_squared_sums,
            );
        }
        if width == 0 {
            return;
        }

        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "local threshold source row is outside frame data",
            });
            return;
        };
        let src_data = src_row.data();
        let dst_data = dst_row.data();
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
            let start = x * bpp;
            dst_data[x] = local_stats_threshold_value(
                packed_luma_fast(&src_data[start..start + bpp], offsets),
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

pub(crate) fn local_stats_threshold_strided_rows<const STRIDE: usize>(
    config: LocalThresholdConfig,
    mode: LocalThresholdMode,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let radius = config.radius;
    let (_values, column_sums, column_squared_sums) = scratch.local_threshold_buffers(0, width);
    column_sums.fill(0);
    column_squared_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = radius.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            let row = src.row(yy)?;
            let data = row.data();
            for x in 0..width {
                let value = data[x * STRIDE] as u32;
                column_sums[x] = column_sums[x].saturating_add(value);
                column_squared_sums[x] =
                    column_squared_sums[x].saturating_add(u64::from(value.saturating_mul(value)));
            }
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
            let Ok(row) = src.row(summed_y_min) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "local threshold source row is outside frame data",
                });
                return;
            };
            let data = row.data();
            for x in 0..width {
                let value = data[x * STRIDE] as u32;
                column_sums[x] = column_sums[x].saturating_sub(value);
                column_squared_sums[x] =
                    column_squared_sums[x].saturating_sub(u64::from(value.saturating_mul(value)));
            }
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let Ok(row) = src.row(summed_y_max) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "local threshold source row is outside frame data",
                });
                return;
            };
            let data = row.data();
            for x in 0..width {
                let value = data[x * STRIDE] as u32;
                column_sums[x] = column_sums[x].saturating_add(value);
                column_squared_sums[x] =
                    column_squared_sums[x].saturating_add(u64::from(value.saturating_mul(value)));
            }
        }
        if width == 0 {
            return;
        }

        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "local threshold source row is outside frame data",
            });
            return;
        };
        let src_data = src_row.data();
        let dst_data = dst_row.data();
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
            dst_data[x] = local_stats_threshold_value(
                src_data[x * STRIDE],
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

#[inline]
pub(crate) fn add_packed_local_stats_row(
    data: &[u8],
    channels: PackedChannels,
    width: usize,
    column_sums: &mut [u32],
    column_squared_sums: &mut [u64],
) {
    let bpp = channels.bytes_per_pixel();
    let offsets = packed_rgb_offsets(channels);
    for (x, pixel) in data.chunks_exact(bpp).take(width).enumerate() {
        let value = u32::from(packed_luma_fast(pixel, offsets));
        column_sums[x] = column_sums[x].saturating_add(value);
        column_squared_sums[x] =
            column_squared_sums[x].saturating_add(u64::from(value.saturating_mul(value)));
    }
}

#[inline]
pub(crate) fn subtract_packed_local_stats_row(
    data: &[u8],
    channels: PackedChannels,
    width: usize,
    column_sums: &mut [u32],
    column_squared_sums: &mut [u64],
) {
    let bpp = channels.bytes_per_pixel();
    let offsets = packed_rgb_offsets(channels);
    for (x, pixel) in data.chunks_exact(bpp).take(width).enumerate() {
        let value = u32::from(packed_luma_fast(pixel, offsets));
        column_sums[x] = column_sums[x].saturating_sub(value);
        column_squared_sums[x] =
            column_squared_sums[x].saturating_sub(u64::from(value.saturating_mul(value)));
    }
}

#[inline]
pub(crate) fn add_strided_local_stats_radius3_row<const STRIDE: usize>(
    data: &[u8],
    width: usize,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
) {
    for x in 0..width {
        let value = u16::from(data[x * STRIDE]);
        column_sums[x] += value;
        column_squared_sums[x] += u32::from(value) * u32::from(value);
    }
}

#[inline]
pub(crate) fn subtract_strided_local_stats_radius3_row<const STRIDE: usize>(
    data: &[u8],
    width: usize,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
) {
    for x in 0..width {
        let value = u16::from(data[x * STRIDE]);
        column_sums[x] -= value;
        column_squared_sums[x] -= u32::from(value) * u32::from(value);
    }
}

#[inline]
pub(crate) fn local_stats_threshold_radius3_strided_row<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    column_squared_sums: &[u32],
    dst_data: &mut [u8],
    width: usize,
    vertical_count: u32,
    k_milli: i16,
    mode: LocalThresholdMode,
) {
    let k = k_milli as f32 * 0.001;
    match mode {
        LocalThresholdMode::Sauvola => local_stats_threshold_radius3_row::<true>(
            |x| src_data[x * STRIDE],
            column_sums,
            column_squared_sums,
            dst_data,
            width,
            vertical_count,
            k,
        ),
        LocalThresholdMode::Niblack => local_stats_threshold_radius3_row::<false>(
            |x| src_data[x * STRIDE],
            column_sums,
            column_squared_sums,
            dst_data,
            width,
            vertical_count,
            k,
        ),
    }
}

#[inline]
pub(crate) fn local_stats_threshold_radius3_row<const SAUVOLA: bool>(
    mut value_at: impl FnMut(usize) -> u8,
    column_sums: &[u16],
    column_squared_sums: &[u32],
    dst_data: &mut [u8],
    width: usize,
    vertical_count: u32,
    k: f32,
) {
    const RADIUS: usize = 3;
    const FULL_WIDTH: u32 = 7;
    if width == 0 {
        return;
    }

    let left_end = width.min(RADIUS);
    for x in 0..left_end {
        let (window_sum, window_squared_sum, horizontal_count) =
            radius3_local_stats_edge_window(column_sums, column_squared_sums, width, x);
        dst_data[x] = local_stats_threshold_value_const::<SAUVOLA>(
            value_at(x),
            window_sum,
            u64::from(window_squared_sum),
            horizontal_count.saturating_mul(vertical_count).max(1) as f32,
            k,
        );
    }

    if width > RADIUS * 2 {
        let mut window_sum = column_sums[..FULL_WIDTH as usize]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let mut window_squared_sum = column_squared_sums[..FULL_WIDTH as usize]
            .iter()
            .copied()
            .sum::<u32>();
        let count = FULL_WIDTH.saturating_mul(vertical_count).max(1) as f32;
        let interior_end = width - RADIUS;
        for x in RADIUS..interior_end {
            dst_data[x] = local_stats_threshold_value_const::<SAUVOLA>(
                value_at(x),
                window_sum,
                u64::from(window_squared_sum),
                count,
                k,
            );
            if x + 1 < interior_end {
                window_sum = window_sum
                    .saturating_sub(u32::from(column_sums[x - RADIUS]))
                    .saturating_add(u32::from(column_sums[x + RADIUS + 1]));
                window_squared_sum = window_squared_sum
                    .saturating_sub(column_squared_sums[x - RADIUS])
                    .saturating_add(column_squared_sums[x + RADIUS + 1]);
            }
        }
    }

    let right_start = if width > RADIUS * 2 {
        width - RADIUS
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, window_squared_sum, horizontal_count) =
            radius3_local_stats_edge_window(column_sums, column_squared_sums, width, x);
        dst_data[x] = local_stats_threshold_value_const::<SAUVOLA>(
            value_at(x),
            window_sum,
            u64::from(window_squared_sum),
            horizontal_count.saturating_mul(vertical_count).max(1) as f32,
            k,
        );
    }
}

#[inline]
pub(crate) fn radius3_local_stats_edge_window(
    column_sums: &[u16],
    column_squared_sums: &[u32],
    width: usize,
    x: usize,
) -> (u32, u32, u32) {
    let x_min = x.saturating_sub(3);
    let x_max = x.saturating_add(3).min(width.saturating_sub(1));
    let mut sum = 0u32;
    let mut squared_sum = 0u32;
    for xx in x_min..=x_max {
        sum += u32::from(column_sums[xx]);
        squared_sum += column_squared_sums[xx];
    }
    (
        sum,
        squared_sum,
        x_max.saturating_sub(x_min).saturating_add(1) as u32,
    )
}

#[inline]
pub(crate) fn local_stats_threshold_value(
    value: u8,
    window_sum: u32,
    window_squared_sum: u64,
    count: u32,
    k_milli: i16,
    mode: LocalThresholdMode,
) -> u8 {
    let k = k_milli as f32 * 0.001;
    let count = count.max(1) as f32;
    match mode {
        LocalThresholdMode::Sauvola => local_stats_threshold_value_const::<true>(
            value,
            window_sum,
            window_squared_sum,
            count,
            k,
        ),
        LocalThresholdMode::Niblack => local_stats_threshold_value_const::<false>(
            value,
            window_sum,
            window_squared_sum,
            count,
            k,
        ),
    }
}

#[inline]
pub(crate) fn local_stats_threshold_value_const<const SAUVOLA: bool>(
    value: u8,
    window_sum: u32,
    window_squared_sum: u64,
    count: f32,
    k: f32,
) -> u8 {
    let mean = window_sum as f32 / count;
    let variance = (window_squared_sum as f32 / count - mean * mean).max(0.0);
    let stddev = variance.sqrt();
    let threshold = if SAUVOLA {
        mean * (1.0 + k * (stddev / 128.0 - 1.0))
    } else {
        mean + k * stddev
    };
    if value as f32 >= threshold { 255 } else { 0 }
}
