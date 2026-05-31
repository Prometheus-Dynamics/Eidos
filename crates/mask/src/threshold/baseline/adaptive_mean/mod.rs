pub(crate) use super::*;
use crate::BitMaskImage;
use crate::ThresholdPolarity;
pub(crate) fn adaptive_mean_threshold_rows(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    luma_row_ring: &mut Vec<u8>,
    luma_row_tags: &mut Vec<usize>,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    adaptive_mean_threshold_rows_range(
        config,
        polarity,
        src,
        dst,
        scratch,
        luma_row_ring,
        luma_row_tags,
        diagnostics,
        0,
        usize::MAX,
    )
}

pub(crate) fn adaptive_mean_threshold_runs(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut RunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if config.radius != 3 {
        return Err(EidosError::IncompatibleFrames {
            reason: "adaptive mean run output currently requires radius 3",
        });
    }
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return adaptive_mean_radius3_strided_runs_u16::<1>(
            config,
            polarity,
            src,
            dst,
            scratch,
            diagnostics,
        );
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return adaptive_mean_radius3_strided_runs_u16::<2>(
            config,
            polarity,
            src,
            dst,
            scratch,
            diagnostics,
        );
    }
    Err(EidosError::IncompatibleFrames {
        reason: "adaptive mean run output currently requires native, NV12, or YUYV luma",
    })
}

pub(crate) fn adaptive_mean_threshold_runs_range(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut Vec<BinaryRun>,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if config.radius != 3 {
        return Err(EidosError::IncompatibleFrames {
            reason: "adaptive mean run output currently requires radius 3",
        });
    }
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return adaptive_mean_radius3_strided_runs_range_u16::<1>(
            config,
            polarity,
            src,
            row_start,
            row_end,
            dst,
            scratch,
            diagnostics,
        );
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return adaptive_mean_radius3_strided_runs_range_u16::<2>(
            config,
            polarity,
            src,
            row_start,
            row_end,
            dst,
            scratch,
            diagnostics,
        );
    }
    Err(EidosError::IncompatibleFrames {
        reason: "adaptive mean run output currently requires native, NV12, or YUYV luma",
    })
}

pub(crate) fn adaptive_mean_threshold_dark_bright_runs_range(
    dark_config: AdaptiveThresholdConfig,
    bright_offset: i16,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dark_dst: &mut Vec<BinaryRun>,
    bright_dst: &mut Vec<BinaryRun>,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if dark_config.radius != 3 {
        return Err(EidosError::IncompatibleFrames {
            reason: "adaptive mean dual run output currently requires radius 3",
        });
    }
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return adaptive_mean_radius3_strided_dark_bright_runs_range_u16::<1>(
            dark_config,
            bright_offset,
            src,
            row_start,
            row_end,
            dark_dst,
            bright_dst,
            scratch,
            diagnostics,
        );
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return adaptive_mean_radius3_strided_dark_bright_runs_range_u16::<2>(
            dark_config,
            bright_offset,
            src,
            row_start,
            row_end,
            dark_dst,
            bright_dst,
            scratch,
            diagnostics,
        );
    }
    Err(EidosError::IncompatibleFrames {
        reason: "adaptive mean dual run output currently requires native, NV12, or YUYV luma",
    })
}

pub(crate) fn adaptive_mean_threshold_compact_runs(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut CompactRunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return if config.radius == 3 {
            adaptive_mean_radius3_strided_compact_runs_u16::<1>(
                config,
                polarity,
                src,
                dst,
                scratch,
                diagnostics,
            )
        } else if config.radius == 5 {
            adaptive_mean_radius5_strided_compact_runs_range_u16::<1>(
                config,
                polarity,
                src,
                0,
                usize::MAX,
                dst,
                scratch,
                diagnostics,
            )
        } else {
            adaptive_mean_strided_compact_runs_range_u16::<1>(
                config,
                polarity,
                src,
                0,
                usize::MAX,
                dst,
                scratch,
                diagnostics,
            )
        };
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return if config.radius == 3 {
            adaptive_mean_radius3_strided_compact_runs_u16::<2>(
                config,
                polarity,
                src,
                dst,
                scratch,
                diagnostics,
            )
        } else if config.radius == 5 {
            adaptive_mean_radius5_strided_compact_runs_range_u16::<2>(
                config,
                polarity,
                src,
                0,
                usize::MAX,
                dst,
                scratch,
                diagnostics,
            )
        } else {
            adaptive_mean_strided_compact_runs_range_u16::<2>(
                config,
                polarity,
                src,
                0,
                usize::MAX,
                dst,
                scratch,
                diagnostics,
            )
        };
    }
    Err(EidosError::IncompatibleFrames {
        reason: "adaptive mean compact run output currently requires native, NV12, or YUYV luma",
    })
}

pub(crate) fn adaptive_mean_threshold_compact_runs_range(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut CompactRunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return if config.radius == 3 {
            adaptive_mean_radius3_strided_compact_runs_range_u16::<1>(
                config,
                polarity,
                src,
                row_start,
                row_end,
                dst,
                scratch,
                diagnostics,
            )
        } else if config.radius == 5 {
            adaptive_mean_radius5_strided_compact_runs_range_u16::<1>(
                config,
                polarity,
                src,
                row_start,
                row_end,
                dst,
                scratch,
                diagnostics,
            )
        } else {
            adaptive_mean_strided_compact_runs_range_u16::<1>(
                config,
                polarity,
                src,
                row_start,
                row_end,
                dst,
                scratch,
                diagnostics,
            )
        };
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return if config.radius == 3 {
            adaptive_mean_radius3_strided_compact_runs_range_u16::<2>(
                config,
                polarity,
                src,
                row_start,
                row_end,
                dst,
                scratch,
                diagnostics,
            )
        } else if config.radius == 5 {
            adaptive_mean_radius5_strided_compact_runs_range_u16::<2>(
                config,
                polarity,
                src,
                row_start,
                row_end,
                dst,
                scratch,
                diagnostics,
            )
        } else {
            adaptive_mean_strided_compact_runs_range_u16::<2>(
                config,
                polarity,
                src,
                row_start,
                row_end,
                dst,
                scratch,
                diagnostics,
            )
        };
    }
    Err(EidosError::IncompatibleFrames {
        reason: "adaptive mean compact run output currently requires native, NV12, or YUYV luma",
    })
}

pub(crate) fn adaptive_mean_threshold_compact_runs_mask_range(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut CompactRunImage,
    mask_rows: &mut [u8],
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return adaptive_mean_strided_compact_runs_mask_range_u16::<1>(
            config,
            polarity,
            src,
            row_start,
            row_end,
            dst,
            mask_rows,
            scratch,
            diagnostics,
        );
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return adaptive_mean_strided_compact_runs_mask_range_u16::<2>(
            config,
            polarity,
            src,
            row_start,
            row_end,
            dst,
            mask_rows,
            scratch,
            diagnostics,
        );
    }
    Err(EidosError::IncompatibleFrames {
        reason: "adaptive mean compact run mask sidecar output currently requires native, NV12, or YUYV luma",
    })
}

pub(crate) fn adaptive_mean_threshold_bitmask(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut BitMaskImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return adaptive_mean_strided_bitmask_u16::<1>(
            config,
            polarity,
            src,
            dst,
            scratch,
            diagnostics,
        );
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return adaptive_mean_strided_bitmask_u16::<2>(
            config,
            polarity,
            src,
            dst,
            scratch,
            diagnostics,
        );
    }
    Err(EidosError::IncompatibleFrames {
        reason: "adaptive mean bitmask output currently requires native, NV12, or YUYV luma",
    })
}

pub(crate) fn adaptive_mean_threshold_rows_range(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    luma_row_ring: &mut Vec<u8>,
    luma_row_tags: &mut Vec<usize>,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
    row_start: usize,
    row_end: usize,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height).max(row_start);
    let radius = config.radius;
    let full_range = row_start == 0 && row_end == height;
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        if radius == 3 {
            return adaptive_mean_radius3_strided_rows_u16::<1>(
                config,
                polarity,
                src,
                dst,
                scratch,
                diagnostics,
                row_start,
                row_end,
            );
        }
        if !full_range {
            return Err(EidosError::IncompatibleFrames {
                reason: "adaptive mean row ranges currently require radius 3 native or YUYV luma",
            });
        }
        if adaptive_mean_radius_fits_u16(radius) {
            return adaptive_mean_threshold_strided_rows_u16::<1>(
                config, polarity, src, dst, scratch,
            );
        }
        return adaptive_mean_threshold_strided_rows::<1>(config, polarity, src, dst, scratch);
    }
    if src.kind() == LumaSourceKind::Yuyv {
        if radius == 3 {
            return adaptive_mean_radius3_strided_rows_u16::<2>(
                config,
                polarity,
                src,
                dst,
                scratch,
                diagnostics,
                row_start,
                row_end,
            );
        }
        if !full_range {
            return Err(EidosError::IncompatibleFrames {
                reason: "adaptive mean row ranges currently require radius 3 native or YUYV luma",
            });
        }
        if adaptive_mean_radius_fits_u16(radius) {
            return adaptive_mean_threshold_strided_rows_u16::<2>(
                config, polarity, src, dst, scratch,
            );
        }
        return adaptive_mean_threshold_strided_rows::<2>(config, polarity, src, dst, scratch);
    }
    if let LumaSourceKind::PackedColor(channels) = src.kind() {
        if !full_range {
            return Err(EidosError::IncompatibleFrames {
                reason: "adaptive mean row ranges currently require radius 3 native or YUYV luma",
            });
        }
        return adaptive_mean_threshold_packed_rows(
            config,
            src,
            dst,
            scratch,
            channels,
            luma_row_ring,
            luma_row_tags,
            polarity,
        );
    }
    if !full_range {
        return Err(EidosError::IncompatibleFrames {
            reason: "adaptive mean row ranges currently require radius 3 native or YUYV luma",
        });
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
                *dst = threshold_polarity_value(255, polarity);
            } else {
                *dst = threshold_polarity_value(0, polarity);
            }
        }
    });
    result
}

