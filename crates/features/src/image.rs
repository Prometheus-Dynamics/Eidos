//! The borrowed one-byte luma image every detector reads.

use eidos_core::CvDimensions;
use eidos_frame::BorrowedLuma;

/// The size of a grey view, for telemetry.
pub(crate) fn grey_dimensions(image: &BorrowedLuma<'_>) -> CvDimensions {
    CvDimensions {
        width: image.width() as u32,
        height: image.height() as u32,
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
