pub(crate) use super::*;
pub(crate) fn local_filter_rows(
    config: LocalFilterConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    window: &mut Vec<u8>,
) -> EidosResult<()> {
    if config.radius == 1 && config.border == BorderMode::Clamp {
        window.reserve(9);
        return local_filter_rows_3x3_clamp(config.mode, src, dst, window);
    }
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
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

pub(crate) fn speckle_rows(
    config: SpeckleDenoiseConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    window: &mut Vec<u8>,
) -> EidosResult<()> {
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