pub(crate) fn adaptive_mean_radius3_strided_runs_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut RunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    const RADIUS: usize = 3;
    let height = src.len();
    let width = src.width();
    dst.reset_dimensions(width as u32, height as u32);
    dst.reserve_runs(width.saturating_mul(height).saturating_div(32));
    if height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
    let full_upper_table = rounded_threshold_upper_table(49, config.offset);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = std::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = RADIUS.min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in 0..height {
        dst.row_offsets[y] = dst.runs.len();
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = std::time::Instant::now();
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_row = src.row(summed_y_min)?;
            summed_y_max += 1;
            let new_row = src.row(summed_y_max)?;
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let src_row = src.row(summed_y_min)?;
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = src.row(summed_y_max)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        let src_row = src.row(y)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = std::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            adaptive_mean_radius3_threshold_luma_row_runs_u16::<STRIDE>(
                src_row.data(),
                column_sums,
                width,
                y as u32,
                vertical_count,
                config.offset,
                &full_upper_table,
                polarity,
                &mut dst.runs,
            );
        }
        #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
        {
            adaptive_mean_radius3_threshold_luma_row_runs_u16::<STRIDE>(
                src_row.data(),
                column_sums,
                width,
                y as u32,
                vertical_count,
                config.offset,
                &full_upper_table,
                polarity,
                &mut dst.runs,
            );
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    dst.row_offsets[height] = dst.runs.len();
    Ok(())
}

pub(crate) fn adaptive_mean_radius3_strided_runs_range_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut Vec<BinaryRun>,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    const RADIUS: usize = 3;
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    if row_start >= row_end || height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
    let full_upper_table = rounded_threshold_upper_table(49, config.offset);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = std::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(RADIUS);
    let mut summed_y_max = row_start
        .saturating_add(RADIUS)
        .min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in row_start..row_end {
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = std::time::Instant::now();
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_row = src.row(summed_y_min)?;
            summed_y_max += 1;
            let new_row = src.row(summed_y_max)?;
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let src_row = src.row(summed_y_min)?;
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = src.row(summed_y_max)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        let src_row = src.row(y)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = std::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        adaptive_mean_radius3_threshold_luma_row_runs_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            y as u32,
            vertical_count,
            config.offset,
            &full_upper_table,
            polarity,
            dst,
        );
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    Ok(())
}

pub(crate) fn adaptive_mean_radius3_strided_dark_bright_runs_range_u16<const STRIDE: usize>(
    dark_config: AdaptiveThresholdConfig,
    bright_offset: i16,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dark_dst: &mut Vec<BinaryRun>,
    bright_dst: &mut Vec<BinaryRun>,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    const RADIUS: usize = 3;
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    if row_start >= row_end || height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
    let dark_full_upper_table = rounded_threshold_upper_table(49, dark_config.offset);
    let bright_full_upper_table = rounded_threshold_upper_table(49, bright_offset);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = std::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(RADIUS);
    let mut summed_y_max = row_start
        .saturating_add(RADIUS)
        .min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in row_start..row_end {
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = std::time::Instant::now();
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_row = src.row(summed_y_min)?;
            summed_y_max += 1;
            let new_row = src.row(summed_y_max)?;
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let src_row = src.row(summed_y_min)?;
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = src.row(summed_y_max)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        let src_row = src.row(y)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = std::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        adaptive_mean_radius3_threshold_luma_row_dark_bright_runs_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            y as u32,
            vertical_count,
            dark_config.offset,
            bright_offset,
            &dark_full_upper_table,
            &bright_full_upper_table,
            dark_dst,
            bright_dst,
        );
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    Ok(())
}

pub(crate) fn adaptive_mean_radius3_strided_compact_runs_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut CompactRunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    const RADIUS: usize = 3;
    let height = src.len();
    let width = src.width();
    dst.reset_dimensions(width as u32, height as u32)?;
    dst.reserve_runs(width.saturating_mul(height).saturating_div(32));
    if height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
    let full_upper_table = rounded_threshold_upper_table(49, config.offset);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = std::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = RADIUS.min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in 0..height {
        dst.begin_row(y);
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = std::time::Instant::now();
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_row = src.row(summed_y_min)?;
            summed_y_max += 1;
            let new_row = src.row(summed_y_max)?;
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let src_row = src.row(summed_y_min)?;
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = src.row(summed_y_max)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        let src_row = src.row(y)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = std::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        adaptive_mean_radius3_threshold_luma_row_compact_runs_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            vertical_count,
            config.offset,
            &full_upper_table,
            polarity,
            dst,
        );
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    dst.finish_rows();
    Ok(())
}

pub(crate) fn adaptive_mean_radius3_strided_compact_runs_range_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut CompactRunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    const RADIUS: usize = 3;
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    let band_height = row_end.saturating_sub(row_start);
    dst.reset_dimensions(width as u32, band_height as u32)?;
    dst.reserve_runs(width.saturating_mul(band_height).saturating_div(32));
    if band_height == 0 || height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
    let full_upper_table = rounded_threshold_upper_table(49, config.offset);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = std::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(RADIUS);
    let mut summed_y_max = row_start
        .saturating_add(RADIUS)
        .min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in row_start..row_end {
        dst.begin_row(y - row_start);
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = std::time::Instant::now();
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_row = src.row(summed_y_min)?;
            summed_y_max += 1;
            let new_row = src.row(summed_y_max)?;
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let src_row = src.row(summed_y_min)?;
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = src.row(summed_y_max)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        let src_row = src.row(y)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = std::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        adaptive_mean_radius3_threshold_luma_row_compact_runs_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            vertical_count,
            config.offset,
            &full_upper_table,
            polarity,
            dst,
        );
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    dst.finish_rows();
    Ok(())
}

pub(crate) fn adaptive_mean_radius5_strided_compact_runs_range_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut CompactRunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if STRIDE == 1 {
        if let Some(data) = src.contiguous_data() {
            return adaptive_mean_radius5_contiguous_compact_runs_range_u16(
                config,
                polarity,
                data,
                src.width(),
                src.len(),
                row_start,
                row_end,
                dst,
                scratch,
                diagnostics,
            );
        }
    }
    const RADIUS: usize = 5;
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    let band_height = row_end.saturating_sub(row_start);
    dst.reset_dimensions(width as u32, band_height as u32)?;
    dst.reserve_runs(
        width
            .div_ceil(2)
            .saturating_mul(band_height)
            .saturating_add(1),
    );
    if band_height == 0 || height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-radius5-column-sums", width);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = std::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(RADIUS);
    let mut summed_y_max = row_start
        .saturating_add(RADIUS)
        .min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in row_start..row_end {
        dst.begin_row(y - row_start);
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = std::time::Instant::now();
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            if STRIDE == 1
                && summed_y_min.saturating_add(1) == y_min
                && summed_y_max.saturating_add(1) == y_max
            {
                let old_row = src.row(summed_y_min)?;
                let new_row = src.row(summed_y_max + 1)?;
                let src_row = src.row(y)?;
                summed_y_min += 1;
                summed_y_max += 1;
                let mut run_start = usize::MAX;
                super::neon::adaptive_mean_radius5_add_sub_threshold_row_compact_runs_shrn_u16(
                    src_row.data(),
                    new_row.data(),
                    old_row.data(),
                    STRIDE,
                    column_sums,
                    width,
                    config.offset,
                    polarity,
                    &mut run_start,
                    dst,
                );
                #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
                {
                    diagnostics.column_update_ns = diagnostics
                        .column_update_ns
                        .saturating_add(column_update_start.elapsed().as_nanos());
                    diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
                }
                continue;
            }
        }
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_row = src.row(summed_y_min)?;
            summed_y_max += 1;
            let new_row = src.row(summed_y_max)?;
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let src_row = src.row(summed_y_min)?;
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = src.row(summed_y_max)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        let src_row = src.row(y)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = std::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        adaptive_mean_radius5_threshold_luma_row_compact_runs_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            vertical_count,
            config.offset,
            polarity,
            dst,
        );
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    dst.finish_rows();
    Ok(())
}

