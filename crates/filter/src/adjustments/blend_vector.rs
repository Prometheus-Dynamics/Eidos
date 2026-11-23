//! Unsharp mask and high-boost blends of a 3x3 clamp Gaussian on the vector
//! layer.
//!
//! Each output register sums its 3x3 binomial window straight from three
//! source rows in 16-bit lanes (`h = a + 2b + c` per row, then
//! `(h0 + 2 h1 + h2 + 8) >> 4`) and blends the blur with the centre pixel
//! using the exact fixed-point rules of [`GaussianBlendLinearMode`]. The
//! first and last columns clamp their taps and run as scalar code.

use super::baseline::{GaussianBlendLinearMode, blend_gaussian_linear_value};
use crate::lanes::{LaneStep, run_lanes, shifted_views};
use eidos_core::CvBackendKind;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::backend_tally::tally;
use eidos_frame::row_execution;
use eidos_frame::vector::{I16x, U8Kernel, U8x, dispatch};

/// Whether this frame blends on the vector layer. With x86 and NEON lanes
/// it replaces the hand-written SSE2/NEON rows over the `u16` ring (AVX2
/// measured 0.75-0.78x of them, NEON tied at 0.97-1.01x on the CM5). `wide`
/// measured 0.61-0.73x of the scalar rows on an x86-64 host but 1.12-1.35x
/// on the CM5, and the portable arrays 5x slower for unsharp amount 0.75.
pub(crate) fn vector_blend() -> bool {
    crate::lanes::vector_route(!cfg!(target_arch = "aarch64"), false)
}

/// Blends a native luma frame in place, returning the executor report and
/// the backend that wrote most pixels. Rows the executor would split over
/// Rayon read a copy of the whole frame; serial rows keep the two source
/// rows they overwrite in `scratch`.
pub(crate) fn blend_gaussian_3x3_clamp_vector_in_place(
    frame: &mut crate::LumaFrame,
    scratch: &mut Vec<u8>,
    mode: GaussianBlendLinearMode,
) -> crate::EidosResult<(Option<row_execution::RowExecutionReport>, CvBackendKind)> {
    let shape = frame.as_frame().plane_shape(0)?;
    let (width, height, stride) = (shape.width, shape.height, shape.stride);
    let last = height.saturating_sub(1);
    let missing_plane = crate::EidosError::InvalidFrameDescriptor {
        reason: "luma plane is missing",
    };
    if width == 0 || height == 0 {
        return Ok((None, CvBackendKind::ScalarSpecialized));
    }
    if row_execution::auto_prefers_rayon(height, width.saturating_mul(height)) {
        scratch.resize(width.saturating_mul(height), 0);
        {
            let planes = frame.as_frame().planes();
            let data = planes.first().ok_or(missing_plane)?.data();
            for (y, copy) in scratch.chunks_exact_mut(width).enumerate() {
                copy.copy_from_slice(&data[y * stride..][..width]);
            }
        }
        let copy = scratch.as_slice();
        let (report, backend) = tally(CvBackendKind::ScalarSpecialized, || {
            row_execution::for_each_visible_row_mut(frame.as_frame_mut(), 0, |y, dst| {
                let row = |yy: usize| &copy[yy * width..][..width];
                let rows = [row(y.saturating_sub(1)), row(y), row((y + 1).min(last))];
                blend_gaussian_3x3_row(rows, &mut dst[..width], mode);
                Ok(())
            })
        });
        return Ok((Some(report?), backend));
    }
    scratch.resize(width.saturating_mul(2), 0);
    let mutability = frame.as_frame().mutability();
    let mut write = frame
        .as_frame_mut()
        .write()
        .ok_or(eidos_core::EidosError::FrameNotWritable { mutability })?;
    let data = write.plane(0).ok_or(missing_plane)?.data;
    let ((), backend) = tally(CvBackendKind::ScalarSpecialized, || {
        for y in 0..height {
            let (above, below) = data.split_at_mut(y * stride + width);
            let dst = &mut above[y * stride..];
            let (first, second) = scratch.split_at_mut(width);
            let (previous, current) = if y % 2 == 0 {
                (&*second, first)
            } else {
                (&*first, second)
            };
            current.copy_from_slice(dst);
            let current: &[u8] = current;
            let previous = if y == 0 { current } else { previous };
            let next = if y < last {
                &below[stride - width..][..width]
            } else {
                current
            };
            blend_gaussian_3x3_row([previous, current, next], dst, mode);
        }
    });
    Ok((None, backend))
}

