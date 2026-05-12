use super::*;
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
