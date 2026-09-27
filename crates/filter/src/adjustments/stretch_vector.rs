//! Exact u8 contrast stretch on the vector layer.
//!
//! `((min(value -sat low, range) * multiplier + bias) >> 8)` never exceeds
//! `u16::MAX` ([`ExactU8StretchAffine`] checks it), so 16-bit lanes hold the
//! same bits whether read as signed or unsigned: the arithmetic shift followed
//! by a byte mask is the unsigned shift.

use crate::ExactU8StretchAffine;
use crate::lanes::{LaneStep, run_lanes};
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
