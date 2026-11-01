//! Exact radius-two and radius-three binomial Gaussian rows on the vector
//! layer.
//!
//! The horizontal pass widens five or seven shifted byte loads to 16-bit
//! lanes. Its sums are at most `16 * 255` or `64 * 255`, so the retained
//! ring holds `i16` rows, which the vertical pass loads in widened lane
//! order. The 5x5 vertical sum plus its rounding bias is at most `65_408`,
//! so it wraps in 16 bits and a logical shift recovers it exactly. The 7x7
//! vertical sum reaches `64 * 16_320`, past 16 bits, so each tap `h` splits
//! into `h >> 6` and its low six bits, whose weighted sums `A` and `B` both
//! fit, and `(64A + B + 2048) >> 12 == (A + ((B + 2048) >> 6)) >> 6` exactly
//! (nested floor division of non-negative integers).

use crate::lanes::{LaneStep, run_lanes_overlapping};
use core::marker::PhantomData;
use eidos_core::{EidosError, EidosResult};
use eidos_frame::vector::{I16x, U8Kernel, U8x, dispatch};

/// One binomial kernel of `N` taps: its weights and the rounded vertical
/// combination of `N` horizontal sums.
trait Binomial<const N: usize> {
    /// The scalar weights, for the clamped edge columns.
    const WEIGHTS: [u16; N];
    /// The weighted sum of `N` taps, wrapping in 16 bits.
    fn weigh<I: I16x>(taps: [I; N]) -> I;
    /// The rounded output of `N` horizontal sums.
    fn vertical<I: I16x>(taps: [I; N]) -> I;
}

/// Weights `1, 4, 6, 4, 1`.
struct Five;

impl Binomial<5> for Five {
    const WEIGHTS: [u16; 5] = [1, 4, 6, 4, 1];

    #[inline(always)]
    fn weigh<I: I16x>(taps: [I; 5]) -> I {
        let outer = taps[0].wrapping_add(taps[4]);
        let four = taps[1].wrapping_add(taps[3]).shl::<2>();
        let six = taps[2].wrapping_mul(I::splat(6));
        outer.wrapping_add(four).wrapping_add(six)
    }

    /// `(sum + 128) >> 8`: the sum plus bias is at most `65_408`, so it
    /// wraps in 16 bits and the logical shift reads it unsigned.
    #[inline(always)]
    fn vertical<I: I16x>(taps: [I; 5]) -> I {
        Self::weigh(taps)
            .wrapping_add(I::splat(128))
            .shr_logical::<8>()
    }
}

/// Weights `1, 6, 15, 20, 15, 6, 1`.
struct Seven;

impl Binomial<7> for Seven {
    const WEIGHTS: [u16; 7] = [1, 6, 15, 20, 15, 6, 1];

    #[inline(always)]
    fn weigh<I: I16x>(taps: [I; 7]) -> I {
        let outer = taps[0].wrapping_add(taps[6]);
        let six = taps[1].wrapping_add(taps[5]).wrapping_mul(I::splat(6));
        let fifteen = taps[2].wrapping_add(taps[4]).wrapping_mul(I::splat(15));
        let twenty = taps[3].wrapping_mul(I::splat(20));
        outer
            .wrapping_add(six)
            .wrapping_add(fifteen)
            .wrapping_add(twenty)
    }

    /// `(sum + 2048) >> 12` through the split sums of the taps.
    #[inline(always)]
    fn vertical<I: I16x>(taps: [I; 7]) -> I {
        let low = I::splat(63);
        let (mut high, mut rest) = (taps, taps);
        for k in 0..7 {
            high[k] = taps[k].shr_logical::<6>();
            rest[k] = taps[k].and(low);
        }
        let (high, rest) = (Self::weigh(high), Self::weigh(rest));
        high.wrapping_add(rest.wrapping_add(I::splat(2_048)).shr_logical::<6>())
            .shr_logical::<6>()
    }
}

/// Half `part` of each of `N` widened taps.
#[inline(always)]
fn half_of<I: Copy, const N: usize>(taps: &[[I; 2]; N], part: usize) -> [I; N] {
    let mut half = [taps[0][part]; N];
    for (half, tap) in half.iter_mut().zip(taps) {
        *half = tap[part];
    }
    half
}

/// Writes the clamped 5-tap horizontal sums of `data[..width]` to `out`,
/// like `horizontal_gaussian_5tap_clamp_row`.
pub(crate) fn horizontal_row5(data: &[u8], width: usize, out: &mut [i16]) -> EidosResult<()> {
    horizontal_row::<Five, 5>(data, width, out)
}

