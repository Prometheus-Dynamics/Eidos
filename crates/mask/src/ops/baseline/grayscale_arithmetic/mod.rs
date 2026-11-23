pub(crate) use super::*;
use crate::luma_vector::{at_least, map_pair};
use eidos_core::FrameLeaseCompat as _;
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
    let width = lhs.width();
    let route = ArithmeticRoute::new(lhs.kind(), rhs.kind());
    let (lhs_bpp, rhs_bpp) = (
        crate::derived_luma_vector::derived_bytes(lhs.kind()),
        crate::derived_luma_vector::derived_bytes(rhs.kind()),
    );
    let tight = lhs
        .contiguous_source_data()
        .zip(rhs.contiguous_source_data());
    let rows = eidos_frame::row_execution::for_each_visible_band_mut_with_policy_and_hint(
        dst,
        0,
        eidos_frame::row_execution::light_kernel_policy(width * lhs.len()),
        eidos_frame::row_execution::RowExecutionWorkHint::Balanced,
        |start, mut band| {
            let (count, stride) = (band.len(), band.stride());
            let data = band.data_mut();
            // Tight sources and mask rows form one span per band.
            if stride == width
                && let Some((lhs_data, rhs_data)) = tight
            {
                let pixels = count * width;
                let lhs_span =
                    lhs_data.get(start * width * lhs_bpp..(start + count) * width * lhs_bpp);
                let rhs_span =
                    rhs_data.get(start * width * rhs_bpp..(start + count) * width * rhs_bpp);
                if let (Some(lhs_span), Some(rhs_span)) = (lhs_span, rhs_span)
                    && route
                        .span(config, pixels, lhs_span, rhs_span, &mut data[..pixels])
                        .is_some()
                {
                    return Ok(());
                }
            }
            for row in 0..count {
                let y = start + row;
                let (lhs_row, rhs_row) = (lhs.row(y)?, rhs.row(y)?);
                let dst_row = &mut data[row * stride..row * stride + width];
                if route
                    .span(config, width, lhs_row.data(), rhs_row.data(), dst_row)
                    .is_some()
                {
                    continue;
                }
                for (x, dst) in dst_row.iter_mut().enumerate() {
                    let value =
                        grayscale_arithmetic_value(config.op, lhs_row.value(x)?, rhs_row.value(x)?);
                    *dst = match config.threshold {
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
            }
            Ok(())
        },
    )?;
    Ok(eidos_frame::row_execution::ExecutionSummary::from(rows))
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

/// The row kernels a grayscale arithmetic frame takes, chosen once per
/// frame from its two luma layouts.
#[derive(Clone, Copy)]
struct ArithmeticRoute {
    lhs: LumaSourceKind,
    rhs: LumaSourceKind,
    /// Same-layout derived pairs on the vector rows
    /// ([`crate::derived_luma_vector::arithmetic_route`]).
    derived: bool,
    /// Native pairs on the vector rows: on `wide`, where no hand-written
    /// rows exist, and on AVX2, where they tied the SSE2 rows on the
    /// memory-bound saturating and min/max ops and ran 1.04-1.1x faster on
    /// absolute differences (Myra cells, 640x480-1080p). SSE2 and NEON keep
    /// their hand-written rows.
    vector_native: bool,
}

impl ArithmeticRoute {
    fn new(lhs: LumaSourceKind, rhs: LumaSourceKind) -> Self {
        Self {
            lhs,
            rhs,
            derived: lhs == rhs && crate::derived_luma_vector::arithmetic_route(lhs),
            vector_native: matches!(
                crate::luma_vector::selected_backend(),
                CvBackendKind::PortableSimd | CvBackendKind::X86Avx2
            ),
        }
    }

    /// Writes `pixels` outputs of `config` from the stored luma `lhs` and
    /// `rhs` (one row, or several tight rows) through the row kernels;
    /// `None` when the pair needs the per-sample fallback.
    fn span(
        self,
        config: GrayscaleArithmeticConfig,
        pixels: usize,
        lhs: &[u8],
        rhs: &[u8],
        dst: &mut [u8],
    ) -> Option<()> {
        let dst = dst.get_mut(..pixels)?;
        let mode = grayscale_arithmetic_mode(config.op);
        match (self.lhs, self.rhs) {
            (
                LumaSourceKind::Native | LumaSourceKind::Nv12,
                LumaSourceKind::Native | LumaSourceKind::Nv12,
            ) => {
                let (lhs, rhs) = (lhs.get(..pixels)?, rhs.get(..pixels)?);
                if self.vector_native {
                    arithmetic_vector_row(config, lhs, rhs, dst);
                } else {
                    eidos_frame::grayscale_arithmetic_native_row(
                        mode,
                        config.threshold,
                        lhs,
                        rhs,
                        dst,
                    );
                }
            }
            (kind, _) if self.derived => {
                let bytes = pixels.saturating_mul(crate::derived_luma_vector::derived_bytes(kind));
                let (lhs, rhs) = (lhs.get(..bytes)?, rhs.get(..bytes)?);
                let backend = arithmetic_derived_row(config, kind, lhs, rhs, dst)?;
                eidos_frame::backend_tally::note(backend, pixels);
            }
            (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => {
                let bytes = pixels.saturating_mul(2);
                let (lhs, rhs) = (lhs.get(..bytes)?, rhs.get(..bytes)?);
                eidos_frame::grayscale_arithmetic_strided_row(
                    mode,
                    config.threshold,
                    2,
                    pixels,
                    lhs,
                    rhs,
                    dst,
                );
            }
            (
                LumaSourceKind::PackedColor(lhs_channels),
                LumaSourceKind::PackedColor(rhs_channels),
            ) => {
                let lhs = lhs.get(..pixels.saturating_mul(lhs_channels.bytes_per_pixel()))?;
                let rhs = rhs.get(..pixels.saturating_mul(rhs_channels.bytes_per_pixel()))?;
                eidos_frame::grayscale_arithmetic_packed_luma_pair_row(
                    mode,
                    config.threshold,
                    lhs_channels,
                    rhs_channels,
                    pixels,
                    lhs,
                    rhs,
                    dst,
                );
            }
            _ => return None,
        }
        Some(())
    }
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
        crate::accel::conform_all(
            &[
                (
                    "eidos.mask.apply_luma_arithmetic",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.mask.apply_luma_arithmetic",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.mask.apply_luma_arithmetic",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.apply_luma_arithmetic",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.mask.apply_luma_arithmetic",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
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
            },
        );
    }
}
