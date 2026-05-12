use super::*;
pub(super) fn threshold_luma_rows(
    level: u8,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "source luma row is outside frame data",
            });
            return;
        };
        if threshold_luma_fast_row(level, src_row, &mut dst_row).is_some() {
            return;
        }
        let dst_data = dst_row.data();
        for (x, dst) in dst_data.iter_mut().enumerate().take(src.width()) {
            match src_row.value(x) {
                Ok(value) => *dst = threshold_value(value, level),
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result
}

fn threshold_luma_fast_row(
    level: u8,
    src_row: eidos_frame::LumaRow<'_>,
    dst_row: &mut eidos_core::VisibleRowMut<'_>,
) -> Option<()> {
    let width = src_row.width();
    let dst = dst_row.data().get_mut(..width)?;
    if level == 0 {
        dst.fill(255);
        return Some(());
    }
    match src_row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let src = src_row.data().get(..width)?;
            threshold_luma_slices(level, src.iter().copied(), dst);
            Some(())
        }
        LumaSourceKind::Yuyv => {
            let src = src_row.data().get(..width.saturating_mul(2))?;
            threshold_luma_slices(level, src.chunks_exact(2).map(|pixel| pixel[0]), dst);
            Some(())
        }
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let src = src_row.data().get(..width.saturating_mul(bpp))?;
            match channels {
                PackedChannels::Rgb => threshold_packed_rgb_row::<3, 0, 1, 2>(level, src, dst),
                PackedChannels::Bgr => threshold_packed_rgb_row::<3, 2, 1, 0>(level, src, dst),
                PackedChannels::Rgba => threshold_packed_rgb_row::<4, 0, 1, 2>(level, src, dst),
                PackedChannels::Bgra => threshold_packed_rgb_row::<4, 2, 1, 0>(level, src, dst),
            }
            Some(())
        }
    }
}

fn threshold_luma_slices(level: u8, src: impl Iterator<Item = u8>, dst: &mut [u8]) {
    for (src, dst) in src.zip(dst.iter_mut()) {
        *dst = threshold_value(src, level);
    }
}

#[inline]
fn threshold_packed_rgb_row<const BPP: usize, const R: usize, const G: usize, const B: usize>(
    level: u8,
    src: &[u8],
    dst: &mut [u8],
) {
    let threshold_sum = u16::from(level) << 8;
    for (pixel, dst) in src.chunks_exact(BPP).zip(dst.iter_mut()) {
        let sum = LUMA_R[pixel[R] as usize] + LUMA_G[pixel[G] as usize] + LUMA_B[pixel[B] as usize];
        *dst = if sum >= threshold_sum { 255 } else { 0 };
    }
}

#[inline]
fn packed_rgb_offsets(channels: PackedChannels) -> (usize, usize, usize) {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => (0, 1, 2),
        PackedChannels::Bgr | PackedChannels::Bgra => (2, 1, 0),
    }
}

#[inline]
fn packed_luma_fast(pixel: &[u8], offsets: (usize, usize, usize)) -> u8 {
    packed_luma_rgb(pixel[offsets.0], pixel[offsets.1], pixel[offsets.2])
}

#[inline]
fn packed_luma_rgb(r: u8, g: u8, b: u8) -> u8 {
    ((LUMA_R[r as usize] + LUMA_G[g as usize] + LUMA_B[b as usize]) >> 8) as u8
}

const LUMA_R: [u16; 256] = weighted_luma_table(77);
const LUMA_G: [u16; 256] = weighted_luma_table(150);
const LUMA_B: [u16; 256] = weighted_luma_table(29);

const fn weighted_luma_table(weight: u16) -> [u16; 256] {
    let mut table = [0u16; 256];
    let mut index = 0usize;
    while index < 256 {
        table[index] = weight * index as u16;
        index += 1;
    }
    table
}