/// Writes the clamped 7-tap horizontal sums of `data[..width]` to `out`,
/// like `horizontal_gaussian_7tap_clamp_row`.
pub(crate) fn horizontal_row7(data: &[u8], width: usize, out: &mut [i16]) -> EidosResult<()> {
    horizontal_row::<Seven, 7>(data, width, out)
}

/// Interior columns on the lanes, the `N / 2` clamped columns at each edge
/// as scalar code.
fn horizontal_row<B: Binomial<N>, const N: usize>(
    data: &[u8],
    width: usize,
    out: &mut [i16],
) -> EidosResult<()> {
    if data.len() < width || out.len() < width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian source or scratch row is shorter than visible width",
        });
    }
    let radius = N / 2;
    let interior = radius..width.saturating_sub(radius).max(radius);
    if interior.end > interior.start {
        dispatch(Horizontal::<B, N> {
            data: &data[..width],
            out: &mut out[..width],
            end: interior.end,
            binomial: PhantomData,
        });
    }
    let edges = (0..interior.start.min(width)).chain(interior.end.max(radius).min(width)..width);
    for x in edges {
        let mut sum = 0u16;
        for (tap, weight) in B::WEIGHTS.iter().enumerate() {
            sum += weight * u16::from(data[(x + tap).saturating_sub(radius).min(width - 1)]);
        }
        out[x] = sum as i16;
    }
    Ok(())
}

struct Horizontal<'a, B, const N: usize> {
    data: &'a [u8],
    out: &'a mut [i16],
    end: usize,
    binomial: PhantomData<B>,
}

impl<B: Binomial<N>, const N: usize> LaneStep for Horizontal<'_, B, N> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let mut taps = [[<V::I16 as I16x>::splat(0); 2]; N];
        for (k, tap) in taps.iter_mut().enumerate() {
            *tap = V::load(&self.data[x - N / 2 + k..]).widen();
        }
        let sums = [B::weigh(half_of(&taps, 0)), B::weigh(half_of(&taps, 1))];
        V::store_i16_wide(sums, &mut self.out[x..]);
    }
}

impl<B: Binomial<N>, const N: usize> U8Kernel for Horizontal<'_, B, N> {
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let end = self.end;
        run_lanes_overlapping::<V, _>(&mut self, N / 2, end)
    }
}

/// Writes the rounded vertical binomial of five horizontal-sum rows to
/// `dst`, like `gaussian_5tap_vertical_row`, and notes the backend.
pub(crate) fn vertical_row5(rows: [&[i16]; 5], dst: &mut [u8]) {
    vertical_row::<Five, 5>(rows, dst);
}

/// Writes the rounded vertical binomial of seven horizontal-sum rows to
/// `dst`, like `gaussian_7tap_vertical_row`, and notes the backend.
pub(crate) fn vertical_row7(rows: [&[i16]; 7], dst: &mut [u8]) {
    vertical_row::<Seven, 7>(rows, dst);
}

fn vertical_row<B: Binomial<N>, const N: usize>(rows: [&[i16]; N], dst: &mut [u8]) {
    let width = dst.len();
    let (vector, backend) = dispatch(Vertical::<B, N> {
        rows: rows.map(|row| &row[..width]),
        dst,
        binomial: PhantomData,
    });
    crate::backend::note_vector_row(backend, width, vector);
}

struct Vertical<'a, B, const N: usize> {
    rows: [&'a [i16]; N],
    dst: &'a mut [u8],
    binomial: PhantomData<B>,
}

impl<B: Binomial<N>, const N: usize> LaneStep for Vertical<'_, B, N> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let mut taps = [[<V::I16 as I16x>::splat(0); 2]; N];
        for (tap, row) in taps.iter_mut().zip(self.rows) {
            *tap = V::load_i16_wide(&row[x..]);
        }
        V::narrow_sat([
            B::vertical(half_of(&taps, 0)),
            B::vertical(half_of(&taps, 1)),
        ])
        .store(&mut self.dst[x..]);
    }
}

impl<B: Binomial<N>, const N: usize> U8Kernel for Vertical<'_, B, N> {
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let width = self.dst.len();
        run_lanes_overlapping::<V, _>(&mut self, 0, width)
    }
}

