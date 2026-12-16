//! Per-channel sums, sums of squares, minima and maxima of packed rows on
//! the shared vector lanes.
//!
//! Each lane accumulates its own 32-bit sums and is folded into exact
//! 64-bit totals often enough that a sum of squares (at most `255^2` per
//! pixel) cannot overflow. The fold splits every 32-bit lane into its four
//! bytes and narrows them back into byte registers, so it needs no wide
//! stores; lane order does not matter for a total.

use eidos_core::CvBackendKind;
use eidos_frame::PackedChannels;
use eidos_frame::vector::{I16x, I32Of, I32x, U8Kernel, U8x, dispatch};

use super::vector_pixels::load_rgb;

/// Registers accumulated between folds; `32_768 * 255^2 < 2^31`.
const BLOCKS_PER_FOLD: usize = 32_768;

/// Exact statistics of one row, per logical channel `[r, g, b, a]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ChannelSums {
    pub(crate) sum: [u64; 4],
    pub(crate) sum_sq: [u64; 4],
    pub(crate) min: [u8; 4],
    pub(crate) max: [u8; 4],
}

impl ChannelSums {
    const fn new() -> Self {
        Self {
            sum: [0; 4],
            sum_sq: [0; 4],
            min: [u8::MAX; 4],
            max: [u8::MIN; 4],
        }
    }

    #[inline(always)]
    fn add(&mut self, channel: usize, value: u8) {
        let value_u64 = u64::from(value);
        self.sum[channel] += value_u64;
        self.sum_sq[channel] += value_u64 * value_u64;
        self.min[channel] = self.min[channel].min(value);
        self.max[channel] = self.max[channel].max(value);
    }
}

/// Statistics of the first `width` pixels of a packed row, and the backend
/// that ran. Alpha totals are only filled for four-channel layouts.
pub(crate) fn channel_sums_row(
    channels: PackedChannels,
    width: usize,
    row: &[u8],
) -> (ChannelSums, CvBackendKind) {
    struct Row<'a> {
        channels: PackedChannels,
        width: usize,
        row: &'a [u8],
    }
    impl U8Kernel for Row<'_> {
        type Output = ChannelSums;
        #[inline(always)]
        fn run<V: U8x>(self) -> ChannelSums {
            let bpp = self.channels.bytes_per_pixel();
            let mut totals = ChannelSums::new();
            let mut lanes = [LaneSums::<V>::new(); 4];
            let full = self.width / V::LANES * V::LANES;
            let mut pending = 0usize;
            for start in (0..full).step_by(V::LANES) {
                let (rgb, alpha) = load_rgb::<V>(self.channels, &self.row[start * bpp..]);
                for (lane, value) in lanes.iter_mut().zip(rgb) {
                    lane.add(value);
                }
                if let Some(alpha) = alpha {
                    lanes[3].add(alpha);
                }
                pending += 1;
                if pending == BLOCKS_PER_FOLD {
                    fold_sums(&mut lanes, &mut totals);
                    pending = 0;
                }
            }
            fold_sums(&mut lanes, &mut totals);
            for (channel, lane) in lanes.iter().enumerate() {
                lane.fold_extrema(channel, &mut totals);
            }
            let offsets = eidos_frame::packed_channel_offsets(self.channels);
            for pixel in self.row[full * bpp..self.width * bpp].chunks_exact(bpp) {
                totals.add(0, pixel[offsets.r]);
                totals.add(1, pixel[offsets.g]);
                totals.add(2, pixel[offsets.b]);
                if let Some(alpha) = offsets.a {
                    totals.add(3, pixel[alpha]);
                }
            }
            totals
        }
    }
    dispatch(Row {
        channels,
        width,
        row,
    })
}

/// One channel's per-lane accumulators: 32-bit quarters of the widened
/// register, as [`U8x::widen`] then [`I16x::widen`] split it.
#[derive(Clone, Copy)]
struct LaneSums<V: U8x> {
    min: V,
    max: V,
    sum: [[I32Of<V>; 2]; 2],
    sum_sq: [[I32Of<V>; 2]; 2],
}

impl<V: U8x> LaneSums<V> {
    #[inline(always)]
    fn new() -> Self {
        let zero = [[I32Of::<V>::splat(0); 2]; 2];
        Self {
            min: V::splat(u8::MAX),
            max: V::splat(u8::MIN),
            sum: zero,
            sum_sq: zero,
        }
    }

    #[inline(always)]
    fn add(&mut self, value: V) {
        self.min = self.min.min(value);
        self.max = self.max.max(value);
        let halves = value.widen();
        for half in 0..2 {
            let quarters = halves[half].widen();
            for quarter in 0..2 {
                let value = quarters[quarter];
                self.sum[half][quarter] = self.sum[half][quarter].wrapping_add(value);
                self.sum_sq[half][quarter] =
                    self.sum_sq[half][quarter].wrapping_add(value.wrapping_mul(value));
            }
        }
    }

