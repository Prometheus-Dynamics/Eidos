use super::*;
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
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = super::super::neon::add_local_stats_radius3_row(
        data,
        STRIDE,
        column_sums,
        column_squared_sums,
        width,
    );
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let start = super::super::x86::add_local_stats_radius3_row(
        data,
        STRIDE,
        column_sums,
        column_squared_sums,
        width,
    );
    #[cfg(not(any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let start = 0;
    let len = width.min(column_sums.len()).min(column_squared_sums.len());
    for x in start..len {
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
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = super::super::neon::subtract_local_stats_radius3_row(
        data,
        STRIDE,
        column_sums,
        column_squared_sums,
        width,
    );
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let start = super::super::x86::subtract_local_stats_radius3_row(
        data,
        STRIDE,
        column_sums,
        column_squared_sums,
        width,
    );
    #[cfg(not(any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let start = 0;
    let len = width.min(column_sums.len()).min(column_squared_sums.len());
    for x in start..len {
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
    for (x, dst_pixel) in dst_data.iter_mut().enumerate().take(left_end) {
        let (window_sum, window_squared_sum, horizontal_count) =
            radius3_local_stats_edge_window(column_sums, column_squared_sums, width, x);
        *dst_pixel = local_stats_threshold_value_const::<SAUVOLA>(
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
        for (x, dst_pixel) in dst_data
            .iter_mut()
            .enumerate()
            .take(interior_end)
            .skip(RADIUS)
        {
            *dst_pixel = local_stats_threshold_value_const::<SAUVOLA>(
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
    for (x, dst_pixel) in dst_data
        .iter_mut()
        .enumerate()
        .take(width)
        .skip(right_start)
    {
        let (window_sum, window_squared_sum, horizontal_count) =
            radius3_local_stats_edge_window(column_sums, column_squared_sums, width, x);
        *dst_pixel = local_stats_threshold_value_const::<SAUVOLA>(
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
