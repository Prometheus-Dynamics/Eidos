//! Fixed-point 3x3 clamp bilateral interior on the vector layer.
//!
//! Range weights come from 256-entry `u32` tables indexed by each tap's
//! absolute difference to the center. The layer has no table gather wider
//! than bytes, so each register's differences are looked up lane by lane
//! into a 32-bit row in widened lane order; the products, sums and rounded
//! division then run in 32-bit lanes. The sums are the scalar `u32` sums
//! bit for bit (wrapping `i32` arithmetic), and the division is exact: see
//! [`divide_rounded`].

use super::*;
use crate::lanes::shifted_views;
use eidos_frame::vector::{F32x, I16x, I32Of, I32x, Lane1, U8Kernel, U8x, dispatch};

/// Weight tables of one 3x3 support: `side` for the four edge neighbours,
/// `corner` for the diagonals of a square support.
#[derive(Clone, Copy)]
pub(crate) struct Bilateral3x3Weights<'a> {
    pub(crate) corner: Option<&'a [u32; 256]>,
    pub(crate) side: &'a [u32; 256],
    pub(crate) center: u32,
}

/// Writes columns `1..width - 1` of one output row from source rows `a`,
/// `b` (the center row) and `c`, and returns the backend that wrote most of
/// them with the count its full registers wrote.
pub(crate) fn bilateral_3x3_interior_row_vector(
    [a, b, c]: [&[u8]; 3],
    dst: &mut [u8],
    weights: Bilateral3x3Weights<'_>,
) -> (usize, CvBackendKind) {
    let width = dst.len();
    let Some(count) = width.checked_sub(2) else {
        return (0, CvBackendKind::ScalarSpecialized);
    };
    let job = Bilateral3x3 {
        rows: [
            shifted_views(a, count),
            shifted_views(b, count),
            shifted_views(c, count),
        ],
        dst: &mut dst[1..1 + count],
        weights,
    };
    match weights.corner {
        Some(_) => dispatch(Bilateral3x3Row::<true>(job)),
        None => dispatch(Bilateral3x3Row::<false>(job)),
    }
}

struct Bilateral3x3<'a> {
    /// `rows[r][dx]` is source row `r` shifted by `dx` columns.
    rows: [[&'a [u8]; 3]; 3],
    dst: &'a mut [u8],
    weights: Bilateral3x3Weights<'a>,
}

struct Bilateral3x3Row<'a, const SQUARE: bool>(Bilateral3x3<'a>);

impl<const SQUARE: bool> U8Kernel for Bilateral3x3Row<'_, SQUARE> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(self) -> usize {
        let job = self.0;
        let count = job.dst.len();
        // Equal lengths let the lane loads drop their bounds checks.
        for view in job.rows.iter().flatten() {
            assert_eq!(view.len(), count);
        }
        let mut x = 0;
        while x + V::LANES <= count {
            bilateral_step::<V, SQUARE>(&job.rows, job.dst, job.weights, x);
            x += V::LANES;
        }
        let vector = x;
        while x < count {
            bilateral_step::<Lane1, SQUARE>(&job.rows, job.dst, job.weights, x);
            x += 1;
        }
        vector
    }
}

/// Weighted sum and weight sum of one register, as doubly widened quarters.
struct Accumulator<V: U8x> {
    weighted: [[I32Of<V>; 2]; 2],
    weights: [[I32Of<V>; 2]; 2],
}

