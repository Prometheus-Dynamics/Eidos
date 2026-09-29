//! Half-size rows on the shared vector lanes.
//!
//! Output pixel `x` reads source pixels `2x` and `2x + 1`. Three-byte rows
//! split channels with `load3`; one-byte rows need no split. Area means add
//! adjacent pixels with `U8x::pair_sums`, and nearest rows keep the even
//! pixels with `U8x::unzip`. [`half_lanes`] says where each row runs on the
//! lanes rather than the word, SSE2 and NEON rows in `fast_paths`.

use eidos_core::CvBackendKind;
use eidos_frame::vector::{I16x, Lane1, U8Kernel, U8x, dispatch};

/// A half-size row the lanes can write.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HalfRow {
    AreaLuma,
    AreaPacked3,
    NearestPacked3,
}

/// Whether `row` runs on the lanes, checked once per frame. Three-byte rows
/// take them where channels split natively (AVX2, NEON) and on `wide` per
/// the verdicts below; SSE2 and the portable arrays keep the word and SSE2
/// rows. Four-byte rows always do: their lanes measured 1.1-1.5x slower on
/// AVX2.
pub(crate) fn half_lanes(row: HalfRow) -> bool {
    use crate::helpers::Lanes;
    let lanes = Lanes::selected();
    match row {
        HalfRow::AreaLuma => match lanes {
            Lanes::Native => LUMA_AREA_NATIVE,
            Lanes::Wide => LUMA_AREA_WIDE,
            Lanes::Other => false,
        },
        HalfRow::AreaPacked3 => lanes.take(PACKED3_AREA_WIDE),
        HalfRow::NearestPacked3 => lanes.take(PACKED3_NEAREST_WIDE),
    }
}

/// One-byte area rows on the lanes, against the SSE2 and NEON pair-sum rows
/// and the `wide` row kernel. AVX2 lanes measured 1.3x faster than the SSE2
/// row; on NEON they tie its own row (0.98-1.02x), which stays.
const LUMA_AREA_NATIVE: bool = !cfg!(target_arch = "aarch64");
/// On `wide` the pair-sum area rows measured 1.2-1.3x (one-byte) and
/// 1.17-1.2x (three-byte) faster than the row kernel and word rows on the
/// CM5, and no different on x86-64 (0.93-1.08x).
const LUMA_AREA_WIDE: bool = cfg!(target_arch = "aarch64");
const PACKED3_AREA_WIDE: bool = cfg!(target_arch = "aarch64");
/// Three-byte nearest rows lose on `wide`: 0.62x on x86-64, 0.87x on the
/// CM5.
const PACKED3_NEAREST_WIDE: bool = false;

/// The channels of source pixels `2x..2x + 2 * LANES` as two registers per
/// channel: pixels from `2x` and from `2x + LANES`.
#[inline(always)]
fn channel_halves<V: U8x>(row: &[u8], x: usize) -> [[V; 3]; 2] {
    let src = &row[6 * x..];
    [V::load3(src), V::load3(&src[3 * V::LANES..])]
}

/// `(top + bottom + 2) >> 2` of two pair sums, narrowed.
#[inline(always)]
fn mean_of_pairs<V: U8x>(top: [V::I16; 2], bottom: [V::I16; 2]) -> V {
    let two = <V::I16 as I16x>::splat(2);
    V::narrow_sat([
        top[0].wrapping_add(bottom[0]).wrapping_add(two).shr::<2>(),
        top[1].wrapping_add(bottom[1]).wrapping_add(two).shr::<2>(),
    ])
}

/// A row kernel: `run` writes `W::LANES` output pixels from pixel `x`.
trait Block {
    fn run<W: U8x>(&mut self, x: usize);
}

/// Runs `block` over `pixels` output pixels in full registers. A ragged end
/// reruns the last register-width span, overlapping the one before it;
/// outputs are pure functions of their inputs, so the rewrite is
/// idempotent. Rows narrower than a register run one lane at a time.
#[inline(always)]
fn for_each_block<V: U8x>(pixels: usize, mut block: impl Block) {
    if pixels < V::LANES {
        for x in 0..pixels {
            block.run::<Lane1>(x);
        }
        return;
    }
    let mut x = 0;
    while x + V::LANES < pixels {
        block.run::<V>(x);
        x += V::LANES;
    }
    block.run::<V>(pixels - V::LANES);
}

/// One-byte area-half row: each output byte is the rounded mean of a 2x2
/// block.
struct AreaLuma<'a> {
    rows: [&'a [u8]; 2],
    dst: &'a mut [u8],
}

impl Block for AreaLuma<'_> {
    #[inline(always)]
    fn run<W: U8x>(&mut self, x: usize) {
        let (top, bottom) = (&self.rows[0][2 * x..], &self.rows[1][2 * x..]);
        let top = W::load(top).pair_sums(W::load(&top[W::LANES..]));
        let bottom = W::load(bottom).pair_sums(W::load(&bottom[W::LANES..]));
        mean_of_pairs::<W>(top, bottom).store(&mut self.dst[x..]);
    }
}

