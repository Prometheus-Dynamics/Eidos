pub(crate) use super::*;
pub(crate) fn combine_frames(
    op: MaskCombineOp,
    lhs: &eidos_core::FrameLease,
    rhs: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<MaskCombineExecutionReport> {
    // The facade has already established mask-compatible one-byte formats and
    // equal logical dimensions. Deriving the span from that validated
    // descriptor avoids repeating three full plane-layout walks on the tight
    // route; the accessors below still validate every backing and exact span.
    let descriptor = lhs.descriptor();
    let row_bytes = descriptor.width as usize;
    let height = descriptor.height as usize;
    let visible_len = row_bytes
        .checked_mul(height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "mask combine contiguous visible byte count overflowed",
        })?;
    let mode = match op {
        MaskCombineOp::And => eidos_frame::BinaryMaskCombineMode::And,
        MaskCombineOp::Or => eidos_frame::BinaryMaskCombineMode::Or,
        MaskCombineOp::Xor => eidos_frame::BinaryMaskCombineMode::Xor,
        MaskCombineOp::Subtract => eidos_frame::BinaryMaskCombineMode::Subtract,
        MaskCombineOp::Replace => eidos_frame::BinaryMaskCombineMode::Replace,
    };
    if !eidos_frame::row_execution::auto_prefers_rayon(height, visible_len)
        && combine_tightly_packed(mode, lhs, rhs, dst, visible_len)?
    {
        return Ok(MaskCombineExecutionReport::serial());
    }

    let rows = combine_rows_fallback(mode, lhs, rhs, dst, height, row_bytes)?;
    Ok(MaskCombineExecutionReport::from_rows(rows))
}

#[inline(never)]
fn combine_rows_fallback(
    mode: eidos_frame::BinaryMaskCombineMode,
    lhs: &eidos_core::FrameLease,
    rhs: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    height: usize,
    row_bytes: usize,
) -> EidosResult<eidos_frame::row_execution::RowExecutionReport> {
    let lhs_rows = lhs.visible_rows(0)?;
    let rhs_rows = rhs.visible_rows(0)?;
    if lhs_rows.len() != height
        || rhs_rows.len() != height
        || lhs_rows.row_bytes() != row_bytes
        || rhs_rows.row_bytes() != row_bytes
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "mask combine inputs and destination shapes differ",
        });
    }
    eidos_frame::row_execution::for_each_visible_row_mut(dst, 0, |y, dst_row| {
        let lhs_row = lhs_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "left mask row is outside frame data",
        })?;
        let rhs_row = rhs_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "right mask row is outside frame data",
        })?;
        eidos_frame::combine_binary_mask_row(mode, lhs_row.data(), rhs_row.data(), dst_row);
        Ok(())
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MaskCombineExecutionReport {
    used_rayon: bool,
    worker_threads: usize,
}

impl MaskCombineExecutionReport {
    const fn serial() -> Self {
        Self {
            used_rayon: false,
            worker_threads: 1,
        }
    }

    const fn from_rows(report: eidos_frame::row_execution::RowExecutionReport) -> Self {
        Self {
            used_rayon: report.used_rayon(),
            worker_threads: report.worker_threads(),
        }
    }

    pub(crate) const fn used_rayon(self) -> bool {
        self.used_rayon
    }

    pub(crate) const fn worker_threads(self) -> usize {
        self.worker_threads
    }
}

/// Combines three tight mask planes in one kernel call.
///
/// The caller has already applied the shared automatic scheduling gate. This
/// helper only removes per-row dispatch for serial work; strided planes and
/// frames large enough for Rayon return to the normal row executor.
#[inline(never)]
fn combine_tightly_packed(
    mode: eidos_frame::BinaryMaskCombineMode,
    lhs: &eidos_core::FrameLease,
    rhs: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    visible_len: usize,
) -> EidosResult<bool> {
    let (Some(lhs), Some(rhs)) = (
        lhs.try_as_contiguous_visible_plane(0)?,
        rhs.try_as_contiguous_visible_plane(0)?,
    ) else {
        return Ok(false);
    };
    let Some(dst) = dst.try_as_contiguous_visible_plane_mut(0)? else {
        return Ok(false);
    };
    let lhs = lhs
        .get(..visible_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "mask combine contiguous lhs is shorter than its visible span",
        })?;
    let rhs = rhs
        .get(..visible_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "mask combine contiguous rhs is shorter than its visible span",
        })?;
    let dst = dst
        .get_mut(..visible_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "mask combine contiguous destination is shorter than its visible span",
        })?;
    eidos_frame::combine_binary_mask_row(mode, lhs, rhs, dst);
    Ok(true)
}
