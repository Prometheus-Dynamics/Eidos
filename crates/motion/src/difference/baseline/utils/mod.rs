pub(crate) use super::*;
pub(crate) fn validate_heatmap_r8(heatmap: &eidos_core::HeatMapFrame) -> EidosResult<()> {
    match heatmap.as_frame().descriptor().fourcc {
        FourCc::R8 | FourCc::GREY => Ok(()),
        fourcc => Err(EidosError::UnsupportedFormat { fourcc }),
    }
}

pub(crate) fn difference_native_slices(
    config: FrameDifferenceConfig,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    match config.mode {
        DifferenceMode::Absolute => {
            for ((prev, current), dst) in prev.iter().zip(current).zip(dst.iter_mut()) {
                *dst = mask_if_gt(current.abs_diff(*prev), config.threshold);
            }
        }
        DifferenceMode::CurrentBrighter => {
            for ((prev, current), dst) in prev.iter().zip(current).zip(dst.iter_mut()) {
                *dst = mask_if_gt(current.saturating_sub(*prev), config.threshold);
            }
        }
        DifferenceMode::CurrentDarker => {
            for ((prev, current), dst) in prev.iter().zip(current).zip(dst.iter_mut()) {
                *dst = mask_if_gt((*prev).saturating_sub(*current), config.threshold);
            }
        }
    }
}

pub(crate) fn difference_yuyv_slices(
    config: FrameDifferenceConfig,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    match config.mode {
        DifferenceMode::Absolute => {
            let mut offset = 0usize;
            for dst in dst.iter_mut() {
                *dst = mask_if_gt(current[offset].abs_diff(prev[offset]), config.threshold);
                offset += 2;
            }
        }
        DifferenceMode::CurrentBrighter => {
            let mut offset = 0usize;
            for dst in dst.iter_mut() {
                *dst = mask_if_gt(
                    current[offset].saturating_sub(prev[offset]),
                    config.threshold,
                );
                offset += 2;
            }
        }
        DifferenceMode::CurrentDarker => {
            let mut offset = 0usize;
            for dst in dst.iter_mut() {
                *dst = mask_if_gt(
                    prev[offset].saturating_sub(current[offset]),
                    config.threshold,
                );
                offset += 2;
            }
        }
    }
}

pub(crate) fn difference_pixel(
    config: FrameDifferenceConfig,
    prev_row: LumaRow<'_>,
    current_row: LumaRow<'_>,
    x: usize,
) -> EidosResult<u8> {
    let prev_value = prev_row.value(x)?;
    let current_value = current_row.value(x)?;
    let changed = match config.mode {
        DifferenceMode::Absolute => current_value.abs_diff(prev_value) > config.threshold,
        DifferenceMode::CurrentBrighter => {
            current_value.saturating_sub(prev_value) > config.threshold
        }
        DifferenceMode::CurrentDarker => {
            prev_value.saturating_sub(current_value) > config.threshold
        }
    };
    Ok(if changed { 255 } else { 0 })
}

pub(crate) fn cleanup_motion_rows(
    config: MotionCleanupConfig,
    width: usize,
    height: usize,
    src: &[u8],
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let min_neighbors = config.min_neighbors as u16;
    dst.for_each_row_mut(|y, mut row| {
        for (x, dst) in row.data().iter_mut().enumerate().take(width) {
            if src[y * width + x] == 0 {
                *dst = 0;
                continue;
            }
            let y0 = y.saturating_sub(1);
            let y1 = y.saturating_add(1).min(height.saturating_sub(1));
            let x0 = x.saturating_sub(1);
            let x1 = x.saturating_add(1).min(width.saturating_sub(1));
            let mut neighbors = 0u16;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    if xx == x && yy == y {
                        continue;
                    }
                    if src[yy * width + xx] != 0 {
                        neighbors += 1;
                    }
                }
            }
            *dst = if neighbors >= min_neighbors { 255 } else { 0 };
        }
    });
    Ok(())
}
