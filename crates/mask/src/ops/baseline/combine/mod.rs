pub(crate) use super::*;
use crate::luma_vector::{map_pair, nonzero};
use eidos_frame::vector::{Map2, U8x};
pub(crate) fn combine_frames(
    op: MaskCombineOp,
    lhs: &eidos_core::FrameLease,
    rhs: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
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
    if !eidos_frame::row_execution::auto_prefers_rayon(height, visible_len)
        && combine_tightly_packed(op, lhs, rhs, dst, visible_len)?
    {
        return Ok(eidos_frame::row_execution::ExecutionSummary::serial());
    }

    let rows = combine_rows_fallback(op, lhs, rhs, dst, height, row_bytes)?;
    Ok(eidos_frame::row_execution::ExecutionSummary::from(rows))
}

/// One combine rule on canonical mask lanes (`0xFF` where nonzero).
trait CombineLanes: Copy {
    fn apply<V: U8x>(lhs: V, rhs: V) -> V;
}

macro_rules! combine_lanes {
    ($($name:ident => |$lhs:ident, $rhs:ident| $body:expr),+ $(,)?) => {$(
        #[derive(Clone, Copy)]
        struct $name;
        impl CombineLanes for $name {
            #[inline(always)]
            fn apply<V: U8x>($lhs: V, $rhs: V) -> V {
                $body
            }
        }
    )+};
}

combine_lanes! {
    // The minimum is nonzero exactly when both bytes are.
    AndLanes => |lhs, rhs| nonzero(lhs.min(rhs)),
    OrLanes => |lhs, rhs| nonzero(lhs.or(rhs)),
    XorLanes => |lhs, rhs| nonzero(lhs).xor(nonzero(rhs)),
    SubtractLanes => |lhs, rhs| nonzero(lhs).and(rhs.eq_mask(V::splat(0))),
    ReplaceLanes => |lhs, _rhs| nonzero(lhs),
}

#[derive(Clone, Copy)]
struct CombineMap<C>(C);

impl<C: CombineLanes> Map2 for CombineMap<C> {
    #[inline(always)]
    fn apply<V: U8x>(self, lhs: V, rhs: V) -> V {
        C::apply(lhs, rhs)
    }
}

/// Writes `op(lhs, rhs)` over the common length as `0`/`255` bytes: the
/// vector rows, which note their backend, with native x86/NEON lanes (`native`),
/// else the eidos-frame scalar rows: on `wide` the vector rows measured
/// 1.1-1.2x slower (2160x2880).
fn combine_row(op: MaskCombineOp, lhs: &[u8], rhs: &[u8], dst: &mut [u8], native: bool) {
    if !native {
        let mode = match op {
            MaskCombineOp::And => eidos_frame::BinaryMaskCombineMode::And,
            MaskCombineOp::Or => eidos_frame::BinaryMaskCombineMode::Or,
            MaskCombineOp::Xor => eidos_frame::BinaryMaskCombineMode::Xor,
            MaskCombineOp::Subtract => eidos_frame::BinaryMaskCombineMode::Subtract,
            MaskCombineOp::Replace => eidos_frame::BinaryMaskCombineMode::Replace,
        };
        eidos_frame::combine_binary_mask_row(mode, lhs, rhs, dst);
        return;
    }
    match op {
        MaskCombineOp::And => map_pair(CombineMap(AndLanes), lhs, rhs, dst),
        MaskCombineOp::Or => map_pair(CombineMap(OrLanes), lhs, rhs, dst),
        MaskCombineOp::Xor => map_pair(CombineMap(XorLanes), lhs, rhs, dst),
        MaskCombineOp::Subtract => map_pair(CombineMap(SubtractLanes), lhs, rhs, dst),
        MaskCombineOp::Replace => map_pair(CombineMap(ReplaceLanes), lhs, rhs, dst),
    };
}

#[inline(never)]
fn combine_rows_fallback(
    op: MaskCombineOp,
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
    let native = crate::luma_vector::native_lanes();
    eidos_frame::row_execution::for_each_visible_row_mut(dst, 0, |y, dst_row| {
        let lhs_row = lhs_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "left mask row is outside frame data",
        })?;
        let rhs_row = rhs_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "right mask row is outside frame data",
        })?;
        combine_row(op, lhs_row.data(), rhs_row.data(), dst_row, native);
        Ok(())
    })
}

/// Combines three tight mask planes in one kernel call.
///
/// The caller has already applied the shared automatic scheduling gate. This
/// helper only removes per-row dispatch for serial work; strided planes and
/// frames large enough for Rayon return to the normal row executor.
#[inline(never)]
fn combine_tightly_packed(
    op: MaskCombineOp,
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
    combine_row(op, lhs, rhs, dst, crate::luma_vector::native_lanes());
    Ok(true)
}

#[cfg(test)]
mod vector_tests {
    use super::*;

    #[test]
    fn combine_rows_match_the_scalar_rule_for_every_op_and_tail() {
        let ops = [
            MaskCombineOp::And,
            MaskCombineOp::Or,
            MaskCombineOp::Xor,
            MaskCombineOp::Subtract,
            MaskCombineOp::Replace,
        ];
        let pick = |i: usize, seed: usize| [0u8, 1, 127, 128, 255, 0, 3][(i * seed + i / 3) % 7];
        for op in ops {
            for width in (0..70).chain([257, 1000]) {
                let lhs: Vec<u8> = (0..width).map(|i| pick(i, 5)).collect();
                let rhs: Vec<u8> = (0..width).map(|i| pick(i, 3)).collect();
                let expected: Vec<u8> = lhs
                    .iter()
                    .zip(&rhs)
                    .map(|(&l, &r)| {
                        let (l, r) = (l != 0, r != 0);
                        let on = match op {
                            MaskCombineOp::And => l && r,
                            MaskCombineOp::Or => l || r,
                            MaskCombineOp::Xor => l ^ r,
                            MaskCombineOp::Subtract => l && !r,
                            MaskCombineOp::Replace => l,
                        };
                        if on { 255 } else { 0 }
                    })
                    .collect();
                for native in [false, true] {
                    let mut actual = vec![9u8; width];
                    combine_row(op, &lhs, &rhs, &mut actual, native);
                    assert_eq!(actual, expected, "{op:?} width={width} native={native}");
                }
            }
        }
    }
}
