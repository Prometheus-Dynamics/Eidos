//! The two image steps the matchers need around a [`BorrowedLuma`] view: a
//! 2x2 box reduction (with the matching change of camera) and a bilinear
//! remap through a calibration map.

use crate::EidosResult;
use eidos_calibration::{CameraCalibration, UndistortRemap};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::BorrowedLuma;

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;

/// `src` reduced 2x2 into `dst` (tight, `(width / 2) x (height / 2)`, odd
/// trailing rows and columns dropped): each output pixel is the rounded mean
/// of its four source pixels. Returns the output size.
pub fn downsample_half(src: BorrowedLuma<'_>, dst: &mut Vec<u8>) -> EidosResult<(usize, usize)> {
    let (width, height) = (src.width() / 2, src.height() / 2);
    if width == 0 || height == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "image too small to halve",
        });
    }
    dst.clear();
    dst.resize(width * height, 0);
    for (y, out) in dst.chunks_exact_mut(width).enumerate() {
        let (a, b) = (src.line(2 * y), src.line(2 * y + 1));
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if neon::available() {
            neon::half_row(a, b, out);
            continue;
        }
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if rvv::available() {
            rvv::half_row(a, b, out);
            continue;
        }
        // Each output pixel is the rounded mean of a 2x2 block; the pairs
        // are walked as chunks so the loop runs without bounds checks.
        for ((value, pa), pb) in out.iter_mut().zip(a.chunks_exact(2)).zip(b.chunks_exact(2)) {
            let sum = u16::from(pa[0]) + u16::from(pa[1]) + u16::from(pb[0]) + u16::from(pb[1]);
            *value = ((sum + 2) >> 2) as u8;
        }
    }
    Ok((width, height))
}

/// `src` reduced by [`downsample_half`] `halvings` times into `dst` (tight).
/// The steps alternate between `tmp` and `dst` so that the last lands in
/// `dst`: with two halvings `tmp` holds the first. The buffers are never
/// swapped, so each keeps its own size. Zero halvings copies `src` tight.
/// Returns the output size.
pub fn downsample_halvings(
    src: BorrowedLuma<'_>,
    halvings: usize,
    tmp: &mut Vec<u8>,
    dst: &mut Vec<u8>,
) -> EidosResult<(usize, usize)> {
    if halvings == 0 {
        src.copy_tight_into(dst);
        return Ok((src.width(), src.height()));
    }
    // Step `i` writes `dst` when an even number of steps follow it.
    let into_dst = |step: usize| (halvings - 1 - step).is_multiple_of(2);
    let mut size = downsample_half(src, if into_dst(0) { &mut *dst } else { &mut *tmp })?;
    for step in 1..halvings {
        let (from, to) = if into_dst(step) {
            (&*tmp, &mut *dst)
        } else {
            (&*dst, &mut *tmp)
        };
        size = downsample_half(BorrowedLuma::tight_grey(from, size.0, size.1)?, to)?;
    }
    Ok(size)
}

/// The camera of an image reduced by [`downsample_half`]:
/// [`CameraCalibration::halved`] once.
pub fn half_calibration(calibration: &CameraCalibration) -> CameraCalibration {
    calibration.halved(1)
}

/// `src` resampled through `map` into `dst` (tight, `map.width x
/// map.height`): each output pixel is the bilinear sample of its source
/// point, rounded, and `border` where the point is outside the source
/// (OpenCV's `remap` with `INTER_LINEAR` and `BORDER_CONSTANT`, in floating
/// point rather than its 5-bit fixed-point weights). Use it with the maps of
/// [`eidos_calibration::stereo_rectify_maps`] to rectify a stereo pair.
pub fn remap_bilinear(src: BorrowedLuma<'_>, map: &UndistortRemap, border: u8, dst: &mut Vec<u8>) {
    dst.clear();
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if neon::available() {
        dst.resize(map.points.len(), 0);
        neon::remap_bilinear(src, &map.points, border, dst);
        return;
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if rvv::available() {
        dst.resize(map.points.len(), 0);
        rvv::remap_bilinear(src, &map.points, border, dst);
        return;
    }
    dst.reserve(map.points.len());
    let max_x = (src.width() - 1) as f32;
    let max_y = (src.height() - 1) as f32;
    for &[x, y] in &map.points {
        let value = if x >= 0.0 && y >= 0.0 && x <= max_x && y <= max_y {
            sample_bilinear(src.as_borrowed(), x, y)
        } else {
            border
        };
        dst.push(value);
    }
}

/// The bilinear sample of `image` at `(x, y)`, `0 <= x <= width - 1` and
/// `0 <= y <= height - 1`, rounded to the nearest level.
#[inline]
pub(crate) fn sample_bilinear(image: BorrowedLuma<'_>, x: f32, y: f32) -> u8 {
    let x0 = (x as usize).min(image.width() - 1);
    let y0 = (y as usize).min(image.height() - 1);
    let x1 = (x0 + 1).min(image.width() - 1);
    let y1 = (y0 + 1).min(image.height() - 1);
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let (r0, r1) = (image.line(y0), image.line(y1));
    let top = f32::from(r0[x0]) + (f32::from(r0[x1]) - f32::from(r0[x0])) * fx;
    let bottom = f32::from(r1[x0]) + (f32::from(r1[x1]) - f32::from(r1[x0])) * fx;
    (top + (bottom - top) * fy + 0.5) as u8
}
