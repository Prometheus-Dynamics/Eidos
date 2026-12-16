//! Half-pixel bilinear luma rows on the shared vector lanes.

use crate::RemapPoint;
use eidos_core::CvBackendKind;
use eidos_frame::vector::{F32Of, F32x, I16x, I32Of, I32x, Lane1, U8Kernel, U8x, dispatch};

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

/// Coordinates below this magnitude floor exactly through `i32` truncation
/// and keep every intermediate of the bilinear sample in range.
pub(super) const LANE_COORDINATE_LIMIT: f32 = 8_388_608.0;

/// The bilinear Clamp samples at `map` between `row0` and `row1`, whose
/// points all lie in the source rows `y_floor` and `y_floor + 1`, and
/// returns the backend that wrote them. Every `map` x must be below
/// [`LANE_COORDINATE_LIMIT`] in magnitude, and the rows hold `width > 0`
/// pixels.
///
/// The same `f32` operations as the scalar row, in the same order: fused
/// `mul_add` stages, then `round` (ties away from zero) and the clamp. Only
/// the four taps are gathered lane by lane.
pub(super) fn fill_linear_clamp_row(
    [row0, row1]: [&[u8]; 2],
    width: usize,
    map: &[RemapPoint],
    y_floor: f32,
    dst: &mut [u8],
) -> CvBackendKind {
    struct Row<'a> {
        rows: [&'a [u8]; 2],
        limit: i32,
        map: &'a [RemapPoint],
        y_floor: f32,
        dst: &'a mut [u8],
    }
    impl U8Kernel for Row<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let len = self.dst.len().min(self.map.len());
            let full = len / V::LANES * V::LANES;
            for x in (0..full).step_by(V::LANES) {
                bilinear_block::<V>(&self, x).store(&mut self.dst[x..]);
            }
            for x in full..len {
                self.dst[x] = bilinear_block::<Lane1>(&self, x).0;
            }
        }
    }
    /// The samples of points `x..x + LANES`.
    #[inline(always)]
    fn bilinear_block<V: U8x>(row: &Row<'_>, x: usize) -> V {
        let (mut xs, mut ys) = ([0f32; 32], [0f32; 32]);
        for (lane, point) in row.map[x..x + V::LANES].iter().enumerate() {
            xs[lane] = point.x;
            ys[lane] = point.y;
        }
        let [[x0, x1], [x2, x3]] = V::load_f32_wide(&xs);
        let [[y0, y1], [y2, y3]] = V::load_f32_wide(&ys);
        V::narrow_sat([
            I16x::narrow_sat([sample::<V>(row, x0, y0), sample::<V>(row, x1, y1)]),
            I16x::narrow_sat([sample::<V>(row, x2, y2), sample::<V>(row, x3, y3)]),
        ])
    }
    /// One quarter of samples, as `i32` in `0..=255`.
    #[inline(always)]
    fn sample<V: U8x>(row: &Row<'_>, x: F32Of<V>, y: F32Of<V>) -> I32Of<V> {
        type F<V> = F32Of<V>;
        type I<V> = I32Of<V>;
        // `floor`: truncation, one lower where it rounded up. Masks are -1.
        let truncated = x.to_i32_trunc();
        let floor = truncated.wrapping_add(truncated.to_f32().gt_mask(x));
        let fx = x.sub(floor.to_f32());
        let fy = y.sub(F::<V>::splat(row.y_floor));
        let (zero, last) = (I::<V>::splat(0), I::<V>::splat(row.limit));
        let x0 = floor.max(zero).min(last);
        let x1 = floor.wrapping_add(I::<V>::splat(1)).max(zero).min(last);
        let [row0, row1] = row.rows;
        let p00 = I::<V>::gather_u8(row0, x0).to_f32();
        let p10 = I::<V>::gather_u8(row0, x1).to_f32();
        let p01 = I::<V>::gather_u8(row1, x0).to_f32();
        let p11 = I::<V>::gather_u8(row1, x1).to_f32();
        let one = F::<V>::splat(1.0);
        let wx = one.sub(fx);
        let top = p00.mul_add(wx, p10.mul(fx));
        let bottom = p01.mul_add(wx, p11.mul(fx));
        top.mul_add(one.sub(fy), bottom.mul(fy))
            .round_half_away()
            .max(zero)
            .min(I::<V>::splat(255))
    }
    dispatch(Row {
        rows: [&row0[..width], &row1[..width]],
        limit: width as i32 - 1,
        map,
        y_floor,
        dst,
    })
    .1
}

