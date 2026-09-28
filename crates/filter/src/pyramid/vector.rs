//! Exact 2x2 area reduction on the vector layer.
//!
//! `load2` splits each source row into its even and odd columns, so one
//! register of outputs sums four widened registers:
//! `(top[2x] + top[2x + 1] + bottom[2x] + bottom[2x + 1] + 2) >> 2`. YUYV
//! rows are split the same way into luma and chroma first, and the fused
//! first level stores the luma rows it reduces.

use eidos_core::CvBackendKind;
use eidos_frame::vector::{I16x, Lane1, U8Kernel, U8x, dispatch};

/// Whether this build reduces on the vector layer: x86 measured 2.2x (native)
/// to 3.5x (YUYV) faster than the scalar word routes. The `wide` backend
/// splits pairs through per-lane copies and measured 2x to 4.5x slower, and
/// the portable arrays do the same, so both keep the word routes.
pub(super) const VECTOR_REDUCTION: bool = cfg!(any(
    all(
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ),
    all(feature = "neon", target_arch = "aarch64")
));

/// Reduces `dst.len()` output pixels from the column pairs of `top` and
/// `bottom`, which hold at least `2 * dst.len()` bytes each. Returns the
/// columns full registers wrote and their backend.
pub(super) fn downsample_pairs_row(
    top: &[u8],
    bottom: &[u8],
    dst: &mut [u8],
) -> (usize, CvBackendKind) {
    let count = dst.len();
    dispatch(DownsamplePairs {
        top: &top[..2 * count],
        bottom: &bottom[..2 * count],
        dst,
    })
}

struct DownsamplePairs<'a> {
    top: &'a [u8],
    bottom: &'a [u8],
    dst: &'a mut [u8],
}

impl U8Kernel for DownsamplePairs<'_> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(self) -> usize {
        let count = self.dst.len();
        assert!(self.top.len() == 2 * count && self.bottom.len() == 2 * count);
        let mut x = 0;
        while x + V::LANES <= count {
            reduce_step::<V>(self.top, self.bottom, self.dst, x);
            x += V::LANES;
        }
        let vector = x;
        while x < count {
            reduce_step::<Lane1>(self.top, self.bottom, self.dst, x);
            x += 1;
        }
        vector
    }
}

#[inline(always)]
fn reduce_step<V: U8x>(top: &[u8], bottom: &[u8], dst: &mut [u8], x: usize) {
    let pairs = 2 * x..2 * (x + V::LANES);
    let [top_even, top_odd] = V::load2(&top[pairs.clone()]);
    let [bottom_even, bottom_odd] = V::load2(&bottom[pairs]);
    let [a, b, c, d] = [
        top_even.widen(),
        top_odd.widen(),
        bottom_even.widen(),
        bottom_odd.widen(),
    ];
    V::narrow_sat([
        average4(a[0], b[0], c[0], d[0]),
        average4(a[1], b[1], c[1], d[1]),
    ])
    .store(&mut dst[x..x + V::LANES]);
}

/// `(a + b + c + d + 2) >> 2` per lane.
#[inline(always)]
fn average4<I: I16x>(a: I, b: I, c: I, d: I) -> I {
    a.wrapping_add(b)
        .wrapping_add(c)
        .wrapping_add(d)
        .wrapping_add(I::splat(2))
        .shr::<2>()
}

/// Extracts the luma of two YUYV rows into `top_dst` and `bottom_dst` and
/// reduces their column pairs into `reduced` (`top_dst.len() / 2` pixels).
/// Returns the reduced columns full registers wrote and their backend.
pub(super) fn yuyv_luma_and_downsample_rows(
    top: &[u8],
    bottom: &[u8],
    top_dst: &mut [u8],
    bottom_dst: &mut [u8],
    reduced: &mut [u8],
) -> (usize, CvBackendKind) {
    let width = top_dst.len();
    dispatch(YuyvReduce {
        top: &top[..2 * width],
        bottom: &bottom[..2 * width],
        top_dst,
        bottom_dst,
        reduced,
    })
}

struct YuyvReduce<'a> {
    top: &'a [u8],
    bottom: &'a [u8],
    top_dst: &'a mut [u8],
    bottom_dst: &'a mut [u8],
    reduced: &'a mut [u8],
}

impl U8Kernel for YuyvReduce<'_> {
    /// Reduced columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(self) -> usize {
        let Self {
            top,
            bottom,
            top_dst,
            bottom_dst,
            reduced,
        } = self;
        let width = top_dst.len();
        let count = width / 2;
        assert!(
            bottom_dst.len() == width
                && top.len() == 2 * width
                && bottom.len() == 2 * width
                && reduced.len() == count
        );
        let mut x = 0;
        while x + V::LANES <= count {
            yuyv_step::<V>([top, bottom], top_dst, bottom_dst, reduced, x);
            x += V::LANES;
        }
        let vector = x;
        while x < count {
            yuyv_step::<Lane1>([top, bottom], top_dst, bottom_dst, reduced, x);
            x += 1;
        }
        if width % 2 == 1 {
            top_dst[width - 1] = top[2 * (width - 1)];
            bottom_dst[width - 1] = bottom[2 * (width - 1)];
        }
        vector
    }
}

/// Output pixels `x..x + LANES` read luma pixels `2x..2x + 2 * LANES`, which
/// are YUYV bytes `4x..4x + 4 * LANES`. The luma is split from the chroma
/// and stored, then read back split into even and odd columns.
#[inline(always)]
fn yuyv_step<V: U8x>(
    src: [&[u8]; 2],
    top_dst: &mut [u8],
    bottom_dst: &mut [u8],
    reduced: &mut [u8],
    x: usize,
) {
    let lanes = V::LANES;
    let (low, high) = (
        4 * x..4 * x + 2 * lanes,
        4 * x + 2 * lanes..4 * x + 4 * lanes,
    );
    let [top_low, _] = V::load2(&src[0][low.clone()]);
    let [top_high, _] = V::load2(&src[0][high.clone()]);
    let [bottom_low, _] = V::load2(&src[1][low]);
    let [bottom_high, _] = V::load2(&src[1][high]);
    top_low.store(&mut top_dst[2 * x..2 * x + lanes]);
    top_high.store(&mut top_dst[2 * x + lanes..2 * x + 2 * lanes]);
    bottom_low.store(&mut bottom_dst[2 * x..2 * x + lanes]);
    bottom_high.store(&mut bottom_dst[2 * x + lanes..2 * x + 2 * lanes]);
    reduce_step::<V>(top_dst, bottom_dst, reduced, x);
}