#[allow(clippy::too_many_arguments)]
#[allow(unsafe_code)]
fn adaptive_mean_radius5_contiguous_compact_runs_range_u16(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src_data: &[u8],
    width: usize,
    height: usize,
    row_start: usize,
    row_end: usize,
    dst: &mut CompactRunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = &diagnostics;
    const RADIUS: usize = 5;
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    let band_height = row_end.saturating_sub(row_start);
    dst.reset_dimensions(width as u32, band_height as u32)?;
    dst.reserve_runs(
        width
            .div_ceil(2)
            .saturating_mul(band_height)
            .saturating_add(1),
    );
    if band_height == 0 || height == 0 {
        return Ok(());
    }

    let row = |y: usize| -> &[u8] {
        debug_assert!(y < height);
        let start = y * width;
        debug_assert!(start + width <= src_data.len());
        unsafe { src_data.get_unchecked(start..start + width) }
    };

    let column_sums = scratch.named_u16s("adaptive-radius5-column-sums", width);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = std::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(RADIUS);
    let mut summed_y_max = row_start
        .saturating_add(RADIUS)
        .min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        add_strided_row_u16::<1>(row(yy), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in row_start..row_end {
        dst.begin_row(y - row_start);
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = std::time::Instant::now();
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            if summed_y_min.saturating_add(1) == y_min && summed_y_max.saturating_add(1) == y_max {
                let old_row = row(summed_y_min);
                let new_row = row(summed_y_max + 1);
                let src_row = row(y);
                summed_y_min += 1;
                summed_y_max += 1;
                let mut run_start = usize::MAX;
                super::neon::adaptive_mean_radius5_add_sub_threshold_row_compact_runs_shrn_u16(
                    src_row,
                    new_row,
                    old_row,
                    1,
                    column_sums,
                    width,
                    config.offset,
                    polarity,
                    &mut run_start,
                    dst,
                );
                #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
                {
                    diagnostics.column_update_ns = diagnostics
                        .column_update_ns
                        .saturating_add(column_update_start.elapsed().as_nanos());
                    diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
                }
                continue;
            }
        }
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_row = row(summed_y_min);
            summed_y_max += 1;
            let new_row = row(summed_y_max);
            add_sub_strided_rows_u16::<1>(new_row, old_row, width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            subtract_strided_row_u16::<1>(row(summed_y_min), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            add_strided_row_u16::<1>(row(summed_y_max), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = std::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        adaptive_mean_radius5_threshold_luma_row_compact_runs_u16::<1>(
            row(y),
            column_sums,
            width,
            vertical_count,
            config.offset,
            polarity,
            dst,
        );
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    dst.finish_rows();
    Ok(())
}

pub(crate) fn adaptive_mean_strided_compact_runs_range_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut CompactRunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    let radius = config.radius;
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    let band_height = row_end.saturating_sub(row_start);
    dst.reset_dimensions(width as u32, band_height as u32)?;
    dst.reserve_runs(width.saturating_mul(band_height).saturating_div(32));
    if band_height == 0 || height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-generic-column-sums", width);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = std::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(radius);
    let mut summed_y_max = row_start
        .saturating_add(radius)
        .min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in row_start..row_end {
        dst.begin_row(y - row_start);
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = std::time::Instant::now();
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            if STRIDE == 1
                && (radius == 6 || radius == 7)
                && summed_y_min.saturating_add(1) == y_min
                && summed_y_max.saturating_add(1) == y_max
            {
                let old_row = src.row(summed_y_min)?;
                let new_row = src.row(summed_y_max + 1)?;
                let src_row = src.row(y)?;
                summed_y_min += 1;
                summed_y_max += 1;
                let mut run_start = usize::MAX;
                match radius {
                    6 => {
                        super::neon::adaptive_mean_box_add_sub_threshold_row_compact_runs_shrn_u16::<
                            6,
                        >(
                            src_row.data(),
                            new_row.data(),
                            old_row.data(),
                            STRIDE,
                            column_sums,
                            width,
                            config.offset,
                            polarity,
                            &mut run_start,
                            dst,
                        );
                    }
                    7 => {
                        super::neon::adaptive_mean_box_add_sub_threshold_row_compact_runs_shrn_u16::<
                            7,
                        >(
                            src_row.data(),
                            new_row.data(),
                            old_row.data(),
                            STRIDE,
                            column_sums,
                            width,
                            config.offset,
                            polarity,
                            &mut run_start,
                            dst,
                        );
                    }
                    _ => unreachable!("radius is checked above"),
                }
                #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
                {
                    diagnostics.column_update_ns = diagnostics
                        .column_update_ns
                        .saturating_add(column_update_start.elapsed().as_nanos());
                    diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
                }
                continue;
            }
        }
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_row = src.row(summed_y_min)?;
            summed_y_max += 1;
            let new_row = src.row(summed_y_max)?;
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let src_row = src.row(summed_y_min)?;
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = src.row(summed_y_max)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        let src_row = src.row(y)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = std::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        adaptive_mean_threshold_luma_row_compact_runs_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            radius,
            vertical_count,
            config.offset,
            polarity,
            dst,
        );
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    dst.finish_rows();
    Ok(())
}

pub(crate) fn adaptive_mean_strided_compact_runs_mask_range_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut CompactRunImage,
    mask_rows: &mut [u8],
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    let radius = config.radius;
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    let band_height = row_end.saturating_sub(row_start);
    if mask_rows.len() < width.saturating_mul(band_height) {
        return Err(EidosError::IncompatibleFrames {
            reason: "compact run mask sidecar is smaller than row band",
        });
    }
    dst.reset_dimensions(width as u32, band_height as u32)?;
    dst.reserve_runs(width.saturating_mul(band_height).saturating_div(32));
    if band_height == 0 || height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-generic-column-sums", width);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = std::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(radius);
    let mut summed_y_max = row_start
        .saturating_add(radius)
        .min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in row_start..row_end {
        let local_y = y - row_start;
        dst.begin_row(local_y);
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = std::time::Instant::now();
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_row = src.row(summed_y_min)?;
            summed_y_max += 1;
            let new_row = src.row(summed_y_max)?;
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let src_row = src.row(summed_y_min)?;
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = src.row(summed_y_max)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        let src_row = src.row(y)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = std::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        let mask_row = &mut mask_rows[local_y * width..local_y * width + width];
        adaptive_mean_threshold_luma_row_compact_runs_mask_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            radius,
            vertical_count,
            config.offset,
            polarity,
            dst,
            mask_row,
        );
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    dst.finish_rows();
    Ok(())
}

pub(crate) fn adaptive_mean_strided_bitmask_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut BitMaskImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    let radius = config.radius;
    let height = src.len();
    let width = src.width();
    dst.reset_dimensions_for_overwrite(width as u32, height as u32);
    if height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-bitmask-column-sums", width);
    let full_width = radius.saturating_mul(2).saturating_add(1);
    let full_count = (full_width as u32).saturating_mul(full_width as u32).max(1);
    let full_upper_table = rounded_threshold_upper_table(full_count, config.offset);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = std::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = radius.min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in 0..height {
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = std::time::Instant::now();
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_row = src.row(summed_y_min)?;
            summed_y_max += 1;
            let new_row = src.row(summed_y_max)?;
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let src_row = src.row(summed_y_min)?;
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = src.row(summed_y_max)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        let src_row = src.row(y)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = std::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        let row_words = dst.row_words_mut(y);
        adaptive_mean_threshold_luma_row_bitmask_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            radius,
            vertical_count,
            config.offset,
            &full_upper_table,
            polarity,
            row_words,
        );
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    Ok(())
}

pub(crate) fn adaptive_mean_threshold_bitmask_range(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut BitMaskImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return adaptive_mean_strided_bitmask_range_u16::<1>(
            config,
            polarity,
            src,
            row_start,
            row_end,
            dst,
            scratch,
            diagnostics,
        );
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return adaptive_mean_strided_bitmask_range_u16::<2>(
            config,
            polarity,
            src,
            row_start,
            row_end,
            dst,
            scratch,
            diagnostics,
        );
    }
    Err(EidosError::IncompatibleFrames {
        reason: "adaptive mean bitmask range output currently requires native, NV12, or YUYV luma",
    })
}

pub(crate) fn adaptive_mean_strided_bitmask_range_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut BitMaskImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    let radius = config.radius;
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    let band_height = row_end.saturating_sub(row_start);
    dst.reset_dimensions_for_overwrite(width as u32, band_height as u32);
    if band_height == 0 || height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-bitmask-column-sums", width);
    let full_width = radius.saturating_mul(2).saturating_add(1);
    let full_count = (full_width as u32).saturating_mul(full_width as u32).max(1);
    let full_upper_table = rounded_threshold_upper_table(full_count, config.offset);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = std::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(radius);
    let mut summed_y_max = row_start
        .saturating_add(radius)
        .min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in row_start..row_end {
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = std::time::Instant::now();
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_row = src.row(summed_y_min)?;
            summed_y_max += 1;
            let new_row = src.row(summed_y_max)?;
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let src_row = src.row(summed_y_min)?;
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = src.row(summed_y_max)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        let src_row = src.row(y)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = std::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        let row_words = dst.row_words_mut(y - row_start);
        adaptive_mean_threshold_luma_row_bitmask_u16::<STRIDE>(
            src_row.data(),
            column_sums,
            width,
            radius,
            vertical_count,
            config.offset,
            &full_upper_table,
            polarity,
            row_words,
        );
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    Ok(())
}

#[allow(dead_code)]
pub(crate) fn append_mask_row_runs(
    mask_row: &[u8],
    width: usize,
    y: u32,
    runs: &mut Vec<BinaryRun>,
) {
    const NO_RUN: usize = usize::MAX;
    const WORD_BYTES: usize = 8;
    const FULL_WORD: u64 = u64::MAX;

    let mut run_start = NO_RUN;
    let row = &mask_row[..width.min(mask_row.len())];
    let mut x = 0usize;
    let mut chunks = row.chunks_exact(WORD_BYTES);

    for chunk in &mut chunks {
        let word = u64::from_ne_bytes([
            chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7],
        ]);
        if word == 0 {
            if run_start != NO_RUN {
                runs.push(BinaryRun {
                    y,
                    start_x: run_start as u32,
                    end_x: x as u32,
                });
                run_start = NO_RUN;
            }
            x += WORD_BYTES;
            continue;
        }
        if word == FULL_WORD {
            if run_start == NO_RUN {
                run_start = x;
            }
            x += WORD_BYTES;
            continue;
        }
        for value in chunk {
            if *value != 0 {
                if run_start == NO_RUN {
                    run_start = x;
                }
            } else if run_start != NO_RUN {
                runs.push(BinaryRun {
                    y,
                    start_x: run_start as u32,
                    end_x: x as u32,
                });
                run_start = NO_RUN;
            }
            x += 1;
        }
    }

    for value in chunks.remainder() {
        if *value != 0 {
            if run_start == NO_RUN {
                run_start = x;
            }
        } else if run_start != NO_RUN {
            runs.push(BinaryRun {
                y,
                start_x: run_start as u32,
                end_x: x as u32,
            });
            run_start = NO_RUN;
        }
        x += 1;
    }
    if run_start != NO_RUN {
        runs.push(BinaryRun {
            y,
            start_x: run_start as u32,
            end_x: width as u32,
        });
    }
}

