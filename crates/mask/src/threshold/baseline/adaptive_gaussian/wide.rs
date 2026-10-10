//! Exact generic Gaussian rows for the radii whose sums outgrow `u64`.
//!
//! A radius-`r` binomial window totals `4^r` per axis, so a window sum is at
//! most `255 * 16^r`: that passes `u64::MAX` from radius 15 on, and the
//! `u64` rows (which also cap their kernel at `u32`) are exact only up to
//! [`GAUSSIAN_U64_MAX_RADIUS`]. These rows sum in five 64-bit limbs, 320 bits,
//! which hold every radius up to 63: the largest column sum is `255 * 4^r`
//! below `2^134`, the largest window sum `255 * 16^r` below `2^260`, and the
//! largest compared product `(255 + offset + 1) * count` below `2^270`. The
//! weights are exact `u128` binomials (`C(126, 63) < 2^123`).

use super::*;

/// The largest radius whose generic `u64` rows are exact: `255 * 16^r` must
/// stay below `u64::MAX`, which holds through radius 14 and fails at 15.
pub(crate) const GAUSSIAN_U64_MAX_RADIUS: usize = 14;

const LIMBS: usize = 5;

/// An unsigned integer of `LIMBS` little-endian 64-bit limbs.
#[derive(Clone, Copy)]
struct Wide([u64; LIMBS]);

impl Wide {
    const ZERO: Self = Self([0; LIMBS]);

    fn from_u64(value: u64) -> Self {
        let mut limbs = [0; LIMBS];
        limbs[0] = value;
        Self(limbs)
    }

    fn from_u128(value: u128) -> Self {
        let mut limbs = [0; LIMBS];
        limbs[0] = value as u64;
        limbs[1] = (value >> 64) as u64;
        Self(limbs)
    }

    /// `self + other`; the caller keeps the sum below `2^(64 * LIMBS)`.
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

    /// `self * other` truncated to `LIMBS` limbs; the caller keeps the
    /// product below `2^(64 * LIMBS)`, so nothing is dropped.
    fn mul(self, other: Self) -> Self {
        let mut out = [0u64; LIMBS];
        for i in 0..LIMBS {
            let mut carry = 0u128;
            for j in 0..LIMBS - i {
                // a * b + out + carry <= (2^64 - 1)^2 + 2 * (2^64 - 1) < 2^128.
                let t =
                    u128::from(self.0[i]) * u128::from(other.0[j]) + u128::from(out[i + j]) + carry;
                out[i + j] = t as u64;
                carry = t >> 64;
            }
        }
        Self(out)
    }

    /// `self / 2`, rounded down.
    fn half(self) -> Self {
        let mut out = [0u64; LIMBS];
        for i in 0..LIMBS {
            let high = if i + 1 < LIMBS {
                self.0[i + 1] << 63
            } else {
                0
            };
            out[i] = (self.0[i] >> 1) | high;
        }
        Self(out)
    }

    fn less_than(self, other: Self) -> bool {
        for i in (0..LIMBS).rev() {
            if self.0[i] != other.0[i] {
                return self.0[i] < other.0[i];
            }
        }
        false
    }
}

/// The binomial weights of order `2 * radius`, the Gaussian kernel of
/// `radius`, exact in `u128` for every radius up to 63.
fn binomial_weights(radius: usize) -> Vec<u128> {
    let mut row = vec![1u128];
    for _ in 0..radius * 2 {
        let mut next = vec![1u128; row.len() + 1];
        for k in 1..row.len() {
            next[k] = row[k - 1] + row[k];
        }
        row = next;
    }
    row
}

/// The generic Gaussian threshold of `luma` (`width * height` bytes, row
/// major) into `dst`, with the same clipped-window rule as the `u64` rows:
/// on when `sum + count / 2 < (value + offset + 1) * count`, where `count` is
/// the clipped window's weight, and never on when `value + offset < 0`.
pub(crate) fn gaussian_wide_threshold_rows(
    config: AdaptiveThresholdConfig,
    luma: &[u8],
    width: usize,
    height: usize,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) {
    let radius = config.radius;
    let kernel = binomial_weights(radius);
    let mut columns = vec![Wide::ZERO; width];
    dst.for_each_row_mut(|y, mut dst_row| {
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        let vertical: u128 = (y_min..=y_max).map(|yy| kernel[yy + radius - y]).sum();
        columns.fill(Wide::ZERO);
        for yy in y_min..=y_max {
            let weight = Wide::from_u128(kernel[yy + radius - y]);
            let source = &luma[yy * width..(yy + 1) * width];
            for (column, &value) in columns.iter_mut().zip(source) {
                *column = column.add(weight.mul(Wide::from_u64(u64::from(value))));
            }
        }
        let source = &luma[y * width..(y + 1) * width];
        for (x, (out, &value)) in dst_row.data().iter_mut().zip(source).enumerate() {
            let x_min = x.saturating_sub(radius);
            let x_max = x.saturating_add(radius).min(width.saturating_sub(1));
            let mut sum = Wide::ZERO;
            let mut horizontal = 0u128;
            for xx in x_min..=x_max {
                let weight = kernel[xx + radius - x];
                horizontal += weight;
                sum = sum.add(Wide::from_u128(weight).mul(columns[xx]));
            }
            let count = Wide::from_u128(vertical).mul(Wide::from_u128(horizontal));
            let numerator = sum.add(count.half());
            let adjusted = i32::from(value) + i32::from(config.offset);
            *out = if adjusted >= 0
                && numerator.less_than(Wide::from_u64((adjusted + 1) as u64).mul(count))
            {
                255
            } else {
                0
            };
        }
    });
}