pub(super) fn threshold_luma_roi_rows(
    level: u8,
    src: eidos_frame::RoiLumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    roi: eidos_frame::FrameRoi,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < roi.y as usize || y >= (roi.y + roi.height) as usize {
            return;
        }
        let Ok(src_row) = src.row(y - roi.y as usize) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "ROI threshold source row is outside frame data",
            });
            return;
        };
        let dst_data = dst_row.data();
        for x in 0..roi.width as usize {
            let dst_x = roi.x as usize + x;
            match src_row.value(x) {
                Ok(value) => dst_data[dst_x] = threshold_value(value, level),
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result
}

#[derive(Clone, Copy)]
pub(super) enum LocalThresholdMode {
    Sauvola,
    Niblack,
}

pub(super) fn local_stats_threshold(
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

pub(super) fn local_stats_threshold_rows(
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

fn local_stats_threshold_radius3_packed_rows(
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

fn local_stats_threshold_radius3_strided_rows<const STRIDE: usize>(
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

fn local_stats_threshold_packed_rows(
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

fn local_stats_threshold_strided_rows<const STRIDE: usize>(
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
fn add_packed_local_stats_row(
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
fn subtract_packed_local_stats_row(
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
fn add_strided_local_stats_radius3_row<const STRIDE: usize>(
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
fn subtract_strided_local_stats_radius3_row<const STRIDE: usize>(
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
fn local_stats_threshold_radius3_strided_row<const STRIDE: usize>(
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
fn local_stats_threshold_radius3_row<const SAUVOLA: bool>(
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
fn radius3_local_stats_edge_window(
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
fn local_stats_threshold_value(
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
fn local_stats_threshold_value_const<const SAUVOLA: bool>(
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

pub(super) fn adaptive_mean_threshold_rows(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    luma_row_ring: &mut Vec<u8>,
    luma_row_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let radius = config.radius;
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        if radius == 3 {
            return adaptive_mean_radius3_strided_rows_u16::<1>(config, src, dst, scratch);
        }
        return adaptive_mean_threshold_strided_rows::<1>(config, src, dst, scratch);
    }
    if src.kind() == LumaSourceKind::Yuyv {
        if radius == 3 {
            return adaptive_mean_radius3_strided_rows_u16::<2>(config, src, dst, scratch);
        }
        return adaptive_mean_threshold_strided_rows::<2>(config, src, dst, scratch);
    }
    if let LumaSourceKind::PackedColor(channels) = src.kind() {
        return adaptive_mean_threshold_packed_rows(
            config,
            src,
            dst,
            scratch,
            channels,
            luma_row_ring,
            luma_row_tags,
        );
    }
    let column_sums = scratch.named_u32s("adaptive-column-sums", width);
    column_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = radius.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            let src_row = src.row(yy)?;
            for (x, sum) in column_sums.iter_mut().enumerate() {
                *sum = sum.saturating_add(src_row.value(x)? as u32);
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
            let Ok(src_row) = src.row(summed_y_min) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            for (x, sum) in column_sums.iter_mut().enumerate() {
                match src_row.value(x) {
                    Ok(value) => *sum = sum.saturating_sub(value as u32),
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let Ok(src_row) = src.row(summed_y_max) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            for (x, sum) in column_sums.iter_mut().enumerate() {
                match src_row.value(x) {
                    Ok(value) => *sum = sum.saturating_add(value as u32),
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
        }
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;

        let dst_data = dst_row.data();
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive threshold source row is outside frame data",
            });
            return;
        };
        let mut window_sum = 0u32;
        let mut left = 0usize;
        let mut right = 0usize;
        for (x, dst) in dst_data.iter_mut().enumerate().take(width) {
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
            let value = match src_row.value(x) {
                Ok(value) => value as i16,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            if value >= mean.saturating_sub(config.offset) {
                *dst = 255;
            } else {
                *dst = 0;
            }
        }
    });
    result
}

fn adaptive_mean_threshold_packed_rows(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    channels: PackedChannels,
    luma_row_ring: &mut Vec<u8>,
    luma_row_tags: &mut Vec<usize>,
) -> EidosResult<()> {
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
                    255
                } else {
                    0
                };
            }
        }
    });
    result
}

fn ensure_adaptive_mean_packed_luma_row<'a>(
    src: eidos_frame::LumaRows<'_>,
    width: usize,
    y: usize,
    bpp: usize,
    offsets: (usize, usize, usize),
    luma_row_ring: &'a mut [u8],
    luma_row_tags: &mut [usize],
) -> EidosResult<&'a [u8]> {
    let slot = y % luma_row_tags.len();
    let out = &mut luma_row_ring[slot * width..(slot + 1) * width];
    if luma_row_tags[slot] != y {
        let row = src.row(y)?;
        fill_packed_luma_row(row.data(), width, bpp, offsets, out);
        luma_row_tags[slot] = y;
    }
    Ok(out)
}

fn add_luma_row(data: &[u8], column_sums: &mut [u32]) {
    for (sum, value) in column_sums.iter_mut().zip(data.iter().copied()) {
        *sum = sum.saturating_add(u32::from(value));
    }
}

fn subtract_luma_row(data: &[u8], column_sums: &mut [u32]) {
    for (sum, value) in column_sums.iter_mut().zip(data.iter().copied()) {
        *sum = sum.saturating_sub(u32::from(value));
    }
}

fn adaptive_mean_threshold_strided_rows<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let radius = config.radius;
    let column_sums = scratch.named_u32s("adaptive-column-sums", width);
    column_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = radius.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            let src_row = src.row(yy)?;
            let data = src_row.data();
            for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
                *sum = sum.saturating_add(u32::from(data[x * STRIDE]));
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
            let Ok(src_row) = src.row(summed_y_min) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            let data = src_row.data();
            for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
                *sum = sum.saturating_sub(u32::from(data[x * STRIDE]));
            }
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let Ok(src_row) = src.row(summed_y_max) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            let data = src_row.data();
            for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
                *sum = sum.saturating_add(u32::from(data[x * STRIDE]));
            }
        }
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive threshold source row is outside frame data",
            });
            return;
        };
        let src_data = src_row.data();
        let dst_data = dst_row.data();
        if radius == 3 {
            adaptive_mean_radius3_threshold_luma_row(
                src_data,
                STRIDE,
                column_sums,
                dst_data,
                width,
                vertical_count,
                config.offset,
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
                let value = src_data[x * STRIDE] as i16;
                dst_data[x] = if value >= mean.saturating_sub(config.offset) {
                    255
                } else {
                    0
                };
            }
        }
    });
    result
}

fn adaptive_mean_radius3_strided_rows_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    const RADIUS: usize = 3;
    let height = src.len();
    let width = src.width();
    let column_sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
    column_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = RADIUS.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            let src_row = src.row(yy)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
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
            let Ok(src_row) = src.row(summed_y_min) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let Ok(src_row) = src.row(summed_y_max) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive threshold source row is outside frame data",
            });
            return;
        };
        adaptive_mean_radius3_threshold_luma_row_u16(
            src_row.data(),
            STRIDE,
            column_sums,
            dst_row.data(),
            width,
            vertical_count,
            config.offset,
        );
    });
    result
}

#[inline]
fn add_strided_row_u16<const STRIDE: usize>(data: &[u8], width: usize, column_sums: &mut [u16]) {
    for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
        *sum += u16::from(data[x * STRIDE]);
    }
}

#[inline]
fn subtract_strided_row_u16<const STRIDE: usize>(
    data: &[u8],
    width: usize,
    column_sums: &mut [u16],
) {
    for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
        *sum -= u16::from(data[x * STRIDE]);
    }
}

fn adaptive_mean_radius3_threshold_luma_row_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    vertical_count: u32,
    offset: i16,
) {
    const RADIUS: usize = 3;
    const FULL_WIDTH: u32 = 7;
    if width == 0 {
        return;
    }
    let left_end = width.min(RADIUS);
    for x in 0..left_end {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
        dst_data[x] = mean_threshold_value(
            src_data[x * src_stride],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
    }
    if width > RADIUS * 2 {
        let mut window_sum = column_sums[..FULL_WIDTH as usize]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let count = FULL_WIDTH.saturating_mul(vertical_count).max(1);
        let upper_table = rounded_threshold_upper_table(count, offset);
        let half_count = count / 2;
        let interior_end = width - RADIUS;
        for x in RADIUS..interior_end {
            dst_data[x] = rounded_mean_threshold_value_with_table(
                src_data[x * src_stride],
                window_sum,
                half_count,
                &upper_table,
            );
            if x + 1 < interior_end {
                window_sum = window_sum
                    .saturating_sub(u32::from(column_sums[x - RADIUS]))
                    .saturating_add(u32::from(column_sums[x + RADIUS + 1]));
            }
        }
    }
    let right_start = if width > RADIUS * 2 {
        width - RADIUS
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
        dst_data[x] = mean_threshold_value(
            src_data[x * src_stride],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
    }
}

fn adaptive_mean_radius3_threshold_luma_row(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u32],
    dst_data: &mut [u8],
    width: usize,
    vertical_count: u32,
    offset: i16,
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
            dst_data[x] = rounded_mean_threshold_value_with_table(
                src_data[x * src_stride],
                window_sum,
                half_count,
                &upper_table,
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
        );
    }
}

