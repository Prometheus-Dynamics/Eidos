//! Arbitrary f32 kernels on the vector layer.
//!
//! Interior output columns, whose taps all fall inside the row, accumulate
//! `sum += sample * weight` in f32 lanes in the scalar row-major tap order,
//! then map `sum.mul_add(scale, offset)` with the fused [`F32x::mul_add`] and
//! round and clamp it exactly like `round().clamp(0.0, 255.0) as u8`. Border
//! columns stay on the scalar rows.

use crate::F32KernelConfig;
use crate::lanes::{LaneStep, LumaTaps, NativeTaps, YuyvTaps, round_to_u8, run_lanes};
use eidos_frame::vector::{F32Of, F32x, I32x, U8Kernel, U8x, dispatch};
use eidos_frame::window_stats::{narrow_quarters, wide_quarters};

/// Kernel rows the vector route takes; taller kernels stay scalar.
pub(crate) const MAX_VECTOR_ROWS: usize = 16;

/// Whether `config`'s interior columns run on the vector layer. Every
/// backend takes it: a generic 3x3 kernel at 1080p measured 0.09x of the
/// scalar rows with AVX2, 0.35x on `wide` and 0.42x on the portable arrays
/// (x86-64 host), and 0.23x with NEON and 0.30x on `wide` and the arrays on
/// the CM5. Kernels whose weighted sums could overflow to infinity (and so
/// to NaN) stay scalar: the lanes' min/max clamp is unspecified for NaN.
pub(crate) fn f32_vector_route(config: &F32KernelConfig) -> bool {
    let bound: f64 = config
        .kernel
        .iter()
        .map(|weight| f64::from(weight.abs()) * 255.0)
        .sum();
    config.height <= MAX_VECTOR_ROWS && bound < f64::from(f32::MAX) / 2.0
}

/// The output columns whose taps all fall inside a row `width` long.
pub(crate) fn interior_columns(config: &F32KernelConfig, width: usize) -> core::ops::Range<usize> {
    let right = config.width - 1 - config.anchor_x;
    let end = width.saturating_sub(right);
    config.anchor_x.min(end)..end
}

/// Writes the interior columns of one output row of native luma. `rows` are
/// the clamped source rows under the kernel, each `width` long, and `dst` is
/// the output row. Notes the backend of the interior and returns its range.
pub(crate) fn convolve_f32_interior(
    config: &F32KernelConfig,
    rows: &[&[u8]],
    dst: &mut [u8],
) -> core::ops::Range<usize> {
    convolve_f32_interior_taps::<NativeTaps>(config, rows, dst)
}

/// [`convolve_f32_interior`] for YUYV rows: `rows` are the raw `2 * width`
/// byte rows, and their luma is read in place from the even bytes.
pub(crate) fn convolve_f32_interior_yuyv(
    config: &F32KernelConfig,
    rows: &[&[u8]],
    dst: &mut [u8],
) -> core::ops::Range<usize> {
    convolve_f32_interior_taps::<YuyvTaps>(config, rows, dst)
}

fn convolve_f32_interior_taps<L: LumaTaps>(
    config: &F32KernelConfig,
    rows: &[&[u8]],
    dst: &mut [u8],
) -> core::ops::Range<usize> {
    let width = dst.len();
    let interior = interior_columns(config, width);
    if interior.is_empty() {
        return interior;
    }
    let taps_start = interior.start - config.anchor_x;
    let mut shifted: [&[u8]; MAX_VECTOR_ROWS] = [&[]; MAX_VECTOR_ROWS];
    for (view, row) in shifted.iter_mut().zip(rows) {
        let end = (width * L::STRIDE).min(row.len());
        *view = &row[taps_start * L::STRIDE..end];
    }
    let (columns, backend) = dispatch(Interior::<L> {
        rows: &shifted[..rows.len()],
        kernel: &config.kernel,
        kernel_width: config.width,
        scale: config.scale,
        offset: config.offset,
        dst: &mut dst[interior.clone()],
        taps: core::marker::PhantomData,
    });
    crate::backend::note_vector_row(backend, interior.len(), columns);
    interior
}

struct Interior<'a, L> {
    /// Source rows starting at the first interior column's leftmost tap.
    rows: &'a [&'a [u8]],
    kernel: &'a [f32],
    kernel_width: usize,
    scale: f32,
    offset: f32,
    dst: &'a mut [u8],
    taps: core::marker::PhantomData<L>,
}

impl<L: LumaTaps> LaneStep for Interior<'_, L> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        type F<V> = F32Of<V>;
        let zero = F::<V>::splat(0.0);
        let [[mut s0, mut s1], [mut s2, mut s3]] = [[zero; 2]; 2];
        for (ky, row) in self.rows.iter().enumerate() {
            let weights = &self.kernel[ky * self.kernel_width..][..self.kernel_width];
            for (kx, &weight) in weights.iter().enumerate() {
                let weight = F::<V>::splat(weight);
                let [[q0, q1], [q2, q3]] = wide_quarters(L::load::<V>(row, x + kx));
                s0 = s0.add(q0.to_f32().mul(weight));
                s1 = s1.add(q1.to_f32().mul(weight));
                s2 = s2.add(q2.to_f32().mul(weight));
                s3 = s3.add(q3.to_f32().mul(weight));
            }
        }
        let (scale, offset) = (F::<V>::splat(self.scale), F::<V>::splat(self.offset));
        narrow_quarters::<V>([
            [
                round_to_u8(s0.mul_add(scale, offset)),
                round_to_u8(s1.mul_add(scale, offset)),
            ],
            [
                round_to_u8(s2.mul_add(scale, offset)),
                round_to_u8(s3.mul_add(scale, offset)),
            ],
        ])
        .store(&mut self.dst[x..x + V::LANES]);
    }
}