/// Writes the blend of `rows[1]` with the Gaussian of the clamped source
/// rows `rows` (each at least `dst.len()` long) into `dst`, and notes its
/// backends.
pub(crate) fn blend_gaussian_3x3_row(
    rows: [&[u8]; 3],
    dst: &mut [u8],
    mode: GaussianBlendLinearMode,
) {
    let width = dst.len();
    let rows = rows.map(|row| &row[..width]);
    if width == 0 {
        return;
    }
    let edge = |dst: &mut [u8], x: usize| {
        let (left, right) = (x.saturating_sub(1), (x + 1).min(width - 1));
        let [h0, h1, h2] =
            rows.map(|row| u16::from(row[left]) + 2 * u16::from(row[x]) + u16::from(row[right]));
        dst[x] =
            blend_gaussian_linear_value(u16::from(rows[1][x]), (h0 + 2 * h1 + h2 + 8) >> 4, mode);
    };
    edge(dst, 0);
    if width > 1 {
        edge(dst, width - 1);
    }
    let count = width.saturating_sub(2);
    let interior = &mut dst[1..1 + count];
    let (columns, backend) = match mode {
        GaussianBlendLinearMode::UnsharpAmount050 | GaussianBlendLinearMode::HighBoost15 => {
            dispatch(Blend::<TiesEven1>::new(rows, interior))
        }
        GaussianBlendLinearMode::UnsharpAmount075 => {
            dispatch(Blend::<TiesEven2>::new(rows, interior))
        }
        GaussianBlendLinearMode::UnsharpAmount100 | GaussianBlendLinearMode::HighBoost20 => {
            dispatch(Blend::<Integer>::new(rows, interior))
        }
    };
    crate::backend::note_vector_row(backend, width, columns);
}

/// One blend rule on 16-bit lanes of the original pixel and its blur;
/// `narrow_sat` of the result clamps to `0..=255`.
trait BlendRule {
    fn apply<I: I16x>(original: I, blurred: I) -> I;
}

/// `original + (original - blurred) / 2`, ties to even.
struct TiesEven1;

impl BlendRule for TiesEven1 {
    #[inline(always)]
    fn apply<I: I16x>(original: I, blurred: I) -> I {
        let n = original
            .shl::<1>()
            .wrapping_add(original)
            .wrapping_sub(blurred)
            .max(I::splat(0));
        let tie = n.shr::<1>().and(I::splat(1));
        n.wrapping_add(tie).shr::<1>()
    }
}

/// `original + (original - blurred) * 3 / 4`, ties to even.
struct TiesEven2;

impl BlendRule for TiesEven2 {
    #[inline(always)]
    fn apply<I: I16x>(original: I, blurred: I) -> I {
        let n = original
            .shl::<3>()
            .wrapping_sub(original)
            .wrapping_sub(blurred.shl::<1>().wrapping_add(blurred))
            .max(I::splat(0));
        let tie = n.shr::<2>().and(I::splat(1));
        n.wrapping_add(I::splat(1)).wrapping_add(tie).shr::<2>()
    }
}

/// `2 * original - blurred`.
struct Integer;

impl BlendRule for Integer {
    #[inline(always)]
    fn apply<I: I16x>(original: I, blurred: I) -> I {
        original.shl::<1>().wrapping_sub(blurred)
    }
}

