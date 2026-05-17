pub(crate) use super::*;

const MEDIAN_HISTOGRAM_SCAN_THRESHOLD: usize = 32;

pub(crate) fn median_blur_rows(
    config: BlurConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    window: &mut Vec<u8>,
) -> EidosResult<()> {
    if config.radius == 0 {
        return copy_luma_rows(src, dst);
    }
    if config.radius == 1 && config.border == BorderMode::Clamp {
        window.reserve(9);
        return local_filter_rows_3x3_clamp(LocalFilterMode::Median, src, dst, window);
    }
    if config.radius == 2
        && config.border == BorderMode::Clamp
        && matches!(
            src.kind(),
            eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12
        )
    {
        return median_blur_rows_5x5_clamp_native(src, dst);
    }
    if config.radius > 1 && config.border == BorderMode::Clamp {
        return median_blur_rows_sliding_histogram_clamp(config, src, dst);
    }
    if config.radius > 1 {
        return median_blur_rows_histogram(config, src, dst, window);
    }
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let diameter = config.radius.saturating_mul(2).saturating_add(1) as usize;
    let window_len = diameter.saturating_mul(diameter).max(1);
    window.clear();
    window.reserve(window_len);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            window.clear();
            for yy in y as i32 - radius..=y as i32 + radius {
                for xx in x as i32 - radius..=x as i32 + radius {
                    match sample_luma(config.border, src, width, height, xx, yy) {
                        Ok(value) => window.push(value),
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    }
                }
            }
            window.sort_unstable();
            *dst = window[window.len() / 2];
        }
    });
    result
}

pub(crate) fn median_blur_rows_5x5_clamp_native(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let ys = [
            y.saturating_sub(2),
            y.saturating_sub(1),
            y,
            (y + 1).min(height.saturating_sub(1)),
            (y + 2).min(height.saturating_sub(1)),
        ];
        let rows = match [
            src.row(ys[0]),
            src.row(ys[1]),
            src.row(ys[2]),
            src.row(ys[3]),
            src.row(ys[4]),
        ] {
            [Ok(a), Ok(b), Ok(c), Ok(d), Ok(e)] => [a, b, c, d, e],
            [Err(err), ..]
            | [_, Err(err), ..]
            | [_, _, Err(err), ..]
            | [_, _, _, Err(err), _]
            | [_, _, _, _, Err(err)] => {
                result = Err(err);
                return;
            }
        };
        let data = [
            rows[0].data(),
            rows[1].data(),
            rows[2].data(),
            rows[3].data(),
            rows[4].data(),
        ];
        if data.iter().any(|row| row.len() < width) {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "native luma row is shorter than visible width",
            });
            return;
        }
        let mut histogram = [0u16; 256];
        for row in data {
            for x in [
                0usize,
                0,
                0,
                1.min(width.saturating_sub(1)),
                2.min(width.saturating_sub(1)),
            ] {
                histogram[row[x] as usize] += 1;
            }
        }
        let (mut median, mut below) = tracked_median_from_histogram_25(&histogram);
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            *dst = median;
            if x + 1 == width {
                continue;
            }
            let remove_x = x.saturating_sub(2);
            let add_x = (x + 3).min(width.saturating_sub(1));
            for row in data {
                remove_tracked_median_sample(&mut histogram, &mut below, median, row[remove_x]);
                add_tracked_median_sample(&mut histogram, &mut below, median, row[add_x]);
            }
            rebalance_tracked_median_25(&histogram, &mut median, &mut below);
        }
    });
    result
}

fn tracked_median_from_histogram_25(histogram: &[u16; 256]) -> (u8, u16) {
    let mut seen = 0u16;
    for (value, count) in histogram.iter().copied().enumerate() {
        if seen + count > 12 {
            return (value as u8, seen);
        }
        seen += count;
    }
    (255, seen.saturating_sub(histogram[255]))
}

fn remove_tracked_median_sample(
    histogram: &mut [u16; 256],
    below: &mut u16,
    median: u8,
    value: u8,
) {
    histogram[value as usize] = histogram[value as usize].saturating_sub(1);
    if value < median {
        *below = below.saturating_sub(1);
    }
}

fn add_tracked_median_sample(histogram: &mut [u16; 256], below: &mut u16, median: u8, value: u8) {
    histogram[value as usize] += 1;
    if value < median {
        *below += 1;
    }
}

