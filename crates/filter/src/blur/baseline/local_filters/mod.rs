pub(crate) use super::*;
pub(crate) fn local_filter_rows(
    config: LocalFilterConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    window: &mut Vec<u8>,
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