/// The bilinear Clamp samples at points `(xs[i], ys[i])` of a tight
/// `width` x `height` luma `plane`, and the backend that wrote them. Every
/// coordinate must be below [`LANE_COORDINATE_LIMIT`] in magnitude, the
/// plane non-empty, no larger than `i32::MAX` bytes and no wider or taller
/// than 2^23.
///
/// The same `f32` operations as [`crate::sample_luma_bilinear`], in the same
/// order; only the four taps are gathered lane by lane.
pub(super) fn sample_bilinear_clamp_points(
    plane: &[u8],
    [width, height]: [usize; 2],
    [xs, ys]: [&[f32]; 2],
    dst: &mut [u8],
) -> CvBackendKind {
    struct Points<'a> {
        plane: &'a [u8],
        width: i32,
        last: [i32; 2],
        coordinates: [&'a [f32]; 2],
        dst: &'a mut [u8],
    }
    impl U8Kernel for Points<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let len = self.dst.len().min(self.coordinates[0].len());
            let full = len / V::LANES * V::LANES;
            for x in (0..full).step_by(V::LANES) {
                points_block::<V>(&self, x).store(&mut self.dst[x..]);
            }
            for x in full..len {
                self.dst[x] = points_block::<Lane1>(&self, x).0;
            }
        }
    }
    /// The samples of points `x..x + LANES`.
    #[inline(always)]
    fn points_block<V: U8x>(points: &Points<'_>, x: usize) -> V {
        let [[x0, x1], [x2, x3]] = V::load_f32_wide(&points.coordinates[0][x..]);
        let [[y0, y1], [y2, y3]] = V::load_f32_wide(&points.coordinates[1][x..]);
        V::narrow_sat([
            I16x::narrow_sat([
                point_samples::<V>(points, x0, y0),
                point_samples::<V>(points, x1, y1),
            ]),
            I16x::narrow_sat([
                point_samples::<V>(points, x2, y2),
                point_samples::<V>(points, x3, y3),
            ]),
        ])
    }
    /// The floor of each lane and its fraction; masks are -1.
    #[inline(always)]
    fn floor<V: U8x>(value: F32Of<V>) -> (I32Of<V>, F32Of<V>) {
        let truncated = value.to_i32_trunc();
        let floor = truncated.wrapping_add(truncated.to_f32().gt_mask(value));
        (floor, value.sub(floor.to_f32()))
    }
    /// One quarter of samples, as `i32`; the narrows clamp to `0..=255`.
    #[inline(always)]
    fn point_samples<V: U8x>(points: &Points<'_>, x: F32Of<V>, y: F32Of<V>) -> I32Of<V> {
        type F<V> = F32Of<V>;
        type I<V> = I32Of<V>;
        let ((floor_x, fx), (floor_y, fy)) = (floor::<V>(x), floor::<V>(y));
        let (zero, one) = (I::<V>::splat(0), I::<V>::splat(1));
        let [last_x, last_y] = [I::<V>::splat(points.last[0]), I::<V>::splat(points.last[1])];
        let x0 = floor_x.max(zero).min(last_x);
        let x1 = floor_x.wrapping_add(one).max(zero).min(last_x);
        let width = I::<V>::splat(points.width);
        let row0 = floor_y.max(zero).min(last_y).wrapping_mul(width);
        let row1 = floor_y
            .wrapping_add(one)
            .max(zero)
            .min(last_y)
            .wrapping_mul(width);
        let plane = points.plane;
        let p00 = I::<V>::gather_u8(plane, row0.wrapping_add(x0)).to_f32();
        let p10 = I::<V>::gather_u8(plane, row0.wrapping_add(x1)).to_f32();
        let p01 = I::<V>::gather_u8(plane, row1.wrapping_add(x0)).to_f32();
        let p11 = I::<V>::gather_u8(plane, row1.wrapping_add(x1)).to_f32();
        let one = F::<V>::splat(1.0);
        let inverse_x = one.sub(fx);
        let top = p00.mul_add(inverse_x, p10.mul(fx));
        let bottom = p01.mul_add(inverse_x, p11.mul(fx));
        top.mul_add(one.sub(fy), bottom.mul(fy)).round_half_away()
    }
    dispatch(Points {
        plane,
        width: width as i32,
        last: [width as i32 - 1, height as i32 - 1],
        coordinates: [xs, ys],
        dst,
    })
    .1
}

