//! Exact radius-three binomial Gaussian rows on the vector layer.
//!
//! The horizontal pass widens seven shifted byte loads to 16-bit lanes. Its
//! sums are at most `64 * 255`, so the retained ring holds `i16` rows, which
//! the vertical pass loads in widened lane order. The vertical sum reaches
//! `64 * 16_320`, past 16 bits, so each tap `h` splits into `h >> 6` and its
//! low six bits, whose weighted sums `A` and `B` both fit, and
//! `(64A + B + 2048) >> 12 == (A + ((B + 2048) >> 6)) >> 6` exactly (nested
//! floor division of non-negative integers).

use crate::lanes::{LaneStep, run_lanes_overlapping};
use eidos_core::{EidosError, EidosResult};
use eidos_frame::vector::{I16x, U8Kernel, U8x, dispatch};

/// The binomial weights `1, 6, 15, 20, 15, 6, 1` applied to seven taps,
/// wrapping (callers keep the sum below `2^15`).
#[inline(always)]
fn binomial7<I: I16x>(taps: [I; 7]) -> I {
    let outer = taps[0].wrapping_add(taps[6]);
    let six = taps[1].wrapping_add(taps[5]).wrapping_mul(I::splat(6));
    let fifteen = taps[2].wrapping_add(taps[4]).wrapping_mul(I::splat(15));
    let twenty = taps[3].wrapping_mul(I::splat(20));
    outer
        .wrapping_add(six)
        .wrapping_add(fifteen)
        .wrapping_add(twenty)
}

/// Half `part` of each of seven widened taps.
#[inline(always)]
fn half_of<I: Copy>(taps: &[[I; 2]; 7], part: usize) -> [I; 7] {
    [
        taps[0][part],
        taps[1][part],
        taps[2][part],
        taps[3][part],
        taps[4][part],
        taps[5][part],
        taps[6][part],
    ]
}

/// Writes the clamped horizontal sums of `data[..width]` to `out`, like
/// `horizontal_gaussian_7tap_clamp_row`: interior columns on the lanes, the
/// three clamped columns at each edge as scalar code.
pub(crate) fn horizontal_row(data: &[u8], width: usize, out: &mut [i16]) -> EidosResult<()> {
    if data.len() < width || out.len() < width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian 7x7 source or scratch row is shorter than visible width",
        });
    }
    let interior = 3..width.saturating_sub(3).max(3);
    if interior.end > interior.start {
        dispatch(Horizontal {
            data: &data[..width],
            out: &mut out[..width],
            end: interior.end,
        });
    }
    let edges = (0..interior.start.min(width)).chain(interior.end.max(3).min(width)..width);
    for x in edges {
        let at = |dx: isize| u16::from(data[x.saturating_add_signed(dx).min(width - 1)]);
        out[x] = (at(-3) + 6 * at(-2) + 15 * at(-1) + 20 * at(0) + 15 * at(1) + 6 * at(2) + at(3))
            as i16;
    }
    Ok(())
}

struct Horizontal<'a> {
    data: &'a [u8],
    out: &'a mut [i16],
    end: usize,
}

impl LaneStep for Horizontal<'_> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let mut taps = [[<V::I16 as I16x>::splat(0); 2]; 7];
        for (k, tap) in taps.iter_mut().enumerate() {
            *tap = V::load(&self.data[x - 3 + k..]).widen();
        }
        let sums = [binomial7(half_of(&taps, 0)), binomial7(half_of(&taps, 1))];
        V::store_i16_wide(sums, &mut self.out[x..]);
    }
}

impl U8Kernel for Horizontal<'_> {
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let end = self.end;
        run_lanes_overlapping::<V, _>(&mut self, 3, end)
    }
}

/// Writes the rounded vertical binomial of seven horizontal-sum rows to
/// `dst`, like `gaussian_7tap_vertical_row`, and notes the backend.
pub(crate) fn vertical_row(rows: [&[i16]; 7], dst: &mut [u8]) {
    let width = dst.len();
    let (vector, backend) = dispatch(Vertical {
        rows: rows.map(|row| &row[..width]),
        dst,
    });
    crate::backend::note_vector_row(backend, width, vector);
}

struct Vertical<'a> {
    rows: [&'a [i16]; 7],
    dst: &'a mut [u8],
}

