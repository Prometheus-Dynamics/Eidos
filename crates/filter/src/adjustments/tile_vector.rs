//! Per-tile pixel maps on the vector layer.
//!
//! Tile adjustments first gather statistics per tile (scalar passes), then
//! map every pixel of a tile through one function of its value. The maps
//! below are those functions in vector lanes, each exact against its
//! scalar form; [`map_tiles_row`] runs them over one row, one dispatch per
//! row, with single lanes for the columns of a tile that do not fill a
//! register.

use crate::lanes::round_to_u8;
use eidos_core::CvBackendKind;
use eidos_frame::vector::{F32Of, F32x, I32Of, I32x, Lane1, U8Kernel, U8x, dispatch};
use eidos_frame::window_stats::{narrow_quarters, wide_quarters};

/// One tile's pixel map.
pub(crate) trait TileMap: Copy {
    fn apply<V: U8x>(self, value: V) -> V;
}

/// Maps the columns of tile `t` (`t * tile_width..`, clipped to the row)
/// through `maps[t]`; `None` leaves a tile as it is.
pub(super) fn map_tiles_row<M: TileMap>(row: &mut [u8], tile_width: usize, maps: &[Option<M>]) {
    struct Tiles<'a, M> {
        row: &'a mut [u8],
        tile_width: usize,
        maps: &'a [Option<M>],
    }
    impl<M: TileMap> Tiles<'_, M> {
        #[inline(always)]
        fn step<V: U8x>(&mut self, map: M, x: usize) {
            map.apply(V::load(&self.row[x..])).store(&mut self.row[x..]);
        }
    }
    impl<M: TileMap> U8Kernel for Tiles<'_, M> {
        /// Pixels mapped by full registers and by single lanes.
        type Output = (usize, usize);

        #[inline(always)]
        fn run<V: U8x>(mut self) -> (usize, usize) {
            let (mut vector, mut single) = (0, 0);
            for (tile, map) in self.maps.iter().enumerate() {
                let Some(map) = *map else { continue };
                let start = tile * self.tile_width;
                let end = (start + self.tile_width).min(self.row.len());
                let mut x = start;
                while x + V::LANES <= end {
                    self.step::<V>(map, x);
                    x += V::LANES;
                }
                vector += x - start;
                single += end - x;
                while x < end {
                    self.step::<Lane1>(map, x);
                    x += 1;
                }
            }
            (vector, single)
        }
    }
    if maps.iter().all(Option::is_none) {
        return;
    }
    let ((vector, single), backend) = dispatch(Tiles {
        row,
        tile_width,
        maps,
    });
    eidos_frame::backend_tally::note(backend, vector);
    eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, single);
}

/// `((value - mean) * scale + target_mean).round().clamp(0, 255)` in `f32`.
#[derive(Clone, Copy)]
pub(crate) struct AffineF32 {
    pub(super) mean: f32,
    pub(super) scale: f32,
    pub(super) target_mean: f32,
}

#[cfg(test)]
impl AffineF32 {
    fn scalar(self, value: u8) -> u8 {
        let normalized = ((value as f32 - self.mean) * self.scale) + self.target_mean;
        normalized.round().clamp(0.0, 255.0) as u8
    }
}

impl TileMap for AffineF32 {
    #[inline(always)]
    fn apply<V: U8x>(self, value: V) -> V {
        let splat = F32Of::<V>::splat;
        let mut quarters = wide_quarters(value);
        for part in 0..2 {
            for index in 0..2 {
                let quarter = &mut quarters[part][index];
                let normalized = quarter
                    .to_f32()
                    .sub(splat(self.mean))
                    .mul(splat(self.scale))
                    .add(splat(self.target_mean));
                *quarter = round_to_u8(normalized);
            }
        }
        narrow_quarters::<V>(quarters)
    }
}

/// `((value * scale_q16 + offset_q16 + 2^15) >> 16).clamp(0, 255)`, in
/// `i32` lanes when [`AffineQ16::new`] shows no step can overflow.
#[derive(Clone, Copy)]
pub(crate) struct AffineQ16 {
    scale: i32,
    offset: i32,
}

impl AffineQ16 {
    pub(super) fn new(scale_q16: i64, offset_q16: i64) -> Option<Self> {
        let bound = 255 * scale_q16.abs() + offset_q16.abs() + (1 << 15);
        (bound <= i64::from(i32::MAX)).then(|| Self {
            scale: scale_q16 as i32,
            offset: (offset_q16 + (1 << 15)) as i32,
        })
    }
}

impl TileMap for AffineQ16 {
    #[inline(always)]
    fn apply<V: U8x>(self, value: V) -> V {
        let (scale, offset) = (
            I32Of::<V>::splat(self.scale),
            I32Of::<V>::splat(self.offset),
        );
        let mut quarters = wide_quarters(value);
        for part in 0..2 {
            for index in 0..2 {
                let quarter = &mut quarters[part][index];
                *quarter = quarter.wrapping_mul(scale).wrapping_add(offset).shr::<16>();
            }
        }
        narrow_quarters::<V>(quarters)
    }
}

/// `trunc(numerator / divisor)` for integer numerators, through one `f32`
/// division: exact over the domains [`GainMilli`] and [`StretchRange`]
/// use, which the tests check exhaustively.
#[inline(always)]
fn divide_trunc<F: F32x>(numerator: F::I32, divisor: F) -> F::I32 {
    numerator.to_f32().div(divisor).to_i32_trunc()
}

/// `min((value * gain + 500) / 1000, 255)`, the gain in milli-units.
#[derive(Clone, Copy)]
pub(crate) struct GainMilli {
    pub(super) gain: u16,
}

