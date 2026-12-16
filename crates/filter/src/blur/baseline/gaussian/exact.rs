//! Exact Gaussian sums for the radii whose `u32` arithmetic overflows.
//!
//! The Gaussian kernel of radius `r` is row `2r` of Pascal's triangle, which
//! totals `4^r`, so the window of a pixel sums to at most `255 * 16^r` and
//! the output is that sum rounded and shifted right by `4r` bits. The `u32`
//! rows hold it through radius 6 (`255 * 2^24 + 2^23 < 2^32`). Past that:
//!
//! - radius 7 to 14 sum in `u64`: `255 * 2^56 + 2^55 < 2^64`;
//! - radius 15 to [`GAUSSIAN_MAX_RADIUS`] sum in [`Wide`], five 64-bit limbs
//!   (320 bits): the largest sum `255 * 2^252` is below `2^260`.
//!
//! The weights are exact `u128` binomials (`C(126, 63) < 2^123`). Both
//! widths keep a ring of `2r + 1` horizontal rows rather than the whole
//! image's, since a `Wide` row is 40 bytes a pixel.

use super::*;

/// The largest radius `BlurConfig` documents, and the largest the sums here
/// hold exactly.
pub(crate) const GAUSSIAN_MAX_RADIUS: u32 = 63;
/// The largest radius whose `u32` sums are exact.
pub(crate) const GAUSSIAN_U32_MAX_RADIUS: u32 = 6;
/// The largest radius whose `u64` sums are exact.
pub(crate) const GAUSSIAN_U64_MAX_RADIUS: u32 = 14;

const LIMBS: usize = 5;

/// An unsigned integer of [`LIMBS`] little-endian 64-bit limbs. Callers keep
/// every value below `2^260`, so nothing here carries out of the top limb.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Wide([u64; LIMBS]);

/// The window sum of the exact Gaussian rows: `u64` or [`Wide`].
pub(crate) trait GaussianSum: Copy + Default {
    /// `value * weight`.
    fn weighted(value: u8, weight: u128) -> Self;
    /// `self + other`.
    fn add(self, other: Self) -> Self;
    /// `self * weight`.
    fn scaled(self, weight: u128) -> Self;
    /// `(self + 2^(bits - 1)) >> bits` as a byte, `bits >= 1`.
    fn rounded_shift(self, bits: u32) -> u8;
}

impl GaussianSum for u64 {
    #[inline]
    fn weighted(value: u8, weight: u128) -> Self {
        u64::from(value) * weight as u64
    }

    #[inline]
    fn add(self, other: Self) -> Self {
        self + other
    }

    #[inline]
    fn scaled(self, weight: u128) -> Self {
        self * weight as u64
    }

    #[inline]
    fn rounded_shift(self, bits: u32) -> u8 {
        ((self + (1u64 << (bits - 1))) >> bits).min(255) as u8
    }
}

impl Wide {
    fn from_u128(value: u128) -> Self {
        let mut limbs = [0; LIMBS];
        limbs[0] = value as u64;
        limbs[1] = (value >> 64) as u64;
        Self(limbs)
    }
}

impl GaussianSum for Wide {
    #[inline]
    fn weighted(value: u8, weight: u128) -> Self {
        Self::from_u128(weight).scaled(u128::from(value))
    }

    #[inline]
    fn add(self, other: Self) -> Self {
        let mut out = [0u64; LIMBS];
        let mut carry = 0u128;
        for (limb, (&a, &b)) in out.iter_mut().zip(self.0.iter().zip(other.0.iter())) {
            let sum = u128::from(a) + u128::from(b) + carry;
            *limb = sum as u64;
            carry = sum >> 64;
        }
        Self(out)
    }

