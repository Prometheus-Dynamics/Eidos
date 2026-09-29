//! Exact 2x2 area reduction on the vector layer.
//!
//! [`U8x::pair_sums`] adds each source row's column pairs in 16-bit lanes,
//! so one register of outputs is `(top pairs + bottom pairs + 2) >> 2`:
//! `(top[2x] + top[2x + 1] + bottom[2x] + bottom[2x + 1] + 2) >> 2`. YUYV
//! rows are split into luma and chroma first, and the fused first level
//! stores the luma rows it reduces.

use eidos_core::CvBackendKind;
use eidos_frame::vector::{I16x, Lane1, U8Kernel, U8x, dispatch};

/// Whether this frame reduces on the vector layer. x86 measured 2.2x
/// (native) to 3.5x (YUYV) faster than the scalar word routes, and pair sums
/// another 0.83-0.93x on AVX2 (NEON tied its `load2` form). With pair sums
/// `wide` measured 0.25-0.48x (native, YUYV) of the word routes on an x86-64
/// host and 0.71-0.79x on the CM5. The portable arrays measured 0.76-0.86x
/// on native luma but 1.65x on YUYV, so the default build keeps the words.
pub(super) fn vector_reduction() -> bool {
    crate::lanes::vector_route(true, false)
}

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
    let lanes = V::LANES;
    let top = V::load(&top[2 * x..]).pair_sums(V::load(&top[2 * x + lanes..2 * (x + lanes)]));
    let bottom =
        V::load(&bottom[2 * x..]).pair_sums(V::load(&bottom[2 * x + lanes..2 * (x + lanes)]));
    V::narrow_sat(average4::<V>(top, bottom)).store(&mut dst[x..x + lanes]);
}

/// `(top + bottom + 2) >> 2` per 16-bit lane of two pair-sum registers.
#[inline(always)]
fn average4<V: U8x>(top: [V::I16; 2], bottom: [V::I16; 2]) -> [V::I16; 2] {
    let two = V::I16::splat(2);
    [
        top[0].wrapping_add(bottom[0]).wrapping_add(two).shr::<2>(),
        top[1].wrapping_add(bottom[1]).wrapping_add(two).shr::<2>(),
    ]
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
/// are YUYV bytes `4x..4x + 4 * LANES`. The luma is split from the chroma,
/// stored, and its column pairs summed in registers.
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
    V::narrow_sat(average4::<V>(
        top_low.pair_sums(top_high),
        bottom_low.pair_sums(bottom_high),
    ))
    .store(&mut reduced[x..x + lanes]);
}