#[cfg(test)]
mod tests {
    use super::super::fill_luma_remap_bilinear_clamp_scalar_row;
    use super::*;

    /// Points spread over and past both edges, at fractions that include
    /// exact halves and quarters, and at the lane limit.
    fn points(width: usize, seed: usize) -> Vec<RemapPoint> {
        (0..width)
            .map(|x| {
                let step = (x * 37 + seed * 11) % 23;
                let fraction = [0.0, 0.25, 0.5, 0.75, 0.125, 0.999_999, 0.3][step % 7];
                let base = x as f32 * 1.5 - 7.0 + (step as f32) - 11.0;
                let px = match (x + seed) % 29 {
                    0 => -LANE_COORDINATE_LIMIT + 1.0,
                    1 => LANE_COORDINATE_LIMIT - 1.0,
                    _ => base + fraction,
                };
                RemapPoint {
                    x: px,
                    y: 4.0 + [0.0, 0.5, 0.25, 0.9][(x + seed) % 4],
                }
            })
            .collect()
    }

    #[test]
    fn bilinear_rows_match_the_scalar_row_at_every_tail() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.sampling.sample_remap_linear",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.sampling.sample_remap_linear",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.sampling.sample_remap_linear",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.sampling.sample_remap_linear",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.sampling.sample_remap_linear",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for width in (1..70).chain([127, 128, 129, 255, 257, 1001]) {
                    for seed in 0..4 {
                        let (row0, row1) = (row(width, seed), row(width, seed + 5));
                        let map = points(width, seed);
                        let mut expected = vec![0u8; width];
                        fill_luma_remap_bilinear_clamp_scalar_row(
                            &row0,
                            &row1,
                            width,
                            &map,
                            &mut expected,
                            4.0,
                        )
                        .expect("scalar row");
                        let mut actual = vec![0xa5; width];
                        fill_linear_clamp_row([&row0, &row1], width, &map, 4.0, &mut actual);
                        assert_eq!(actual, expected, "width {width} seed {seed}");
                    }
                }
            },
        );
    }

    /// Lanes against the scalar row on a 1080p row of a shear; the minimum
    /// of each is printed. `cargo test --release -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing"]
    #[allow(clippy::print_stdout, reason = "the timing report")]
    fn time_bilinear_lanes_against_the_scalar_row() {
        let width = 1920;
        let (row0, row1) = (row(width, 1), row(width, 2));
        let map: Vec<RemapPoint> = (0..width)
            .map(|x| RemapPoint {
                x: x as f32 * 0.9 + 3.3,
                y: 4.4,
            })
            .collect();
        let mut dst = vec![0u8; width];
        let mut best = [u128::MAX; 2];
        for _ in 0..300 {
            for (route, best) in best.iter_mut().enumerate() {
                let start = std::time::Instant::now();
                for _ in 0..8 {
                    if route == 0 {
                        fill_luma_remap_bilinear_clamp_scalar_row(
                            &row0, &row1, width, &map, &mut dst, 4.0,
                        )
                        .expect("scalar row");
                    } else {
                        fill_linear_clamp_row([&row0, &row1], width, &map, 4.0, &mut dst);
                    }
                }
                *best = (*best).min(start.elapsed().as_nanos() / 8);
            }
        }
        println!("bilinear ns/row: scalar {} lanes {}", best[0], best[1]);
    }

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
