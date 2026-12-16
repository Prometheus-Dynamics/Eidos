//! Exact u8 contrast stretch on the vector layer.
//!
//! `((min(value -sat low, range) * multiplier + bias) >> 8)` never exceeds
//! `u16::MAX` ([`ExactU8StretchAffine`] checks it), so 16-bit lanes hold the
//! same bits whether read as signed or unsigned: the arithmetic shift followed
//! by a byte mask is the unsigned shift.

use crate::lanes::{LaneStep, run_lanes};
use crate::{ExactU8StretchAffine, ExactU8StretchReciprocal};
use eidos_core::CvBackendKind;
use eidos_frame::vector::{I16x, U8Kernel, U8x, dispatch};

/// Stretches `row` in place and returns the columns full registers wrote and
/// the backend that ran.
pub(super) fn stretch_row_in_place(
    row: &mut [u8],
    low: u8,
    range: u8,
    affine: ExactU8StretchAffine,
) -> (usize, CvBackendKind) {
    let count = row.len();
    dispatch(Stretch {
        row,
        low,
        range,
        multiplier: affine.multiplier as i16,
        bias: affine.bias as i16,
        count,
    })
}

struct Stretch<'a> {
    row: &'a mut [u8],
    low: u8,
    range: u8,
    /// `u16` constants carried bit for bit in `i16` lanes.
    multiplier: i16,
    bias: i16,
    count: usize,
}

impl LaneStep for Stretch<'_> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let lanes = x..x + V::LANES;
        let delta = V::load(&self.row[lanes.clone()])
            .saturating_sub(V::splat(self.low))
            .min(V::splat(self.range))
            .widen();
        V::narrow_sat([
            affine_high_byte(delta[0], self.multiplier, self.bias),
            affine_high_byte(delta[1], self.multiplier, self.bias),
        ])
        .store(&mut self.row[lanes]);
    }
}

#[inline(always)]
fn affine_high_byte<I: I16x>(delta: I, multiplier: i16, bias: i16) -> I {
    delta
        .wrapping_mul(I::splat(multiplier))
        .wrapping_add(I::splat(bias))
        .shr::<8>()
        .and(I::splat(0xFF))
}

impl U8Kernel for Stretch<'_> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let count = self.count;
        run_lanes::<V, _>(&mut self, 0, count)
    }
}

/// Stretches `row` in place with `reciprocal` and returns the columns full
/// registers wrote and the backend that ran.
pub(super) fn stretch_row_reciprocal_in_place(
    row: &mut [u8],
    low: u8,
    range: u8,
    reciprocal: ExactU8StretchReciprocal,
) -> (usize, CvBackendKind) {
    let count = row.len();
    let job = Reciprocal {
        row,
        low,
        range,
        half: i16::from(range / 2),
        multiplier: reciprocal.multiplier as i16,
        count,
    };
    match reciprocal.shift {
        1 => dispatch(Shifted::<1>(job)),
        2 => dispatch(Shifted::<2>(job)),
        3 => dispatch(Shifted::<3>(job)),
        4 => dispatch(Shifted::<4>(job)),
        5 => dispatch(Shifted::<5>(job)),
        6 => dispatch(Shifted::<6>(job)),
        7 => dispatch(Shifted::<7>(job)),
        _ => dispatch(Shifted::<8>(job)),
    }
}

struct Reciprocal<'a> {
    row: &'a mut [u8],
    low: u8,
    range: u8,
    half: i16,
    /// A `u16` constant carried bit for bit in `i16` lanes.
    multiplier: i16,
    count: usize,
}

/// [`Reciprocal`] with its final shift.
struct Shifted<'a, const SHIFT: i32>(Reciprocal<'a>);

impl<const SHIFT: i32> LaneStep for Shifted<'_, SHIFT> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let job = &mut self.0;
        let lanes = x..x + V::LANES;
        let delta = V::load(&job.row[lanes.clone()])
            .saturating_sub(V::splat(job.low))
            .min(V::splat(job.range))
            .widen();
        V::narrow_sat([
            reciprocal_quotient::<_, SHIFT>(delta[0], job.half, job.multiplier),
            reciprocal_quotient::<_, SHIFT>(delta[1], job.half, job.multiplier),
        ])
        .store(&mut job.row[lanes]);
    }
}

/// `mulhi(delta * 255 + half, multiplier) >> SHIFT`, unsigned. The
/// numerator is at most `65_152`, so it wraps in 16-bit lanes. The signed
/// high multiply plus its correction ran 1.8x faster than
/// `I16x::mul_high_unsigned` here on AVX2 (Zen 3). That primitive is one
/// `vpmulhuw`, but LLVM folds the final shift into its generic form,
/// `(zext * zext) >> (16 + SHIFT)`, and with this runtime multiplier lowers
/// the result as a widened 32-bit multiply: two `vpmovzxwd`, two `vpmulhuw`,
/// `vpackusdw` and `vpermq` per 16 lanes, mostly on the shuffle ports.
#[inline(always)]
fn reciprocal_quotient<I: I16x, const SHIFT: i32>(delta: I, half: i16, multiplier: i16) -> I {
    let numerator = delta
        .shl::<8>()
        .wrapping_sub(delta)
        .wrapping_add(I::splat(half));
    let multiplier = I::splat(multiplier);
    // The unsigned high product from the signed one: add the multiplier
    // where the numerator reads negative, and the numerator where the
    // multiplier does.
    numerator
        .mul_high(multiplier)
        .wrapping_add(multiplier.and(numerator.shr::<15>()))
        .wrapping_add(numerator.and(multiplier.shr::<15>()))
        .shr_logical::<SHIFT>()
}

impl<const SHIFT: i32> U8Kernel for Shifted<'_, SHIFT> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let count = self.0.count;
        run_lanes::<V, _>(&mut self, 0, count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adjustments::baseline::{build_stretch_table, derive_exact_u8_stretch_reciprocal};

    #[test]
    fn reciprocal_stretch_matches_the_table_for_every_range_value_and_tail() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.contrast_stretch",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.filter.contrast_stretch",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.filter.contrast_stretch",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.contrast_stretch",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.contrast_stretch",
                    daedalus_accel::Backend::X86Sse2,
                ),
                (
                    "eidos.filter.tile_percentile_contrast_stretch",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.filter.tile_percentile_contrast_stretch",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.filter.tile_percentile_contrast_stretch",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.tile_percentile_contrast_stretch",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.tile_percentile_contrast_stretch",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                let mut derived = 0;
                for range in 1..=255u8 {
                    let Some(reciprocal) = derive_exact_u8_stretch_reciprocal(range) else {
                        continue;
                    };
                    derived += 1;
                    for low in [0, (255 - range) / 2, 255 - range] {
                        let mut table = [0u8; 256];
                        build_stretch_table(low, low + range, &mut table);
                        for len in (0..70).chain([256, 300]) {
                            let src: Vec<u8> = (0..len)
                                .map(|i| (i * 37 + usize::from(range)) as u8)
                                .collect();
                            let mut row = src.clone();
                            stretch_row_reciprocal_in_place(&mut row, low, range, reciprocal);
                            let expected: Vec<u8> =
                                src.iter().map(|&v| table[usize::from(v)]).collect();
                            assert_eq!(row, expected, "range {range} low {low} len {len}");
                        }
                        let mut every: Vec<u8> = (0..=255).collect();
                        stretch_row_reciprocal_in_place(&mut every, low, range, reciprocal);
                        assert_eq!(every, table, "range {range} low {low}");
                    }
                }
                // All but five ranges have the reciprocal form.
                assert_eq!(derived, 250);
            },
        );
    }
}