fn rebalance_tracked_median_25(histogram: &[u16; 256], median: &mut u8, below: &mut u16) {
    while usize::from(*median) < 255 && *below + histogram[*median as usize] <= 12 {
        *below += histogram[*median as usize];
        *median += 1;
    }
    while *median > 0 && *below > 12 {
        *median -= 1;
        *below = below.saturating_sub(histogram[*median as usize]);
    }
}

pub(crate) fn median_blur_rows_sliding_histogram_clamp(
    config: BlurConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let diameter = config.radius.saturating_mul(2).saturating_add(1) as usize;
    let target_rank = diameter.saturating_mul(diameter) / 2;
    let mut histogram = [0u32; 256];
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        histogram.fill(0);
        for yy in y as i32 - radius..=y as i32 + radius {
            for xx in -radius..=radius {
                match sample_luma(BorderMode::Clamp, src, width, height, xx, yy) {
                    Ok(value) => histogram[value as usize] += 1,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
        }
        let (mut median, mut below) = tracked_median_from_histogram(&histogram, target_rank);
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            *dst = median;
            if x + 1 == width {
                continue;
            }
            let remove_x = x as i32 - radius;
            let add_x = x as i32 + radius + 1;
            for yy in y as i32 - radius..=y as i32 + radius {
                let remove = match sample_luma(BorderMode::Clamp, src, width, height, remove_x, yy)
                {
                    Ok(value) => value,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                };
                remove_tracked_median_sample_u32(&mut histogram, &mut below, median, remove);
                let add = match sample_luma(BorderMode::Clamp, src, width, height, add_x, yy) {
                    Ok(value) => value,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                };
                add_tracked_median_sample_u32(&mut histogram, &mut below, median, add);
            }
            rebalance_tracked_median(&histogram, target_rank, &mut median, &mut below);
        }
    });
    result
}

pub(crate) fn median_blur_rows_histogram(
    config: BlurConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    touched_bins: &mut Vec<u8>,
) -> EidosResult<()> {
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let diameter = config.radius.saturating_mul(2).saturating_add(1) as usize;
    let target_rank = diameter.saturating_mul(diameter) / 2;
    let mut histogram = [0u32; 256];
    touched_bins.clear();
    touched_bins.reserve(256);

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            touched_bins.clear();
            for yy in y as i32 - radius..=y as i32 + radius {
                for xx in x as i32 - radius..=x as i32 + radius {
                    let value = match sample_luma(config.border, src, width, height, xx, yy) {
                        Ok(value) => value,
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    };
                    let count = &mut histogram[value as usize];
                    if *count == 0 {
                        touched_bins.push(value);
                    }
                    *count = count.saturating_add(1);
                }
            }

            let scan_histogram = touched_bins.len() >= MEDIAN_HISTOGRAM_SCAN_THRESHOLD;
            if scan_histogram {
                *dst = median_from_histogram(&histogram, target_rank);
            } else {
                touched_bins.sort_unstable();
                *dst = median_from_touched_histogram(&histogram, touched_bins, target_rank);
            }
            for bin in touched_bins.iter().copied() {
                histogram[bin as usize] = 0;
            }
        }
    });
    result
}

fn median_from_histogram(histogram: &[u32; 256], target_rank: usize) -> u8 {
    let mut seen = 0usize;
    for (value, count) in histogram.iter().copied().enumerate() {
        seen = seen.saturating_add(count as usize);
        if seen > target_rank {
            return value as u8;
        }
    }
    255
}

fn tracked_median_from_histogram(histogram: &[u32; 256], target_rank: usize) -> (u8, u32) {
    let mut seen = 0u32;
    for (value, count) in histogram.iter().copied().enumerate() {
        if seen.saturating_add(count) > target_rank as u32 {
            return (value as u8, seen);
        }
        seen = seen.saturating_add(count);
    }
    (255, seen.saturating_sub(histogram[255]))
}

fn remove_tracked_median_sample_u32(
    histogram: &mut [u32; 256],
    below: &mut u32,
    median: u8,
    value: u8,
) {
    histogram[value as usize] = histogram[value as usize].saturating_sub(1);
    if value < median {
        *below = below.saturating_sub(1);
    }
}

fn add_tracked_median_sample_u32(
    histogram: &mut [u32; 256],
    below: &mut u32,
    median: u8,
    value: u8,
) {
    histogram[value as usize] = histogram[value as usize].saturating_add(1);
    if value < median {
        *below = below.saturating_add(1);
    }
}