    #[inline]
    fn scaled(self, weight: u128) -> Self {
        let multiplier = [weight as u64, (weight >> 64) as u64];
        let mut out = [0u64; LIMBS];
        for (j, &m) in multiplier.iter().enumerate() {
            if m == 0 {
                continue;
            }
            let mut carry = 0u128;
            for i in 0..LIMBS - j {
                // a * m + out + carry <= (2^64 - 1)^2 + 2 (2^64 - 1) < 2^128.
                let t = u128::from(self.0[i]) * u128::from(m) + u128::from(out[i + j]) + carry;
                out[i + j] = t as u64;
                carry = t >> 64;
            }
        }
        Self(out)
    }

    fn rounded_shift(self, bits: u32) -> u8 {
        let bits = bits as usize;
        let mut half = [0u64; LIMBS];
        half[(bits - 1) / 64] = 1u64 << ((bits - 1) % 64);
        let sum = self.add(Self(half)).0;
        let (limb, offset) = (bits / 64, bits % 64);
        if sum.iter().skip(limb + 2).any(|&l| l != 0) {
            return 255;
        }
        let low = u128::from(sum[limb]);
        let high = sum.get(limb + 1).map_or(0, |&l| u128::from(l));
        ((low | (high << 64)) >> offset).min(255) as u8
    }
}

/// The binomial weights of order `2 * radius`, exact for every radius up to
/// [`GAUSSIAN_MAX_RADIUS`].
pub(crate) fn binomial_weights_u128(radius: usize, weights: &mut Vec<u128>) {
    weights.clear();
    weights.push(1);
    for _ in 0..radius * 2 {
        weights.push(1);
        for k in (1..weights.len() - 1).rev() {
            weights[k] += weights[k - 1];
        }
    }
}

/// Scratch of the exact Gaussian rows, kept across frames.
#[derive(Default)]
pub(crate) struct GaussianExactScratch {
    kernel: Vec<u128>,
    ring_u64: Vec<u64>,
    vertical_u64: Vec<u64>,
    ring_wide: Vec<Wide>,
    vertical_wide: Vec<Wide>,
    ring_tags: Vec<usize>,
}

impl GaussianExactScratch {
    pub(crate) fn capacity_bytes(&self) -> usize {
        self.kernel.capacity() * core::mem::size_of::<u128>()
            + (self.ring_u64.capacity() + self.vertical_u64.capacity())
                * core::mem::size_of::<u64>()
            + (self.ring_wide.capacity() + self.vertical_wide.capacity())
                * core::mem::size_of::<Wide>()
            + self.ring_tags.capacity() * core::mem::size_of::<usize>()
    }

    /// Releases the buffers of the width this radius doesn't use.
    fn keep_only(&mut self, wide: bool) {
        if wide {
            self.ring_u64 = Vec::new();
            self.vertical_u64 = Vec::new();
        } else {
            self.ring_wide = Vec::new();
            self.vertical_wide = Vec::new();
        }
    }
}

/// Where the exact rows go: a frame's visible rows, or a tight buffer.
trait ExactRows {
    fn each_row(&mut self, row: &mut dyn FnMut(usize, &mut [u8])) -> EidosResult<()>;
}

impl ExactRows for &mut eidos_core::FrameLease {
    fn each_row(&mut self, row: &mut dyn FnMut(usize, &mut [u8])) -> EidosResult<()> {
        let mut dst = self.visible_rows_mut(0)?;
        dst.for_each_row_mut(|y, mut dst_row| row(y, dst_row.data()));
        Ok(())
    }
}

/// A tight `width`-byte-row buffer.
struct TightRows<'a> {
    data: &'a mut [u8],
    width: usize,
}

impl ExactRows for TightRows<'_> {
    fn each_row(&mut self, row: &mut dyn FnMut(usize, &mut [u8])) -> EidosResult<()> {
        for (y, out) in self.data.chunks_exact_mut(self.width.max(1)).enumerate() {
            row(y, out);
        }
        Ok(())
    }
}