impl<L: LumaTaps> U8Kernel for Interior<'_, L> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let count = self.dst.len();
        run_lanes::<V, _>(&mut self, 0, count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BorderMode;

    fn scalar(config: &F32KernelConfig, rows: &[Vec<u8>], x: usize) -> u8 {
        let mut sum = 0.0f32;
        for (ky, row) in rows.iter().enumerate() {
            for kx in 0..config.width {
                sum += f32::from(row[x + kx - config.anchor_x])
                    * config.kernel[ky * config.width + kx];
            }
        }
        sum.mul_add(config.scale, config.offset)
            .round()
            .clamp(0.0, 255.0) as u8
    }

    #[test]
    fn yuyv_interiors_match_the_scalar_f32_sum_for_every_tail() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.convolve_luma_f32",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.filter.convolve_luma_f32",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.filter.convolve_luma_f32",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.convolve_luma_f32",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.convolve_luma_f32",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                let kernels: [(usize, usize, usize, Vec<f32>, f32, f32); 3] = [
                    (
                        3,
                        3,
                        1,
                        vec![0.1, 0.2, 0.1, 0.2, 0.4, 0.2, 0.1, 0.2, 0.1],
                        1.0,
                        0.0,
                    ),
                    (3, 3, 1, vec![1.0 / 9.0; 9], 1.0, -3.5),
                    (3, 1, 2, vec![-1.5, 2.25, 0.5], 0.75, 127.5),
                ];
                for (width_k, height_k, anchor_x, kernel, scale, offset) in kernels {
                    let config = F32KernelConfig {
                        kernel,
                        width: width_k,
                        height: height_k,
                        anchor_x,
                        anchor_y: 0,
                        scale,
                        offset,
                        border: BorderMode::Clamp,
                    };
                    for width in (0..70).chain([257, 1000]) {
                        // Luma per row, interleaved with chroma bytes into YUYV rows.
                        let luma: Vec<Vec<u8>> = (0..height_k)
                            .map(|k| {
                                (0..width)
                                    .map(|x| match (x + k) % 7 {
                                        0 => 0,
                                        1 => 255,
                                        _ => (x * 37 + k * 11 + width) as u8,
                                    })
                                    .collect()
                            })
                            .collect();
                        let yuyv: Vec<Vec<u8>> = luma
                            .iter()
                            .map(|row| {
                                (0..2 * width)
                                    .map(|i| {
                                        if i % 2 == 0 {
                                            row[i / 2]
                                        } else {
                                            (i * 29) as u8
                                        }
                                    })
                                    .collect()
                            })
                            .collect();
                        let views: Vec<&[u8]> = yuyv.iter().map(Vec::as_slice).collect();
                        let mut dst = vec![0xA5; width];
                        let interior = convolve_f32_interior_yuyv(&config, &views, &mut dst);
                        for x in interior {
                            assert_eq!(dst[x], scalar(&config, &luma, x), "width={width} x={x}");
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn vector_interiors_match_the_scalar_f32_sum_for_every_tail() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.convolve_luma_f32",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.filter.convolve_luma_f32",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.filter.convolve_luma_f32",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.convolve_luma_f32",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.convolve_luma_f32",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                let kernels: [(usize, usize, usize, Vec<f32>, f32, f32); 4] = [
                    (
                        3,
                        3,
                        1,
                        vec![0.1, 0.2, 0.1, 0.2, 0.4, 0.2, 0.1, 0.2, 0.1],
                        1.0,
                        0.0,
                    ),
                    (3, 1, 2, vec![-1.5, 2.25, 0.5], 0.75, 127.5),
                    (
                        5,
                        2,
                        0,
                        (0..10).map(|i| (i as f32 - 4.5) * 0.37).collect(),
                        1.3,
                        -0.5,
                    ),
                    (1, 1, 0, vec![1.0], 1.0, 0.5),
                ];
                for (width_k, height_k, anchor_x, kernel, scale, offset) in kernels {
                    let config = F32KernelConfig {
                        kernel,
                        width: width_k,
                        height: height_k,
                        anchor_x,
                        anchor_y: 0,
                        scale,
                        offset,
                        border: BorderMode::Clamp,
                    };
                    for width in (0..70).chain([257, 1000]) {
                        let rows: Vec<Vec<u8>> = (0..height_k)
                            .map(|k| {
                                (0..width)
                                    .map(|x| match (x + k) % 7 {
                                        0 => 0,
                                        1 => 255,
                                        _ => (x * 37 + k * 11 + width) as u8,
                                    })
                                    .collect()
                            })
                            .collect();
                        let views: Vec<&[u8]> = rows.iter().map(Vec::as_slice).collect();
                        let mut dst = vec![0xA5; width];
                        let interior = convolve_f32_interior(&config, &views, &mut dst);
                        for x in interior {
                            assert_eq!(dst[x], scalar(&config, &rows, x), "width={width} x={x}");
                        }
                    }
                }
            },
        );
    }
}