fn radius3_box_edge_window_u16(column_sums: &[u16], width: usize, x: usize) -> (u32, u32) {
    let x_min = x.saturating_sub(3);
    let x_max = x.saturating_add(3).min(width.saturating_sub(1));
    let mut sum = 0u32;
    for value in column_sums.iter().take(x_max + 1).skip(x_min) {
        sum += u32::from(*value);
    }
    (sum, x_max.saturating_sub(x_min).saturating_add(1) as u32)
}

fn radius3_box_edge_window(column_sums: &[u32], width: usize, x: usize) -> (u32, u32) {
    let x_min = x.saturating_sub(3);
    let x_max = x.saturating_add(3).min(width.saturating_sub(1));
    let mut sum = 0u32;
    for value in column_sums.iter().take(x_max + 1).skip(x_min) {
        sum = sum.saturating_add(*value);
    }
    (sum, x_max.saturating_sub(x_min).saturating_add(1) as u32)
}

#[inline]
fn mean_threshold_value(value: u8, window_sum: u32, count: u32, offset: i16) -> u8 {
    rounded_mean_threshold_value(value, window_sum, count, offset)
}

pub(super) fn adaptive_gaussian_threshold_rows(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    column_sums: &mut Vec<u64>,
    radius3_column_sums: &mut Vec<u32>,
    luma_row_ring: &mut Vec<u8>,
    luma_row_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let radius = config.radius;
    if radius == 3 {
        if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            return adaptive_gaussian_radius3_strided_threshold_rows::<1>(
                config,
                src,
                dst,
                radius3_column_sums,
            );
        }
        if matches!(
            src.kind(),
            LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
        ) {
            return adaptive_gaussian_radius3_luma_ring_threshold_rows(
                config,
                src,
                dst,
                radius3_column_sums,
                luma_row_ring,
                luma_row_tags,
            );
        }
        return adaptive_gaussian_radius3_source_threshold_rows(
            config,
            src,
            dst,
            radius3_column_sums,
        );
    }
    let values = scratch.named_bytes("adaptive-gaussian-luma", width.saturating_mul(height));
    materialize_luma(src, width, height, values)?;
    if radius == 3 {
        return adaptive_gaussian_radius3_threshold_rows(
            config,
            values,
            width,
            height,
            dst,
            radius3_column_sums,
        );
    }
    let kernel = gaussian_integer_kernel(radius);
    column_sums.resize(width, 0);
    let result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        column_sums.fill(0);
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        let mut vertical_weight = 0u64;
        for yy in y_min..=y_max {
            let weight = kernel[yy + radius - y] as u64;
            vertical_weight = vertical_weight.saturating_add(weight);
            let src_row = &values[yy * width..(yy + 1) * width];
            for (sum, value) in column_sums.iter_mut().zip(src_row.iter().copied()) {
                *sum = sum.saturating_add(u64::from(value).saturating_mul(weight));
            }
        }

        let src_row = &values[y * width..(y + 1) * width];
        let dst_data = dst_row.data();
        for (x, dst) in dst_data.iter_mut().enumerate().take(width) {
            let x_min = x.saturating_sub(radius);
            let x_max = x.saturating_add(radius).min(width.saturating_sub(1));
            let mut window_sum = 0u64;
            let mut horizontal_weight = 0u64;
            for xx in x_min..=x_max {
                let weight = kernel[xx + radius - x] as u64;
                horizontal_weight = horizontal_weight.saturating_add(weight);
                window_sum = window_sum.saturating_add(column_sums[xx].saturating_mul(weight));
            }
            let count = horizontal_weight.saturating_mul(vertical_weight).max(1);
            let mean = ((window_sum + count / 2) / count) as i16;
            let value = src_row[x] as i16;
            if value >= mean.saturating_sub(config.offset) {
                *dst = 255;
            } else {
                *dst = 0;
            }
        }
    });
    result
}

fn adaptive_gaussian_radius3_strided_threshold_rows<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    column_sums: &mut Vec<u32>,
) -> EidosResult<()> {
    const K0: u32 = 1;
    const K1: u32 = 6;
    const K2: u32 = 15;
    const K3: u32 = 20;
    const FULL_WEIGHT: u32 = K0 + K1 + K2 + K3 + K2 + K1 + K0;

    let height = src.len();
    let width = src.width();
    column_sums.resize(width, 0);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let vertical_weight = if y >= 3 && y + 3 < height {
            let rows = match (
                src.row(y - 3),
                src.row(y - 2),
                src.row(y - 1),
                src.row(y),
                src.row(y + 1),
                src.row(y + 2),
                src.row(y + 3),
            ) {
                (Ok(r0), Ok(r1), Ok(r2), Ok(r3), Ok(r4), Ok(r5), Ok(r6)) => [
                    r0.data(),
                    r1.data(),
                    r2.data(),
                    r3.data(),
                    r4.data(),
                    r5.data(),
                    r6.data(),
                ],
                _ => {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "adaptive Gaussian threshold source row is outside frame data",
                    });
                    return;
                }
            };
            for x in 0..width {
                let sx = x * STRIDE;
                column_sums[x] = u32::from(rows[0][sx]) * K0
                    + u32::from(rows[1][sx]) * K1
                    + u32::from(rows[2][sx]) * K2
                    + u32::from(rows[3][sx]) * K3
                    + u32::from(rows[4][sx]) * K2
                    + u32::from(rows[5][sx]) * K1
                    + u32::from(rows[6][sx]) * K0;
            }
            FULL_WEIGHT
        } else {
            column_sums.fill(0);
            let y_min = y.saturating_sub(3);
            let y_max = y.saturating_add(3).min(height.saturating_sub(1));
            let mut weight_sum = 0u32;
            for yy in y_min..=y_max {
                let Ok(src_row) = src.row(yy) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "adaptive Gaussian threshold source row is outside frame data",
                    });
                    return;
                };
                let src_data = src_row.data();
                let weight = radius3_weight(yy + 3 - y);
                weight_sum += weight;
                for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
                    *sum += u32::from(src_data[x * STRIDE]) * weight;
                }
            }
            weight_sum
        };

        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive Gaussian threshold source row is outside frame data",
            });
            return;
        };
        let src_data = src_row.data();
        let dst_data = dst_row.data();
        let left_edge = width.min(3);
        for x in 0..left_edge {
            let (window_sum, horizontal_weight) =
                radius3_horizontal_edge_window(column_sums, width, x);
            let count = (horizontal_weight * vertical_weight).max(1);
            dst_data[x] =
                radius3_threshold_value(src_data[x * STRIDE], window_sum, count, config.offset);
        }
        if width > 6 {
            let count = FULL_WEIGHT * vertical_weight;
            let upper_table = rounded_threshold_upper_table(count.max(1), config.offset);
            let half_count = count / 2;
            for x in 3..width - 3 {
                let window_sum = column_sums[x - 3] * K0
                    + column_sums[x - 2] * K1
                    + column_sums[x - 1] * K2
                    + column_sums[x] * K3
                    + column_sums[x + 1] * K2
                    + column_sums[x + 2] * K1
                    + column_sums[x + 3] * K0;
                dst_data[x] = rounded_mean_threshold_value_with_table(
                    src_data[x * STRIDE],
                    window_sum,
                    half_count,
                    &upper_table,
                );
            }
        }
        for x in width.saturating_sub(3).max(left_edge)..width {
            let (window_sum, horizontal_weight) =
                radius3_horizontal_edge_window(column_sums, width, x);
            let count = (horizontal_weight * vertical_weight).max(1);
            dst_data[x] =
                radius3_threshold_value(src_data[x * STRIDE], window_sum, count, config.offset);
        }
    });
    result
}

