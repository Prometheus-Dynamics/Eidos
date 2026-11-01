use crate::{ExactU8StretchAffine, ExactU8StretchReciprocal};
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(crate) fn build_stretch_table(low: u8, high: u8, table: &mut [u8; 256]) {
    let low = low as i32;
    let range = (high as i32 - low).max(1);
    for (input, output) in table.iter_mut().enumerate() {
        let scaled = ((input as i32 - low) * 255 + range / 2) / range;
        *output = scaled.clamp(0, 255) as u8;
    }
}

pub(crate) fn derive_exact_u8_stretch_affine(range: u8) -> Option<ExactU8StretchAffine> {
    if range == 0 {
        return None;
    }
    let range = i32::from(range);

    // An exact shift-8 multiplier, when one exists, is adjacent to the ideal
    // rational slope. The small symmetric window also keeps construction
    // independent of the range size.
    let ideal_floor = 65_280 / range;
    for multiplier in ideal_floor.saturating_sub(1)..=ideal_floor + 2 {
        let mut first_bias = 0i32;
        let mut last_bias = 255i32;
        for delta in 0..=range {
            let expected = (delta * 255 + range / 2) / range;
            first_bias = first_bias.max(expected * 256 - delta * multiplier);
            last_bias = last_bias.min(expected * 256 + 255 - delta * multiplier);
        }
        if first_bias > last_bias {
            continue;
        }
        let affine = ExactU8StretchAffine {
            multiplier: multiplier as u16,
            bias: first_bias as u16,
        };
        if exact_u8_stretch_affine_matches(range as u8, affine) {
            return Some(affine);
        }
    }
    None
}

/// The reciprocal form of the stretch over `range` when one is exact for
/// every delta: the multiplier rounds `2^(16 + shift)` up, for the smallest
/// shift that keeps it within 16 bits and matches the integer quotient.
pub(crate) fn derive_exact_u8_stretch_reciprocal(range: u8) -> Option<ExactU8StretchReciprocal> {
    if range == 0 {
        return None;
    }
    let range = u32::from(range);
    let half = range / 2;
    // Shifts start at one: NEON has no zero-bit vector shift.
    (1..=8u8).find_map(|shift| {
        let multiplier = (1u32 << (16 + u32::from(shift))).div_ceil(range);
        let exact = multiplier <= u32::from(u16::MAX)
            && (0..=range).all(|delta| {
                let numerator = delta * 255 + half;
                ((numerator * multiplier) >> 16) >> shift == numerator / range
            });
        exact.then_some(ExactU8StretchReciprocal {
            multiplier: multiplier as u16,
            shift,
        })
    })
}

#[inline(always)]
pub(crate) fn exact_u8_stretch_affine_value(
    value: u8,
    low: u8,
    range: u8,
    affine: ExactU8StretchAffine,
) -> u8 {
    let delta = value.saturating_sub(low).min(range);
    ((u16::from(delta) * affine.multiplier + affine.bias) >> 8) as u8
}

fn exact_u8_stretch_affine_matches(range: u8, affine: ExactU8StretchAffine) -> bool {
    let range_u16 = u16::from(range);
    if u32::from(range) * u32::from(affine.multiplier) + u32::from(affine.bias)
        > u32::from(u16::MAX)
    {
        return false;
    }
    (0..=range_u16).all(|delta| {
        let expected = (delta * 255 + range_u16 / 2) / range_u16;
        let actual = (delta * affine.multiplier + affine.bias) >> 8;
        actual == expected
    })
}

pub(crate) fn build_equalize_table(histogram: &[u32; 256], table: &mut [u8; 256]) {
    let total: u32 = histogram.iter().sum();
    if total == 0 {
        table.fill(0);
        return;
    }
    let cdf_min = histogram
        .iter()
        .copied()
        .find(|count| *count != 0)
        .unwrap_or(0);
    if cdf_min == total {
        for (i, value) in table.iter_mut().enumerate() {
            *value = i as u8;
        }
        return;
    }
    let mut cdf = 0u32;
    for (i, count) in histogram.iter().enumerate() {
        cdf += *count;
        let value = ((cdf.saturating_sub(cdf_min)) as f32 / (total - cdf_min) as f32) * 255.0;
        table[i] = value.round().clamp(0.0, 255.0) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::{
        build_stretch_table, derive_exact_u8_stretch_affine, exact_u8_stretch_affine_value,
    };

    #[test]
    fn selected_stretch_route_matches_frozen_scalar_for_all_ranges_and_values() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.contrast_stretch",
                    daedalus_accel::Backend::Neon32,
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
            ],
            || {
                let affines = core::array::from_fn::<_, 256, _>(|range| {
                    derive_exact_u8_stretch_affine(range as u8)
                });
                assert_eq!(affines.iter().flatten().count(), 119);
                let range_192 = affines[192].expect("range 192 exact affine");
                assert_eq!(range_192.multiplier, 340);
                assert!((128..=131).contains(&range_192.bias));

                let mut table = [0u8; 256];
                let mut ranges = 0usize;
                let mut values = 0usize;
                for low in 0u16..=254 {
                    for high in low + 1..=255 {
                        let low_u8 = low as u8;
                        let high_u8 = high as u8;
                        let range = (high - low) as u8;
                        build_stretch_table(low_u8, high_u8, &mut table);
                        for (input, &fallback) in table.iter().enumerate() {
                            let expected = (((input as i32 - i32::from(low)) * 255
                                + i32::from(range) / 2)
                                / i32::from(range))
                            .clamp(0, 255) as u8;
                            let actual = affines[range as usize].map_or(fallback, |affine| {
                                exact_u8_stretch_affine_value(input as u8, low_u8, range, affine)
                            });
                            assert_eq!(actual, expected, "low={low}, high={high}, input={input}");
                            values += 1;
                        }
                        ranges += 1;
                    }
                }
                assert_eq!(ranges, 32_640);
                assert_eq!(values, 32_640 * 256);
            },
        );
    }
}
