//! Packed RGB pixels on the shared vector lanes.
//!
//! Loads split `V::LANES` packed pixels into logical `(r, g, b)` registers
//! plus alpha, whatever the byte order; stores merge them back, writing
//! opaque alpha when the source had none. Converted rows use the same rule
//! as the scalar rows: destination alpha is the source alpha when there is
//! one, otherwise 255.

use eidos_core::{CvBackendKind, EidosError, EidosResult};
use eidos_frame::PackedChannels;
use eidos_frame::vector::{I16x, Lane1, Map3I32, U8Kernel, U8x, dispatch, map3_i32};

/// Loads `V::LANES` pixels as `[r, g, b]` and the alpha register, if any.
#[inline(always)]
pub(crate) fn load_rgb<V: U8x>(channels: PackedChannels, src: &[u8]) -> ([V; 3], Option<V>) {
    match channels {
        PackedChannels::Rgb => (V::load3(src), None),
        PackedChannels::Bgr => {
            let [b, g, r] = V::load3(src);
            ([r, g, b], None)
        }
        PackedChannels::Rgba => {
            let [r, g, b, a] = V::load4(src);
            ([r, g, b], Some(a))
        }
        PackedChannels::Bgra => {
            let [b, g, r, a] = V::load4(src);
            ([r, g, b], Some(a))
        }
    }
}

/// Stores `[r, g, b]` as `V::LANES` pixels, with `alpha` or opaque alpha.
#[inline(always)]
pub(crate) fn store_rgb<V: U8x>(
    channels: PackedChannels,
    dst: &mut [u8],
    [r, g, b]: [V; 3],
    alpha: Option<V>,
) {
    let alpha = alpha.unwrap_or_else(|| V::splat(u8::MAX));
    match channels {
        PackedChannels::Rgb => V::store3([r, g, b], dst),
        PackedChannels::Bgr => V::store3([b, g, r], dst),
        PackedChannels::Rgba => V::store4([r, g, b, alpha], dst),
        PackedChannels::Bgra => V::store4([b, g, r, alpha], dst),
    }
}

/// Loads `V::LANES` pixels in memory order, three or four registers.
#[inline(always)]
pub(crate) fn load_packed<V: U8x>(channels: PackedChannels, src: &[u8]) -> [V; 4] {
    if channels.bytes_per_pixel() == 4 {
        V::load4(src)
    } else {
        let [c0, c1, c2] = V::load3(src);
        [c0, c1, c2, c2]
    }
}

/// Stores registers from [`load_packed`] back in memory order.
#[inline(always)]
pub(crate) fn store_packed<V: U8x>(channels: PackedChannels, dst: &mut [u8], bytes: [V; 4]) {
    if channels.bytes_per_pixel() == 4 {
        V::store4(bytes, dst);
    } else {
        V::store3([bytes[0], bytes[1], bytes[2]], dst);
    }
}

/// Work on one row in blocks of pixels, written once for every lane type.
/// `block::<V>(pixel)` handles the `V::LANES` pixels starting at `pixel`.
pub(crate) trait PixelBlocks {
    fn block<V: U8x>(&mut self, pixel: usize);
}

/// Runs `blocks` over `width` pixels: full registers on the best available
/// backend, then one-lane tails. Returns the backend that ran.
pub(crate) fn run_pixel_blocks<B: PixelBlocks>(blocks: B, width: usize) -> CvBackendKind {
    struct Row<B> {
        blocks: B,
        width: usize,
    }
    impl<B: PixelBlocks> U8Kernel for Row<B> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(mut self) {
            let full = self.width / V::LANES * V::LANES;
            for start in (0..full).step_by(V::LANES) {
                self.blocks.block::<V>(start);
            }
            for pixel in full..self.width {
                self.blocks.block::<Lane1>(pixel);
            }
        }
    }
    dispatch(Row { blocks, width }).1
}

/// The backend [`dispatch`] selects in this build and on this CPU.
pub(crate) fn lane_backend() -> CvBackendKind {
    struct Probe;
    impl U8Kernel for Probe {
        type Output = ();
        fn run<V: U8x>(self) {}
    }
    dispatch(Probe).1
}

/// Whether [`dispatch`] runs native intrinsics (x86, NEON) rather than the
/// portable lanes, which lose to auto-vectorized scalar code on arithmetic
/// rows. Checked once per frame.
fn native_lanes() -> bool {
    !matches!(
        lane_backend(),
        CvBackendKind::ScalarSpecialized | CvBackendKind::PortableSimd
    )
}

/// Whether the Rec.601 luma rows (luma and luma-range masks) run on the
/// vector lanes: on native lanes (x86, NEON), and on `wide` on x86-64,
/// where the lanes measured 1.6-1.8x (luma) and 1.05-1.9x (ranges) faster
/// than the scalar and `eidos_frame` rows. The CM5 is untimed, so `wide`
/// there keeps those rows.
pub(crate) fn luma_lanes() -> bool {
    native_lanes()
        || (cfg!(target_arch = "x86_64") && lane_backend() == CvBackendKind::PortableSimd)
}