fn rebalance_tracked_median(
    histogram: &[u32; 256],
    target_rank: usize,
    median: &mut u8,
    below: &mut u32,
) {
    let target_rank = target_rank as u32;
    while usize::from(*median) < 255
        && below.saturating_add(histogram[*median as usize]) <= target_rank
    {
        *below = below.saturating_add(histogram[*median as usize]);
        *median += 1;
    }
    while *median > 0 && *below > target_rank {
        *median -= 1;
        *below = below.saturating_sub(histogram[*median as usize]);
    }
}

fn median_from_touched_histogram(
    histogram: &[u32; 256],
    touched_bins: &[u8],
    target_rank: usize,
) -> u8 {
    let mut seen = 0usize;
    for value in touched_bins.iter().copied() {
        seen = seen.saturating_add(histogram[value as usize] as usize);
        if seen > target_rank {
            return value;
        }
    }
    touched_bins.last().copied().unwrap_or(0)
}

pub(crate) fn local_filter_rows_3x3_clamp(
    mode: LocalFilterMode,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    if mode == LocalFilterMode::Median {
        return median_filter_rows_3x3_clamp(src, dst, scratch);
    }
    let width = src.width();
    let height = src.len();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        let row0 = match src.row(y0) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let row1 = match src.row(y1) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let row2 = match src.row(y2) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let x0 = x.saturating_sub(1);
            let x1 = x;
            let x2 = (x + 1).min(width.saturating_sub(1));
            let window = match luma_3x3(row0, row1, row2, x0, x1, x2) {
                Ok(window) => window,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            *dst = local_filter_value_3x3(mode, window);
        }
    });
    result
}

pub(crate) fn median_filter_rows_3x3_clamp(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if matches!(
        src.kind(),
        LumaSourceKind::PackedColor(_) | LumaSourceKind::Yuyv
    ) {
        return median_filter_packed_rows_3x3_cached(src, dst, scratch);
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        let rows = match (src.row(y0), src.row(y1), src.row(y2)) {
            (Ok(row0), Ok(row1), Ok(row2)) => (row0, row1, row2),
            _ => {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "median filter source row is outside frame data",
                });
                return;
            }
        };
        match rows.0.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                median_3x3_u8_clamp_row(
                    rows.0.data(),
                    rows.1.data(),
                    rows.2.data(),
                    width,
                    dst_row.data(),
                );
            }
            LumaSourceKind::Yuyv => unreachable!("YUYV median rows use the luma row cache"),
            LumaSourceKind::PackedColor(channels) => {
                median_filter_packed_rows_3x3(
                    rows.0.data(),
                    rows.1.data(),
                    rows.2.data(),
                    channels,
                    width,
                    dst_row.data(),
                );
            }
        }
    });
    result
}

pub(crate) fn median_filter_packed_rows_3x3_cached(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    scratch.resize(width.saturating_mul(3), 0);
    let mut tags = [usize::MAX; 3];
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        for yy in [y0, y1, y2] {
            if let Err(err) = ensure_packed_luma_cache_row(src, width, yy, scratch, &mut tags) {
                result = Err(err);
                return;
            }
        }
        let row0 = packed_luma_cache_row(scratch, width, y0);
        let row1 = packed_luma_cache_row(scratch, width, y1);
        let row2 = packed_luma_cache_row(scratch, width, y2);
        median_3x3_u8_clamp_row(row0, row1, row2, width, dst_row.data());
    });
    result
}

pub(crate) fn ensure_packed_luma_cache_row(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    scratch: &mut [u8],
    tags: &mut [usize; 3],
) -> EidosResult<()> {
    let slot = y % tags.len();
    if tags[slot] == y {
        return Ok(());
    }
    let row = src.row(y)?;
    let out = &mut scratch[slot * width..(slot + 1) * width];
    match row.kind() {
        LumaSourceKind::Yuyv => {
            eidos_frame::luma_strided_row(2, width, row.data(), out);
        }
        LumaSourceKind::PackedColor(channels) => {
            eidos_frame::packed_luma_row(channels, width, row.data(), out);
        }
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "median luma cache requires YUYV or packed color rows",
            });
        }
    }
    tags[slot] = y;
    Ok(())
}

pub(crate) fn packed_luma_cache_row(scratch: &[u8], width: usize, y: usize) -> &[u8] {
    let slot = y % 3;
    &scratch[slot * width..(slot + 1) * width]
}

