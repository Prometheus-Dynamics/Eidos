pub(crate) use super::*;
pub(crate) fn local_filter_rows(
    config: LocalFilterConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    window: &mut Vec<u8>,
    row_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    if config.radius == 0 {
        return match config.mode {
            LocalFilterMode::Range => fill_luma_rows(dst, src.width(), 0),
            LocalFilterMode::Min
            | LocalFilterMode::Max
            | LocalFilterMode::Mean
            | LocalFilterMode::Median
            | LocalFilterMode::Rank { .. } => copy_luma_rows(src, dst),
        };
    }
    if config.radius == 1 && config.border == BorderMode::Clamp {
        window.reserve(9);
        return local_filter_rows_3x3_clamp(config.mode, src, dst, window);
    }
    if config.radius == 2
        && config.border == BorderMode::Clamp
        && matches!(
            config.mode,
            LocalFilterMode::Min | LocalFilterMode::Max | LocalFilterMode::Range
        )
        && matches!(
            src.kind(),
            eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12
        )
    {
        return local_filter_rows_5x5_min_max_range_clamp_native(
            config.mode,
            src,
            dst,
            window,
            row_tags,
        );
    }
    if config.radius > 2
        && config.border == BorderMode::Clamp
        && matches!(
            config.mode,
            LocalFilterMode::Min | LocalFilterMode::Max | LocalFilterMode::Range
        )
        && matches!(
            src.kind(),
            eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12
        )
    {
        return local_filter_rows_large_min_max_range_clamp_native(
            config.mode,
            config.radius,
            src,
            dst,
            window,
            row_tags,
        );
    }
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    match config.mode {
        LocalFilterMode::Min
        | LocalFilterMode::Max
        | LocalFilterMode::Mean
        | LocalFilterMode::Range => {
            return local_filter_rows_direct(config, src, dst, radius, width, height);
        }
        LocalFilterMode::Median | LocalFilterMode::Rank { .. } => {}
    }
    let diameter = config.radius.saturating_mul(2).saturating_add(1) as usize;
    window.reserve(diameter.saturating_mul(diameter));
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
            *dst = local_filter_value(config.mode, window);
        }
    });
    result
}

pub(crate) fn copy_luma_rows(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let width = src.width();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let row = match src.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        if let Err(err) = row.copy_luma_to(&mut dst_row.data()[..width]) {
            result = Err(err);
        }
    });
    result
}

pub(crate) fn fill_luma_rows(
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    value: u8,
) -> EidosResult<()> {
    dst.for_each_row_mut(|_, mut dst_row| {
        eidos_frame::fill_u8_row(width, dst_row.data(), value);
    });
    Ok(())
}

fn local_filter_rows_direct(
    config: LocalFilterConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    radius: i32,
    width: usize,
    height: usize,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let mut min = u8::MAX;
            let mut max = u8::MIN;
            let mut sum = 0u32;
            let mut count = 0u32;
            for yy in y as i32 - radius..=y as i32 + radius {
                for xx in x as i32 - radius..=x as i32 + radius {
                    match sample_luma(config.border, src, width, height, xx, yy) {
                        Ok(value) => {
                            min = min.min(value);
                            max = max.max(value);
                            sum += u32::from(value);
                            count += 1;
                        }
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    }
                }
            }
            *dst = match config.mode {
                LocalFilterMode::Min => min,
                LocalFilterMode::Max => max,
                LocalFilterMode::Mean => ((sum + count / 2) / count.max(1)).min(255) as u8,
                LocalFilterMode::Range => max.saturating_sub(min),
                LocalFilterMode::Median | LocalFilterMode::Rank { .. } => unreachable!(),
            };
        }
    });
    result
}

pub(crate) fn local_filter_rows_large_min_max_range_clamp_native(
    mode: LocalFilterMode,
    radius: u32,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Vec<u8>,
    deque: &mut Vec<usize>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let pixels = width.saturating_mul(height);
    if pixels == 0 {
        return Ok(());
    }
    let radius = radius as usize;
    match mode {
        LocalFilterMode::Min => {
            scratch.resize(pixels.saturating_mul(2), 0);
            let (horizontal_min, output) = scratch.split_at_mut(pixels);
            fill_horizontal_min_max_clamp_rows(
                src,
                width,
                height,
                radius,
                false,
                horizontal_min,
                deque,
            )?;
            fill_vertical_min_max_clamp_columns(
                horizontal_min,
                width,
                height,
                radius,
                false,
                output,
                deque,
            );
            copy_luma_frame_to_rows(output, width, dst)
        }
        LocalFilterMode::Max => {
            scratch.resize(pixels.saturating_mul(2), 0);
            let (horizontal_max, output) = scratch.split_at_mut(pixels);
            fill_horizontal_min_max_clamp_rows(
                src,
                width,
                height,
                radius,
                true,
                horizontal_max,
                deque,
            )?;
            fill_vertical_min_max_clamp_columns(
                horizontal_max,
                width,
                height,
                radius,
                true,
                output,
                deque,
            );
            copy_luma_frame_to_rows(output, width, dst)
        }
        LocalFilterMode::Range => {
            scratch.resize(pixels.saturating_mul(4), 0);
            let (horizontal_min, rest) = scratch.split_at_mut(pixels);
            let (horizontal_max, rest) = rest.split_at_mut(pixels);
            let (vertical_min, vertical_max) = rest.split_at_mut(pixels);
            fill_horizontal_min_max_clamp_rows(
                src,
                width,
                height,
                radius,
                false,
                horizontal_min,
                deque,
            )?;
            fill_horizontal_min_max_clamp_rows(
                src,
                width,
                height,
                radius,
                true,
                horizontal_max,
                deque,
            )?;
            fill_vertical_min_max_clamp_columns(
                horizontal_min,
                width,
                height,
                radius,
                false,
                vertical_min,
                deque,
            );
            fill_vertical_min_max_clamp_columns(
                horizontal_max,
                width,
                height,
                radius,
                true,
                vertical_max,
                deque,
            );
            copy_luma_range_frame_to_rows(vertical_min, vertical_max, width, dst)
        }
        LocalFilterMode::Mean | LocalFilterMode::Median | LocalFilterMode::Rank { .. } => {
            unreachable!()
        }
    }
}