#[inline(always)]
fn bilateral_step<V: U8x, const SQUARE: bool>(
    rows: &[[&[u8]; 3]; 3],
    dst: &mut [u8],
    weights: Bilateral3x3Weights<'_>,
    x: usize,
) {
    let lanes = x..x + V::LANES;
    let center = V::load(&rows[1][1][lanes.clone()]);
    let center_weight = <I32Of<V> as I32x>::splat(weights.center as i32);
    let [[c0, c1], [c2, c3]] = widen_quarters(center);
    let mut acc = Accumulator::<V> {
        weighted: [
            [
                c0.wrapping_mul(center_weight),
                c1.wrapping_mul(center_weight),
            ],
            [
                c2.wrapping_mul(center_weight),
                c3.wrapping_mul(center_weight),
            ],
        ],
        weights: [[center_weight; 2]; 2],
    };
    let side = weights.side;
    accumulate(&mut acc, V::load(&rows[0][1][lanes.clone()]), center, side);
    accumulate(&mut acc, V::load(&rows[1][0][lanes.clone()]), center, side);
    accumulate(&mut acc, V::load(&rows[1][2][lanes.clone()]), center, side);
    accumulate(&mut acc, V::load(&rows[2][1][lanes.clone()]), center, side);
    if SQUARE {
        let corner = weights.corner.unwrap_or(side);
        accumulate(
            &mut acc,
            V::load(&rows[0][0][lanes.clone()]),
            center,
            corner,
        );
        accumulate(
            &mut acc,
            V::load(&rows[0][2][lanes.clone()]),
            center,
            corner,
        );
        accumulate(
            &mut acc,
            V::load(&rows[2][0][lanes.clone()]),
            center,
            corner,
        );
        accumulate(
            &mut acc,
            V::load(&rows[2][2][lanes.clone()]),
            center,
            corner,
        );
    }
    let [[w0, w1], [w2, w3]] = acc.weighted;
    let [[s0, s1], [s2, s3]] = acc.weights;
    V::narrow_sat([
        <V::I16 as I16x>::narrow_sat([divide_rounded(w0, s0), divide_rounded(w1, s1)]),
        <V::I16 as I16x>::narrow_sat([divide_rounded(w2, s2), divide_rounded(w3, s3)]),
    ])
    .store(&mut dst[lanes]);
}

/// Adds `sample * table[|sample - center|]` and the weight to `acc`.
#[inline(always)]
fn accumulate<V: U8x>(acc: &mut Accumulator<V>, sample: V, center: V, table: &[u32; 256]) {
    let mut diffs = [0u8; 32];
    sample.abs_diff(center).store(&mut diffs);
    let mut gathered = [0i32; 32];
    for (weight, &diff) in gathered.iter_mut().zip(&diffs[..V::LANES]) {
        *weight = table[usize::from(diff)] as i32;
    }
    let [[g0, g1], [g2, g3]] = V::load_i32_wide(&gathered);
    let [[v0, v1], [v2, v3]] = widen_quarters(sample);
    let [[w0, w1], [w2, w3]] = &mut acc.weighted;
    let [[s0, s1], [s2, s3]] = &mut acc.weights;
    multiply_add(w0, s0, v0, g0);
    multiply_add(w1, s1, v1, g1);
    multiply_add(w2, s2, v2, g2);
    multiply_add(w3, s3, v3, g3);
}

#[inline(always)]
fn multiply_add<I: I32x>(weighted: &mut I, weights: &mut I, sample: I, weight: I) {
    *weighted = weighted.wrapping_add(sample.wrapping_mul(weight));
    *weights = weights.wrapping_add(weight);
}

#[inline(always)]
fn widen_quarters<V: U8x>(value: V) -> [[I32Of<V>; 2]; 2] {
    let [low, high] = value.widen();
    [low.widen(), high.widen()]
}