/// Whether radius-two and radius-three clamp blurs take these rows: on
/// x86, NEON and `wide` lanes, where the 7x7 rows measured 1.5-1.8x (AVX2)
/// and 1.07-1.12x (`wide`) faster than the auto-vectorized `u16` rows (Myra
/// 1080p cells, every format); the portable arrays keep those rows (0.9x).
pub(crate) fn vector_route() -> bool {
    crate::lanes::vector_route(true, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    type ScalarHorizontal = fn(&[u8], usize, &mut [u16]) -> EidosResult<()>;
    type VectorHorizontal = fn(&[u8], usize, &mut [i16]) -> EidosResult<()>;

    fn horizontal_rows_match<const N: usize>(scalar: ScalarHorizontal, vector: VectorHorizontal) {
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
                vector(&data, width, &mut out).expect("vector row");
                let mut expected = vec![0u16; width];
                scalar(&data, width, &mut expected).expect("scalar row");
                let expected: Vec<i16> = expected.into_iter().map(|value| value as i16).collect();
                assert_eq!(out, expected, "taps {N} width {width} fill {fill:?}");
            }
        }
    }

    #[test]
    fn horizontal_rows_match_the_scalar_rows_at_every_width() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.blur_gaussian",
                    daedalus_accel::Backend::Neon32,
                ),
                ("eidos.filter.blur_gaussian", daedalus_accel::Backend::Rvv),
                (
                    "eidos.filter.blur_gaussian",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.blur_gaussian",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.blur_gaussian",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                horizontal_rows_match::<5>(
                    super::super::horizontal_gaussian_5tap_clamp_row,
                    horizontal_row5,
                );
                horizontal_rows_match::<7>(
                    super::super::horizontal_gaussian_7tap_clamp_row,
                    horizontal_row7,
                );
            },
        );
    }

    fn vertical_rows_match<const N: usize>(
        scalar: fn([&[u16]; N], &mut [u8]),
        vector: fn([&[i16]; N], &mut [u8]),
        max: u16,
    ) {
        let mut state = 0x2545_f491u32;
        for width in (0..80).chain([255, 256, 257, 1920]) {
            for mode in 0..4 {
                let rows: Vec<Vec<u16>> = (0..N)
                    .map(|row| {
                        (0..width)
                            .map(|x| {
                                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                                match mode {
                                    0 => (state >> 18) as u16 % (max + 1),
                                    1 => max,
                                    2 => 0,
                                    // Sums one below and at each rounding edge.
                                    _ => ((x * 64 + row * 7) % (usize::from(max) + 1)) as u16,
                                }
                            })
                            .collect()
                    })
                    .collect();
                let mut expected = vec![0u8; width];
                scalar(core::array::from_fn(|k| rows[k].as_slice()), &mut expected);
                let signed: Vec<Vec<i16>> = rows
                    .iter()
                    .map(|row| row.iter().map(|&value| value as i16).collect())
                    .collect();
                let mut actual = vec![0xa5u8; width];
                vector(core::array::from_fn(|k| signed[k].as_slice()), &mut actual);
                assert_eq!(actual, expected, "taps {N} width {width} mode {mode}");
            }
        }
    }

    #[test]
    fn vertical_rows_match_the_scalar_rows_for_every_width_and_extreme() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.blur_gaussian",
                    daedalus_accel::Backend::Neon32,
                ),
                ("eidos.filter.blur_gaussian", daedalus_accel::Backend::Rvv),
                (
                    "eidos.filter.blur_gaussian",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.blur_gaussian",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.blur_gaussian",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                vertical_rows_match::<5>(
                    super::super::gaussian_5tap_vertical_row,
                    vertical_row5,
                    4_080,
                );
                vertical_rows_match::<7>(
                    super::super::gaussian_7tap_vertical_row,
                    vertical_row7,
                    16_320,
                );
            },
        );
    }

    #[test]
    fn five_tap_rounding_is_exact_for_every_vertical_sum() {
        type I = <eidos_frame::vector::Lane1 as U8x>::I16;
        for sum in 0..=16 * 4_080u32 {
            let rounded = Five::vertical::<I>([
                I::splat(0),
                I::splat(0),
                I::splat(0),
                I::splat(0),
                I::splat(sum as u16 as i16),
            ]);
            let byte = eidos_frame::vector::Lane1::narrow_sat([rounded, rounded]).0;
            assert_eq!(u32::from(byte), (sum + 128) >> 8, "sum {sum}");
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