fn adaptive_gaussian_radius3_source_threshold_rows(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    column_sums: &mut Vec<u32>,
) -> EidosResult<()> {
    const K0: u32 = 1;
    const K1: u32 = 6;
    const K2: u32 = 15;
    const K3: u32 = 20;
    const FULL_WEIGHT: u32 = K0 + K1 + K2 + K3 + K2 + K1 + K0;

    let height = src.len();
    let width = src.width();
    column_sums.resize(width, 0);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let vertical_weight = if y >= 3 && y + 3 < height {
            let rows = match (
                src.row(y - 3),
                src.row(y - 2),
                src.row(y - 1),
                src.row(y),
                src.row(y + 1),
                src.row(y + 2),
                src.row(y + 3),
            ) {
                (Ok(r0), Ok(r1), Ok(r2), Ok(r3), Ok(r4), Ok(r5), Ok(r6)) => {
                    [r0, r1, r2, r3, r4, r5, r6]
                }
                _ => {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "adaptive Gaussian threshold source row is outside frame data",
                    });
                    return;
                }
            };
            for x in 0..width {
                column_sums[x] = u32::from(radius3_luma_value(rows[0], x)) * K0
                    + u32::from(radius3_luma_value(rows[1], x)) * K1
                    + u32::from(radius3_luma_value(rows[2], x)) * K2
                    + u32::from(radius3_luma_value(rows[3], x)) * K3
                    + u32::from(radius3_luma_value(rows[4], x)) * K2
                    + u32::from(radius3_luma_value(rows[5], x)) * K1
                    + u32::from(radius3_luma_value(rows[6], x)) * K0;
            }
            FULL_WEIGHT
        } else {
            column_sums.fill(0);
            let y_min = y.saturating_sub(3);
            let y_max = y.saturating_add(3).min(height.saturating_sub(1));
            let mut weight_sum = 0u32;
            for yy in y_min..=y_max {
                let Ok(src_row) = src.row(yy) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "adaptive Gaussian threshold source row is outside frame data",
                    });
                    return;
                };
                let weight = radius3_weight(yy + 3 - y);
                weight_sum += weight;
                for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
                    *sum += u32::from(radius3_luma_value(src_row, x)) * weight;
                }
            }
            weight_sum
        };

        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive Gaussian threshold source row is outside frame data",
            });
            return;
        };
        let dst_data = dst_row.data();
        for (x, dst) in dst_data.iter_mut().enumerate().take(width) {
            let (window_sum, horizontal_weight) = if x >= 3 && x + 3 < width {
                (
                    column_sums[x - 3] * K0
                        + column_sums[x - 2] * K1
                        + column_sums[x - 1] * K2
                        + column_sums[x] * K3
                        + column_sums[x + 1] * K2
                        + column_sums[x + 2] * K1
                        + column_sums[x + 3] * K0,
                    FULL_WEIGHT,
                )
            } else {
                let x_min = x.saturating_sub(3);
                let x_max = x.saturating_add(3).min(width.saturating_sub(1));
                let mut sum = 0u32;
                let mut weight_sum = 0u32;
                for xx in x_min..=x_max {
                    let weight = radius3_weight(xx + 3 - x);
                    weight_sum += weight;
                    sum += column_sums[xx] * weight;
                }
                (sum, weight_sum)
            };
            let count = (horizontal_weight * vertical_weight).max(1);
            *dst = radius3_threshold_value(
                radius3_luma_value(src_row, x),
                window_sum,
                count,
                config.offset,
            );
        }
    });
    result
}