pub(crate) fn adaptive_mean_threshold_packed_rows(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    channels: PackedChannels,
    luma_row_ring: &mut Vec<u8>,
    luma_row_tags: &mut Vec<usize>,
    polarity: ThresholdPolarity,
) -> EidosResult<()> {
    if config.radius == 3 {
        return adaptive_mean_radius3_packed_rows_u16(
            config,
            src,
            dst,
            scratch,
            channels,
            luma_row_ring,
            luma_row_tags,
            polarity,
        );
    }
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
                polarity,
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
                    threshold_polarity_value(255, polarity)
                } else {
                    threshold_polarity_value(0, polarity)
                };
            }
        }
    });
    result
}

pub(crate) fn adaptive_mean_radius3_packed_rows_u16(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    channels: PackedChannels,
    luma_row_ring: &mut Vec<u8>,
    luma_row_tags: &mut Vec<usize>,
    polarity: ThresholdPolarity,
) -> EidosResult<()> {
    const RADIUS: usize = 3;
    const RING_ROWS: usize = RADIUS * 2 + 1;
    let height = src.len();
    let width = src.width();
    let bpp = channels.bytes_per_pixel();
    let offsets = packed_rgb_offsets(channels);
    luma_row_ring.resize(width.saturating_mul(RING_ROWS), 0);
    luma_row_tags.clear();
    luma_row_tags.resize(RING_ROWS, usize::MAX);
    let column_sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
    let full_upper_table = rounded_threshold_upper_table(49, config.offset);
    column_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = RADIUS.min(height.saturating_sub(1));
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
            add_luma_row_u16(src_row, column_sums);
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
            subtract_luma_row_u16(src_row, column_sums);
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
            add_luma_row_u16(src_row, column_sums);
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
        adaptive_mean_radius3_threshold_luma_row_u16(
            src_data,
            1,
            column_sums,
            dst_row.data(),
            width,
            vertical_count,
            config.offset,
            &full_upper_table,
            polarity,
        );
    });
    result
}

pub(crate) fn ensure_adaptive_mean_packed_luma_row<'a>(
    src: eidos_frame::LumaRows<'_>,
    width: usize,
    y: usize,
    _bpp: usize,
    _offsets: (usize, usize, usize),
    luma_row_ring: &'a mut [u8],
    luma_row_tags: &mut [usize],
) -> EidosResult<&'a [u8]> {
    let slot = y % luma_row_tags.len();
    let out = &mut luma_row_ring[slot * width..(slot + 1) * width];
    if luma_row_tags[slot] != y {
        let row = src.row(y)?;
        row.copy_luma_to(out)?;
        luma_row_tags[slot] = y;
    }
    Ok(out)
}

pub(crate) fn add_luma_row(data: &[u8], column_sums: &mut [u32]) {
    for (sum, value) in column_sums.iter_mut().zip(data.iter().copied()) {
        *sum = sum.saturating_add(u32::from(value));
    }
}

pub(crate) fn subtract_luma_row(data: &[u8], column_sums: &mut [u32]) {
    for (sum, value) in column_sums.iter_mut().zip(data.iter().copied()) {
        *sum = sum.saturating_sub(u32::from(value));
    }
}

pub(crate) fn add_luma_row_u16(data: &[u8], column_sums: &mut [u16]) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = super::neon::add_u8_to_u16_row(data, 1, column_sums);
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let start = super::x86::add_u8_to_u16_row(data, 1, column_sums);
    #[cfg(not(any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let start = 0;
    for (sum, value) in column_sums[start..]
        .iter_mut()
        .zip(data[start..].iter().copied())
    {
        *sum += u16::from(value);
    }
}

pub(crate) fn subtract_luma_row_u16(data: &[u8], column_sums: &mut [u16]) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = super::neon::subtract_u8_from_u16_row(data, 1, column_sums);
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let start = super::x86::subtract_u8_from_u16_row(data, 1, column_sums);
    #[cfg(not(any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let start = 0;
    for (sum, value) in column_sums[start..]
        .iter_mut()
        .zip(data[start..].iter().copied())
    {
        *sum -= u16::from(value);
    }
}

pub(crate) fn adaptive_mean_threshold_strided_rows<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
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
                polarity,
            );
        } else {
            adaptive_mean_threshold_luma_row(
                src_data,
                STRIDE,
                column_sums,
                dst_data,
                width,
                radius,
                vertical_count,
                config.offset,
                polarity,
            );
        }
    });
    result
}

pub(crate) fn adaptive_mean_radius3_strided_rows_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
    row_start: usize,
    row_end: usize,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    const RADIUS: usize = 3;
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height).max(row_start);
    if row_start == row_end {
        return Ok(());
    }
    let column_sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
    let full_upper_table = rounded_threshold_upper_table(49, config.offset);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = std::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = row_start.saturating_sub(RADIUS);
    let mut summed_y_max = row_start
        .saturating_add(RADIUS)
        .min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        if y < row_start || y >= row_end {
            return;
        }
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = std::time::Instant::now();
        while summed_y_min < y_min && summed_y_max < y_max {
            let Ok(old_row) = src.row(summed_y_min) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            summed_y_max += 1;
            let Ok(new_row) = src.row(summed_y_max) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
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
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive threshold source row is outside frame data",
            });
            return;
        };
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = std::time::Instant::now();
        adaptive_mean_radius3_threshold_luma_row_u16(
            src_row.data(),
            STRIDE,
            column_sums,
            dst_row.data(),
            width,
            vertical_count,
            config.offset,
            &full_upper_table,
            polarity,
        );
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    });
    result
}

pub(crate) fn adaptive_mean_threshold_strided_rows_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let radius = config.radius;
    let column_sums = scratch.named_u16s("adaptive-column-sums-u16", width);
    column_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = radius.min(height.saturating_sub(1));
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
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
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
        adaptive_mean_threshold_luma_row_u16(
            src_row.data(),
            STRIDE,
            column_sums,
            dst_row.data(),
            width,
            radius,
            vertical_count,
            config.offset,
            polarity,
        );
    });
    result
}

#[inline]
pub(crate) fn add_strided_row_u16<const STRIDE: usize>(
    data: &[u8],
    width: usize,
    column_sums: &mut [u16],
) {
    let len = width.min(column_sums.len());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = super::neon::add_u8_to_u16_row(data, STRIDE, &mut column_sums[..len]);
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let start = super::x86::add_u8_to_u16_row(data, STRIDE, &mut column_sums[..len]);
    #[cfg(not(any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let start = 0;
    for (x, sum) in column_sums[start..len].iter_mut().enumerate() {
        let x = start + x;
        *sum += u16::from(data[x * STRIDE]);
    }
}

#[inline]
pub(crate) fn add_sub_strided_rows_u16<const STRIDE: usize>(
    add_data: &[u8],
    sub_data: &[u8],
    width: usize,
    column_sums: &mut [u16],
) {
    let len = width.min(column_sums.len());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = super::neon::add_sub_u8_rows_to_u16_row(
        add_data,
        sub_data,
        STRIDE,
        &mut column_sums[..len],
    );
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let start =
        super::x86::add_sub_u8_rows_to_u16_row(add_data, sub_data, STRIDE, &mut column_sums[..len]);
    #[cfg(not(any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let start = 0;
    for (x, sum) in column_sums[start..len].iter_mut().enumerate() {
        let x = start + x;
        *sum += u16::from(add_data[x * STRIDE]);
        *sum -= u16::from(sub_data[x * STRIDE]);
    }
}

#[inline]
pub(crate) fn subtract_strided_row_u16<const STRIDE: usize>(
    data: &[u8],
    width: usize,
    column_sums: &mut [u16],
) {
    let len = width.min(column_sums.len());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = super::neon::subtract_u8_from_u16_row(data, STRIDE, &mut column_sums[..len]);
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let start = super::x86::subtract_u8_from_u16_row(data, STRIDE, &mut column_sums[..len]);
    #[cfg(not(any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let start = 0;
    for (x, sum) in column_sums[start..len].iter_mut().enumerate() {
        let x = start + x;
        *sum -= u16::from(data[x * STRIDE]);
    }
}

