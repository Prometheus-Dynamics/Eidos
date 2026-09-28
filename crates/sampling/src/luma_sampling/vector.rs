//! Half-pixel bilinear luma rows on the shared vector lanes.

use eidos_core::CvBackendKind;
use eidos_frame::vector::{I16x, Lane1, U8Kernel, U8x, dispatch};

/// Writes `dst[x] = (row0[x] + row0[x + 1] + row1[x] + row1[x + 1] + 2) >> 2`,
/// the bilinear sample at `(x + 0.5, y + 0.5)`, and returns the backend that
/// wrote it. Both rows must hold `dst.len() + 1` bytes.
pub(super) fn fill_linear_half_luma_row(row0: &[u8], row1: &[u8], dst: &mut [u8]) -> CvBackendKind {
    struct Row<'a> {
        rows: [&'a [u8]; 2],
        dst: &'a mut [u8],
    }
    impl U8Kernel for Row<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let len = self.dst.len();
            let full = len / V::LANES * V::LANES;
            for x in (0..full).step_by(V::LANES) {
                block::<V>(self.rows, x).store(&mut self.dst[x..]);
            }
            for x in full..len {
                self.dst[x] = block::<Lane1>(self.rows, x).0;
            }
        }
    }
    dispatch(Row {
        rows: [row0, row1],
        dst,
    })
    .1
}

/// The rounded mean of each 2x2 block whose top-left pixel is in
/// `x..x + LANES`.
#[inline(always)]
fn block<V: U8x>([row0, row1]: [&[u8]; 2], x: usize) -> V {
    let [a0, a1] = V::load(&row0[x..]).widen();
    let [b0, b1] = V::load(&row0[x + 1..]).widen();
    let [c0, c1] = V::load(&row1[x..]).widen();
    let [d0, d1] = V::load(&row1[x + 1..]).widen();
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

#[cfg(test)]
mod tests {
    use super::super::fill_luma_remap_bilinear_clamp_scalar_row;
    use super::*;
    use crate::RemapPoint;

    fn row(len: usize, seed: usize) -> Vec<u8> {
        (0..len)
            .map(|index| match (index * 5 + seed) % 9 {
                0 => 0,
                1 => 255,
                2 => 254,
                3 => 1,
                _ => (index.wrapping_mul(151) ^ seed.wrapping_mul(37)) as u8,
            })
            .collect()
    }

    #[test]
    fn half_pixel_rows_match_scalar_bilinear_samples() {
        for width in (0..70).chain([127, 128, 129, 255, 257, 1001]) {
            for seed in 0..3 {
                let (row0, row1) = (row(width + 1, seed), row(width + 1, seed + 7));
                let map: Vec<RemapPoint> = (0..width)
                    .map(|x| RemapPoint {
                        x: x as f32 + 0.5,
                        y: 3.5,
                    })
                    .collect();
                let mut expected = vec![0u8; width];
                fill_luma_remap_bilinear_clamp_scalar_row(
                    &row0,
                    &row1,
                    width + 1,
                    &map,
                    &mut expected,
                    3.0,
                )
                .expect("scalar half-pixel row");
                let mut actual = vec![0xa5; width];
                fill_linear_half_luma_row(&row0, &row1, &mut actual);
                assert_eq!(actual, expected, "width {width} seed {seed}");
            }
        }
    }

    /// Every 2x2 sum `0..=1020` rounds like the scalar sample.
    #[test]
    fn half_pixel_rounding_matches_every_block_sum() {
        let blocks: Vec<[u8; 4]> = (0..=1020u16)
            .map(|sum| {
                let mut block = [0u8; 4];
                let mut rest = sum;
                for value in &mut block {
                    *value = rest.min(255) as u8;
                    rest -= u16::from(*value);
                }
                block
            })
            .collect();
        let row0: Vec<u8> = blocks
            .iter()
            .flat_map(|block| [block[0], block[1]])
            .collect();
        let row1: Vec<u8> = blocks
            .iter()
            .flat_map(|block| [block[2], block[3]])
            .collect();
        let mut actual = vec![0u8; row0.len() - 1];
        fill_linear_half_luma_row(&row0, &row1, &mut actual);
        for (index, block) in blocks.iter().enumerate() {
            let sum: u16 = block.iter().map(|&value| u16::from(value)).sum();
            let sample = (f32::from(sum) / 4.0).round() as u8;
            assert_eq!(actual[2 * index], sample, "sum {sum}");
        }
    }
}
