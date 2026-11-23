pub(crate) use super::*;
use eidos_core::FrameLeaseCompat as _;
pub(crate) fn validate_heatmap_r8(heatmap: &eidos_core::HeatMapFrame) -> EidosResult<()> {
    match heatmap.as_frame().descriptor().fourcc {
        FourCc::R8 | FourCc::GREY => Ok(()),
        fourcc => Err(EidosError::UnsupportedFormat { fourcc }),
    }
}

/// Writes the motion mask of a YUYV pair and returns the backend that ran.
pub(crate) fn difference_yuyv_slices(
    mode: DifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) -> eidos_core::CvBackendKind {
    let source_len = dst
        .len()
        .checked_mul(2)
        .expect("YUYV difference source length overflowed");
    let prev = &prev[..source_len];
    let current = &current[..source_len];
    if threshold == u8::MAX {
        dst.fill(0);
        return eidos_core::CvBackendKind::ScalarSpecialized;
    }
    let (arithmetic, lhs, rhs) = match mode {
        DifferenceMode::Absolute => (eidos_frame::GrayscaleArithmeticMode::AbsDiff, current, prev),
        DifferenceMode::CurrentBrighter => (
            eidos_frame::GrayscaleArithmeticMode::SaturatingSubtract,
            current,
            prev,
        ),
        DifferenceMode::CurrentDarker => (
            eidos_frame::GrayscaleArithmeticMode::SaturatingSubtract,
            prev,
            current,
        ),
    };
    eidos_frame::grayscale_arithmetic_strided_row(
        arithmetic,
        Some(threshold + 1),
        2,
        dst.len(),
        lhs,
        rhs,
        dst,
    );
    yuyv_arithmetic_backend()
}

/// The luma change a [`DifferenceMode`] thresholds.
pub(crate) fn mode_delta(mode: DifferenceMode, prev: u8, current: u8) -> u8 {
    match mode {
        DifferenceMode::Absolute => current.abs_diff(prev),
        DifferenceMode::CurrentBrighter => current.saturating_sub(prev),
        DifferenceMode::CurrentDarker => prev.saturating_sub(current),
    }
}

pub(crate) fn cleanup_motion_rows(
    config: MotionCleanupConfig,
    width: usize,
    height: usize,
    src: &[u8],
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<eidos_frame::row_execution::RowExecutionReport> {
    let min_neighbors = config.min_neighbors as u16;
    eidos_frame::row_execution::for_each_visible_row_mut(dst, 0, |y, row| {
        for (x, dst) in row.iter_mut().enumerate().take(width) {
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
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yuyv_difference_adapter_preserves_strict_thresholds_tails_and_chroma() {
        let widths = [0usize, 1, 3, 4, 7, 8, 9, 15, 16, 17];
        for threshold in [0u8, 1, 254, 255] {
            let greater = threshold.saturating_add(1);
            let pairs = [
                (0, threshold),
                (0, greater),
                (threshold, 0),
                (greater, 0),
                (0, 255),
                (255, 0),
                (127, 127),
                (17, 193),
            ];
            for width in widths {
                let mut prev = vec![0xA5; width * 2 + 7];
                let mut current = vec![0x5A; width * 2 + 9];
                for x in 0..width {
                    let (prev_luma, current_luma) = pairs[x % pairs.len()];
                    prev[x * 2] = prev_luma;
                    prev[x * 2 + 1] = (x as u8).wrapping_mul(37);
                    current[x * 2] = current_luma;
                    current[x * 2 + 1] = (x as u8).wrapping_mul(53).wrapping_add(11);
                }
                let prev_before = prev.clone();
                let current_before = current.clone();

                for mode in [
                    DifferenceMode::Absolute,
                    DifferenceMode::CurrentBrighter,
                    DifferenceMode::CurrentDarker,
                ] {
                    let mut dst = vec![0xC3; width + 5];
                    difference_yuyv_slices(mode, threshold, &prev, &current, &mut dst[..width]);

                    for x in 0..width {
                        let prev_luma = prev[x * 2];
                        let current_luma = current[x * 2];
                        let delta = match mode {
                            DifferenceMode::Absolute => current_luma.abs_diff(prev_luma),
                            DifferenceMode::CurrentBrighter => {
                                current_luma.saturating_sub(prev_luma)
                            }
                            DifferenceMode::CurrentDarker => prev_luma.saturating_sub(current_luma),
                        };
                        assert_eq!(
                            dst[x],
                            0u8.wrapping_sub((delta > threshold) as u8),
                            "width {width}, x {x}, threshold {threshold}, mode {mode:?}"
                        );
                    }
                    assert!(dst[width..].iter().all(|&value| value == 0xC3));
                }

                assert_eq!(prev, prev_before);
                assert_eq!(current, current_before);
            }
        }
    }
}