pub(crate) fn adaptive_mean_radius3_threshold_luma_row_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    vertical_count: u32,
    offset: i16,
    full_upper_table: &[u32; 256],
    polarity: ThresholdPolarity,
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
            polarity,
        );
    }
    if width > RADIUS * 2 {
        let mut window_sum = column_sums[..FULL_WIDTH as usize]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let count = FULL_WIDTH.saturating_mul(vertical_count).max(1);
        let row_upper_table;
        let upper_table = if count == 49 {
            full_upper_table
        } else {
            row_upper_table = rounded_threshold_upper_table(count, offset);
            &row_upper_table
        };
        let half_count = count / 2;
        let interior_end = width - RADIUS;
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let mut x = if (src_stride == 1 || src_stride == 2)
            && vertical_count == 7
            && matches!(offset, 2..=10)
        {
            super::neon::adaptive_mean_radius3_offset_threshold_row_u16(
                src_data,
                src_stride,
                column_sums,
                dst_data,
                width,
                offset,
                polarity,
            )
        } else {
            RADIUS
        };
        #[cfg(all(
            not(all(feature = "neon", target_arch = "aarch64")),
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        let mut x = if (src_stride == 1 || src_stride == 2)
            && vertical_count == 7
            && matches!(offset, 2..=10)
        {
            super::x86::adaptive_mean_radius3_offset_threshold_row_u16(
                src_data,
                src_stride,
                column_sums,
                dst_data,
                width,
                offset,
                polarity,
            )
        } else {
            RADIUS
        };
        #[cfg(not(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        )))]
        let mut x = RADIUS;
        if x > RADIUS && x < interior_end {
            window_sum = column_sums[x - RADIUS..=x + RADIUS]
                .iter()
                .copied()
                .map(u32::from)
                .sum::<u32>();
        }
        while x < interior_end {
            dst_data[x] = threshold_polarity_value(
                rounded_mean_threshold_value_with_table(
                    src_data[x * src_stride],
                    window_sum,
                    half_count,
                    &upper_table,
                ),
                polarity,
            );
            if x + 1 < interior_end {
                window_sum = window_sum
                    .saturating_sub(u32::from(column_sums[x - RADIUS]))
                    .saturating_add(u32::from(column_sums[x + RADIUS + 1]));
            }
            x += 1;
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
            polarity,
        );
    }
}

pub(crate) fn adaptive_mean_radius3_threshold_luma_row_runs_u16<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    y: u32,
    vertical_count: u32,
    offset: i16,
    full_upper_table: &[u32; 256],
    polarity: ThresholdPolarity,
    runs: &mut Vec<BinaryRun>,
) {
    const RADIUS: usize = 3;
    const FULL_WIDTH: u32 = 7;
    const NO_RUN: usize = usize::MAX;
    let invert = polarity == ThresholdPolarity::BinaryInv;
    let mut run_start = NO_RUN;

    let left_end = width.min(RADIUS);
    for x in 0..left_end {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        let foreground = (thresholded != 0) ^ invert;
        if foreground {
            if run_start == NO_RUN {
                run_start = x;
            }
        } else if run_start != NO_RUN {
            runs.push(BinaryRun {
                y,
                start_x: run_start as u32,
                end_x: x as u32,
            });
            run_start = NO_RUN;
        }
    }
    if width > RADIUS * 2 {
        let mut window_sum = column_sums[..FULL_WIDTH as usize]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let count = FULL_WIDTH.saturating_mul(vertical_count).max(1);
        let row_upper_table;
        let upper_table = if count == 49 {
            full_upper_table
        } else {
            row_upper_table = rounded_threshold_upper_table(count, offset);
            &row_upper_table
        };
        let half_count = count / 2;
        let interior_end = width - RADIUS;
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let mut x =
            if (STRIDE == 1 || STRIDE == 2) && vertical_count == 7 && matches!(offset, 2..=10) {
                super::neon::adaptive_mean_radius3_offset_threshold_row_runs_shrn_u16(
                    src_data,
                    STRIDE,
                    column_sums,
                    width,
                    y,
                    offset,
                    polarity,
                    &mut run_start,
                    runs,
                )
            } else {
                RADIUS
            };
        #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
        let mut x = RADIUS;
        if x > RADIUS && x < interior_end {
            window_sum = column_sums[x - RADIUS..=x + RADIUS]
                .iter()
                .copied()
                .map(u32::from)
                .sum::<u32>();
        }
        while x < interior_end {
            let thresholded = rounded_mean_threshold_value_with_table(
                src_data[x * STRIDE],
                window_sum,
                half_count,
                upper_table,
            );
            let foreground = (thresholded != 0) ^ invert;
            if foreground {
                if run_start == NO_RUN {
                    run_start = x;
                }
            } else if run_start != NO_RUN {
                runs.push(BinaryRun {
                    y,
                    start_x: run_start as u32,
                    end_x: x as u32,
                });
                run_start = NO_RUN;
            }
            if x + 1 < interior_end {
                window_sum = window_sum
                    .saturating_sub(u32::from(column_sums[x - RADIUS]))
                    .saturating_add(u32::from(column_sums[x + RADIUS + 1]));
            }
            x += 1;
        }
    }
    let right_start = if width > RADIUS * 2 {
        width - RADIUS
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        let foreground = (thresholded != 0) ^ invert;
        if foreground {
            if run_start == NO_RUN {
                run_start = x;
            }
        } else if run_start != NO_RUN {
            runs.push(BinaryRun {
                y,
                start_x: run_start as u32,
                end_x: x as u32,
            });
            run_start = NO_RUN;
        }
    }
    if run_start != NO_RUN {
        runs.push(BinaryRun {
            y,
            start_x: run_start as u32,
            end_x: width as u32,
        });
    }
}

pub(crate) fn adaptive_mean_radius3_threshold_luma_row_dark_bright_runs_u16<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    y: u32,
    vertical_count: u32,
    dark_offset: i16,
    bright_offset: i16,
    dark_full_upper_table: &[u32; 256],
    bright_full_upper_table: &[u32; 256],
    dark_runs: &mut Vec<BinaryRun>,
    bright_runs: &mut Vec<BinaryRun>,
) {
    const RADIUS: usize = 3;
    const FULL_WIDTH: u32 = 7;
    const NO_RUN: usize = usize::MAX;
    let mut dark_run_start = NO_RUN;
    let mut bright_run_start = NO_RUN;

    macro_rules! push_dark {
        ($end_x:expr) => {
            if dark_run_start != NO_RUN {
                dark_runs.push(BinaryRun {
                    y,
                    start_x: dark_run_start as u32,
                    end_x: $end_x as u32,
                });
                dark_run_start = NO_RUN;
            }
        };
    }
    macro_rules! push_bright {
        ($end_x:expr) => {
            if bright_run_start != NO_RUN {
                bright_runs.push(BinaryRun {
                    y,
                    start_x: bright_run_start as u32,
                    end_x: $end_x as u32,
                });
                bright_run_start = NO_RUN;
            }
        };
    }

    let left_end = width.min(RADIUS);
    for x in 0..left_end {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
        let count = horizontal_count.saturating_mul(vertical_count).max(1);
        let pixel = src_data[x * STRIDE];
        let dark_thresholded = rounded_mean_threshold_value(pixel, window_sum, count, dark_offset);
        let bright_thresholded =
            rounded_mean_threshold_value(pixel, window_sum, count, bright_offset);
        if dark_thresholded == 0 {
            if dark_run_start == NO_RUN {
                dark_run_start = x;
            }
        } else {
            push_dark!(x);
        }
        if bright_thresholded != 0 {
            if bright_run_start == NO_RUN {
                bright_run_start = x;
            }
        } else {
            push_bright!(x);
        }
    }
    if width > RADIUS * 2 {
        let mut window_sum = column_sums[..FULL_WIDTH as usize]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let count = FULL_WIDTH.saturating_mul(vertical_count).max(1);
        let dark_row_upper_table;
        let dark_upper_table = if count == 49 {
            dark_full_upper_table
        } else {
            dark_row_upper_table = rounded_threshold_upper_table(count, dark_offset);
            &dark_row_upper_table
        };
        let bright_row_upper_table;
        let bright_upper_table = if count == 49 {
            bright_full_upper_table
        } else {
            bright_row_upper_table = rounded_threshold_upper_table(count, bright_offset);
            &bright_row_upper_table
        };
        let half_count = count / 2;
        let interior_end = width - RADIUS;
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let mut x = if (STRIDE == 1 || STRIDE == 2) && vertical_count == 7 {
            super::neon::adaptive_mean_radius3_dark_bright_threshold_row_runs_shrn_u16(
                src_data,
                STRIDE,
                column_sums,
                width,
                y,
                dark_offset,
                bright_offset,
                &mut dark_run_start,
                &mut bright_run_start,
                dark_runs,
                bright_runs,
            )
        } else {
            RADIUS
        };
        #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
        let mut x = RADIUS;
        if x > RADIUS && x < interior_end {
            window_sum = column_sums[x - RADIUS..=x + RADIUS]
                .iter()
                .copied()
                .map(u32::from)
                .sum::<u32>();
        }
        while x < interior_end {
            let pixel = src_data[x * STRIDE];
            let dark_thresholded = rounded_mean_threshold_value_with_table(
                pixel,
                window_sum,
                half_count,
                dark_upper_table,
            );
            let bright_thresholded = rounded_mean_threshold_value_with_table(
                pixel,
                window_sum,
                half_count,
                bright_upper_table,
            );
            if dark_thresholded == 0 {
                if dark_run_start == NO_RUN {
                    dark_run_start = x;
                }
            } else {
                push_dark!(x);
            }
            if bright_thresholded != 0 {
                if bright_run_start == NO_RUN {
                    bright_run_start = x;
                }
            } else {
                push_bright!(x);
            }
            if x + 1 < interior_end {
                window_sum = window_sum
                    .saturating_sub(u32::from(column_sums[x - RADIUS]))
                    .saturating_add(u32::from(column_sums[x + RADIUS + 1]));
            }
            x += 1;
        }
    }
    let right_start = if width > RADIUS * 2 {
        width - RADIUS
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
        let count = horizontal_count.saturating_mul(vertical_count).max(1);
        let pixel = src_data[x * STRIDE];
        let dark_thresholded = rounded_mean_threshold_value(pixel, window_sum, count, dark_offset);
        let bright_thresholded =
            rounded_mean_threshold_value(pixel, window_sum, count, bright_offset);
        if dark_thresholded == 0 {
            if dark_run_start == NO_RUN {
                dark_run_start = x;
            }
        } else {
            push_dark!(x);
        }
        if bright_thresholded != 0 {
            if bright_run_start == NO_RUN {
                bright_run_start = x;
            }
        } else {
            push_bright!(x);
        }
    }
    if dark_run_start != NO_RUN {
        dark_runs.push(BinaryRun {
            y,
            start_x: dark_run_start as u32,
            end_x: width as u32,
        });
    }
    if bright_run_start != NO_RUN {
        bright_runs.push(BinaryRun {
            y,
            start_x: bright_run_start as u32,
            end_x: width as u32,
        });
    }
}