fn adaptive_gaussian_radius3_luma_ring_threshold_rows(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    column_sums: &mut Vec<u32>,
    luma_row_ring: &mut Vec<u8>,
    luma_row_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    const K0: u32 = 1;
    const K1: u32 = 6;
    const K2: u32 = 15;
    const K3: u32 = 20;
    const FULL_WEIGHT: u32 = K0 + K1 + K2 + K3 + K2 + K1 + K0;

    let height = src.len();
    let width = src.width();
    column_sums.resize(width, 0);
    luma_row_ring.resize(width.saturating_mul(7), 0);
    luma_row_tags.clear();
    luma_row_tags.resize(7, usize::MAX);

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let vertical_weight = if y >= 3 && y + 3 < height {
            let row_indices = [y - 3, y - 2, y - 1, y, y + 1, y + 2, y + 3];
            let mut slots = [0usize; 7];
            for (slot, yy) in slots.iter_mut().zip(row_indices) {
                match ensure_luma_ring_row(src, width, yy, luma_row_ring, luma_row_tags) {
                    Ok(row_slot) => *slot = row_slot,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
            let row0 = &luma_row_ring[slots[0] * width..(slots[0] + 1) * width];
            let row1 = &luma_row_ring[slots[1] * width..(slots[1] + 1) * width];
            let row2 = &luma_row_ring[slots[2] * width..(slots[2] + 1) * width];
            let row3 = &luma_row_ring[slots[3] * width..(slots[3] + 1) * width];
            let row4 = &luma_row_ring[slots[4] * width..(slots[4] + 1) * width];
            let row5 = &luma_row_ring[slots[5] * width..(slots[5] + 1) * width];
            let row6 = &luma_row_ring[slots[6] * width..(slots[6] + 1) * width];
            for x in 0..width {
                column_sums[x] = u32::from(row0[x]) * K0
                    + u32::from(row1[x]) * K1
                    + u32::from(row2[x]) * K2
                    + u32::from(row3[x]) * K3
                    + u32::from(row4[x]) * K2
                    + u32::from(row5[x]) * K1
                    + u32::from(row6[x]) * K0;
            }
            FULL_WEIGHT
        } else {
            column_sums.fill(0);
            let y_min = y.saturating_sub(3);
            let y_max = y.saturating_add(3).min(height.saturating_sub(1));
            let mut weight_sum = 0u32;
            for yy in y_min..=y_max {
                let weight = radius3_weight(yy + 3 - y);
                weight_sum += weight;
                let row_slot =
                    match ensure_luma_ring_row(src, width, yy, luma_row_ring, luma_row_tags) {
                        Ok(row_slot) => row_slot,
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    };
                let src_row = &luma_row_ring[row_slot * width..(row_slot + 1) * width];
                for (sum, value) in column_sums.iter_mut().zip(src_row.iter().copied()) {
                    *sum += u32::from(value) * weight;
                }
            }
            weight_sum
        };

        let src_row_slot = match ensure_luma_ring_row(src, width, y, luma_row_ring, luma_row_tags) {
            Ok(row_slot) => row_slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let src_row = &luma_row_ring[src_row_slot * width..(src_row_slot + 1) * width];
        let dst_data = dst_row.data();
        let left_end = width.min(3);
        for x in 0..left_end {
            let (window_sum, horizontal_weight) =
                radius3_horizontal_edge_window(column_sums, width, x);
            let count = (horizontal_weight * vertical_weight).max(1);
            dst_data[x] = radius3_threshold_value(src_row[x], window_sum, count, config.offset);
        }
        if width > 6 {
            let count = (FULL_WEIGHT * vertical_weight).max(1);
            let upper_table = rounded_threshold_upper_table(count, config.offset);
            let half_count = count / 2;
            for x in 3..width - 3 {
                let window_sum = radius3_horizontal_full_window(column_sums, x);
                dst_data[x] = rounded_mean_threshold_value_with_table(
                    src_row[x],
                    window_sum,
                    half_count,
                    &upper_table,
                );
            }
        }
        let right_start = if width > 6 { width - 3 } else { left_end };
        for x in right_start..width {
            let (window_sum, horizontal_weight) =
                radius3_horizontal_edge_window(column_sums, width, x);
            let count = (horizontal_weight * vertical_weight).max(1);
            dst_data[x] = radius3_threshold_value(src_row[x], window_sum, count, config.offset);
        }
    });
    result
}

fn adaptive_gaussian_radius3_threshold_rows(
    config: AdaptiveThresholdConfig,
    values: &[u8],
    width: usize,
    height: usize,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    column_sums: &mut Vec<u32>,
) -> EidosResult<()> {
    const K0: u32 = 1;
    const K1: u32 = 6;
    const K2: u32 = 15;
    const K3: u32 = 20;
    const FULL_WEIGHT: u32 = K0 + K1 + K2 + K3 + K2 + K1 + K0;

    column_sums.resize(width, 0);
    let result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let vertical_weight = if y >= 3 && y + 3 < height {
            let y0 = (y - 3) * width;
            let y1 = (y - 2) * width;
            let y2 = (y - 1) * width;
            let y3 = y * width;
            let y4 = (y + 1) * width;
            let y5 = (y + 2) * width;
            let y6 = (y + 3) * width;
            for x in 0..width {
                column_sums[x] = u32::from(values[y0 + x]) * K0
                    + u32::from(values[y1 + x]) * K1
                    + u32::from(values[y2 + x]) * K2
                    + u32::from(values[y3 + x]) * K3
                    + u32::from(values[y4 + x]) * K2
                    + u32::from(values[y5 + x]) * K1
                    + u32::from(values[y6 + x]) * K0;
            }
            FULL_WEIGHT
        } else {
            column_sums.fill(0);
            let y_min = y.saturating_sub(3);
            let y_max = y.saturating_add(3).min(height.saturating_sub(1));
            let mut weight_sum = 0u32;
            for yy in y_min..=y_max {
                let weight = radius3_weight(yy + 3 - y);
                weight_sum += weight;
                let src_row = &values[yy * width..(yy + 1) * width];
                for (sum, value) in column_sums.iter_mut().zip(src_row.iter().copied()) {
                    *sum += u32::from(value) * weight;
                }
            }
            weight_sum
        };

        let src_row = &values[y * width..(y + 1) * width];
        let dst_data = dst_row.data();
        for (x, dst) in dst_data.iter_mut().enumerate().take(width) {
            let (window_sum, horizontal_weight) = if x >= 3 && x + 3 < width {
                (
                    column_sums[x - 3] * K0
                        + column_sums[x - 2] * K1
                        + column_sums[x - 1] * K2
                        + column_sums[x] * K3
                        + column_sums[x + 1] * K2
                        + column_sums[x + 2] * K1
                        + column_sums[x + 3] * K0,
                    FULL_WEIGHT,
                )
            } else {
                let x_min = x.saturating_sub(3);
                let x_max = x.saturating_add(3).min(width.saturating_sub(1));
                let mut sum = 0u32;
                let mut weight_sum = 0u32;
                for xx in x_min..=x_max {
                    let weight = radius3_weight(xx + 3 - x);
                    weight_sum += weight;
                    sum += column_sums[xx] * weight;
                }
                (sum, weight_sum)
            };
            let count = (horizontal_weight * vertical_weight).max(1);
            *dst = radius3_threshold_value(src_row[x], window_sum, count, config.offset);
        }
    });
    result
}

#[inline]
fn radius3_horizontal_full_window(column_sums: &[u32], x: usize) -> u32 {
    column_sums[x - 3]
        + column_sums[x - 2] * 6
        + column_sums[x - 1] * 15
        + column_sums[x] * 20
        + column_sums[x + 1] * 15
        + column_sums[x + 2] * 6
        + column_sums[x + 3]
}

fn radius3_horizontal_edge_window(column_sums: &[u32], width: usize, x: usize) -> (u32, u32) {
    let x_min = x.saturating_sub(3);
    let x_max = x.saturating_add(3).min(width.saturating_sub(1));
    let mut sum = 0u32;
    let mut weight_sum = 0u32;
    for xx in x_min..=x_max {
        let weight = radius3_weight(xx + 3 - x);
        weight_sum += weight;
        sum += column_sums[xx] * weight;
    }
    (sum, weight_sum)
}

#[inline]
fn radius3_threshold_value(value: u8, window_sum: u32, count: u32, offset: i16) -> u8 {
    rounded_mean_threshold_value(value, window_sum, count, offset)
}

#[inline]
fn rounded_mean_threshold_value(value: u8, window_sum: u32, count: u32, offset: i16) -> u8 {
    let adjusted = i32::from(value) + i32::from(offset);
    if adjusted < 0 {
        return 0;
    }
    let rounded_numerator = u64::from(window_sum) + u64::from(count / 2);
    let upper = (adjusted as u64 + 1).saturating_mul(u64::from(count));
    if rounded_numerator < upper { 255 } else { 0 }
}