fn fill_horizontal_min_max_clamp_rows(
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    radius: usize,
    find_max: bool,
    output: &mut [u8],
    deque: &mut Vec<usize>,
) -> EidosResult<()> {
    for y in 0..height {
        let row = src.row(y)?;
        let data = row.data();
        if data.len() < width {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "native luma row is shorter than visible width",
            });
        }
        sliding_min_max_clamp_indexed(
            width,
            radius,
            find_max,
            deque,
            |x| data[x],
            |x, value| output[y * width + x] = value,
        );
    }
    Ok(())
}

fn fill_vertical_min_max_clamp_columns(
    input: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    find_max: bool,
    output: &mut [u8],
    deque: &mut Vec<usize>,
) {
    for x in 0..width {
        sliding_min_max_clamp_indexed(
            height,
            radius,
            find_max,
            deque,
            |y| input[y * width + x],
            |y, value| output[y * width + x] = value,
        );
    }
}

fn sliding_min_max_clamp_indexed<F, G>(
    len: usize,
    radius: usize,
    find_max: bool,
    deque: &mut Vec<usize>,
    value_at: F,
    mut set_output: G,
) where
    F: Fn(usize) -> u8,
    G: FnMut(usize, u8),
{
    deque.clear();
    deque.reserve(len.saturating_add(radius.saturating_mul(2)));
    let diameter = radius.saturating_mul(2);
    let expanded_len = len.saturating_add(diameter);
    let mut head = 0usize;
    for position in 0..expanded_len {
        let index = clamp_expanded_index(position, radius, len);
        let value = value_at(index);
        while deque.len() > head {
            let back = *deque.last().expect("deque has a back element");
            let back_value = value_at(clamp_expanded_index(back, radius, len));
            if (find_max && back_value <= value) || (!find_max && back_value >= value) {
                deque.pop();
            } else {
                break;
            }
        }
        deque.push(position);
        if position < diameter {
            continue;
        }
        let output_index = position - diameter;
        while deque.get(head).is_some_and(|&front| front < output_index) {
            head += 1;
        }
        let source_index = clamp_expanded_index(deque[head], radius, len);
        set_output(output_index, value_at(source_index));
    }
}

fn clamp_expanded_index(position: usize, radius: usize, len: usize) -> usize {
    if position < radius {
        0
    } else {
        (position - radius).min(len.saturating_sub(1))
    }
}

fn copy_luma_frame_to_rows(
    frame: &[u8],
    width: usize,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src) = frame.get(y * width..(y + 1) * width) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "local filter scratch frame is shorter than destination rows",
            });
            return;
        };
        dst_row.data()[..width].copy_from_slice(src);
    });
    result
}

fn copy_luma_range_frame_to_rows(
    min_frame: &[u8],
    max_frame: &[u8],
    width: usize,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(min_row) = min_frame.get(y * width..(y + 1) * width) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "local min scratch frame is shorter than destination rows",
            });
            return;
        };
        let Some(max_row) = max_frame.get(y * width..(y + 1) * width) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "local max scratch frame is shorter than destination rows",
            });
            return;
        };
        for ((dst, min), max) in dst_row
            .data()
            .iter_mut()
            .take(width)
            .zip(min_row.iter().copied())
            .zip(max_row.iter().copied())
        {
            *dst = max.saturating_sub(min);
        }
    });
    result
}