pub(crate) fn adaptive_mean_radius3_threshold_luma_row_compact_runs_u16<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    vertical_count: u32,
    offset: i16,
    full_upper_table: &[u32; 256],
    polarity: ThresholdPolarity,
    runs: &mut CompactRunImage,
) {
    const RADIUS: usize = 3;
    const FULL_WIDTH: u32 = 7;
    const NO_RUN: usize = usize::MAX;
    let invert = polarity == ThresholdPolarity::BinaryInv;
    let mut run_start = NO_RUN;

    let left_end = width.min(RADIUS);
    for x in 0..left_end {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        let foreground = (thresholded != 0) ^ invert;
        if foreground {
            if run_start == NO_RUN {
                run_start = x;
            }
        } else if run_start != NO_RUN {
            runs.push_run_reserved(RowRun {
                start_x: run_start as u16,
                end_x: x as u16,
            });
            run_start = NO_RUN;
        }
    }
    if width > RADIUS * 2 {
        let mut window_sum = column_sums[..FULL_WIDTH as usize]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let count = FULL_WIDTH.saturating_mul(vertical_count).max(1);
        let row_upper_table;
        let upper_table = if count == 49 {
            full_upper_table
        } else {
            row_upper_table = rounded_threshold_upper_table(count, offset);
            &row_upper_table
        };
        let half_count = count / 2;
        let interior_end = width - RADIUS;
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let mut x =
            if (STRIDE == 1 || STRIDE == 2) && vertical_count == 7 && matches!(offset, 2..=10) {
                super::neon::adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_u16(
                    src_data,
                    STRIDE,
                    column_sums,
                    width,
                    offset,
                    polarity,
                    &mut run_start,
                    runs,
                )
            } else {
                RADIUS
            };
        #[cfg(all(
            not(all(feature = "neon", target_arch = "aarch64")),
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        let mut x = if STRIDE == 1 && vertical_count == 7 && matches!(offset, 2..=10) {
            super::x86::adaptive_mean_radius3_offset_threshold_row_compact_runs_u16(
                src_data,
                STRIDE,
                column_sums,
                width,
                offset,
                polarity,
                &mut run_start,
                runs,
            )
        } else {
            RADIUS
        };
        #[cfg(not(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        )))]
        let mut x = RADIUS;
        if x > RADIUS && x < interior_end {
            window_sum = column_sums[x - RADIUS..=x + RADIUS]
                .iter()
                .copied()
                .map(u32::from)
                .sum::<u32>();
        }
        while x < interior_end {
            let thresholded = rounded_mean_threshold_value_with_table(
                src_data[x * STRIDE],
                window_sum,
                half_count,
                upper_table,
            );
            let foreground = (thresholded != 0) ^ invert;
            if foreground {
                if run_start == NO_RUN {
                    run_start = x;
                }
            } else if run_start != NO_RUN {
                runs.push_run_reserved(RowRun {
                    start_x: run_start as u16,
                    end_x: x as u16,
                });
                run_start = NO_RUN;
            }
            if x + 1 < interior_end {
                window_sum = window_sum
                    .saturating_sub(u32::from(column_sums[x - RADIUS]))
                    .saturating_add(u32::from(column_sums[x + RADIUS + 1]));
            }
            x += 1;
        }
    }
    let right_start = if width > RADIUS * 2 {
        width - RADIUS
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) = radius3_box_edge_window_u16(column_sums, width, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        let foreground = (thresholded != 0) ^ invert;
        if foreground {
            if run_start == NO_RUN {
                run_start = x;
            }
        } else if run_start != NO_RUN {
            runs.push_run_reserved(RowRun {
                start_x: run_start as u16,
                end_x: x as u16,
            });
            run_start = NO_RUN;
        }
    }
    if run_start != NO_RUN {
        runs.push_run_reserved(RowRun {
            start_x: run_start as u16,
            end_x: width as u16,
        });
    }
}

pub(crate) fn adaptive_mean_radius5_threshold_luma_row_compact_runs_u16<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    vertical_count: u32,
    offset: i16,
    polarity: ThresholdPolarity,
    runs: &mut CompactRunImage,
) {
    const RADIUS: usize = 5;
    const FULL_WIDTH: u32 = 11;
    const NO_RUN: usize = usize::MAX;
    let invert = polarity == ThresholdPolarity::BinaryInv;
    let mut run_start = NO_RUN;

    let left_end = width.min(RADIUS);
    for x in 0..left_end {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, RADIUS, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        let foreground = (thresholded != 0) ^ invert;
        if foreground {
            if run_start == NO_RUN {
                run_start = x;
            }
        } else if run_start != NO_RUN {
            runs.push_run_reserved(RowRun {
                start_x: run_start as u16,
                end_x: x as u16,
            });
            run_start = NO_RUN;
        }
    }

    if width > RADIUS * 2 {
        let mut window_sum = column_sums[..FULL_WIDTH as usize]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let count = FULL_WIDTH.saturating_mul(vertical_count).max(1);
        let half_count = count / 2;
        let interior_end = width - RADIUS;
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let mut x = if STRIDE == 1 || STRIDE == 2 {
            super::neon::adaptive_mean_box_offset_threshold_row_compact_runs_shrn_u16::<5>(
                src_data,
                STRIDE,
                column_sums,
                width,
                offset,
                polarity,
                &mut run_start,
                runs,
            )
        } else {
            RADIUS
        };
        #[cfg(all(
            not(all(feature = "neon", target_arch = "aarch64")),
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        let mut x = if STRIDE == 1 {
            super::x86::adaptive_mean_box_offset_threshold_row_compact_runs_u16::<5>(
                src_data,
                STRIDE,
                column_sums,
                width,
                offset,
                polarity,
                &mut run_start,
                runs,
            )
        } else {
            RADIUS
        };
        #[cfg(not(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        )))]
        let mut x = RADIUS;
        if x > RADIUS && x < interior_end {
            window_sum = column_sums[x - RADIUS..=x + RADIUS]
                .iter()
                .copied()
                .map(u32::from)
                .sum::<u32>();
        }
        if x < interior_end {
            let upper_table = rounded_threshold_upper_table(count, offset);
            while x < interior_end {
                let thresholded = rounded_mean_threshold_value_with_table(
                    src_data[x * STRIDE],
                    window_sum,
                    half_count,
                    &upper_table,
                );
                let foreground = (thresholded != 0) ^ invert;
                if foreground {
                    if run_start == NO_RUN {
                        run_start = x;
                    }
                } else if run_start != NO_RUN {
                    runs.push_run_reserved(RowRun {
                        start_x: run_start as u16,
                        end_x: x as u16,
                    });
                    run_start = NO_RUN;
                }
                if x + 1 < interior_end {
                    window_sum = window_sum
                        .saturating_sub(u32::from(column_sums[x - RADIUS]))
                        .saturating_add(u32::from(column_sums[x + RADIUS + 1]));
                }
                x += 1;
            }
        }
    }

    let right_start = if width > RADIUS * 2 {
        width - RADIUS
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, RADIUS, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        let foreground = (thresholded != 0) ^ invert;
        if foreground {
            if run_start == NO_RUN {
                run_start = x;
            }
        } else if run_start != NO_RUN {
            runs.push_run_reserved(RowRun {
                start_x: run_start as u16,
                end_x: x as u16,
            });
            run_start = NO_RUN;
        }
    }
    if run_start != NO_RUN {
        runs.push_run_reserved(RowRun {
            start_x: run_start as u16,
            end_x: width as u16,
        });
    }
}

