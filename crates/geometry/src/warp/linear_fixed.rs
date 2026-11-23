//! The fixed-point bilinear contract of
//! [`Interpolation::LinearFixedPoint`](crate::Interpolation::LinearFixedPoint),
//! OpenCV's `INTER_LINEAR` arithmetic for 8-bit images.
//!
//! A destination pixel samples the same `f32` source point as
//! [`Interpolation::Linear`](crate::Interpolation::Linear). That point is
//! quantized to 1/32 pixel (`INTER_BITS = 5`), rounding half to even as
//! OpenCV's `cvRound(x * INTER_TAB_SIZE)` does; the quantized coordinate
//! splits into the pixel `X >> 5` and the step `X & 31`. The four taps are
//! weighted from OpenCV's `INTER_REMAP_COEF_BITS = 15` table: entry
//! `(fx, fy)` holds `(32 - fx | fx) * (32 - fy | fy) * 32` for the taps
//! `[p00, p10, p01, p11]`, except that `(0, 0)` saturates `32768` to `32767`
//! and OpenCV moves the lost unit to `p11`. The sample is `(Σ p·w + 2^14) >>
//! 15`.
//!
//! Every other entry is 32 times the 10-bit product, and the saturated
//! entry gives the same result (`p00 * 32767 + p11 + 2^14` shifts to `p00`
//! for any bytes), so rows evaluate the equivalent separable form
//! `((32 - fy)·h0 + fy·h1 + 2^9) >> 10` with `h = (32 - fx)·left + fx·right`,
//! all exact in 32 bits. The tests check it against a table built the way
//! OpenCV builds it.
//!
//! Compared with the float contract, weights take 32 steps per pixel
//! instead of the point's exact fraction, so samples can differ by a few
//! levels where neighbouring taps differ strongly; results agree wherever
//! the fraction is a multiple of 1/32 and the float sum is not a tie.

use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Fraction bits of a quantized coordinate (`INTER_BITS`).
pub(crate) const FIXED_BITS: i32 = 5;
/// One pixel in quantized units (`INTER_TAB_SIZE`).
pub(crate) const FIXED_ONE: i32 = 1 << FIXED_BITS;
/// The largest source side the lanes quantize exactly: coordinates clamped
/// to `-2..=side + 1` stay below 2^22 in 1/32 pixels.
pub(crate) const FIXED_LANE_SIZE_LIMIT: usize = 1 << 16;

/// `cvRound(value * 32)`: `value` in 1/32 pixels, ties to even, saturating
/// at the `i32` range. `value` must be finite.
#[inline(always)]
pub(crate) fn quantize_fixed(value: f32) -> i32 {
    (value * FIXED_ONE as f32).round_ties_even() as i32
}

/// The pixel and step of a quantized coordinate.
#[inline(always)]
pub(crate) fn split_fixed(quantized: i32) -> (i32, u32) {
    (
        quantized >> FIXED_BITS,
        (quantized & (FIXED_ONE - 1)) as u32,
    )
}

/// The fixed-point contract on one channel: taps `[p00, p10, p01, p11]`
/// and steps `fx`, `fy` in `0..32`.
#[inline(always)]
pub(crate) fn blend_fixed(p00: u8, p10: u8, p01: u8, p11: u8, fx: u32, fy: u32) -> u8 {
    let one = FIXED_ONE as u32;
    let top = (one - fx) * u32::from(p00) + fx * u32::from(p10);
    let bottom = (one - fx) * u32::from(p01) + fx * u32::from(p11);
    (((one - fy) * top + fy * bottom + (1 << (2 * FIXED_BITS - 1))) >> (2 * FIXED_BITS)) as u8
}

impl<const BPP: usize> LinearClampRowSampler<'_, BPP> {
    /// Writes one fixed-point sample, or fails on a non-finite point like
    /// [`LinearClampRowSampler::write_point`].
    #[inline(always)]
    pub(crate) fn write_point_fixed(&mut self, point: PointF, dst: &mut [u8]) -> EidosResult<()> {
        debug_assert_eq!(dst.len(), BPP);
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "warp source coordinate is outside a sampleable frame",
            });
        }
        let (x, fx) = split_fixed(quantize_fixed(point.x));
        let (y, fy) = split_fixed(quantize_fixed(point.y));
        let [x0, x1, y0, y1] = self.clamped_taps(x, y);
        let (data, stride) = self.plane();
        let (row0, row1) = (y0 * stride, y1 * stride);
        for (channel, out) in dst.iter_mut().enumerate() {
            *out = blend_fixed(
                data[row0 + x0 * BPP + channel],
                data[row0 + x1 * BPP + channel],
                data[row1 + x0 * BPP + channel],
                data[row1 + x1 * BPP + channel],
                fx,
                fy,
            );
        }
        Ok(())
    }
}

/// [`sample_linear`] under the fixed-point contract, for any border mode.
pub(crate) fn sample_linear_fixed(
    rows: &eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    bpp: usize,
    border: BorderMode,
    point: PointF,
) -> EidosResult<[u8; 4]> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return constant_or_invalid(border);
    }
    let (x, fx) = split_fixed(quantize_fixed(point.x));
    let (y, fy) = split_fixed(quantize_fixed(point.y));
    let (x1, y1) = (x.saturating_add(1), y.saturating_add(1));
    let p00 = sample_integer(rows, width, height, bpp, border, x, y)?;
    let p10 = sample_integer(rows, width, height, bpp, border, x1, y)?;
    let p01 = sample_integer(rows, width, height, bpp, border, x, y1)?;
    let p11 = sample_integer(rows, width, height, bpp, border, x1, y1)?;
    let mut out = [0u8; 4];
    for channel in 0..bpp {
        out[channel] = blend_fixed(
            p00[channel],
            p10[channel],
            p01[channel],
            p11[channel],
            fx,
            fy,
        );
    }
    Ok(out)
}