/// Whether a packed-pixel kernel runs on the vector lanes, checked once per
/// frame. Backends that split channels natively (AVX2, NEON) always take
/// them and SSE2 and the portable arrays never do; `wide` takes them where
/// the operation measured faster there, which the caller passes as `wide`.
pub(crate) fn packed_lanes(wide: bool) -> bool {
    struct Probe;
    impl U8Kernel for Probe {
        type Output = bool;
        fn run<V: U8x>(self) -> bool {
            V::FAST_CHANNEL_SPLIT
        }
    }
    let (native, backend) = dispatch(Probe);
    native || (wide && backend == CvBackendKind::PortableSimd)
}

/// The row-execution hint for packed pixel rows, `native` when they run
/// native vector kernels. On AArch64 those rows are bandwidth-bound: on the
/// 4-core CM5, Rayon measured 1.0-1.7x slower than serial rows at 1080p.
/// Other rows keep the balanced gate.
pub(crate) fn packed_row_hint(native: bool) -> eidos_frame::row_execution::RowExecutionWorkHint {
    use eidos_frame::row_execution::RowExecutionWorkHint;
    if native {
        RowExecutionWorkHint::BandwidthBound
    } else {
        RowExecutionWorkHint::Balanced
    }
}

/// Rec.601 luma `(77r + 150g + 29b + ROUND) >> 8` per lane. The sum stays
/// below `2^16`, so wrapping 16-bit lanes hold it exactly as unsigned; the
/// mask after the arithmetic shift drops the sign extension.
#[inline(always)]
pub(crate) fn rec601_luma<V: U8x, const ROUND: i16>([r, g, b]: [V; 3]) -> V {
    let [r, g, b] = [r.widen(), g.widen(), b.widen()];
    V::narrow_sat([
        rec601_luma_i16::<V::I16, ROUND>(r[0], g[0], b[0]),
        rec601_luma_i16::<V::I16, ROUND>(r[1], g[1], b[1]),
    ])
}

#[inline(always)]
fn rec601_luma_i16<I: I16x, const ROUND: i16>(r: I, g: I, b: I) -> I {
    r.wrapping_mul(I::splat(77))
        .wrapping_add(g.wrapping_mul(I::splat(150)))
        .wrapping_add(b.wrapping_mul(I::splat(29)))
        .wrapping_add(I::splat(ROUND))
        .shr::<8>()
        .and(I::splat(0xFF))
}

/// All-ones lanes where `min <= value <= max`; `min <= max` is required.
#[inline(always)]
pub(crate) fn in_range<V: U8x>(value: V, min: V, max: V) -> V {
    value.max(min).min(max).eq_mask(value)
}

/// Converts one row of `width` pixels with `map`, on the best available
/// backend, and returns the backend that ran.
pub(crate) fn map_rgb_row<M: Map3I32>(
    map: M,
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    let (src_bpp, dst_bpp) = (
        src_channels.bytes_per_pixel(),
        dst_channels.bytes_per_pixel(),
    );
    if src.len() < width * src_bpp || dst.len() < width * dst_bpp {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "packed color row is shorter than its width",
        });
    }
    struct Row<'a, M> {
        map: M,
        src_channels: PackedChannels,
        dst_channels: PackedChannels,
        src: &'a [u8],
        dst: &'a mut [u8],
    }
    impl<M: Map3I32> PixelBlocks for Row<'_, M> {
        #[inline(always)]
        fn block<V: U8x>(&mut self, pixel: usize) {
            let (rgb, alpha) = load_rgb::<V>(
                self.src_channels,
                &self.src[pixel * self.src_channels.bytes_per_pixel()..],
            );
            let converted = map3_i32::<V, M>(self.map, rgb);
            store_rgb(
                self.dst_channels,
                &mut self.dst[pixel * self.dst_channels.bytes_per_pixel()..],
                converted,
                alpha,
            );
        }
    }
    Ok(run_pixel_blocks(
        Row {
            map,
            src_channels,
            dst_channels,
            src,
            dst,
        },
        width,
    ))
}

/// [`map_rgb_row`] over every visible row, returning the backend that ran.
/// A frame without rows reports `ScalarSpecialized`.
pub(crate) fn map_rgb_rows<M: Map3I32>(
    map: M,
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<CvBackendKind> {
    let mut result = Ok(CvBackendKind::ScalarSpecialized);
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        result = match src.row(y) {
            Some(src_row) => map_rgb_row(
                map,
                src_channels,
                dst_channels,
                width,
                src_row.data(),
                dst_row.data(),
            ),
            None => Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            }),
        };
    });
    result
}
