//! Integer 3x3 clamp convolution on the vector layer.
//!
//! Interior columns accumulate `sum += sample * weight` in f32 lanes, then
//! take `sum / divisor` truncated toward zero and add the offset, which is
//! the i32 `(sum / divisor) + offset` of the scalar rows. Every partial sum
//! is an integer below 2^24 in magnitude ([`conv3x3_vector_route`] checks
//! the bound), so the lanes hold it exactly, and the correctly rounded
//! quotient keeps the integer part of the exact quotient. Edge columns stay
//! on the scalar rows.

use crate::lanes::{LaneStep, LumaTaps, run_lanes};
use eidos_frame::vector::{F32Of, F32x, I32Of, I32x, U8Kernel, U8x, dispatch};
use eidos_frame::window_stats::{narrow_quarters, wide_quarters};

/// Whether a 3x3 kernel with `divisor` takes the vector rows. The sums must
/// stay below 2^24 in magnitude for every 8-bit input, the divisor must be
/// non-zero, and the vector layer must be a SIMD backend: the portable
/// arrays keep the scalar rows.
pub(crate) fn conv3x3_vector_route(kernel: &[i16], divisor: i32) -> bool {
    let bound: i64 = kernel
        .iter()
        .map(|weight| i64::from(*weight).abs() * 255)
        .sum();
    divisor != 0 && bound < 1 << 24 && crate::lanes::vector_route(true, false)
}

/// Writes the interior columns `1..width - 1` of one 3x3 output row, where
/// `width` is `dst.len()`. `rows` are the three source rows above, under and
/// at the output row, read under the taps `L`. The edge columns are the
/// caller's. Notes the backend of the interior.
pub(crate) fn conv3x3_interior<L: LumaTaps>(
    kernel: &[i16],
    divisor: i32,
    offset: i32,
    rows: [&[u8]; 3],
    dst: &mut [u8],
) {
    let width = dst.len();
    if width < 3 {
        return;
    }
    let mut weights = [0.0f32; 9];
    for (weight, value) in weights.iter_mut().zip(kernel) {
        *weight = f32::from(*value);
    }
    let (columns, backend) = dispatch(Conv3x3::<L> {
        rows,
        weights,
        divisor: divisor as f32,
        offset,
        dst,
        taps: core::marker::PhantomData,
    });
    // The two edge columns are written by the caller on the scalar rows.
    crate::backend::note_vector_row(backend, width, columns);
}

struct Conv3x3<'a, L> {
    rows: [&'a [u8]; 3],
    weights: [f32; 9],
    divisor: f32,
    offset: i32,
    dst: &'a mut [u8],
    taps: core::marker::PhantomData<L>,
}

impl<L: LumaTaps> LaneStep for Conv3x3<'_, L> {
    /// Output column `x`, whose taps are `x - 1 ..= x + 1`.
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        type F<V> = F32Of<V>;
        type I<V> = I32Of<V>;
        let zero = F::<V>::splat(0.0);
        let [[mut s0, mut s1], [mut s2, mut s3]] = [[zero; 2]; 2];
        for (ky, row) in self.rows.iter().enumerate() {
            for kx in 0..3 {
                let weight = F::<V>::splat(self.weights[ky * 3 + kx]);
                let [[q0, q1], [q2, q3]] = wide_quarters(L::load::<V>(row, x - 1 + kx));
                s0 = s0.add(q0.to_f32().mul(weight));
                s1 = s1.add(q1.to_f32().mul(weight));
                s2 = s2.add(q2.to_f32().mul(weight));
                s3 = s3.add(q3.to_f32().mul(weight));
            }
        }
        let divisor = F::<V>::splat(self.divisor);
        let offset = I::<V>::splat(self.offset);
        let (low, high) = (I::<V>::splat(0), I::<V>::splat(255));
        let quarter = |sum: F<V>| {
            sum.div(divisor)
                .to_i32_trunc()
                .wrapping_add(offset)
                .max(low)
                .min(high)
        };
        narrow_quarters::<V>([[quarter(s0), quarter(s1)], [quarter(s2), quarter(s3)]])
            .store(&mut self.dst[x..x + V::LANES]);
    }
}