    #[inline(always)]
    fn fold_extrema(&self, channel: usize, totals: &mut ChannelSums) {
        let mut bytes = [0u8; 32];
        self.min.store(&mut bytes);
        let min = bytes[..V::LANES].iter().copied().min();
        self.max.store(&mut bytes);
        let max = bytes[..V::LANES].iter().copied().max();
        totals.min[channel] = totals.min[channel].min(min.unwrap_or(u8::MAX));
        totals.max[channel] = totals.max[channel].max(max.unwrap_or(u8::MIN));
    }
}

/// Adds every lane's sums into `totals` and clears them.
#[inline(always)]
fn fold_sums<V: U8x>(lanes: &mut [LaneSums<V>; 4], totals: &mut ChannelSums) {
    let zero = [[I32Of::<V>::splat(0); 2]; 2];
    for (channel, lane) in lanes.iter_mut().enumerate() {
        totals.sum[channel] += lane_total::<V>(lane.sum);
        totals.sum_sq[channel] += lane_total::<V>(lane.sum_sq);
        lane.sum = zero;
        lane.sum_sq = zero;
    }
}

/// The total of non-negative 32-bit lanes, byte plane by byte plane.
#[inline(always)]
fn lane_total<V: U8x>(quarters: [[I32Of<V>; 2]; 2]) -> u64 {
    byte_plane_total::<V, 24>(quarters)
        + (byte_plane_total::<V, 16>(quarters) << 8)
        + (byte_plane_total::<V, 8>(quarters) << 16)
        + (byte_plane_total::<V, 0>(quarters) << 24)
}

/// The total of byte `(24 - LIFT) / 8` of every lane.
#[inline(always)]
fn byte_plane_total<V: U8x, const LIFT: i32>(quarters: [[I32Of<V>; 2]; 2]) -> u64 {
    let plane = V::narrow_sat([
        <V::I16 as I16x>::narrow_sat([
            byte_of::<V, LIFT>(quarters[0][0]),
            byte_of::<V, LIFT>(quarters[0][1]),
        ]),
        <V::I16 as I16x>::narrow_sat([
            byte_of::<V, LIFT>(quarters[1][0]),
            byte_of::<V, LIFT>(quarters[1][1]),
        ]),
    ]);
    let mut bytes = [0u8; 32];
    plane.store(&mut bytes);
    bytes[..V::LANES].iter().map(|&byte| u64::from(byte)).sum()
}

/// Byte `(24 - LIFT) / 8` of each lane: lift it into the top byte, then
/// shift it back down. Both counts stay inside every backend's immediate
/// range (NEON rejects a right shift by zero even in an untaken branch).
#[inline(always)]
fn byte_of<V: U8x, const LIFT: i32>(value: I32Of<V>) -> I32Of<V> {
    value.shl::<LIFT>().shr::<24>().and(I32Of::<V>::splat(0xFF))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAYOUTS: [PackedChannels; 4] = [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ];

    fn oracle(channels: PackedChannels, width: usize, row: &[u8]) -> ChannelSums {
        let offsets = eidos_frame::packed_channel_offsets(channels);
        let mut totals = ChannelSums::new();
        for pixel in row.chunks_exact(channels.bytes_per_pixel()).take(width) {
            totals.add(0, pixel[offsets.r]);
            totals.add(1, pixel[offsets.g]);
            totals.add(2, pixel[offsets.b]);
            if let Some(alpha) = offsets.a {
                totals.add(3, pixel[alpha]);
            }
        }
        totals
    }

    #[test]
    fn vector_channel_sums_match_the_scalar_totals_for_every_layout_and_tail() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.color.measure_color_stats",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.color.measure_color_stats",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.color.measure_color_stats",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.color.measure_color_stats",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.color.measure_color_stats",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for channels in LAYOUTS {
                    for width in (0..70).chain([257, 1000]) {
                        let row: Vec<u8> = (0..width * channels.bytes_per_pixel() + 5)
                            .map(|index| match index % 11 {
                                0 => 0,
                                5 => 255,
                                _ => (index * 97 + 13 + width) as u8,
                            })
                            .collect();
                        assert_eq!(
                            channel_sums_row(channels, width, &row).0,
                            oracle(channels, width, &row),
                            "{channels:?} width={width}"
                        );
                    }
                }
            },
        );
    }

    #[test]
    fn vector_channel_sums_fold_before_saturated_lanes_overflow() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.color.measure_color_stats",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.color.measure_color_stats",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.color.measure_color_stats",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.color.measure_color_stats",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.color.measure_color_stats",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                // Enough all-255 pixels that one lane sees several folds.
                let width = BLOCKS_PER_FOLD * 32 * 2 + 17;
                let row = vec![u8::MAX; width * 4];
                let (sums, _) = channel_sums_row(PackedChannels::Rgba, width, &row);
                assert_eq!(sums, oracle(PackedChannels::Rgba, width, &row));
            },
        );
    }
}