pub(crate) fn adaptive_mean_threshold_luma_row_compact_runs_u16<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    radius: usize,
    vertical_count: u32,
    offset: i16,
    polarity: ThresholdPolarity,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    let invert = polarity == ThresholdPolarity::BinaryInv;
    let mut run_start = NO_RUN;

    let left_end = width.min(radius);
    for x in 0..left_end {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, radius, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        let foreground = (thresholded != 0) ^ invert;
        if foreground {
            if run_start == NO_RUN {
                run_start = x;
            }
        } else if run_start != NO_RUN {
            runs.push_run_reserved(RowRun {
                start_x: run_start as u16,
                end_x: x as u16,
            });
            run_start = NO_RUN;
        }
    }

    if width > radius.saturating_mul(2) {
        let full_width = radius.saturating_mul(2).saturating_add(1);
        let count = (full_width as u32).saturating_mul(vertical_count).max(1);
        let half_count = count / 2;
        let interior_end = width - radius;
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let mut x = if STRIDE == 1 || STRIDE == 2 {
            match radius {
                5 => {
                    super::neon::adaptive_mean_box_offset_threshold_row_compact_runs_shrn_u16::<5>(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        &mut run_start,
                        runs,
                    )
                }
                6 => {
                    super::neon::adaptive_mean_box_offset_threshold_row_compact_runs_shrn_u16::<6>(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        &mut run_start,
                        runs,
                    )
                }
                7 => {
                    super::neon::adaptive_mean_box_offset_threshold_row_compact_runs_shrn_u16::<7>(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        &mut run_start,
                        runs,
                    )
                }
                8..=31 => match radius {
                    8 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            8,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    9 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            9,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    10 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            10,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    11 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            11,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    12 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            12,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    13 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            13,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    14 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            14,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    15 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            15,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    16 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            16,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    17 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            17,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    18 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            18,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    19 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            19,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    20 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            20,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    21 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            21,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    22 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            22,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    23 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            23,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    24 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            24,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    25 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            25,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    26 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            26,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    27 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            27,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    28 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            28,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    29 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            29,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    30 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            30,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    31 => {
                        super::neon::adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<
                            31,
                        >(
                            src_data,
                            STRIDE,
                            column_sums,
                            width,
                            offset,
                            polarity,
                            &mut run_start,
                            runs,
                            vertical_count,
                        )
                    }
                    _ => radius,
                },
                _ => radius,
            }
        } else {
            radius
        };
        #[cfg(all(
            not(all(feature = "neon", target_arch = "aarch64")),
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        let mut x = if STRIDE == 1 {
            match radius {
                5 => super::x86::adaptive_mean_box_offset_threshold_row_compact_runs_u16::<5>(
                    src_data,
                    STRIDE,
                    column_sums,
                    width,
                    offset,
                    polarity,
                    &mut run_start,
                    runs,
                ),
                6 => super::x86::adaptive_mean_box_offset_threshold_row_compact_runs_u16::<6>(
                    src_data,
                    STRIDE,
                    column_sums,
                    width,
                    offset,
                    polarity,
                    &mut run_start,
                    runs,
                ),
                7 => super::x86::adaptive_mean_box_offset_threshold_row_compact_runs_u16::<7>(
                    src_data,
                    STRIDE,
                    column_sums,
                    width,
                    offset,
                    polarity,
                    &mut run_start,
                    runs,
                ),
                _ => radius,
            }
        } else {
            radius
        };
        #[cfg(not(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        )))]
        let mut x = radius;
        if x < interior_end {
            let mut window_sum = column_sums[x - radius..=x + radius]
                .iter()
                .copied()
                .map(u32::from)
                .sum::<u32>();
            if interior_end.saturating_sub(x) <= 16 {
                while x < interior_end {
                    let thresholded = rounded_mean_threshold_value(
                        src_data[x * STRIDE],
                        window_sum,
                        count,
                        offset,
                    );
                    let foreground = (thresholded != 0) ^ invert;
                    if foreground {
                        if run_start == NO_RUN {
                            run_start = x;
                        }
                    } else if run_start != NO_RUN {
                        runs.push_run_reserved(RowRun {
                            start_x: run_start as u16,
                            end_x: x as u16,
                        });
                        run_start = NO_RUN;
                    }
                    if x + 1 < interior_end {
                        window_sum = window_sum
                            .saturating_sub(u32::from(column_sums[x - radius]))
                            .saturating_add(u32::from(column_sums[x + radius + 1]));
                    }
                    x += 1;
                }
            } else {
                let upper_table = rounded_threshold_upper_table(count, offset);
                while x < interior_end {
                    let thresholded = rounded_mean_threshold_value_with_table(
                        src_data[x * STRIDE],
                        window_sum,
                        half_count,
                        &upper_table,
                    );
                    let foreground = (thresholded != 0) ^ invert;
                    if foreground {
                        if run_start == NO_RUN {
                            run_start = x;
                        }
                    } else if run_start != NO_RUN {
                        runs.push_run_reserved(RowRun {
                            start_x: run_start as u16,
                            end_x: x as u16,
                        });
                        run_start = NO_RUN;
                    }
                    if x + 1 < interior_end {
                        window_sum = window_sum
                            .saturating_sub(u32::from(column_sums[x - radius]))
                            .saturating_add(u32::from(column_sums[x + radius + 1]));
                    }
                    x += 1;
                }
            }
        }
    }

    let right_start = if width > radius.saturating_mul(2) {
        width - radius
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, radius, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        let foreground = (thresholded != 0) ^ invert;
        if foreground {
            if run_start == NO_RUN {
                run_start = x;
            }
        } else if run_start != NO_RUN {
            runs.push_run_reserved(RowRun {
                start_x: run_start as u16,
                end_x: x as u16,
            });
            run_start = NO_RUN;
        }
    }
    if run_start != NO_RUN {
        runs.push_run_reserved(RowRun {
            start_x: run_start as u16,
            end_x: width as u16,
        });
    }
}

pub(crate) fn adaptive_mean_threshold_luma_row_compact_runs_mask_u16<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    radius: usize,
    vertical_count: u32,
    offset: i16,
    polarity: ThresholdPolarity,
    runs: &mut CompactRunImage,
    mask_row: &mut [u8],
) {
    const NO_RUN: usize = usize::MAX;
    let width = width.min(mask_row.len());
    let invert = polarity == ThresholdPolarity::BinaryInv;
    let mut run_start = NO_RUN;

    let left_end = width.min(radius);
    for x in 0..left_end {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, radius, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        let foreground = (thresholded != 0) ^ invert;
        if foreground {
            mask_row[x] = 255;
            if run_start == NO_RUN {
                run_start = x;
            }
        } else {
            mask_row[x] = 0;
            if run_start != NO_RUN {
                runs.push_run_reserved(RowRun {
                    start_x: run_start as u16,
                    end_x: x as u16,
                });
                run_start = NO_RUN;
            }
        }
    }

    if width > radius.saturating_mul(2) {
        let full_width = radius.saturating_mul(2).saturating_add(1);
        let count = (full_width as u32).saturating_mul(vertical_count).max(1);
        let half_count = count / 2;
        let interior_end = width - radius;
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let mut x = if STRIDE == 1 || STRIDE == 2 {
            match radius {
                5 => {
                    super::neon::adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_u16::<
                        5,
                    >(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        &mut run_start,
                        runs,
                        mask_row,
                    )
                }
                6 => {
                    super::neon::adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_u16::<
                        6,
                    >(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        &mut run_start,
                        runs,
                        mask_row,
                    )
                }
                7 => {
                    super::neon::adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_u16::<
                        7,
                    >(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        &mut run_start,
                        runs,
                        mask_row,
                    )
                }
                _ => radius,
            }
        } else {
            radius
        };
        #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
        let mut x = radius;
        if x < interior_end {
            let mut window_sum = column_sums[x - radius..=x + radius]
                .iter()
                .copied()
                .map(u32::from)
                .sum::<u32>();
            if interior_end.saturating_sub(x) <= 16 {
                while x < interior_end {
                    let thresholded = rounded_mean_threshold_value(
                        src_data[x * STRIDE],
                        window_sum,
                        count,
                        offset,
                    );
                    let foreground = (thresholded != 0) ^ invert;
                    if foreground {
                        mask_row[x] = 255;
                        if run_start == NO_RUN {
                            run_start = x;
                        }
                    } else {
                        mask_row[x] = 0;
                        if run_start != NO_RUN {
                            runs.push_run_reserved(RowRun {
                                start_x: run_start as u16,
                                end_x: x as u16,
                            });
                            run_start = NO_RUN;
                        }
                    }
                    if x + 1 < interior_end {
                        window_sum = window_sum
                            .saturating_sub(u32::from(column_sums[x - radius]))
                            .saturating_add(u32::from(column_sums[x + radius + 1]));
                    }
                    x += 1;
                }
            } else {
                let upper_table = rounded_threshold_upper_table(count, offset);
                while x < interior_end {
                    let thresholded = rounded_mean_threshold_value_with_table(
                        src_data[x * STRIDE],
                        window_sum,
                        half_count,
                        &upper_table,
                    );
                    let foreground = (thresholded != 0) ^ invert;
                    if foreground {
                        mask_row[x] = 255;
                        if run_start == NO_RUN {
                            run_start = x;
                        }
                    } else {
                        mask_row[x] = 0;
                        if run_start != NO_RUN {
                            runs.push_run_reserved(RowRun {
                                start_x: run_start as u16,
                                end_x: x as u16,
                            });
                            run_start = NO_RUN;
                        }
                    }
                    if x + 1 < interior_end {
                        window_sum = window_sum
                            .saturating_sub(u32::from(column_sums[x - radius]))
                            .saturating_add(u32::from(column_sums[x + radius + 1]));
                    }
                    x += 1;
                }
            }
        }
    }

    let right_start = if width > radius.saturating_mul(2) {
        width - radius
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, radius, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        let foreground = (thresholded != 0) ^ invert;
        if foreground {
            mask_row[x] = 255;
            if run_start == NO_RUN {
                run_start = x;
            }
        } else {
            mask_row[x] = 0;
            if run_start != NO_RUN {
                runs.push_run_reserved(RowRun {
                    start_x: run_start as u16,
                    end_x: x as u16,
                });
                run_start = NO_RUN;
            }
        }
    }
    if run_start != NO_RUN {
        runs.push_run_reserved(RowRun {
            start_x: run_start as u16,
            end_x: width as u16,
        });
    }
}