pub(crate) fn median_filter_packed_rows_3x3(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    channels: eidos_frame::PackedChannels,
    width: usize,
    dst: &mut [u8],
) {
    let bpp = channels.bytes_per_pixel();
    let offsets = packed_rgb_offsets(channels);
    for (x, dst) in dst.iter_mut().enumerate().take(width) {
        let x0 = x.saturating_sub(1) * bpp;
        let x1 = x * bpp;
        let x2 = (x + 1).min(width.saturating_sub(1)) * bpp;
        *dst = median9([
            packed_luma_fast(&row0[x0..x0 + bpp], offsets),
            packed_luma_fast(&row0[x1..x1 + bpp], offsets),
            packed_luma_fast(&row0[x2..x2 + bpp], offsets),
            packed_luma_fast(&row1[x0..x0 + bpp], offsets),
            packed_luma_fast(&row1[x1..x1 + bpp], offsets),
            packed_luma_fast(&row1[x2..x2 + bpp], offsets),
            packed_luma_fast(&row2[x0..x0 + bpp], offsets),
            packed_luma_fast(&row2[x1..x1 + bpp], offsets),
            packed_luma_fast(&row2[x2..x2 + bpp], offsets),
        ]);
    }
}

pub(crate) fn speckle_rows_3x3_clamp(
    config: SpeckleDenoiseConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if matches!(
        src.kind(),
        LumaSourceKind::PackedColor(_) | LumaSourceKind::Yuyv
    ) {
        return speckle_packed_rows_3x3_cached(config, src, dst, scratch);
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        let rows = match (src.row(y0), src.row(y1), src.row(y2)) {
            (Ok(row0), Ok(row1), Ok(row2)) => (row0, row1, row2),
            _ => {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "speckle denoise source row is outside frame data",
                });
                return;
            }
        };
        match rows.0.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                speckle_contiguous_u8_rows_3x3(
                    rows.0.data(),
                    rows.1.data(),
                    rows.2.data(),
                    width,
                    config.threshold,
                    dst_row.data(),
                );
            }
            LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_) => {
                unreachable!("derived-luma speckle rows use the luma row cache")
            }
        }
    });
    result
}

pub(crate) fn speckle_packed_rows_3x3_cached(
    config: SpeckleDenoiseConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    scratch.resize(width.saturating_mul(3), 0);
    let mut tags = [usize::MAX; 3];
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        for yy in [y0, y1, y2] {
            if let Err(err) = ensure_packed_luma_cache_row(src, width, yy, scratch, &mut tags) {
                result = Err(err);
                return;
            }
        }
        let row0 = packed_luma_cache_row(scratch, width, y0);
        let row1 = packed_luma_cache_row(scratch, width, y1);
        let row2 = packed_luma_cache_row(scratch, width, y2);
        speckle_contiguous_u8_rows_3x3(row0, row1, row2, width, config.threshold, dst_row.data());
    });
    result
}

pub(crate) fn speckle_contiguous_u8_rows_3x3(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    threshold: u8,
    dst: &mut [u8],
) {
    if width == 0 {
        return;
    }
    dst[0] = speckle_value(
        [
            row0[0],
            row0[0],
            row0[1.min(row0.len().saturating_sub(1))],
            row1[0],
            row1[0],
            row1[1.min(row1.len().saturating_sub(1))],
            row2[0],
            row2[0],
            row2[1.min(row2.len().saturating_sub(1))],
        ],
        threshold,
    );
    for x in 1..width.saturating_sub(1) {
        dst[x] = speckle_value(
            [
                row0[x - 1],
                row0[x],
                row0[x + 1],
                row1[x - 1],
                row1[x],
                row1[x + 1],
                row2[x - 1],
                row2[x],
                row2[x + 1],
            ],
            threshold,
        );
    }
    if width > 1 {
        let x = width - 1;
        dst[x] = speckle_value(
            [
                row0[x - 1],
                row0[x],
                row0[x],
                row1[x - 1],
                row1[x],
                row1[x],
                row2[x - 1],
                row2[x],
                row2[x],
            ],
            threshold,
        );
    }
}

#[inline]
pub(crate) fn speckle_value(window: [u8; 9], threshold: u8) -> u8 {
    let center = window[4];
    let median = median9(window);
    if center.abs_diff(median) >= threshold {
        median
    } else {
        center
    }
}