pub(crate) fn local_filter_rows_5x5_min_max_range_clamp_native(
    mode: LocalFilterMode,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    row_cache: &mut Vec<u8>,
    row_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    row_cache.resize(width.saturating_mul(10), 0);
    row_tags.resize(5, usize::MAX);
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
        for yy in ys {
            if let Err(err) =
                ensure_local_5x5_min_max_horizontal_row(src, width, yy, row_cache, row_tags)
            {
                result = Err(err);
                return;
            }
        }
        let (min_rows, max_rows) = row_cache.split_at(width * row_tags.len());
        let min0 = local_row_ring_slice(min_rows, width, row_tags.len(), ys[0]);
        let min1 = local_row_ring_slice(min_rows, width, row_tags.len(), ys[1]);
        let min2 = local_row_ring_slice(min_rows, width, row_tags.len(), ys[2]);
        let min3 = local_row_ring_slice(min_rows, width, row_tags.len(), ys[3]);
        let min4 = local_row_ring_slice(min_rows, width, row_tags.len(), ys[4]);
        let max0 = local_row_ring_slice(max_rows, width, row_tags.len(), ys[0]);
        let max1 = local_row_ring_slice(max_rows, width, row_tags.len(), ys[1]);
        let max2 = local_row_ring_slice(max_rows, width, row_tags.len(), ys[2]);
        let max3 = local_row_ring_slice(max_rows, width, row_tags.len(), ys[3]);
        let max4 = local_row_ring_slice(max_rows, width, row_tags.len(), ys[4]);
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let min = min0[x].min(min1[x]).min(min2[x]).min(min3[x]).min(min4[x]);
            let max = max0[x].max(max1[x]).max(max2[x]).max(max3[x]).max(max4[x]);
            *dst = match mode {
                LocalFilterMode::Min => min,
                LocalFilterMode::Max => max,
                LocalFilterMode::Range => max.saturating_sub(min),
                LocalFilterMode::Mean | LocalFilterMode::Median | LocalFilterMode::Rank { .. } => {
                    unreachable!()
                }
            };
        }
    });
    result
}

fn local_row_ring_slice(rows: &[u8], width: usize, slots: usize, y: usize) -> &[u8] {
    let slot = y % slots;
    &rows[slot * width..(slot + 1) * width]
}

fn ensure_local_5x5_min_max_horizontal_row(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    row_cache: &mut [u8],
    row_tags: &mut [usize],
) -> EidosResult<()> {
    let slot = y % row_tags.len();
    if row_tags[slot] == y {
        return Ok(());
    }
    let row = src.row(y)?;
    let data = row.data();
    if data.len() < width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "native luma row is shorter than visible width",
        });
    }
    let (min_rows, max_rows) = row_cache.split_at_mut(width * row_tags.len());
    let min_row = &mut min_rows[slot * width..(slot + 1) * width];
    let max_row = &mut max_rows[slot * width..(slot + 1) * width];
    for x in 0..width {
        let start = x.saturating_sub(2);
        let end = (x + 2).min(width.saturating_sub(1));
        let mut min = u8::MAX;
        let mut max = u8::MIN;
        for value in data[start..=end].iter().copied() {
            min = min.min(value);
            max = max.max(value);
        }
        min_row[x] = min;
        max_row[x] = max;
    }
    row_tags[slot] = y;
    Ok(())
}

pub(crate) fn speckle_rows(
    config: SpeckleDenoiseConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    window: &mut Vec<u8>,
) -> EidosResult<()> {
    if config.radius == 0 || config.threshold == 0 {
        return copy_luma_rows(src, dst);
    }
    if config.radius == 1 && config.border == BorderMode::Clamp {
        window.reserve(9);
        return speckle_rows_3x3_clamp(config, src, dst, window);
    }
    let local = LocalFilterConfig {
        radius: config.radius,
        mode: LocalFilterMode::Median,
        border: config.border,
    };
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    window.reserve((config.radius.saturating_mul(2).saturating_add(1) as usize).pow(2));
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let center = match sample_luma(config.border, src, width, height, x as i32, y as i32) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            window.clear();
            for yy in y as i32 - radius..=y as i32 + radius {
                for xx in x as i32 - radius..=x as i32 + radius {
                    match sample_luma(local.border, src, width, height, xx, yy) {
                        Ok(value) => window.push(value),
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    }
                }
            }
            let median = local_filter_value(local.mode, window);
            *dst = if center.abs_diff(median) >= config.threshold {
                median
            } else {
                center
            };
        }
    });
    result
}

pub(crate) fn local_filter_value(mode: LocalFilterMode, window: &mut [u8]) -> u8 {
    match mode {
        LocalFilterMode::Min => *window.iter().min().unwrap_or(&0),
        LocalFilterMode::Max => *window.iter().max().unwrap_or(&0),
        LocalFilterMode::Mean => {
            let sum: u32 = window.iter().map(|value| *value as u32).sum();
            ((sum + window.len() as u32 / 2) / window.len().max(1) as u32).min(255) as u8
        }
        LocalFilterMode::Range => {
            let min = *window.iter().min().unwrap_or(&0);
            let max = *window.iter().max().unwrap_or(&0);
            max.saturating_sub(min)
        }
        LocalFilterMode::Median => {
            window.sort_unstable();
            window[window.len() / 2]
        }
        LocalFilterMode::Rank { rank } => {
            window.sort_unstable();
            let index = ((rank as usize * window.len().saturating_sub(1)) + 50) / 100;
            window[index]
        }
    }
}