/// Three-byte area-half row.
struct AreaPacked3<'a> {
    rows: [&'a [u8]; 2],
    dst: &'a mut [u8],
}

impl Block for AreaPacked3<'_> {
    #[inline(always)]
    fn run<W: U8x>(&mut self, x: usize) {
        let [top_low, top_high] = channel_halves::<W>(self.rows[0], x);
        let [bottom_low, bottom_high] = channel_halves::<W>(self.rows[1], x);
        let mut out = [W::splat(0); 3];
        for channel in 0..3 {
            out[channel] = mean_of_pairs::<W>(
                top_low[channel].pair_sums(top_high[channel]),
                bottom_low[channel].pair_sums(bottom_high[channel]),
            );
        }
        W::store3(out, &mut self.dst[3 * x..]);
    }
}

/// Three-byte nearest-half row: output pixel `x` is source pixel `2x`.
struct NearestPacked3<'a> {
    src: &'a [u8],
    dst: &'a mut [u8],
}

impl Block for NearestPacked3<'_> {
    #[inline(always)]
    fn run<W: U8x>(&mut self, x: usize) {
        let [low, high] = channel_halves::<W>(self.src, x);
        let mut even = [W::splat(0); 3];
        for channel in 0..3 {
            even[channel] = W::unzip(low[channel], high[channel])[0];
        }
        W::store3(even, &mut self.dst[3 * x..]);
    }
}

/// Runs `block` over `pixels` output pixels and returns the backend.
fn run_row<B: Block>(block: B, pixels: usize) -> CvBackendKind {
    struct Job<B> {
        block: B,
        pixels: usize,
    }
    impl<B: Block> U8Kernel for Job<B> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            for_each_block::<V>(self.pixels, self.block);
        }
    }
    dispatch(Job { block, pixels }).1
}

/// Writes the 2x2 area means of the one-byte `rows` into `dst`.
pub(super) fn area_half_row_luma(rows: [&[u8]; 2], dst: &mut [u8]) -> CvBackendKind {
    let pixels = dst.len();
    run_row(AreaLuma { rows, dst }, pixels)
}

/// Writes the 2x2 area means of `rows` into `dst`, whose three-byte pixels
/// each read two pixels of both rows.
pub(super) fn area_half_row_packed3(rows: [&[u8]; 2], dst: &mut [u8]) -> CvBackendKind {
    let pixels = dst.len() / 3;
    run_row(AreaPacked3 { rows, dst }, pixels)
}

/// Writes every second three-byte pixel of `src` into `dst`.
pub(super) fn nearest_half_row_packed3(src: &[u8], dst: &mut [u8]) -> CvBackendKind {
    let pixels = dst.len() / 3;
    run_row(NearestPacked3 { src, dst }, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pattern(len: usize, seed: usize) -> Vec<u8> {
        (0..len)
            .map(|index| match (index + seed) % 11 {
                0 => 0,
                1 => 255,
                2 => 254,
                3 => 1,
                _ => (index.wrapping_mul(193) ^ seed.wrapping_mul(71)) as u8,
            })
            .collect()
    }

    fn widths() -> impl Iterator<Item = usize> {
        (0..70).chain([127, 128, 129, 255, 257, 640, 1001])
    }

    fn assert_area_means(bpp: usize, run: fn([&[u8]; 2], &mut [u8]) -> CvBackendKind) {
        for width in widths() {
            let (row0, row1) = (pattern(2 * bpp * width, 3), pattern(2 * bpp * width, 8));
            let mut dst = vec![0xa5; bpp * width];
            run([&row0, &row1], &mut dst);
            for (index, &value) in dst.iter().enumerate() {
                let (x, channel) = (index / bpp, index % bpp);
                let at = |row: &[u8], pixel: usize| u16::from(row[bpp * pixel + channel]);
                let sum = at(&row0, 2 * x)
                    + at(&row0, 2 * x + 1)
                    + at(&row1, 2 * x)
                    + at(&row1, 2 * x + 1);
                assert_eq!(value, ((sum + 2) >> 2) as u8, "width {width} byte {index}");
            }
        }
    }

    #[test]
    fn area_half_rows_match_rounded_block_means() {
        assert_area_means(1, area_half_row_luma);
        assert_area_means(3, area_half_row_packed3);
        let (row0, row1) = ([255u8; 192], [255u8; 192]);
        let mut dst = [0u8; 96];
        area_half_row_luma([&row0, &row1], &mut dst);
        area_half_row_packed3([&row0, &row1], &mut dst);
        assert!(dst.iter().all(|&value| value == 255));
    }

    #[test]
    fn nearest_half_rows_match_even_pixels() {
        for width in widths() {
            let src = pattern(6 * width, 5);
            let mut dst = vec![0xa5; 3 * width];
            nearest_half_row_packed3(&src, &mut dst);
            for x in 0..width {
                assert_eq!(
                    &dst[3 * x..3 * x + 3],
                    &src[6 * x..6 * x + 3],
                    "width {width} pixel {x}"
                );
            }
        }
    }
}