struct Blend<'a, R> {
    /// Each row's taps at columns `x - 1`, `x` and `x + 1` of the interior.
    taps: [[&'a [u8]; 3]; 3],
    dst: &'a mut [u8],
    rule: core::marker::PhantomData<R>,
}

impl<'a, R> Blend<'a, R> {
    fn new(rows: [&'a [u8]; 3], dst: &'a mut [u8]) -> Self {
        let count = dst.len();
        Self {
            taps: rows.map(|row| shifted_views(row, count)),
            dst,
            rule: core::marker::PhantomData,
        }
    }
}

/// `a + 2b + c` of three registers, widened.
#[inline(always)]
fn tap3<V: U8x>([a, b, c]: [&[u8]; 3], x: usize) -> [V::I16; 2] {
    let lanes = x..x + V::LANES;
    let a = V::load(&a[lanes.clone()]).widen();
    let b = V::load(&b[lanes.clone()]).widen();
    let c = V::load(&c[lanes]).widen();
    [
        a[0].wrapping_add(b[0].shl::<1>()).wrapping_add(c[0]),
        a[1].wrapping_add(b[1].shl::<1>()).wrapping_add(c[1]),
    ]
}

/// `(h0 + 2 h1 + h2 + 8) >> 4` blended with `original`.
#[inline(always)]
fn blend_half<R: BlendRule, I: I16x>(h0: I, h1: I, h2: I, original: I) -> I {
    let blurred = h0
        .wrapping_add(h1.shl::<1>())
        .wrapping_add(h2)
        .wrapping_add(I::splat(8))
        .shr::<4>();
    R::apply(original, blurred)
}

impl<R: BlendRule> LaneStep for Blend<'_, R> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let [t0, t1, t2] = self.taps;
        let (h0, h1, h2) = (tap3::<V>(t0, x), tap3::<V>(t1, x), tap3::<V>(t2, x));
        let original = V::load(&t1[1][x..x + V::LANES]).widen();
        V::narrow_sat([
            blend_half::<R, _>(h0[0], h1[0], h2[0], original[0]),
            blend_half::<R, _>(h0[1], h1[1], h2[1], original[1]),
        ])
        .store(&mut self.dst[x..x + V::LANES]);
    }
}

impl<R: BlendRule> U8Kernel for Blend<'_, R> {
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

    const MODES: [GaussianBlendLinearMode; 5] = [
        GaussianBlendLinearMode::UnsharpAmount050,
        GaussianBlendLinearMode::UnsharpAmount075,
        GaussianBlendLinearMode::UnsharpAmount100,
        GaussianBlendLinearMode::HighBoost15,
        GaussianBlendLinearMode::HighBoost20,
    ];

    fn scalar(rows: [&[u8]; 3], x: usize, mode: GaussianBlendLinearMode) -> u8 {
        let width = rows[1].len();
        let (left, right) = (x.saturating_sub(1), (x + 1).min(width - 1));
        let [h0, h1, h2] =
            rows.map(|row| u16::from(row[left]) + 2 * u16::from(row[x]) + u16::from(row[right]));
        blend_gaussian_linear_value(u16::from(rows[1][x]), (h0 + 2 * h1 + h2 + 8) >> 4, mode)
    }

    #[test]
    fn vector_blend_rows_match_the_scalar_rules_for_every_tail_and_edge_value() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.high_boost_sharpen",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.filter.high_boost_sharpen",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.filter.high_boost_sharpen",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.high_boost_sharpen",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.high_boost_sharpen",
                    daedalus_accel::Backend::X86Sse2,
                ),
                ("eidos.filter.unsharp_mask", daedalus_accel::Backend::Neon32),
                ("eidos.filter.unsharp_mask", daedalus_accel::Backend::Rvv),
                ("eidos.filter.unsharp_mask", daedalus_accel::Backend::Neon64),
                (
                    "eidos.filter.unsharp_mask",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.unsharp_mask",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for width in (0..70).chain([257, 1000]) {
                    for seed in 0..3usize {
                        let row = |k: usize| -> Vec<u8> {
                            (0..width)
                                .map(|x| match seed {
                                    0 => (x * (31 + 17 * k) + k * 7 + width) as u8,
                                    1 => [0u8, 255][(x + k) % 2],
                                    _ => [0u8, 255, 1, 254, 128][(x * (k + 1)) % 5],
                                })
                                .collect()
                        };
                        let (a, b, c) = (row(0), row(1), row(2));
                        for mode in MODES {
                            let mut dst = vec![0xA5; width];
                            blend_gaussian_3x3_row([&a, &b, &c], &mut dst, mode);
                            let expected: Vec<u8> =
                                (0..width).map(|x| scalar([&a, &b, &c], x, mode)).collect();
                            assert_eq!(dst, expected, "width={width} seed={seed}");
                        }
                    }
                }
            },
        );
    }
}