/// The Gaussian blur for a radius from `GAUSSIAN_U32_MAX_RADIUS + 1` to
/// [`GAUSSIAN_MAX_RADIUS`], exact on every image.
pub(crate) fn gaussian_blur_rows_exact(
    config: BlurConfig,
    src: &LumaRows<'_>,
    dst_frame: &mut eidos_core::FrameLease,
    scratch: &mut GaussianExactScratch,
    timings: &mut GaussianStageTimings,
) -> EidosResult<()> {
    exact_blur(config, src, dst_frame, scratch, timings)
}

/// [`gaussian_blur_rows_exact`] into a tight buffer of `src`'s size (the
/// sharpening ops' blurred copy).
pub(crate) fn gaussian_blur_exact_into(
    config: BlurConfig,
    src: &LumaRows<'_>,
    out: &mut [u8],
    scratch: &mut GaussianExactScratch,
) -> EidosResult<()> {
    let width = src.width();
    exact_blur(
        config,
        src,
        TightRows { data: out, width },
        scratch,
        &mut GaussianStageTimings::default(),
    )
}

fn exact_blur(
    config: BlurConfig,
    src: &LumaRows<'_>,
    dst_frame: impl ExactRows,
    scratch: &mut GaussianExactScratch,
    timings: &mut GaussianStageTimings,
) -> EidosResult<()> {
    debug_assert!((GAUSSIAN_U32_MAX_RADIUS + 1..=GAUSSIAN_MAX_RADIUS).contains(&config.radius));
    binomial_weights_u128(config.radius as usize, &mut scratch.kernel);
    let wide = config.radius > GAUSSIAN_U64_MAX_RADIUS;
    scratch.keep_only(wide);
    let GaussianExactScratch {
        kernel,
        ring_u64,
        vertical_u64,
        ring_wide,
        vertical_wide,
        ring_tags,
    } = scratch;
    if wide {
        exact_rows(
            config,
            src,
            dst_frame,
            kernel,
            ring_wide,
            vertical_wide,
            ring_tags,
            timings,
        )
    } else {
        exact_rows(
            config,
            src,
            dst_frame,
            kernel,
            ring_u64,
            vertical_u64,
            ring_tags,
            timings,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn exact_rows<A: GaussianSum>(
    config: BlurConfig,
    src: &LumaRows<'_>,
    mut dst_frame: impl ExactRows,
    kernel: &[u128],
    ring: &mut Vec<A>,
    vertical: &mut Vec<A>,
    ring_tags: &mut Vec<usize>,
    timings: &mut GaussianStageTimings,
) -> EidosResult<()> {
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let taps = kernel.len();
    let shift = 4 * config.radius;
    let kernel_sum = 1u128 << (2 * config.radius);
    ring.clear();
    ring.resize(width.saturating_mul(taps), A::default());
    vertical.clear();
    vertical.resize(width, A::default());
    ring_tags.clear();
    ring_tags.resize(taps, usize::MAX);
    let mut result = Ok(());
    dst_frame.each_row(&mut |y, dst_row| {
        if result.is_err() {
            return;
        }
        vertical.fill(A::default());
        for (k, &wy) in kernel.iter().enumerate() {
            let yy = y as i32 - radius + k as i32;
            if yy < 0 || yy >= height as i32 {
                match config.border {
                    BorderMode::Constant(value) => {
                        let fill = A::weighted(value, kernel_sum).scaled(wy);
                        for sum in vertical.iter_mut() {
                            *sum = sum.add(fill);
                        }
                        continue;
                    }
                    BorderMode::Transparent => continue,
                    BorderMode::Skip => {
                        result = Err(EidosError::InvalidFrameDescriptor {
                            reason: "sample skipped by border policy",
                        });
                        return;
                    }
                    BorderMode::Clamp
                    | BorderMode::Mirror
                    | BorderMode::Repeat
                    | BorderMode::Reflect101 => {}
                }
            }
            let Some((_, mapped)) = border_coord(config.border, 1, height, 0, yy) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "source frame has no sampleable rows",
                });
                return;
            };
            let slot = mapped % taps;
            let row = &mut ring[slot * width..(slot + 1) * width];
            if ring_tags[slot] != mapped {
                let stage = timings.start();
                if let Err(err) = exact_horizontal_row(
                    config.border,
                    src,
                    width,
                    height,
                    mapped as i32,
                    radius,
                    kernel,
                    row,
                ) {
                    ring_tags[slot] = usize::MAX;
                    result = Err(err);
                    return;
                }
                ring_tags[slot] = mapped;
                timings.add_horizontal(stage);
            }
            for (sum, &horizontal) in vertical.iter_mut().zip(row.iter()) {
                *sum = sum.add(horizontal.scaled(wy));
            }
        }
        let stage = timings.start();
        for (dst, sum) in dst_row.iter_mut().zip(vertical.iter()).take(width) {
            *dst = sum.rounded_shift(shift);
        }
        timings.add_vertical_output(stage);
    })?;
    result
}

