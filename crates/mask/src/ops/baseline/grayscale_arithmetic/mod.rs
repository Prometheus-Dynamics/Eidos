pub(crate) use super::*;
use crate::luma_vector::{at_least, map_pair};
use eidos_frame::vector::{Map2, U8x};
pub(crate) fn grayscale_arithmetic_rows(
    config: GrayscaleArithmeticConfig,
    lhs: eidos_frame::LumaRows<'_>,
    rhs: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let dst_shape = dst.plane_shape(0)?;
    if lhs.len() != rhs.len()
        || lhs.width() != rhs.width()
        || lhs.len() != dst_shape.height
        || lhs.width() != dst_shape.row_bytes
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "grayscale arithmetic source luma and destination mask shapes differ",
        });
    }
    if matches!(
        (lhs.kind(), rhs.kind()),
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12
        )
    ) {
        let visible_bytes = lhs.width().saturating_mul(lhs.len());
        if !eidos_frame::row_execution::auto_prefers_rayon(lhs.len(), visible_bytes)
            && grayscale_arithmetic_tightly_packed(config, lhs, rhs, dst)?
        {
            return Ok(eidos_frame::row_execution::ExecutionSummary::serial());
        }
    }

    let width = lhs.width();
    let derived =
        lhs.kind() == rhs.kind() && crate::derived_luma_vector::arithmetic_route(lhs.kind());
    let rows = eidos_frame::row_execution::for_each_visible_row_mut(dst, 0, |y, dst_row| {
        let lhs_row = lhs.row(y)?;
        let rhs_row = rhs.row(y)?;
        if grayscale_arithmetic_fast_row(config, lhs_row, rhs_row, dst_row, derived).is_some() {
            return Ok(());
        }
        for x in 0..width {
            let lhs_value = lhs_row.value(x)?;
            let rhs_value = rhs_row.value(x)?;
            let value = grayscale_arithmetic_value(config.op, lhs_value, rhs_value);
            dst_row[x] = match config.threshold {
                Some(threshold) => {
                    if value >= threshold {
                        255
                    } else {
                        0
                    }
                }
                None => value,
            };
        }
        Ok(())
    })?;
    Ok(eidos_frame::row_execution::ExecutionSummary::from(rows))
}

/// Processes two contiguous native luma spans as one serial kernel call.
///
/// Automatic scheduling is checked before this helper is entered. Keeping the
/// packed-plane route serial avoids bypassing Rayon on large frames while
/// removing per-row dispatch for the small and medium native cases where the
/// shared scheduler would run on the calling thread.
#[inline(never)]
fn grayscale_arithmetic_tightly_packed(
    config: GrayscaleArithmeticConfig,
    lhs: eidos_frame::LumaRows<'_>,
    rhs: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<bool> {
    if !matches!(
        (lhs.kind(), rhs.kind()),
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12
        )
    ) || !matches!(dst.descriptor().fourcc, FourCc::R8 | FourCc::GREY)
    {
        return Ok(false);
    }
    let (Some(lhs_data), Some(rhs_data)) = (lhs.contiguous_data(), rhs.contiguous_data()) else {
        return Ok(false);
    };
    let width = lhs.width();
    let height = lhs.len();
    let visible_len = width
        .checked_mul(height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "grayscale arithmetic contiguous visible byte count overflowed",
        })?;
    let shape = dst.plane_shape(0)?;
    if shape.height != height || shape.row_bytes != width || shape.stride != width {
        return Ok(false);
    }
    let lhs = lhs_data
        .get(..visible_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "grayscale arithmetic contiguous lhs is shorter than its visible span",
        })?;
    let rhs = rhs_data
        .get(..visible_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "grayscale arithmetic contiguous rhs is shorter than its visible span",
        })?;
    let mut planes = dst.planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "grayscale arithmetic destination has no writable plane",
        })?;
    let dst = plane
        .data()
        .get_mut(..visible_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "grayscale arithmetic contiguous destination is shorter than its visible span",
        })?;
    if crate::luma_vector::portable_simd_selected() {
        arithmetic_vector_row(config, lhs, rhs, dst);
        return Ok(true);
    }
    eidos_frame::grayscale_arithmetic_native_row(
        grayscale_arithmetic_mode(config.op),
        config.threshold,
        lhs,
        rhs,
        dst,
    );
    Ok(true)
}

/// One grayscale arithmetic rule on vector lanes.
trait ArithmeticLanes: Copy {
    fn apply<V: U8x>(lhs: V, rhs: V) -> V;
}

macro_rules! arithmetic_lanes {
    ($($name:ident => $method:ident),+ $(,)?) => {$(
        #[derive(Clone, Copy)]
        struct $name;
        impl ArithmeticLanes for $name {
            #[inline(always)]
            fn apply<V: U8x>(lhs: V, rhs: V) -> V {
                lhs.$method(rhs)
            }
        }
    )+};
}

arithmetic_lanes! {
    AbsDiffLanes => abs_diff,
    SaturatingAddLanes => saturating_add,
    SaturatingSubLanes => saturating_sub,
    MinLanes => min,
    MaxLanes => max,
}