pub(crate) fn adaptive_mean_threshold_luma_row_bitmask_u16<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    radius: usize,
    vertical_count: u32,
    offset: i16,
    full_upper_table: &[u32; 256],
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) {
    row_words.fill(0);
    let invert = polarity == ThresholdPolarity::BinaryInv;
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let neon_offset_fits = {
        let adjusted = i32::from(offset).saturating_add(1);
        adjusted >= 0
            && (adjusted as u32)
                .saturating_mul((radius.saturating_mul(2).saturating_add(1) as u32).pow(2))
                <= u32::from(u16::MAX)
    };

    let left_end = width.min(radius);
    for x in 0..left_end {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, radius, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        if (thresholded != 0) ^ invert {
            set_threshold_bit(row_words, x);
        }
    }
    if width > radius.saturating_mul(2) {
        let full_width = radius.saturating_mul(2).saturating_add(1);
        let mut window_sum = column_sums[..full_width]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let count = (full_width as u32).saturating_mul(vertical_count).max(1);
        let row_upper_table;
        let full_count = (full_width as u32).saturating_mul(full_width as u32);
        let upper_table = if count == full_count {
            full_upper_table
        } else {
            row_upper_table = rounded_threshold_upper_table(count, offset);
            &row_upper_table
        };
        let half_count = count / 2;
        let interior_end = width - radius;
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let mut x = if STRIDE == 1 || STRIDE == 2 {
            match radius {
                3 if vertical_count == 7 && neon_offset_fits => {
                    super::neon::adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_u16(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        row_words,
                    )
                }
                5 if vertical_count == 11 && neon_offset_fits => {
                    super::neon::adaptive_mean_box_offset_threshold_row_bitmask_shrn_u16::<5>(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        row_words,
                    )
                }
                6 if vertical_count == 13 && neon_offset_fits => {
                    super::neon::adaptive_mean_box_offset_threshold_row_bitmask_shrn_u16::<6>(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        row_words,
                    )
                }
                7 if vertical_count == 15 && neon_offset_fits => {
                    super::neon::adaptive_mean_box_offset_threshold_row_bitmask_shrn_u16::<7>(
                        src_data,
                        STRIDE,
                        column_sums,
                        width,
                        offset,
                        polarity,
                        row_words,
                    )
                }
                _ => radius,
            }
        } else {
            radius
        };
        #[cfg(all(
            not(all(feature = "neon", target_arch = "aarch64")),
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        let mut x = if STRIDE == 1 && radius == 3 && vertical_count == 7 && matches!(offset, 2..=10)
        {
            super::x86::adaptive_mean_radius3_offset_threshold_row_bitmask_u16(
                src_data,
                STRIDE,
                column_sums,
                width,
                offset,
                polarity,
                row_words,
            )
        } else {
            radius
        };
        #[cfg(not(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(
                not(all(feature = "neon", target_arch = "aarch64")),
                feature = "x86",
                any(target_arch = "x86", target_arch = "x86_64")
            )
        )))]
        let mut x = radius;
        if x > radius && x < interior_end {
            window_sum = column_sums[x - radius..=x + radius]
                .iter()
                .copied()
                .map(u32::from)
                .sum::<u32>();
        }
        while x < interior_end {
            let thresholded = rounded_mean_threshold_value_with_table(
                src_data[x * STRIDE],
                window_sum,
                half_count,
                upper_table,
            );
            if (thresholded != 0) ^ invert {
                set_threshold_bit(row_words, x);
            }
            if x + 1 < interior_end {
                window_sum = window_sum
                    .saturating_sub(u32::from(column_sums[x - radius]))
                    .saturating_add(u32::from(column_sums[x + radius + 1]));
            }
            x += 1;
        }
    }
    let right_start = if width > radius.saturating_mul(2) {
        width - radius
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, radius, x);
        let thresholded = rounded_mean_threshold_value(
            src_data[x * STRIDE],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
        );
        if (thresholded != 0) ^ invert {
            set_threshold_bit(row_words, x);
        }
    }
}

#[inline(always)]
fn set_threshold_bit(row_words: &mut [u64], x: usize) {
    row_words[x >> 6] |= 1u64 << (x & 63);
}

pub(crate) fn adaptive_mean_radius3_threshold_luma_row(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u32],
    dst_data: &mut [u8],
    width: usize,
    vertical_count: u32,
    offset: i16,
    polarity: ThresholdPolarity,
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
            polarity,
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
            dst_data[x] = threshold_polarity_value(
                rounded_mean_threshold_value_with_table(
                    src_data[x * src_stride],
                    window_sum,
                    half_count,
                    &upper_table,
                ),
                polarity,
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
            polarity,
        );
    }
}

pub(crate) fn adaptive_mean_threshold_luma_row(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u32],
    dst_data: &mut [u8],
    width: usize,
    radius: usize,
    vertical_count: u32,
    offset: i16,
    polarity: ThresholdPolarity,
) {
    if width == 0 {
        return;
    }
    let left_end = width.min(radius);
    for x in 0..left_end {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window(column_sums, width, radius, x);
        dst_data[x] = mean_threshold_value(
            src_data[x * src_stride],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
            polarity,
        );
    }
    if width > radius.saturating_mul(2) {
        let full_width = radius.saturating_mul(2).saturating_add(1);
        let mut window_sum = column_sums[..full_width].iter().copied().sum::<u32>();
        let count = (full_width as u32).saturating_mul(vertical_count).max(1);
        let upper_table = rounded_threshold_upper_table(count, offset);
        let half_count = count / 2;
        let interior_end = width - radius;
        for x in radius..interior_end {
            dst_data[x] = threshold_polarity_value(
                rounded_mean_threshold_value_with_table(
                    src_data[x * src_stride],
                    window_sum,
                    half_count,
                    &upper_table,
                ),
                polarity,
            );
            if x + 1 < interior_end {
                window_sum = window_sum
                    .saturating_sub(column_sums[x - radius])
                    .saturating_add(column_sums[x + radius + 1]);
            }
        }
    }
    let right_start = if width > radius.saturating_mul(2) {
        width - radius
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window(column_sums, width, radius, x);
        dst_data[x] = mean_threshold_value(
            src_data[x * src_stride],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
            polarity,
        );
    }
}

pub(crate) fn adaptive_mean_threshold_luma_row_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    radius: usize,
    vertical_count: u32,
    offset: i16,
    polarity: ThresholdPolarity,
) {
    if width == 0 {
        return;
    }
    let left_end = width.min(radius);
    for x in 0..left_end {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, radius, x);
        dst_data[x] = mean_threshold_value(
            src_data[x * src_stride],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
            polarity,
        );
    }
    if width > radius.saturating_mul(2) {
        let full_width = radius.saturating_mul(2).saturating_add(1);
        let mut window_sum = column_sums[..full_width]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let count = (full_width as u32).saturating_mul(vertical_count).max(1);
        let upper_table = rounded_threshold_upper_table(count, offset);
        let half_count = count / 2;
        let interior_end = width - radius;
        for x in radius..interior_end {
            dst_data[x] = threshold_polarity_value(
                rounded_mean_threshold_value_with_table(
                    src_data[x * src_stride],
                    window_sum,
                    half_count,
                    &upper_table,
                ),
                polarity,
            );
            if x + 1 < interior_end {
                window_sum = window_sum
                    .saturating_sub(u32::from(column_sums[x - radius]))
                    .saturating_add(u32::from(column_sums[x + radius + 1]));
            }
        }
    }
    let right_start = if width > radius.saturating_mul(2) {
        width - radius
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, horizontal_count) =
            adaptive_box_edge_window_u16(column_sums, width, radius, x);
        dst_data[x] = mean_threshold_value(
            src_data[x * src_stride],
            window_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            offset,
            polarity,
        );
    }
}

pub(crate) fn radius3_box_edge_window_u16(
    column_sums: &[u16],
    width: usize,
    x: usize,
) -> (u32, u32) {
    let x_min = x.saturating_sub(3);
    let x_max = x.saturating_add(3).min(width.saturating_sub(1));
    let mut sum = 0u32;
    for value in column_sums.iter().take(x_max + 1).skip(x_min) {
        sum += u32::from(*value);
    }
    (sum, x_max.saturating_sub(x_min).saturating_add(1) as u32)
}

pub(crate) fn radius3_box_edge_window(column_sums: &[u32], width: usize, x: usize) -> (u32, u32) {
    let x_min = x.saturating_sub(3);
    let x_max = x.saturating_add(3).min(width.saturating_sub(1));
    let mut sum = 0u32;
    for value in column_sums.iter().take(x_max + 1).skip(x_min) {
        sum = sum.saturating_add(*value);
    }
    (sum, x_max.saturating_sub(x_min).saturating_add(1) as u32)
}

pub(crate) fn adaptive_box_edge_window(
    column_sums: &[u32],
    width: usize,
    radius: usize,
    x: usize,
) -> (u32, u32) {
    let x_min = x.saturating_sub(radius);
    let x_max = x.saturating_add(radius).min(width.saturating_sub(1));
    let mut sum = 0u32;
    for value in column_sums.iter().take(x_max + 1).skip(x_min) {
        sum = sum.saturating_add(*value);
    }
    (sum, x_max.saturating_sub(x_min).saturating_add(1) as u32)
}

pub(crate) fn adaptive_box_edge_window_u16(
    column_sums: &[u16],
    width: usize,
    radius: usize,
    x: usize,
) -> (u32, u32) {
    let x_min = x.saturating_sub(radius);
    let x_max = x.saturating_add(radius).min(width.saturating_sub(1));
    let mut sum = 0u32;
    for value in column_sums.iter().take(x_max + 1).skip(x_min) {
        sum += u32::from(*value);
    }
    (sum, x_max.saturating_sub(x_min).saturating_add(1) as u32)
}

#[inline(always)]
pub(crate) fn adaptive_mean_radius_fits_u16(radius: usize) -> bool {
    radius <= 128
}

#[inline]
pub(crate) fn mean_threshold_value(
    value: u8,
    window_sum: u32,
    count: u32,
    offset: i16,
    polarity: ThresholdPolarity,
) -> u8 {
    threshold_polarity_value(
        rounded_mean_threshold_value(value, window_sum, count, offset),
        polarity,
    )
}

#[inline]
pub(crate) fn threshold_polarity_value(value: u8, polarity: ThresholdPolarity) -> u8 {
    match polarity {
        ThresholdPolarity::Binary => value,
        ThresholdPolarity::BinaryInv => !value,
    }
}
