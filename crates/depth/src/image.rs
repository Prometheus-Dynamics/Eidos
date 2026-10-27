//! The borrowed one-byte grey image every matcher reads, and the two image
//! steps the matchers need around it: a 2x2 box reduction (with the matching
//! change of camera) and a bilinear remap through a calibration map.

use crate::EidosResult;
use eidos_calibration::{CameraCalibration, UndistortRemap};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// A borrowed 8-bit grey image: `height` rows of `width` pixels, each row
/// starting `stride` bytes after the previous one.
#[derive(Clone, Copy, Debug)]
pub struct GreyImage<'a> {
    data: &'a [u8],
    width: usize,
    height: usize,
    stride: usize,
}

impl<'a> GreyImage<'a> {
    /// An image over `data`; an error when the dimensions do not fit it.
    pub fn new(data: &'a [u8], width: usize, height: usize, stride: usize) -> EidosResult<Self> {
        let invalid = EidosError::InvalidFrameDescriptor {
            reason: "grey image dimensions do not fit its data",
        };
        if width == 0 || height == 0 || stride < width {
            return Err(invalid);
        }
        let required = (height - 1)
            .checked_mul(stride)
            .and_then(|bytes| bytes.checked_add(width))
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "grey image dimensions overflow",
            })?;
        if data.len() < required {
            return Err(invalid);
        }
        Ok(Self {
            data,
            width,
            height,
            stride,
        })
    }

    /// A tightly packed image (`stride == width`).
    pub fn tight(data: &'a [u8], width: usize, height: usize) -> EidosResult<Self> {
        Self::new(data, width, height, width)
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn stride(&self) -> usize {
        self.stride
    }

    /// The bytes the image is read from: row `y` starts at `y * stride`.
    #[inline]
    pub(crate) fn raw(&self) -> &'a [u8] {
        self.data
    }

    /// Row `y`, `width` pixels.
    #[inline]
    pub fn row(&self, y: usize) -> &'a [u8] {
        let start = y * self.stride;
        &self.data[start..start + self.width]
    }

    /// Pixel `(x, y)`.
    #[inline]
    pub fn at(&self, x: usize, y: usize) -> u8 {
        self.data[y * self.stride + x]
    }
}

/// `src` reduced 2x2 into `dst` (tight, `(width / 2) x (height / 2)`, odd
/// trailing rows and columns dropped): each output pixel is the rounded mean
/// of its four source pixels. Returns the output size.
pub fn downsample_half(src: GreyImage<'_>, dst: &mut Vec<u8>) -> EidosResult<(usize, usize)> {
    let (width, height) = (src.width() / 2, src.height() / 2);
    if width == 0 || height == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "image too small to halve",
        });
    }
    dst.clear();
    dst.resize(width * height, 0);
    for (y, out) in dst.chunks_exact_mut(width).enumerate() {
        let (a, b) = (src.row(2 * y), src.row(2 * y + 1));
        // Each output pixel is the rounded mean of a 2x2 block; the pairs
        // are walked as chunks so the loop runs without bounds checks.
        for ((value, pa), pb) in out.iter_mut().zip(a.chunks_exact(2)).zip(b.chunks_exact(2)) {
            let sum = u16::from(pa[0]) + u16::from(pa[1]) + u16::from(pb[0]) + u16::from(pb[1]);
            *value = ((sum + 2) >> 2) as u8;
        }
    }
    Ok((width, height))
}

/// The camera of an image reduced by [`downsample_half`]: pixel centres at
/// integer coordinates, so output pixel `i` is centred on source coordinate
/// `2 i + 0.5`. The lens model and its coefficients are unchanged.
pub fn half_calibration(calibration: &CameraCalibration) -> CameraCalibration {
    let mut half = *calibration;
    let k = &mut half.intrinsics;
    k.fx *= 0.5;
    k.fy *= 0.5;
    k.skew *= 0.5;
    k.cx = (k.cx - 0.5) * 0.5;
    k.cy = (k.cy - 0.5) * 0.5;
    half
}

/// `src` resampled through `map` into `dst` (tight, `map.width x
/// map.height`): each output pixel is the bilinear sample of its source
/// point, rounded, and `border` where the point is outside the source
/// (OpenCV's `remap` with `INTER_LINEAR` and `BORDER_CONSTANT`, in floating
/// point rather than its 5-bit fixed-point weights). Use it with the maps of
/// [`eidos_calibration::stereo_rectify_maps`] to rectify a stereo pair.
pub fn remap_bilinear(src: GreyImage<'_>, map: &UndistortRemap, border: u8, dst: &mut Vec<u8>) {
    dst.clear();
    dst.reserve(map.points.len());
    let max_x = (src.width() - 1) as f32;
    let max_y = (src.height() - 1) as f32;
    for &[x, y] in &map.points {
        let value = if x >= 0.0 && y >= 0.0 && x <= max_x && y <= max_y {
            sample_bilinear(src, x, y)
        } else {
            border
        };
        dst.push(value);
    }
}

/// The bilinear sample of `image` at `(x, y)`, `0 <= x <= width - 1` and
/// `0 <= y <= height - 1`, rounded to the nearest level.
#[inline]
pub(crate) fn sample_bilinear(image: GreyImage<'_>, x: f32, y: f32) -> u8 {
    let x0 = (x as usize).min(image.width() - 1);
    let y0 = (y as usize).min(image.height() - 1);
    let x1 = (x0 + 1).min(image.width() - 1);
    let y1 = (y0 + 1).min(image.height() - 1);
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let (r0, r1) = (image.row(y0), image.row(y1));
    let top = f32::from(r0[x0]) + (f32::from(r0[x1]) - f32::from(r0[x0])) * fx;
    let bottom = f32::from(r1[x0]) + (f32::from(r1[x1]) - f32::from(r1[x0])) * fx;
    (top + (bottom - top) * fy + 0.5) as u8
}