impl<L: LumaTaps> U8Kernel for Conv3x3<'_, L> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let end = self.dst.len().saturating_sub(1);
        run_lanes::<V, _>(&mut self, 1, end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::convolution::convolve_3x3_luma_slices_interior;
    use crate::lanes::{NativeTaps, YuyvTaps};

    /// Kernels across the shapes the node and the config allow: the built-in
    /// smoothing, sharpen, Laplacian and emboss weights, a negative divisor,
    /// and large weights up to the exactness bound.
    fn kernels() -> Vec<(Vec<i16>, i32, i32)> {
        vec![
            (vec![1, 2, 1, 2, 4, 2, 1, 2, 1], 16, 0),
            (vec![1, 1, 1, 1, 1, 1, 1, 1, 1], 9, 0),
            (vec![0, 1, 0, 1, -4, 1, 0, 1, 0], 1, 128),
            (vec![-2, -1, 0, -1, 1, 1, 0, 1, 2], 1, -255),
            (vec![0, -1, 0, -1, 5, -1, 0, -1, 0], 1, 255),
            (vec![-7000, 3000, 1234, -1, 0, 5000, 77, -2048, 999], -3, 17),
        ]
    }

    /// Luma samples with the edge values and some noise, `width` long.
    fn luma(width: usize, row: usize) -> Vec<u8> {
        (0..width)
            .map(|x| match (x + row) % 7 {
                0 => 0,
                1 => 255,
                _ => (x * 37 + row * 11 + width) as u8,
            })
            .collect()
    }

    #[test]
    fn native_interiors_match_the_scalar_rows_for_every_tail_and_kernel() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.convolve_luma",
                    daedalus_accel::Backend::Neon32,
                ),
                ("eidos.filter.convolve_luma", daedalus_accel::Backend::Rvv),
                (
                    "eidos.filter.convolve_luma",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.convolve_luma",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.convolve_luma",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for (kernel, divisor, offset) in kernels() {
                    for width in (0..70).chain([257, 1000]) {
                        let (a, b, c) = (luma(width, 0), luma(width, 1), luma(width, 2));
                        let mut dst = vec![0xA5; width];
                        conv3x3_interior::<NativeTaps>(
                            &kernel,
                            divisor,
                            offset,
                            [&a, &b, &c],
                            &mut dst,
                        );
                        for x in 1..width.saturating_sub(1) {
                            let expected = convolve_3x3_luma_slices_interior(
                                &a, &b, &c, x, &kernel, divisor, offset,
                            );
                            assert_eq!(dst[x], expected, "width={width} x={x} d={divisor}");
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn yuyv_interiors_match_the_scalar_rows_for_every_tail_and_kernel() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.convolve_luma",
                    daedalus_accel::Backend::Neon32,
                ),
                ("eidos.filter.convolve_luma", daedalus_accel::Backend::Rvv),
                (
                    "eidos.filter.convolve_luma",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.convolve_luma",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.convolve_luma",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for (kernel, divisor, offset) in kernels() {
                    for width in (0..70).chain([257, 1000]) {
                        let yuyv = |row: usize| -> Vec<u8> {
                            let y = luma(width, row);
                            (0..2 * width)
                                .map(|i| {
                                    if i % 2 == 0 {
                                        y[i / 2]
                                    } else {
                                        (i * 13 + row) as u8
                                    }
                                })
                                .collect()
                        };
                        let (raw_a, raw_b, raw_c) = (yuyv(0), yuyv(1), yuyv(2));
                        let (a, b, c) = (luma(width, 0), luma(width, 1), luma(width, 2));
                        let mut dst = vec![0xA5; width];
                        conv3x3_interior::<YuyvTaps>(
                            &kernel,
                            divisor,
                            offset,
                            [&raw_a, &raw_b, &raw_c],
                            &mut dst,
                        );
                        for x in 1..width.saturating_sub(1) {
                            let expected = convolve_3x3_luma_slices_interior(
                                &a, &b, &c, x, &kernel, divisor, offset,
                            );
                            assert_eq!(dst[x], expected, "width={width} x={x} d={divisor}");
                        }
                    }
                }
            },
        );
    }
}