fn rounded_threshold_upper_table(count: u32, offset: i16) -> [u32; 256] {
    let mut table = [0u32; 256];
    for (value, upper) in table.iter_mut().enumerate() {
        let adjusted = value as i32 + i32::from(offset);
        if adjusted >= 0 {
            *upper = (adjusted as u32 + 1).saturating_mul(count);
        }
    }
    table
}

#[inline]
fn rounded_mean_threshold_value_with_table(
    value: u8,
    window_sum: u32,
    half_count: u32,
    upper_table: &[u32; 256],
) -> u8 {
    let upper = upper_table[value as usize];
    if upper != 0 && window_sum + half_count < upper {
        255
    } else {
        0
    }
}

fn ensure_luma_ring_row(
    src: eidos_frame::LumaRows<'_>,
    width: usize,
    y: usize,
    luma_row_ring: &mut [u8],
    luma_row_tags: &mut [usize],
) -> EidosResult<usize> {
    let slot = y % luma_row_tags.len();
    if luma_row_tags[slot] == y {
        return Ok(slot);
    }
    let row = src.row(y)?;
    let out = &mut luma_row_ring[slot * width..(slot + 1) * width];
    match row.kind() {
        LumaSourceKind::Yuyv => {
            for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(2)) {
                *dst = pixel[0];
            }
        }
        LumaSourceKind::PackedColor(channels) => {
            fill_packed_luma_row_for_channels(row.data(), width, channels, out)
        }
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive Gaussian luma row ring requires a derived-luma source row",
            });
        }
    }
    luma_row_tags[slot] = y;
    Ok(slot)
}

#[inline]
fn fill_packed_luma_row(
    data: &[u8],
    width: usize,
    bpp: usize,
    offsets: (usize, usize, usize),
    out: &mut [u8],
) {
    match (bpp, offsets) {
        (3, (2, 1, 0)) => fill_packed_luma_row_offsets::<3, 2, 1, 0>(data, width, out),
        (4, (2, 1, 0)) => fill_packed_luma_row_offsets::<4, 2, 1, 0>(data, width, out),
        _ => {
            for (dst, pixel) in out.iter_mut().zip(data.chunks_exact(bpp)).take(width) {
                *dst = packed_luma_fast(pixel, offsets);
            }
        }
    }
}

#[inline]
fn fill_packed_luma_row_for_channels(
    data: &[u8],
    width: usize,
    channels: PackedChannels,
    out: &mut [u8],
) {
    match channels {
        PackedChannels::Rgb => {
            for (dst, pixel) in out.iter_mut().zip(data.chunks_exact(3)).take(width) {
                *dst = packed_luma_rgb(pixel[0], pixel[1], pixel[2]);
            }
        }
        PackedChannels::Bgr => fill_packed_luma_row_offsets::<3, 2, 1, 0>(data, width, out),
        PackedChannels::Rgba => {
            for (dst, pixel) in out.iter_mut().zip(data.chunks_exact(4)).take(width) {
                *dst = packed_luma_rgb(pixel[0], pixel[1], pixel[2]);
            }
        }
        PackedChannels::Bgra => fill_packed_luma_row_offsets::<4, 2, 1, 0>(data, width, out),
    }
}

#[inline]
fn fill_packed_luma_row_offsets<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    data: &[u8],
    width: usize,
    out: &mut [u8],
) {
    for x in 0..width {
        let start = x * BPP;
        out[x] = packed_luma_rgb(data[start + R], data[start + G], data[start + B]);
    }
}

#[inline]
fn radius3_weight(index: usize) -> u32 {
    const WEIGHTS: [u32; 7] = [1, 6, 15, 20, 15, 6, 1];
    WEIGHTS[index]
}

#[inline]
fn radius3_luma_value(row: eidos_frame::LumaRow<'_>, x: usize) -> u8 {
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => row.data()[x],
        LumaSourceKind::Yuyv => row.data()[x * 2],
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let start = x * bpp;
            packed_luma_fast(
                &row.data()[start..start + bpp],
                packed_rgb_offsets(channels),
            )
        }
    }
}

fn materialize_luma(
    src: eidos_frame::LumaRows<'_>,
    width: usize,
    height: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    for y in 0..height {
        let row = src.row(y)?;
        let out = &mut dst[y * width..(y + 1) * width];
        match row.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                out.copy_from_slice(&row.data()[..width]);
            }
            LumaSourceKind::Yuyv => {
                for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(2)) {
                    *dst = pixel[0];
                }
            }
            LumaSourceKind::PackedColor(channels) => {
                let bpp = channels.bytes_per_pixel();
                let offsets = packed_rgb_offsets(channels);
                for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(bpp)) {
                    *dst = packed_luma_fast(pixel, offsets);
                }
            }
        }
    }
    Ok(())
}

pub(super) fn hysteresis_threshold_rows(
    config: HysteresisThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut MaskFrame,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    const STRONG: u8 = 2;

    let height = src.len();
    let width = src.width();
    let pixels = width.saturating_mul(height);
    if pixels > u32::MAX as usize {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "hysteresis queue exceeds u32 pixel index capacity",
        });
    }
    let low = config.low.min(config.high);
    let high = config.low.max(config.high);
    let (_, queue) = scratch.named_bytes_and_u32_stack_buffer("hysteresis-state", 0);
    let mut planes = dst.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "hysteresis threshold output has no writable plane",
        })?;
    let stride = plane.stride();
    let state = plane.data();

    for y in 0..height {
        let row = src.row(y)?;
        let row_start = y * stride;
        classify_hysteresis_row(row, low, high, &mut state[row_start..row_start + width])?;
    }

    if stride == width {
        for y in 0..height {
            for x in 0..width {
                let index = y * width + x;
                if state[index] == STRONG {
                    promote_weak_hysteresis_neighbors_contiguous_scan(
                        state, queue, width, height, x, y, index,
                    );
                }
            }
        }

        let mut head = 0usize;
        while head < queue.len() {
            let index = queue[head] as usize;
            head += 1;
            let x = index % width;
            let y = index / width;
            promote_weak_hysteresis_neighbors_contiguous(state, queue, width, height, x, y);
        }
    } else {
        for y in 0..height {
            let row_start = y * stride;
            for x in 0..width {
                if state[row_start + x] == STRONG {
                    promote_weak_hysteresis_neighbors_strided_scan(
                        state,
                        queue,
                        width,
                        height,
                        stride,
                        x,
                        y,
                        y * width + x,
                    );
                }
            }
        }

        let mut head = 0usize;
        while head < queue.len() {
            let index = queue[head] as usize;
            head += 1;
            let x = index % width;
            let y = index / width;
            promote_weak_hysteresis_neighbors_strided(state, queue, width, height, stride, x, y);
        }
    }

    for y in 0..height {
        let row_start = y * stride;
        let row = &mut state[row_start..row_start + width];
        for value in row {
            *value = if *value == STRONG { 255 } else { 0 };
        }
    }
    Ok(())
}