/// `op(lhs, rhs)`, thresholded to `0`/`255` when `threshold` is set. The
/// op and the threshold choice are type parameters, so each row loop is
/// branch-free.
#[derive(Clone, Copy)]
struct ArithmeticMap<O, const THRESHOLD: bool>(u8, O);

impl<O: ArithmeticLanes, const THRESHOLD: bool> Map2 for ArithmeticMap<O, THRESHOLD> {
    #[inline(always)]
    fn apply<V: U8x>(self, lhs: V, rhs: V) -> V {
        let value = O::apply(lhs, rhs);
        if THRESHOLD {
            at_least(value, self.0)
        } else {
            value
        }
    }
}

/// Writes `config` over native luma rows on the vector layer.
fn arithmetic_vector_row(
    config: GrayscaleArithmeticConfig,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    fn run<O: ArithmeticLanes>(
        op: O,
        threshold: Option<u8>,
        lhs: &[u8],
        rhs: &[u8],
        dst: &mut [u8],
    ) {
        match threshold {
            Some(level) => map_pair(ArithmeticMap::<O, true>(level, op), lhs, rhs, dst),
            None => map_pair(ArithmeticMap::<O, false>(0, op), lhs, rhs, dst),
        };
    }
    let threshold = config.threshold;
    match config.op {
        GrayscaleArithmeticOp::AbsDiff => run(AbsDiffLanes, threshold, lhs, rhs, dst),
        GrayscaleArithmeticOp::SaturatingAdd => run(SaturatingAddLanes, threshold, lhs, rhs, dst),
        GrayscaleArithmeticOp::SaturatingSubtract => {
            run(SaturatingSubLanes, threshold, lhs, rhs, dst)
        }
        GrayscaleArithmeticOp::Min => run(MinLanes, threshold, lhs, rhs, dst),
        GrayscaleArithmeticOp::Max => run(MaxLanes, threshold, lhs, rhs, dst),
    }
}

impl<O: ArithmeticLanes, const THRESHOLD: bool> crate::derived_luma_vector::LumaPairRule
    for ArithmeticMap<O, THRESHOLD>
{
    #[inline(always)]
    fn apply<V: U8x>(self, lhs: V, rhs: V) -> V {
        Map2::apply(self, lhs, rhs)
    }
}

/// Writes `config` over two derived luma rows of layout `kind` on the
/// vector layer, returning the backend (`None` for native luma).
fn arithmetic_derived_row(
    config: GrayscaleArithmeticConfig,
    kind: LumaSourceKind,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) -> Option<CvBackendKind> {
    fn run<O: ArithmeticLanes>(
        op: O,
        threshold: Option<u8>,
        kind: LumaSourceKind,
        lhs: &[u8],
        rhs: &[u8],
        dst: &mut [u8],
    ) -> Option<CvBackendKind> {
        use crate::derived_luma_vector::pair_row;
        match threshold {
            Some(level) => pair_row(kind, ArithmeticMap::<O, true>(level, op), lhs, rhs, dst),
            None => pair_row(kind, ArithmeticMap::<O, false>(0, op), lhs, rhs, dst),
        }
    }
    let threshold = config.threshold;
    match config.op {
        GrayscaleArithmeticOp::AbsDiff => run(AbsDiffLanes, threshold, kind, lhs, rhs, dst),
        GrayscaleArithmeticOp::SaturatingAdd => {
            run(SaturatingAddLanes, threshold, kind, lhs, rhs, dst)
        }
        GrayscaleArithmeticOp::SaturatingSubtract => {
            run(SaturatingSubLanes, threshold, kind, lhs, rhs, dst)
        }
        GrayscaleArithmeticOp::Min => run(MinLanes, threshold, kind, lhs, rhs, dst),
        GrayscaleArithmeticOp::Max => run(MaxLanes, threshold, kind, lhs, rhs, dst),
    }
}