pub(crate) fn luma_3x3(
    row0: eidos_frame::LumaRow<'_>,
    row1: eidos_frame::LumaRow<'_>,
    row2: eidos_frame::LumaRow<'_>,
    x0: usize,
    x1: usize,
    x2: usize,
) -> EidosResult<[u8; 9]> {
    match row0.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let a = row0.data();
            let b = row1.data();
            let c = row2.data();
            Ok([
                a[x0], a[x1], a[x2], b[x0], b[x1], b[x2], c[x0], c[x1], c[x2],
            ])
        }
        LumaSourceKind::Yuyv => {
            let a = row0.data();
            let b = row1.data();
            let c = row2.data();
            let x0 = x0 * 2;
            let x1 = x1 * 2;
            let x2 = x2 * 2;
            Ok([
                a[x0], a[x1], a[x2], b[x0], b[x1], b[x2], c[x0], c[x1], c[x2],
            ])
        }
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let offsets = packed_rgb_offsets(channels);
            let a = row0.data();
            let b = row1.data();
            let c = row2.data();
            let x0 = x0 * bpp;
            let x1 = x1 * bpp;
            let x2 = x2 * bpp;
            Ok([
                packed_luma_fast(&a[x0..x0 + bpp], offsets),
                packed_luma_fast(&a[x1..x1 + bpp], offsets),
                packed_luma_fast(&a[x2..x2 + bpp], offsets),
                packed_luma_fast(&b[x0..x0 + bpp], offsets),
                packed_luma_fast(&b[x1..x1 + bpp], offsets),
                packed_luma_fast(&b[x2..x2 + bpp], offsets),
                packed_luma_fast(&c[x0..x0 + bpp], offsets),
                packed_luma_fast(&c[x1..x1 + bpp], offsets),
                packed_luma_fast(&c[x2..x2 + bpp], offsets),
            ])
        }
    }
}

#[inline]
pub(crate) fn packed_rgb_offsets(channels: eidos_frame::PackedChannels) -> (usize, usize, usize) {
    match channels {
        eidos_frame::PackedChannels::Rgb | eidos_frame::PackedChannels::Rgba => (0, 1, 2),
        eidos_frame::PackedChannels::Bgr | eidos_frame::PackedChannels::Bgra => (2, 1, 0),
    }
}

#[inline]
pub(crate) fn packed_luma_fast(pixel: &[u8], offsets: (usize, usize, usize)) -> u8 {
    eidos_frame::packed_luma_rgb(pixel[offsets.0], pixel[offsets.1], pixel[offsets.2])
}

pub(crate) fn local_filter_value_3x3(mode: LocalFilterMode, window: [u8; 9]) -> u8 {
    match mode {
        LocalFilterMode::Min => window.into_iter().min().unwrap_or(0),
        LocalFilterMode::Max => window.into_iter().max().unwrap_or(0),
        LocalFilterMode::Mean => {
            let sum: u32 = window.into_iter().map(u32::from).sum();
            ((sum + 4) / 9) as u8
        }
        LocalFilterMode::Range => {
            let min = window.into_iter().min().unwrap_or(0);
            let max = window.into_iter().max().unwrap_or(0);
            max.saturating_sub(min)
        }
        LocalFilterMode::Median => median9(window),
        LocalFilterMode::Rank { rank } => {
            let mut sorted = window;
            sorted.sort_unstable();
            let index = ((rank as usize * 8) + 50) / 100;
            sorted[index]
        }
    }
}

pub(crate) fn median9(mut values: [u8; 9]) -> u8 {
    macro_rules! sort_pair {
        ($a:expr, $b:expr) => {
            if values[$a] > values[$b] {
                values.swap($a, $b);
            }
        };
    }
    sort_pair!(1, 2);
    sort_pair!(4, 5);
    sort_pair!(7, 8);
    sort_pair!(0, 1);
    sort_pair!(3, 4);
    sort_pair!(6, 7);
    sort_pair!(1, 2);
    sort_pair!(4, 5);
    sort_pair!(7, 8);
    sort_pair!(0, 3);
    sort_pair!(5, 8);
    sort_pair!(4, 7);
    sort_pair!(3, 6);
    sort_pair!(1, 4);
    sort_pair!(2, 5);
    sort_pair!(4, 7);
    sort_pair!(4, 2);
    sort_pair!(6, 4);
    sort_pair!(4, 2);
    values[4]
}
