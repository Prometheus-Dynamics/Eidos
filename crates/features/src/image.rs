//! The borrowed one-byte luma image every detector reads.

use crate::EidosResult;
use eidos_core::{CvDimensions, EidosError, FrameLease};
use eidos_frame::{LumaPolicy, LumaSourceKind, luma_source};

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

    /// The luma plane of `frame`, when it stores one byte of luma per pixel
    /// in its first plane (R8, GREY and the Y plane of NV12, NV21, I420 and
    /// YV12; tight or strided).
    pub fn from_frame(frame: &'a FrameLease) -> EidosResult<Self> {
        let source = luma_source(frame, LumaPolicy::PreferNative)?;
        if !matches!(source.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            return Err(EidosError::UnsupportedFormat {
                fourcc: frame.meta().format.code,
            });
        }
        let rows = source.rows()?;
        let plane = source.first_plane()?;
        Self::new(plane.data(), rows.width(), rows.len(), plane.stride())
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

    /// The bytes from the first pixel on (rows `stride` apart).
    pub fn data(&self) -> &'a [u8] {
        self.data
    }

    /// Row `y`, `width` pixels.
    #[inline]
    pub fn row(&self, y: usize) -> &'a [u8] {
        let start = y * self.stride;
        &self.data[start..start + self.width]
    }

    /// The size, for telemetry.
    pub(crate) fn dimensions(&self) -> CvDimensions {
        CvDimensions {
            width: self.width as u32,
            height: self.height as u32,
        }
    }

    /// Pixel `(x, y)`.
    #[inline]
    pub fn at(&self, x: usize, y: usize) -> u8 {
        self.data[y * self.stride + x]
    }
}

/// OpenCV's `BORDER_REFLECT_101` index (`borderInterpolate`): `gfedcb|abcdefgh|gfedcba`.
#[inline]
pub(crate) fn reflect101(index: isize, len: usize) -> usize {
    let len = len as isize;
    if len == 1 {
        return 0;
    }
    let mut p = index;
    while p < 0 || p >= len {
        if p < 0 {
            p = -p;
        } else {
            p = 2 * len - p - 2;
        }
    }
    p as usize
}

/// `x` rounded half to even, for `|x| < 2^22`: adding and subtracting
/// `2^23` rounds to an integer in the default rounding mode. Exact like
/// `f32::round_ties_even`, which becomes a library call on x86 targets
/// without SSE4.1.
#[inline]
pub(crate) fn round_even(x: f32) -> f32 {
    const MAGIC: f32 = 8_388_608.0;
    ((x.abs() + MAGIC) - MAGIC).copysign(x)
}
