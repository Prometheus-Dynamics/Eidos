pub(crate) use super::*;

pub(crate) fn difference_rows(
    config: FrameDifferenceConfig,
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let width = prev.width();
    let height = prev.len();
    let dst_shape = dst.plane_shape(0)?;
    if prev.len() != current.len()
        || prev.width() != current.width()
        || prev.len() != dst_shape.height
        || prev.width() != dst_shape.row_bytes
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "motion difference source luma and destination mask shapes differ",
        });
    }
    let visible_len = width
        .checked_mul(height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "motion difference visible byte count overflowed",
        })?;
    let execution = if !eidos_frame::row_execution::auto_prefers_rayon(height, visible_len)
        && difference_contiguous(config, prev, current, dst, visible_len)?
    {
        eidos_frame::row_execution::ExecutionSummary::serial()
    } else {
        let rows = eidos_frame::row_execution::for_each_visible_row_mut(dst, 0, |y, dst_row| {
            let prev_row = prev.row(y)?;
            let current_row = current.row(y)?;
            if difference_fast_row(config, prev_row, current_row, dst_row).is_some() {
                return Ok(());
            }
            for (x, dst) in dst_row.iter_mut().enumerate().take(prev.width()) {
                *dst = difference_pixel(config, prev_row, current_row, x)?;
            }
            Ok(())
        })?;
        eidos_frame::row_execution::ExecutionSummary::from(rows)
    };
    if let Some(cleanup_config) = config.cleanup {
        let rows = dst.visible_rows(0)?;
        let mut cleanup = Vec::with_capacity(width.saturating_mul(height));
        for y in 0..height {
            let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "motion cleanup source row is outside frame data",
            })?;
            cleanup.extend_from_slice(&row.data()[..width]);
        }
        return cleanup_motion_rows(cleanup_config, width, height, &cleanup, dst)
            .map(eidos_frame::row_execution::ExecutionSummary::from_rows);
    }
    Ok(execution)
}

#[inline(never)]
fn difference_contiguous(
    config: FrameDifferenceConfig,
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    pixels: usize,
) -> EidosResult<bool> {
    let (Some(prev_data), Some(current_data)) = (
        prev.contiguous_source_data(),
        current.contiguous_source_data(),
    ) else {
        return Ok(false);
    };
    let Some(dst_data) = dst.try_as_contiguous_visible_plane_mut(0)? else {
        return Ok(false);
    };
    let dst_data = dst_data
        .get_mut(..pixels)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "motion difference contiguous destination is shorter than its visible span",
        })?;

    match (prev.kind(), current.kind()) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => {
            let prev_data = prev_data
                .get(..pixels)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "motion difference contiguous previous luma is too short",
                })?;
            let current_data =
                current_data
                    .get(..pixels)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "motion difference contiguous current luma is too short",
                    })?;
            difference_native_slices(config, prev_data, current_data, dst_data);
        }
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => {
            let source_len = pixels
                .checked_mul(2)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "motion difference contiguous YUYV byte count overflowed",
                })?;
            let prev_data =
                prev_data
                    .get(..source_len)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "motion difference contiguous previous YUYV data is too short",
                    })?;
            let current_data =
                current_data
                    .get(..source_len)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "motion difference contiguous current YUYV data is too short",
                    })?;
            difference_yuyv_slices(config, prev_data, current_data, dst_data);
        }
        (
            LumaSourceKind::PackedColor(prev_channels),
            LumaSourceKind::PackedColor(current_channels),
        ) => {
            difference_packed_slices(
                config,
                pixels,
                prev_data,
                prev_channels,
                current_data,
                current_channels,
                dst_data,
            );
        }
        _ => return Ok(false),
    }
    Ok(true)
}

pub(crate) fn difference_fast_row(
    config: FrameDifferenceConfig,
    prev_row: LumaRow<'_>,
    current_row: LumaRow<'_>,
    dst_row: &mut [u8],
) -> Option<()> {
    let width = prev_row.width();
    let dst = dst_row.get_mut(..width)?;
    if matches!(
        (prev_row.kind(), current_row.kind()),
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12
        )
    ) {
        let prev = prev_row.data().get(..width)?;
        let current = current_row.data().get(..width)?;
        difference_native_slices(config, prev, current, dst);
        return Some(());
    }
    if matches!(
        (prev_row.kind(), current_row.kind()),
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv)
    ) {
        let prev = prev_row.data().get(..width.saturating_mul(2))?;
        let current = current_row.data().get(..width.saturating_mul(2))?;
        difference_yuyv_slices(config, prev, current, dst);
        return Some(());
    }
    if let (
        LumaSourceKind::PackedColor(prev_channels),
        LumaSourceKind::PackedColor(current_channels),
    ) = (prev_row.kind(), current_row.kind())
    {
        let prev_bpp = prev_channels.bytes_per_pixel();
        let current_bpp = current_channels.bytes_per_pixel();
        let prev = prev_row.data().get(..width.saturating_mul(prev_bpp))?;
        let current = current_row
            .data()
            .get(..width.saturating_mul(current_bpp))?;
        difference_packed_slices(
            config,
            width,
            prev,
            prev_channels,
            current,
            current_channels,
            dst,
        );
        return Some(());
    }
    None
}

pub(crate) fn difference_packed_slices(
    config: FrameDifferenceConfig,
    width: usize,
    prev: &[u8],
    prev_channels: PackedChannels,
    current: &[u8],
    current_channels: PackedChannels,
    dst: &mut [u8],
) {
    let mode = match config.mode {
        DifferenceMode::Absolute => LumaDifferenceMode::Absolute,
        DifferenceMode::CurrentBrighter => LumaDifferenceMode::CurrentBrighter,
        DifferenceMode::CurrentDarker => LumaDifferenceMode::CurrentDarker,
    };
    eidos_frame::packed_luma_difference_mask_row(
        prev_channels,
        current_channels,
        width,
        mode,
        config.threshold,
        prev,
        current,
        dst,
    );
}
