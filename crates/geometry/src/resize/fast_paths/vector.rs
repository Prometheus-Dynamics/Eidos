//! Half-size rows of three-byte pixels on the shared vector lanes.
//!
//! Output pixel `x` reads source pixels `2x` and `2x + 1`. The kernels split
//! channels with `load3`, then the even and odd pixels of each channel with
//! `load2`, and run on the backend [`dispatch`] selects. They win only where
//! both splits are native shuffles (AVX2, NEON): elsewhere, and for one- and
//! four-byte pixels, the word and SSE2 rows in `fast_paths` measured faster
//! (four-byte area and nearest rows 1.1-1.5x slower on AVX2; one-byte area
//! rows 1.2x slower than the SSE2 pair sums, which never deinterleave).

use eidos_core::CvBackendKind;
use eidos_frame::vector::{I16x, Lane1, U8Kernel, U8x, dispatch};

/// The channels of the even and odd source pixels of output pixels
/// `x..x + LANES`.
#[inline(always)]
fn pixel_pairs<V: U8x>(row: &[u8], x: usize) -> [[V; 3]; 2] {
    let src = &row[6 * x..];
    let (low, high) = (V::load3(src), V::load3(&src[3 * V::LANES..]));
    // Each channel's `2 * LANES` consecutive pixels, split by parity. The
    // round trip through the stack forwards whole stores to whole loads.
    let mut pairs = [[V::splat(0); 3]; 2];
    let mut plane = [0u8; 64];
    for channel in 0..3 {
        low[channel].store(&mut plane);
        high[channel].store(&mut plane[V::LANES..]);
        let [even, odd] = V::load2(&plane);
        pairs[0][channel] = even;
        pairs[1][channel] = odd;
    }
    pairs
}

/// `(a + b + c + d + 2) >> 2` per lane.
#[inline(always)]
fn mean4<V: U8x>(a: V, b: V, c: V, d: V) -> V {
    let ([a0, a1], [b0, b1]) = (a.widen(), b.widen());
    let ([c0, c1], [d0, d1]) = (c.widen(), d.widen());
    let two = <V::I16 as I16x>::splat(2);
    V::narrow_sat([
        a0.wrapping_add(b0)
            .wrapping_add(c0.wrapping_add(d0))
            .wrapping_add(two)
            .shr::<2>(),
        a1.wrapping_add(b1)
            .wrapping_add(c1.wrapping_add(d1))
            .wrapping_add(two)
            .shr::<2>(),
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

/// Area-half row: each output pixel is the rounded mean of a 2x2 block.
struct AreaHalf<'a> {
    rows: [&'a [u8]; 2],
    dst: &'a mut [u8],
}

impl Block for AreaHalf<'_> {
    #[inline(always)]
    fn run<W: U8x>(&mut self, x: usize) {
        let [top_even, top_odd] = pixel_pairs::<W>(self.rows[0], x);
        let [bottom_even, bottom_odd] = pixel_pairs::<W>(self.rows[1], x);
        let mut out = [W::splat(0); 3];
        for channel in 0..3 {
            out[channel] = mean4(
                top_even[channel],
                top_odd[channel],
                bottom_even[channel],
                bottom_odd[channel],
            );
        }
        W::store3(out, &mut self.dst[3 * x..]);
    }
}

/// Nearest-half row: output pixel `x` is source pixel `2x`.
struct NearestHalf<'a> {
    src: &'a [u8],
    dst: &'a mut [u8],
}

impl Block for NearestHalf<'_> {
    #[inline(always)]
    fn run<W: U8x>(&mut self, x: usize) {
        let [even, _] = pixel_pairs::<W>(self.src, x);
        W::store3(even, &mut self.dst[3 * x..]);
    }
}

/// Runs `block` over the whole three-byte pixels of a `dst_len`-byte row
/// where channel splits are native; returns the backend, or `None` without
/// writing.
fn run_row<B: Block>(block: B, dst_len: usize) -> Option<CvBackendKind> {
    struct Job<B> {
        block: B,
        pixels: usize,
    }
    impl<B: Block> U8Kernel for Job<B> {
        type Output = bool;
        #[inline(always)]
        fn run<V: U8x>(self) -> bool {
            if !V::FAST_CHANNEL_SPLIT {
                return false;
            }
            for_each_block::<V>(self.pixels, self.block);
            true
        }
    }
    let (ran, backend) = dispatch(Job {
        block,
        pixels: dst_len / 3,
    });
    ran.then_some(backend)
}

/// Writes the 2x2 area means of `rows` into `dst`, whose three-byte pixels
/// each read two pixels of both rows.
pub(super) fn area_half_row_packed3(rows: [&[u8]; 2], dst: &mut [u8]) -> Option<CvBackendKind> {
    let dst_len = dst.len();
    run_row(AreaHalf { rows, dst }, dst_len)
}

/// Writes every second three-byte pixel of `src` into `dst`.
pub(super) fn nearest_half_row_packed3(src: &[u8], dst: &mut [u8]) -> Option<CvBackendKind> {
    let dst_len = dst.len();
    run_row(NearestHalf { src, dst }, dst_len)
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

    #[test]
    fn area_half_rows_match_rounded_block_means() {
        for width in widths() {
            let (row0, row1) = (pattern(6 * width, 3), pattern(6 * width, 8));
            let mut dst = vec![0xa5; 3 * width];
            if area_half_row_packed3([&row0, &row1], &mut dst).is_none() {
                assert!(dst.iter().all(|&value| value == 0xa5));
                continue;
            }
            for (index, &value) in dst.iter().enumerate() {
                let (x, channel) = (index / 3, index % 3);
                let at = |row: &[u8], pixel: usize| u16::from(row[3 * pixel + channel]);
                let sum = at(&row0, 2 * x)
                    + at(&row0, 2 * x + 1)
                    + at(&row1, 2 * x)
                    + at(&row1, 2 * x + 1);
                assert_eq!(value, ((sum + 2) >> 2) as u8, "width {width} byte {index}");
            }
        }
    }

    #[test]
    fn nearest_half_rows_match_even_pixels() {
        for width in widths() {
            let src = pattern(6 * width, 5);
            let mut dst = vec![0xa5; 3 * width];
            if nearest_half_row_packed3(&src, &mut dst).is_none() {
                assert!(dst.iter().all(|&value| value == 0xa5));
                continue;
            }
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