/// Writes one row through the eidos-frame row kernels, or the vector rows
/// where `derived` ([`crate::derived_luma_vector::arithmetic_route`] of a
/// same-layout pair) holds; `None` when the row needs the per-sample
/// fallback.
pub(crate) fn grayscale_arithmetic_fast_row(
    config: GrayscaleArithmeticConfig,
    lhs_row: eidos_frame::LumaRow<'_>,
    rhs_row: eidos_frame::LumaRow<'_>,
    dst_row: &mut [u8],
    derived: bool,
) -> Option<()> {
    let width = lhs_row.width();
    let dst = dst_row.get_mut(..width)?;
    if matches!(
        (lhs_row.kind(), rhs_row.kind()),
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12
        )
    ) {
        let lhs = lhs_row.data().get(..width)?;
        let rhs = rhs_row.data().get(..width)?;
        // x86 and NEON keep their hand-written rows; the vector layer covers
        // the portable backend. Packed and YUYV pairs stay on the scalar
        // rows there: `wide` splits channels per pixel, and the vector pair
        // rows measured 2-9x slower (640x480).
        if crate::luma_vector::portable_simd_selected() {
            arithmetic_vector_row(config, lhs, rhs, dst);
            return Some(());
        }
        eidos_frame::grayscale_arithmetic_native_row(
            grayscale_arithmetic_mode(config.op),
            config.threshold,
            lhs,
            rhs,
            dst,
        );
        return Some(());
    }
    let kind = lhs_row.kind();
    if derived {
        let bytes = width.saturating_mul(crate::derived_luma_vector::derived_bytes(kind));
        let lhs = lhs_row.data().get(..bytes)?;
        let rhs = rhs_row.data().get(..bytes)?;
        let backend = arithmetic_derived_row(config, kind, lhs, rhs, dst)?;
        eidos_frame::backend_tally::note(backend, width);
        return Some(());
    }
    if matches!(
        (lhs_row.kind(), rhs_row.kind()),
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv)
    ) {
        let lhs = lhs_row.data().get(..width.saturating_mul(2))?;
        let rhs = rhs_row.data().get(..width.saturating_mul(2))?;
        eidos_frame::grayscale_arithmetic_strided_row(
            grayscale_arithmetic_mode(config.op),
            config.threshold,
            2,
            width,
            lhs,
            rhs,
            dst,
        );
        return Some(());
    }
    if let (LumaSourceKind::PackedColor(lhs_channels), LumaSourceKind::PackedColor(rhs_channels)) =
        (lhs_row.kind(), rhs_row.kind())
    {
        let lhs_bpp = lhs_channels.bytes_per_pixel();
        let rhs_bpp = rhs_channels.bytes_per_pixel();
        let lhs = lhs_row.data().get(..width.saturating_mul(lhs_bpp))?;
        let rhs = rhs_row.data().get(..width.saturating_mul(rhs_bpp))?;
        eidos_frame::grayscale_arithmetic_packed_luma_pair_row(
            grayscale_arithmetic_mode(config.op),
            config.threshold,
            lhs_channels,
            rhs_channels,
            width,
            lhs,
            rhs,
            dst,
        );
        return Some(());
    }
    None
}

pub(crate) fn grayscale_arithmetic_value(op: GrayscaleArithmeticOp, lhs: u8, rhs: u8) -> u8 {
    match op {
        GrayscaleArithmeticOp::AbsDiff => lhs.abs_diff(rhs),
        GrayscaleArithmeticOp::SaturatingAdd => lhs.saturating_add(rhs),
        GrayscaleArithmeticOp::SaturatingSubtract => lhs.saturating_sub(rhs),
        GrayscaleArithmeticOp::Min => lhs.min(rhs),
        GrayscaleArithmeticOp::Max => lhs.max(rhs),
    }
}

#[inline]
pub(crate) fn grayscale_arithmetic_mode(
    op: GrayscaleArithmeticOp,
) -> eidos_frame::GrayscaleArithmeticMode {
    match op {
        GrayscaleArithmeticOp::AbsDiff => eidos_frame::GrayscaleArithmeticMode::AbsDiff,
        GrayscaleArithmeticOp::SaturatingAdd => eidos_frame::GrayscaleArithmeticMode::SaturatingAdd,
        GrayscaleArithmeticOp::SaturatingSubtract => {
            eidos_frame::GrayscaleArithmeticMode::SaturatingSubtract
        }
        GrayscaleArithmeticOp::Min => eidos_frame::GrayscaleArithmeticMode::Min,
        GrayscaleArithmeticOp::Max => eidos_frame::GrayscaleArithmeticMode::Max,
    }
}

#[cfg(test)]
mod vector_tests {
    use super::*;

    /// The vector rule against the eidos-frame native row, for every op,
    /// threshold and tail.
    #[test]
    fn vector_rows_match_the_frame_rows() {
        let ops = [
            GrayscaleArithmeticOp::AbsDiff,
            GrayscaleArithmeticOp::SaturatingAdd,
            GrayscaleArithmeticOp::SaturatingSubtract,
            GrayscaleArithmeticOp::Min,
            GrayscaleArithmeticOp::Max,
        ];
        for op in ops {
            for threshold in [None, Some(0), Some(1), Some(32), Some(255)] {
                let config = GrayscaleArithmeticConfig { op, threshold };
                for width in (0..70).chain([257, 1000]) {
                    let lhs: Vec<u8> = (0..width).map(|i| (i * 89 + 7) as u8).collect();
                    let rhs: Vec<u8> = (0..width).map(|i| (i * 61 + 200) as u8).collect();
                    let mut expected = vec![3u8; width];
                    eidos_frame::grayscale_arithmetic_native_row(
                        grayscale_arithmetic_mode(op),
                        threshold,
                        &lhs,
                        &rhs,
                        &mut expected,
                    );
                    let mut actual = vec![3u8; width];
                    arithmetic_vector_row(config, &lhs, &rhs, &mut actual);
                    assert_eq!(actual, expected, "{op:?} {threshold:?} width={width}");
                }
            }
        }
    }
}