fn classify_hysteresis_row(
    row: eidos_frame::LumaRow<'_>,
    low: u8,
    high: u8,
    state: &mut [u8],
) -> EidosResult<()> {
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            classify_hysteresis_native_row(row.data(), low, high, state);
        }
        LumaSourceKind::Yuyv => {
            classify_hysteresis_strided_row::<2>(row.data(), low, high, state);
        }
        LumaSourceKind::PackedColor(channels) => {
            classify_hysteresis_packed_row(row.data(), channels, low, high, state);
        }
    }
    Ok(())
}

#[inline]
fn classify_hysteresis_native_row(data: &[u8], low: u8, high: u8, state: &mut [u8]) {
    for x in 0..state.len() {
        state[x] = classify_hysteresis_value(data[x], low, high);
    }
}

#[inline]
fn classify_hysteresis_strided_row<const STRIDE: usize>(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
) {
    for x in 0..state.len() {
        state[x] = classify_hysteresis_value(data[x * STRIDE], low, high);
    }
}

#[inline]
fn classify_hysteresis_packed_row(
    data: &[u8],
    channels: PackedChannels,
    low: u8,
    high: u8,
    state: &mut [u8],
) {
    match channels {
        PackedChannels::Rgb => {
            classify_hysteresis_packed_row_offsets::<3, 0, 1, 2>(data, low, high, state)
        }
        PackedChannels::Bgr => {
            classify_hysteresis_packed_row_offsets::<3, 2, 1, 0>(data, low, high, state)
        }
        PackedChannels::Rgba => {
            classify_hysteresis_packed_row_offsets::<4, 0, 1, 2>(data, low, high, state)
        }
        PackedChannels::Bgra => {
            classify_hysteresis_packed_row_offsets::<4, 2, 1, 0>(data, low, high, state)
        }
    }
}

#[inline]
fn classify_hysteresis_packed_row_offsets<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
) {
    let low_sum = u16::from(low) << 8;
    let high_sum = u16::from(high) << 8;
    for x in 0..state.len() {
        let start = x * BPP;
        let sum = LUMA_R[data[start + R] as usize]
            + LUMA_G[data[start + G] as usize]
            + LUMA_B[data[start + B] as usize];
        state[x] = classify_hysteresis_luma_sum(sum, low_sum, high_sum);
    }
}

#[inline]
fn classify_hysteresis_luma_sum(value: u16, low: u16, high: u16) -> u8 {
    const WEAK: u8 = 1;
    const STRONG: u8 = 2;

    if value >= high {
        STRONG
    } else if value >= low {
        WEAK
    } else {
        0
    }
}

#[inline]
fn classify_hysteresis_value(value: u8, low: u8, high: u8) -> u8 {
    const WEAK: u8 = 1;
    const STRONG: u8 = 2;

    if value >= high {
        STRONG
    } else if value >= low {
        WEAK
    } else {
        0
    }
}

fn promote_weak_hysteresis_neighbors_contiguous(
    state: &mut [u8],
    queue: &mut Vec<u32>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) {
    if x > 0 && y > 0 && x + 1 < width && y + 1 < height {
        let center = y * width + x;
        promote_hysteresis_neighbor(state, queue, center - width - 1, center - width - 1);
        promote_hysteresis_neighbor(state, queue, center - width, center - width);
        promote_hysteresis_neighbor(state, queue, center - width + 1, center - width + 1);
        promote_hysteresis_neighbor(state, queue, center - 1, center - 1);
        promote_hysteresis_neighbor(state, queue, center + 1, center + 1);
        promote_hysteresis_neighbor(state, queue, center + width - 1, center + width - 1);
        promote_hysteresis_neighbor(state, queue, center + width, center + width);
        promote_hysteresis_neighbor(state, queue, center + width + 1, center + width + 1);
        return;
    }

    let y_min = y.saturating_sub(1);
    let y_max = y.saturating_add(1).min(height.saturating_sub(1));
    let x_min = x.saturating_sub(1);
    let x_max = x.saturating_add(1).min(width.saturating_sub(1));
    for yy in y_min..=y_max {
        for xx in x_min..=x_max {
            let neighbor = yy * width + xx;
            promote_hysteresis_neighbor(state, queue, neighbor, neighbor);
        }
    }
}

fn promote_weak_hysteresis_neighbors_contiguous_scan(
    state: &mut [u8],
    queue: &mut Vec<u32>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    scan_index: usize,
) {
    if x > 0 && y > 0 && x + 1 < width && y + 1 < height {
        let center = y * width + x;
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center - width - 1,
            center - width - 1,
            scan_index,
        );
        promote_hysteresis_neighbor_scan(state, queue, center - width, center - width, scan_index);
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center - width + 1,
            center - width + 1,
            scan_index,
        );
        promote_hysteresis_neighbor_scan(state, queue, center - 1, center - 1, scan_index);
        promote_hysteresis_neighbor_scan(state, queue, center + 1, center + 1, scan_index);
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center + width - 1,
            center + width - 1,
            scan_index,
        );
        promote_hysteresis_neighbor_scan(state, queue, center + width, center + width, scan_index);
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center + width + 1,
            center + width + 1,
            scan_index,
        );
        return;
    }

    let y_min = y.saturating_sub(1);
    let y_max = y.saturating_add(1).min(height.saturating_sub(1));
    let x_min = x.saturating_sub(1);
    let x_max = x.saturating_add(1).min(width.saturating_sub(1));
    for yy in y_min..=y_max {
        for xx in x_min..=x_max {
            let neighbor = yy * width + xx;
            promote_hysteresis_neighbor_scan(state, queue, neighbor, neighbor, scan_index);
        }
    }
}