/// `(weighted + weights / 2) / weights` as `u32` division, for weight sums
/// below `2^24` and quotients below 256.
///
/// The dividend may use all 32 bits, so it is converted to `f32` in two
/// exact 16-bit halves; the single rounding of their sum and of the division
/// leave the truncated quotient at most one away from the exact one (the
/// relative error is below `2^-22` and the quotient below 256), and one
/// remainder check in each direction corrects it.
#[inline(always)]
fn divide_rounded<I: I32x>(weighted: I, weights: I) -> I {
    let low_mask = I::splat(0xFFFF);
    let dividend = weighted.wrapping_add(weights.shr::<1>());
    let high = dividend.shr::<16>().and(low_mask).to_f32();
    let low = dividend.and(low_mask).to_f32();
    let dividend_f32 = high.mul(<I::F32 as F32x>::splat(65536.0)).add(low);
    let estimate = dividend_f32.div(weights.to_f32()).to_i32_trunc();
    let remainder = dividend.wrapping_sub(estimate.wrapping_mul(weights));
    // Masks are all-ones (-1): subtracting one adds, adding one subtracts.
    let too_small = remainder.gt_mask(weights.wrapping_sub(I::splat(1)));
    let too_large = I::splat(0).gt_mask(remainder);
    estimate.wrapping_sub(too_small).wrapping_add(too_large)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blur::bilateral_backend::ScalarBilateral3x3;

    fn divide(weighted: u32, weights: u32) -> u32 {
        type I = I32Of<Lane1>;
        let mut out = [0i32];
        divide_rounded(I::splat(weighted as i32), I::splat(weights as i32)).store(&mut out);
        out[0] as u32
    }

    /// Every quotient boundary of every weight sum a 3x3 support can reach
    /// is exact, including dividends above `2^31`.
    #[test]
    fn divide_rounded_matches_u32_division_at_every_quotient_boundary() {
        let mut weights = 1u32;
        while weights <= 9 << 20 {
            for quotient in 0..256u32 {
                let base = quotient * weights;
                for offset in [0, 1, weights / 2, weights.saturating_sub(1)] {
                    let dividend = base + offset.min(weights - 1);
                    let Some(weighted) = dividend.checked_sub(weights / 2) else {
                        continue;
                    };
                    assert_eq!(
                        divide(weighted, weights),
                        (weighted + weights / 2) / weights,
                        "{weighted} / {weights}"
                    );
                }
            }
            weights = weights * 5 / 4 + 1;
        }
    }

    fn weights_for(config: BilateralConfig) -> Vec<u32> {
        let mut fixed = Vec::new();
        if config.spatial_support == BilateralSpatialSupport::Disc {
            prepare_bilateral_disc_fixed_weights(config, &mut fixed);
        } else {
            prepare_bilateral_fixed_weights(config, &mut fixed);
        }
        fixed
    }

    /// The vector interior matches the scalar rows for both supports, weight
    /// sums up to the `u32` limit (wide sigmas, full-range samples) and every
    /// tail width.
    #[test]
    fn interior_row_matches_scalar_rows_for_every_support_and_width() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.filter_bilateral",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.filter.filter_bilateral",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.filter.filter_bilateral",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.filter_bilateral",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.filter_bilateral",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                let configs = [(1.5, 16.0), (0.6, 3.0), (50.0, 2000.0)];
                for (spatial_sigma, range_sigma) in configs {
                    for spatial_support in [
                        BilateralSpatialSupport::Disc,
                        BilateralSpatialSupport::Square,
                    ] {
                        let config = BilateralConfig {
                            radius: 1,
                            spatial_sigma,
                            range_sigma,
                            border: BorderMode::Clamp,
                            spatial_support,
                        };
                        let fixed = weights_for(config);
                        let table = |start: usize| -> &[u32; 256] {
                            fixed[start..start + 256].try_into().expect("table")
                        };
                        let weights = if spatial_support == BilateralSpatialSupport::Disc {
                            Bilateral3x3Weights {
                                corner: None,
                                side: table(0),
                                center: fixed[256],
                            }
                        } else {
                            Bilateral3x3Weights {
                                corner: Some(table(0)),
                                side: table(256),
                                center: fixed[512],
                            }
                        };
                        for width in (0..=70usize).chain([131, 260]) {
                            for pattern in 0..3usize {
                                let rows: Vec<Vec<u8>> = (0..3)
                                    .map(|r| {
                                        (0..width)
                                            .map(|x| match pattern {
                                                0 => {
                                                    ((x * 97 + r * 131 + width)
                                                        .wrapping_mul(2_654_435_761)
                                                        >> 11)
                                                        as u8
                                                }
                                                1 => {
                                                    if (x + r) % 2 == 0 {
                                                        255
                                                    } else {
                                                        0
                                                    }
                                                }
                                                _ => 250 + ((x + r) % 6) as u8,
                                            })
                                            .collect()
                                    })
                                    .collect();
                                let [a, b, c] = [&rows[0][..], &rows[1][..], &rows[2][..]];
                                let mut expected = vec![0xA5u8; width];
                                match weights.corner {
                                    None => ScalarBilateral3x3::disc_interior_row(
                                        a,
                                        b,
                                        c,
                                        &mut expected,
                                        weights.side,
                                        weights.center,
                                    ),
                                    Some(corner) => ScalarBilateral3x3::square_interior_row(
                                        a,
                                        b,
                                        c,
                                        &mut expected,
                                        corner,
                                        weights.side,
                                        weights.center,
                                    ),
                                }
                                let mut actual = vec![0xA5u8; width];
                                bilateral_3x3_interior_row_vector([a, b, c], &mut actual, weights);
                                assert_eq!(
                                    actual, expected,
                                    "{spatial_support:?} sigma {spatial_sigma}/{range_sigma} width {width} pattern {pattern}"
                                );
                            }
                        }
                    }
                }
            },
        );
    }
}