impl TileMap for GainMilli {
    #[inline(always)]
    fn apply<V: U8x>(self, value: V) -> V {
        let gain = I32Of::<V>::splat(i32::from(self.gain));
        let (half, thousand) = (I32Of::<V>::splat(500), F32Of::<V>::splat(1000.0));
        let mut quarters = wide_quarters(value);
        for part in 0..2 {
            for index in 0..2 {
                let quarter = &mut quarters[part][index];
                *quarter = divide_trunc(quarter.wrapping_mul(gain).wrapping_add(half), thousand);
            }
        }
        narrow_quarters::<V>(quarters)
    }
}

/// `(((value - low) * 255 + range / 2) / range).clamp(0, 255)`, with
/// `range` in `1..=255` and division truncating toward zero.
#[derive(Clone, Copy)]
pub(crate) struct StretchRange {
    pub(super) low: u8,
    pub(super) range: u8,
}

impl TileMap for StretchRange {
    #[inline(always)]
    fn apply<V: U8x>(self, value: V) -> V {
        let splat = I32Of::<V>::splat;
        let (low, half) = (splat(i32::from(self.low)), splat(i32::from(self.range / 2)));
        let range = F32Of::<V>::splat(f32::from(self.range));
        let mut quarters = wide_quarters(value);
        for part in 0..2 {
            for index in 0..2 {
                let quarter = &mut quarters[part][index];
                let numerator = quarter
                    .wrapping_sub(low)
                    .wrapping_mul(splat(255))
                    .wrapping_add(half);
                *quarter = divide_trunc(numerator, range);
            }
        }
        narrow_quarters::<V>(quarters)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `divide_trunc` on every numerator either map can produce.
    #[test]
    fn f32_division_truncates_exactly_over_both_domains() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.tile_mean_stddev_normalize",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.filter.tile_mean_stddev_normalize",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.filter.tile_mean_stddev_normalize",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.tile_mean_stddev_normalize",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.tile_mean_stddev_normalize",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                let trunc = |numerator: i32, divisor: f32| (numerator as f32 / divisor) as i32;
                for numerator in 0..=255 * 65_535 + 500 {
                    assert_eq!(trunc(numerator, 1000.0), numerator / 1000, "{numerator}");
                }
                for range in 1..=255i32 {
                    for delta in -255..=255 {
                        let numerator = delta * 255 + range / 2;
                        assert_eq!(trunc(numerator, range as f32), numerator / range);
                    }
                }
            },
        );
    }

    #[test]
    fn maps_match_their_scalar_forms_on_every_value() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.tile_mean_stddev_fixed_point_normalize",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.filter.tile_mean_stddev_fixed_point_normalize",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.filter.tile_mean_stddev_fixed_point_normalize",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.tile_mean_stddev_fixed_point_normalize",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.tile_mean_stddev_fixed_point_normalize",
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
                (
                    "eidos.filter.tile_mean_gain_map_correction",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.filter.tile_mean_gain_map_correction",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.filter.tile_mean_gain_map_correction",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.tile_mean_gain_map_correction",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.tile_mean_gain_map_correction",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                struct Apply<M>(M, Vec<u8>);
                impl<M: TileMap> U8Kernel for Apply<M> {
                    type Output = Vec<u8>;
                    fn run<V: U8x>(mut self) -> Vec<u8> {
                        for chunk in self.1.chunks_exact_mut(V::LANES) {
                            self.0.apply(V::load(chunk)).store(chunk);
                        }
                        self.1
                    }
                }
                fn run<M: TileMap>(map: M) -> Vec<u8> {
                    let values: Vec<u8> = (0..=255).collect();
                    let vector = dispatch(Apply(map, values.clone())).0;
                    let single = Apply(map, values).run::<Lane1>();
                    assert_eq!(vector, single);
                    vector
                }
                for gain in [0, 1, 999, 1000, 1001, 4000, u16::MAX] {
                    let expected: Vec<u8> = (0..=255u32)
                        .map(|v| ((v * u32::from(gain) + 500) / 1000).min(255) as u8)
                        .collect();
                    assert_eq!(run(GainMilli { gain }), expected, "gain {gain}");
                }
                for (low, high) in [(0, 1), (0, 255), (20, 200), (254, 255), (100, 101)] {
                    let range = high - low;
                    let expected: Vec<u8> = (0..=255i32)
                        .map(|v| {
                            let range = i32::from(range);
                            (((v - i32::from(low)) * 255 + range / 2) / range).clamp(0, 255) as u8
                        })
                        .collect();
                    assert_eq!(run(StretchRange { low, range }), expected, "{low}..{high}");
                }
                for (scale, offset) in [(65_536, 0), (786_432, -50_000_000), (-3_000, 9_000_000)] {
                    let map = AffineQ16::new(scale, offset).expect("fits");
                    let expected: Vec<u8> = (0..=255i64)
                        .map(|v| ((v * scale + offset + 32_768) >> 16).clamp(0, 255) as u8)
                        .collect();
                    assert_eq!(run(map), expected, "{scale} {offset}");
                }
                assert!(AffineQ16::new(1 << 24, 0).is_none());
                for (mean, scale, target_mean) in
                    [(127.3, 1.7, 128.0), (3.0, 12.0, 0.0), (250.0, 0.01, 255.0)]
                {
                    let map = AffineF32 {
                        mean,
                        scale,
                        target_mean,
                    };
                    let expected: Vec<u8> = (0..=255).map(|v| map.scalar(v)).collect();
                    assert_eq!(run(map), expected, "{mean} {scale} {target_mean}");
                }
            },
        );
    }
}