fn promote_weak_hysteresis_neighbors_strided(
    state: &mut [u8],
    queue: &mut Vec<u32>,
    width: usize,
    height: usize,
    stride: usize,
    x: usize,
    y: usize,
) {
    if x > 0 && y > 0 && x + 1 < width && y + 1 < height {
        let center = y * stride + x;
        let queue_center = y * width + x;
        promote_hysteresis_neighbor(state, queue, center - stride - 1, queue_center - width - 1);
        promote_hysteresis_neighbor(state, queue, center - stride, queue_center - width);
        promote_hysteresis_neighbor(state, queue, center - stride + 1, queue_center - width + 1);
        promote_hysteresis_neighbor(state, queue, center - 1, queue_center - 1);
        promote_hysteresis_neighbor(state, queue, center + 1, queue_center + 1);
        promote_hysteresis_neighbor(state, queue, center + stride - 1, queue_center + width - 1);
        promote_hysteresis_neighbor(state, queue, center + stride, queue_center + width);
        promote_hysteresis_neighbor(state, queue, center + stride + 1, queue_center + width + 1);
        return;
    }

    let y_min = y.saturating_sub(1);
    let y_max = y.saturating_add(1).min(height.saturating_sub(1));
    let x_min = x.saturating_sub(1);
    let x_max = x.saturating_add(1).min(width.saturating_sub(1));
    for yy in y_min..=y_max {
        for xx in x_min..=x_max {
            let state_index = yy * stride + xx;
            let queue_index = yy * width + xx;
            promote_hysteresis_neighbor(state, queue, state_index, queue_index);
        }
    }
}

fn promote_weak_hysteresis_neighbors_strided_scan(
    state: &mut [u8],
    queue: &mut Vec<u32>,
    width: usize,
    height: usize,
    stride: usize,
    x: usize,
    y: usize,
    scan_index: usize,
) {
    if x > 0 && y > 0 && x + 1 < width && y + 1 < height {
        let center = y * stride + x;
        let queue_center = y * width + x;
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center - stride - 1,
            queue_center - width - 1,
            scan_index,
        );
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center - stride,
            queue_center - width,
            scan_index,
        );
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center - stride + 1,
            queue_center - width + 1,
            scan_index,
        );
        promote_hysteresis_neighbor_scan(state, queue, center - 1, queue_center - 1, scan_index);
        promote_hysteresis_neighbor_scan(state, queue, center + 1, queue_center + 1, scan_index);
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center + stride - 1,
            queue_center + width - 1,
            scan_index,
        );
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center + stride,
            queue_center + width,
            scan_index,
        );
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center + stride + 1,
            queue_center + width + 1,
            scan_index,
        );
        return;
    }

    let y_min = y.saturating_sub(1);
    let y_max = y.saturating_add(1).min(height.saturating_sub(1));
    let x_min = x.saturating_sub(1);
    let x_max = x.saturating_add(1).min(width.saturating_sub(1));
    for yy in y_min..=y_max {
        for xx in x_min..=x_max {
            let state_index = yy * stride + xx;
            let queue_index = yy * width + xx;
            promote_hysteresis_neighbor_scan(state, queue, state_index, queue_index, scan_index);
        }
    }
}

#[inline]
fn promote_hysteresis_neighbor(
    state: &mut [u8],
    queue: &mut Vec<u32>,
    state_index: usize,
    queue_index: usize,
) {
    const WEAK: u8 = 1;
    const STRONG: u8 = 2;

    if state[state_index] == WEAK {
        state[state_index] = STRONG;
        queue.push(queue_index as u32);
    }
}

#[inline]
fn promote_hysteresis_neighbor_scan(
    state: &mut [u8],
    queue: &mut Vec<u32>,
    state_index: usize,
    queue_index: usize,
    scan_index: usize,
) {
    const WEAK: u8 = 1;
    const STRONG: u8 = 2;

    if state[state_index] == WEAK {
        state[state_index] = STRONG;
        if queue_index <= scan_index {
            queue.push(queue_index as u32);
        }
    }
}

fn gaussian_integer_kernel(radius: usize) -> Vec<u32> {
    if radius == 0 {
        return vec![1];
    }
    let order = radius.saturating_mul(2);
    let mut weights = Vec::with_capacity(order.saturating_add(1));
    let mut value = 1u32;
    weights.push(value);
    for k in 1..=order {
        let numerator = order.saturating_sub(k).saturating_add(1) as u32;
        value = value.saturating_mul(numerator) / k as u32;
        weights.push(value.max(1));
    }
    weights
}

fn threshold_value(value: u8, level: u8) -> u8 {
    if value >= level { 255 } else { 0 }
}

pub(super) fn otsu_level(histogram: &[u32; 256]) -> u8 {
    let total: u64 = histogram.iter().map(|&count| count as u64).sum();
    if total == 0 {
        return 0;
    }
    let sum_total: u64 = histogram
        .iter()
        .enumerate()
        .map(|(value, &count)| value as u64 * count as u64)
        .sum();

    let mut background_weight = 0u64;
    let mut background_sum = 0u64;
    let mut best_level = 0u8;
    let mut best_between = 0f64;

    for (value, &count) in histogram.iter().enumerate() {
        background_weight += count as u64;
        if background_weight == 0 {
            continue;
        }
        let foreground_weight = total - background_weight;
        if foreground_weight == 0 {
            break;
        }
        background_sum += value as u64 * count as u64;
        let background_mean = background_sum as f64 / background_weight as f64;
        let foreground_mean = (sum_total - background_sum) as f64 / foreground_weight as f64;
        let delta = background_mean - foreground_mean;
        let between = background_weight as f64 * foreground_weight as f64 * delta * delta;
        if between > best_between {
            best_between = between;
            best_level = value as u8;
        }
    }
    best_level.saturating_add(1)
}

pub(super) fn triangle_level(histogram: &[u32; 256]) -> u8 {
    let Some(min) = histogram.iter().position(|count| *count != 0) else {
        return 0;
    };
    let max = histogram
        .iter()
        .rposition(|count| *count != 0)
        .unwrap_or(min);
    if min == max {
        return min as u8;
    }
    let peak = histogram[min..=max]
        .iter()
        .enumerate()
        .max_by_key(|(_, count)| *count)
        .map(|(offset, _)| min + offset)
        .unwrap_or(min);
    let (left, right) = if peak - min < max - peak {
        (max, min)
    } else {
        (min, max)
    };
    let x0 = left as f64;
    let y0 = histogram[left] as f64;
    let x1 = right as f64;
    let y1 = histogram[right] as f64;
    let dx = x1 - x0;
    let dy = y1 - y0;
    let denom = (dx * dx + dy * dy).sqrt().max(f64::EPSILON);
    let start = left.min(right);
    let end = left.max(right);
    let mut best = peak;
    let mut best_distance = -1.0;
    for x in start..=end {
        let y = histogram[x] as f64;
        let distance = (dy * x as f64 - dx * y + x1 * y0 - y1 * x0).abs() / denom;
        if distance > best_distance {
            best_distance = distance;
            best = x;
        }
    }
    best as u8
}