impl Vertical<'_> {
    /// One widened half of the output: the split sums of its taps.
    #[inline(always)]
    fn half<I: I16x>(taps: [I; 7]) -> I {
        let low = I::splat(63);
        let (mut high, mut rest) = (taps, taps);
        for k in 0..7 {
            high[k] = taps[k].shr_logical::<6>();
            rest[k] = taps[k].and(low);
        }
        let (high, rest) = (binomial7(high), binomial7(rest));
        high.wrapping_add(rest.wrapping_add(I::splat(2_048)).shr_logical::<6>())
            .shr_logical::<6>()
    }
}

impl LaneStep for Vertical<'_> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let mut taps = [[<V::I16 as I16x>::splat(0); 2]; 7];
        for (tap, row) in taps.iter_mut().zip(self.rows) {
            *tap = V::load_i16_wide(&row[x..]);
        }
        V::narrow_sat([Self::half(half_of(&taps, 0)), Self::half(half_of(&taps, 1))])
            .store(&mut self.dst[x..]);
    }
}

impl U8Kernel for Vertical<'_> {
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let width = self.dst.len();
        run_lanes_overlapping::<V, _>(&mut self, 0, width)
    }
}

/// Whether radius-three clamp blurs take these rows: on x86, NEON and
/// `wide` lanes, where they measured 1.5-1.8x (AVX2) and 1.07-1.12x
/// (`wide`) faster than the auto-vectorized `u16` rows (Myra 1080p cells,
/// every format); the portable arrays keep those rows (0.9x).
pub(crate) fn binomial7_vector_route() -> bool {
    crate::lanes::vector_route(true, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scalar_horizontal(data: &[u8]) -> Vec<u16> {
        let mut out = vec![0; data.len()];
        super::super::horizontal_gaussian_7tap_clamp_row(data, data.len(), &mut out)
            .expect("scalar row");
        out
    }

    #[test]
    fn horizontal_rows_match_the_scalar_rows_at_every_width() {
        let mut state = 0x9e37_79b9u32;
        for width in (0..80).chain([255, 256, 257, 1920]) {
            for fill in [None, Some(0u8), Some(255)] {
                let data: Vec<u8> = (0..width)
                    .map(|_| {
                        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        fill.unwrap_or((state >> 24) as u8)
                    })
                    .collect();
                let mut out = vec![-1i16; width];
                horizontal_row(&data, width, &mut out).expect("vector row");
                let expected: Vec<i16> = scalar_horizontal(&data)
                    .into_iter()
                    .map(|value| value as i16)
                    .collect();
                assert_eq!(out, expected, "width {width} fill {fill:?}");
            }
        }
    }

    #[test]
    fn vertical_rows_match_the_scalar_rows_for_every_width_and_extreme() {
        let mut state = 0x2545_f491u32;
        for width in (0..80).chain([255, 256, 257, 1920]) {
            for mode in 0..4 {
                let rows: Vec<Vec<u16>> = (0..7)
                    .map(|row| {
                        (0..width)
                            .map(|x| {
                                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                                match mode {
                                    0 => (state >> 18) as u16 % 16_321,
                                    1 => 16_320,
                                    2 => 0,
                                    // Sums one below and at each rounding edge.
                                    _ => ((x * 64 + row * 7) % 16_321) as u16,
                                }
                            })
                            .collect()
                    })
                    .collect();
                let mut expected = vec![0u8; width];
                super::super::gaussian_7tap_vertical_row(
                    std::array::from_fn(|k| rows[k].as_slice()),
                    &mut expected,
                );
                let signed: Vec<Vec<i16>> = rows
                    .iter()
                    .map(|row| row.iter().map(|&value| value as i16).collect())
                    .collect();
                let mut actual = vec![0xa5u8; width];
                vertical_row(std::array::from_fn(|k| signed[k].as_slice()), &mut actual);
                assert_eq!(actual, expected, "width {width} mode {mode}");
            }
        }
    }

    #[test]
    fn split_vertical_rounding_is_exact_for_every_low_sum() {
        // `A` ranges over all weighted high sums and `B` over all weighted
        // low sums; the identity only depends on those two.
        for high in 0..=64 * 255u32 {
            for rest in [0u32, 1, 31, 32, 63, 2_047, 2_048, 4_032] {
                let exact = (64 * high + rest + 2_048) >> 12;
                assert_eq!(exact, (high + ((rest + 2_048) >> 6)) >> 6);
            }
        }
        for rest in 0..=64 * 63u32 {
            for high in [0u32, 1, 63, 64, 16_319, 16_320] {
                let exact = (64 * high + rest + 2_048) >> 12;
                assert_eq!(exact, (high + ((rest + 2_048) >> 6)) >> 6);
            }
        }
    }
}