#[allow(clippy::too_many_arguments)]
fn exact_horizontal_row<A: GaussianSum>(
    border: BorderMode,
    src: &LumaRows<'_>,
    width: usize,
    height: usize,
    y: i32,
    radius: i32,
    kernel: &[u128],
    out: &mut [A],
) -> EidosResult<()> {
    for (x, sum) in out.iter_mut().enumerate().take(width) {
        let mut horizontal = A::default();
        for (k, &wx) in kernel.iter().enumerate() {
            let xx = x as i32 - radius + k as i32;
            let value = sample_luma(border, src, width, height, xx, y)?;
            horizontal = horizontal.add(A::weighted(value, wx));
        }
        *sum = horizontal;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binomial_weights_match_pascal_and_total_four_to_the_radius() {
        let mut weights = Vec::new();
        for radius in 0..=GAUSSIAN_MAX_RADIUS as usize {
            binomial_weights_u128(radius, &mut weights);
            assert_eq!(weights.len(), 2 * radius + 1);
            assert_eq!(weights[0], 1);
            assert_eq!(weights[radius * 2], 1);
            // The total is 4^r: below 2^127 through radius 63, so this sum
            // cannot overflow.
            assert_eq!(weights.iter().sum::<u128>(), 1u128 << (2 * radius));
        }
        binomial_weights_u128(3, &mut weights);
        assert_eq!(weights, [1, 6, 15, 20, 15, 6, 1]);
    }

    #[test]
    fn wide_rounded_shift_matches_u128_where_both_fit() {
        for (value, weight, bits) in [
            (255u8, 1u128 << 100, 100u32),
            (255, (1u128 << 100) - 1, 100),
            (17, 3u128 << 90, 91),
            (1, 1, 1),
            (255, u128::MAX >> 9, 64),
            (128, 1u128 << 63, 63),
            (200, 12345u128 << 70, 72),
        ] {
            let wide = Wide::weighted(value, weight);
            let exact = u128::from(value) * weight;
            let expected = ((exact >> (bits - 1)).div_ceil(2)).min(255) as u8;
            assert_eq!(
                wide.rounded_shift(bits),
                expected,
                "{value} {weight} {bits}"
            );
        }
        // The largest sum of radius 63: every pixel 255, a window of 16^63.
        let top = Wide::weighted(255, 1u128 << 126).scaled(1u128 << 126);
        assert_eq!(top.rounded_shift(252), 255);
        let below = Wide::weighted(254, 1u128 << 126).scaled(1u128 << 126);
        assert_eq!(below.rounded_shift(252), 254);
        let half = Wide::weighted(1, 1u128 << 126).scaled(1u128 << 125);
        assert_eq!(half.rounded_shift(252), 1);
        let under_half = Wide::weighted(1, (1u128 << 126) - 1).scaled(1u128 << 125);
        assert_eq!(under_half.rounded_shift(252), 0);
    }
}
