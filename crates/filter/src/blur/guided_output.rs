//! The fast guided filter's output pass on the vector layer:
//! `round(a * src + b)` clamped to a byte, in `f32` lanes.
//!
//! Each byte register is widened twice to 32-bit quarters and converted to
//! `f32`; the coefficients are gathered into the same lane positions (see
//! [`widened_layout`]) and combined in the scalar pass's operation order (a
//! product, then a sum, never fused), so every value is bit-identical.
//! Rounding half away from zero is rebuilt exactly from truncation: for `q`
//! in `0..=255`, `q - trunc(q)` is exact and the result rounds up when it is
//! at least one half. NaN (a zero-variance window with zero epsilon) becomes
//! 0, as `as u8` makes it in the scalar pass.

use eidos_core::CvBackendKind;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::vector::{F32Of, F32x, I16x, I32Of, I32x, Lane1, U8Kernel, U8x, dispatch};

/// Writes `dst[x] = round(a[x] * src[x] + b[x])` clamped to `0..=255` for
/// every column of `dst`; returns the columns full registers wrote and their
/// backend.
pub(super) fn guided_output_row(
    src: &[u8],
    a: &[f32],
    b: &[f32],
    dst: &mut [u8],
) -> (usize, CvBackendKind) {
    let width = dst.len();
    dispatch(GuidedOutput {
        src: &src[..width],
        a: &a[..width],
        b: &b[..width],
        dst,
    })
}

/// The scalar pass: the default build's route and the tests' reference.
#[inline(always)]
pub(super) fn guided_output_pixel(src: u8, a: f32, b: f32) -> u8 {
    let q = a * src as f32 + b;
    q.round().clamp(0.0, 255.0) as u8
}

struct GuidedOutput<'a> {
    src: &'a [u8],
    a: &'a [f32],
    b: &'a [f32],
    dst: &'a mut [u8],
}

impl U8Kernel for GuidedOutput<'_> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(self) -> usize {
        let Self { src, a, b, dst } = self;
        let width = dst.len();
        assert!(src.len() == width && a.len() == width && b.len() == width);
        let layout = widened_layout::<V>();
        let single = widened_layout::<Lane1>();
        let mut x = 0;
        while x + V::LANES <= width {
            output_step::<V>(src, dst, [a, b], &layout, x);
            x += V::LANES;
        }
        let vector = x;
        while x < width {
            output_step::<Lane1>(src, dst, [a, b], &single, x);
            x += 1;
        }
        vector
    }
}

/// The byte lane each position of the doubly widened quarters holds, in
/// quarter-major register order. Coefficients gathered in this order line up
/// with the widened samples: registers whose halves interleave (AVX2) do not
/// widen in natural order, and the layer has no `f32` load that follows it.
#[inline(always)]
fn widened_layout<V: U8x>() -> [usize; 32] {
    let natural: [i32; 32] = core::array::from_fn(|lane| lane as i32);
    let [[q0, q1], [q2, q3]] = V::load_i32_wide(&natural);
    let n = <I32Of<V> as I32x>::LANES;
    let mut positions = [0i32; 32];
    q0.store(&mut positions[..n]);
    if V::LANES > n {
        q1.store(&mut positions[n..2 * n]);
        q2.store(&mut positions[2 * n..3 * n]);
        q3.store(&mut positions[3 * n..4 * n]);
    }
    positions.map(|lane| lane as usize)
}

#[inline(always)]
fn output_step<V: U8x>(
    src: &[u8],
    dst: &mut [u8],
    [a, b]: [&[f32]; 2],
    layout: &[usize; 32],
    x: usize,
) {
    let lanes = x..x + V::LANES;
    let [low, high] = V::load(&src[lanes.clone()]).widen();
    let [q0, q1] = low.widen();
    let [q2, q3] = high.widen();
    let (a, b) = (&a[lanes.clone()], &b[lanes.clone()]);
    let mut a_block = [0.0f32; 32];
    let mut b_block = [0.0f32; 32];
    for (position, &lane) in layout[..V::LANES].iter().enumerate() {
        a_block[position] = a[lane];
        b_block[position] = b[lane];
    }
    // A one-lane register has only the first quarter; the others are never
    // stored.
    let n = <F32Of<V> as F32x>::LANES;
    let q0 = output_quarter::<V>(q0, &a_block[..n], &b_block[..n]);
    let (q1, q2, q3) = if V::LANES > n {
        (
            output_quarter::<V>(q1, &a_block[n..2 * n], &b_block[n..2 * n]),
            output_quarter::<V>(q2, &a_block[2 * n..3 * n], &b_block[2 * n..3 * n]),
            output_quarter::<V>(q3, &a_block[3 * n..4 * n], &b_block[3 * n..4 * n]),
        )
    } else {
        (q1, q2, q3)
    };
    V::narrow_sat([
        <V::I16 as I16x>::narrow_sat([q0, q1]),
        <V::I16 as I16x>::narrow_sat([q2, q3]),
    ])
    .store(&mut dst[lanes]);
}

/// One 32-bit quarter: `src` samples and their coefficients.
#[inline(always)]
fn output_quarter<V: U8x>(src: I32Of<V>, a: &[f32], b: &[f32]) -> I32Of<V> {
    type F<V> = F32Of<V>;
    let q = F::<V>::load(a).mul(src.to_f32()).add(F::<V>::load(b));
    let zero = F::<V>::splat(0.0);
    // NaN becomes 0, as in the scalar pass; `round_to_u8` needs non-NaN.
    crate::lanes::round_to_u8(F::<V>::select(q.eq_mask(q), q, zero))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Coefficients around every rounding boundary, the clamp limits, signed
    /// zeros and NaN, against the scalar pass at every tail width.
    #[test]
    fn output_row_matches_scalar_pass_at_boundaries_and_tails() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.filter_fast_guided",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.filter.filter_fast_guided",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.filter.filter_fast_guided",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.filter_fast_guided",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.filter_fast_guided",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                let specials = [
                    (0.0, 0.0),
                    (0.0, 0.5),
                    (0.0, 0.499_999_97),
                    (0.0, -0.4),
                    (0.0, -0.0),
                    (0.0, 254.5),
                    (0.0, 255.499_98),
                    (0.0, 255.5),
                    (0.0, 300.0),
                    (1.0, 0.5),
                    (0.5, 0.25),
                    (f32::NAN, 1.0),
                    (0.999_999_94, 127.5),
                    (0.1, -30.0),
                ];
                for width in (0..=70usize).chain([131, 257]) {
                    let src: Vec<u8> = (0..width).map(|x| (x * 83 + width) as u8).collect();
                    let (a, b): (Vec<f32>, Vec<f32>) = (0..width)
                        .map(|x| {
                            if x % 3 == 0 {
                                specials[(x / 3 + width) % specials.len()]
                            } else {
                                let seed =
                                    (x.wrapping_mul(2_654_435_761).wrapping_add(width)) as u32;
                                ((seed % 1000) as f32 / 999.0, (seed >> 10) as f32 % 256.0)
                            }
                        })
                        .unzip();
                    let expected: Vec<u8> = (0..width)
                        .map(|x| guided_output_pixel(src[x], a[x], b[x]))
                        .collect();
                    let mut actual = vec![0xA5; width];
                    guided_output_row(&src, &a, &b, &mut actual);
                    assert_eq!(actual, expected, "width {width}");
                }
            },
        );
    }
}
