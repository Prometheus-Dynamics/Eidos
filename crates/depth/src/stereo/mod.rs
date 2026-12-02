//! Classic two-view stereo on rectified pairs, with OpenCV's semantics:
//! [`StereoSgbm`] (`cv::StereoSGBM`) and [`StereoBm`] (`cv::StereoBM`),
//! their shared post-filters, and [`RectifiedStereo`], which rectifies a
//! calibrated pair with `eidos-calibration`'s Bouguet rectification and
//! turns disparities into depth.

use alloc::vec::Vec;
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
use eidos_frame::vector::{I16x, U8Kernel, U8x, dispatch};

mod bm;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
mod rectified;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
mod sgbm;
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
mod x86;

pub use bm::{BmPreFilter, StereoBm, StereoBmConfig};
pub use rectified::{RectifiedStereo, disparity_to_depth_map};
pub use sgbm::{SgbmMode, StereoSgbm, StereoSgbmConfig};

/// Fractional bits of the fixed-point disparities (OpenCV's `DISP_SHIFT`).
pub const DISP_SHIFT: i32 = 4;
/// `1 << DISP_SHIFT`.
pub const DISP_SCALE: i32 = 1 << DISP_SHIFT;

#[inline(always)]
fn sort3_i16(mut a: i16, mut b: i16, mut c: i16) -> (i16, i16, i16) {
    let (lo, hi) = (a.min(b), a.max(b));
    a = lo;
    b = hi;
    let (lo, hi) = (b.min(c), b.max(c));
    b = lo;
    c = hi;
    let (lo, hi) = (a.min(b), a.max(b));
    (lo, hi, c)
}

#[inline(always)]
fn med3_i16(a: i16, b: i16, c: i16) -> i16 {
    a.min(b).max(a.max(b).min(c))
}

#[inline(always)]
fn median9_i16(v: [i16; 9]) -> i16 {
    let (a0, a1, a2) = sort3_i16(v[0], v[1], v[2]);
    let (b0, b1, b2) = sort3_i16(v[3], v[4], v[5]);
    let (c0, c1, c2) = sort3_i16(v[6], v[7], v[8]);
    let x = a0.max(b0).max(c0);
    let y = med3_i16(a1, b1, c1);
    let z = a2.min(b2).min(c2);
    med3_i16(x, y, z)
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
struct Median3Interior<'a> {
    copy: &'a [i16],
    map: &'a mut [i16],
    width: usize,
    height: usize,
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
impl U8Kernel for Median3Interior<'_> {
    type Output = ();
    #[inline(always)]
    fn run<V: U8x>(self) {
        median3_interior_lanes::<V::I16>(self);
    }
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
#[inline(always)]
fn sort3_lanes<V: I16x>(a: V, b: V, c: V) -> (V, V, V) {
    let (a, b) = (a.min(b), a.max(b));
    let (b, c) = (b.min(c), b.max(c));
    let (a, b) = (a.min(b), a.max(b));
    (a, b, c)
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
#[inline(always)]
fn med3_lanes<V: I16x>(a: V, b: V, c: V) -> V {
    a.min(b).max(a.max(b).min(c))
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
#[inline(always)]
fn median3_interior_lanes<V: I16x>(k: Median3Interior<'_>) {
    let Median3Interior {
        copy,
        map,
        width,
        height,
    } = k;
    let lanes = V::LANES;
    for y in 0..height {
        let r0 = &copy[y.saturating_sub(1) * width..][..width];
        let r1 = &copy[y * width..][..width];
        let r2 = &copy[(y + 1).min(height - 1) * width..][..width];
        let dst = &mut map[y * width..][..width];
        dst[0] = median9_i16([
            r0[0], r0[0], r0[1], r1[0], r1[0], r1[1], r2[0], r2[0], r2[1],
        ]);
        let mut x = 1usize;
        while x + lanes < width {
            let (a0, a1, a2) = sort3_lanes(
                V::load(&r0[x - 1..]),
                V::load(&r0[x..]),
                V::load(&r0[x + 1..]),
            );
            let (b0, b1, b2) = sort3_lanes(
                V::load(&r1[x - 1..]),
                V::load(&r1[x..]),
                V::load(&r1[x + 1..]),
            );
            let (c0, c1, c2) = sort3_lanes(
                V::load(&r2[x - 1..]),
                V::load(&r2[x..]),
                V::load(&r2[x + 1..]),
            );
            let lo = a0.max(b0).max(c0);
            let mid = med3_lanes(a1, b1, c1);
            let hi = a2.min(b2).min(c2);
            med3_lanes(lo, mid, hi).store(&mut dst[x..]);
            x += lanes;
        }
        while x + 1 < width {
            dst[x] = median9_i16([
                r0[x - 1],
                r0[x],
                r0[x + 1],
                r1[x - 1],
                r1[x],
                r1[x + 1],
                r2[x - 1],
                r2[x],
                r2[x + 1],
            ]);
            x += 1;
        }
        let last = width - 1;
        dst[last] = median9_i16([
            r0[last - 1],
            r0[last],
            r0[last],
            r1[last - 1],
            r1[last],
            r1[last],
            r2[last - 1],
            r2[last],
            r2[last],
        ]);
    }
}

/// OpenCV's `medianBlur(disp, disp, 3)` on a tight `width x height` map:
/// each value the median of its 3x3 neighbourhood, edges replicated.
pub(crate) fn median3(map: &mut [i16], width: usize, height: usize, copy: &mut Vec<i16>) {
    if width == 0 || height == 0 {
        return;
    }
    copy.clear();
    copy.extend_from_slice(map);
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    if width >= 3 {
        let _ = dispatch(Median3Interior {
            copy,
            map,
            width,
            height,
        });
        return;
    }
    for y in 0..height {
        let r0 = &copy[y.saturating_sub(1) * width..][..width];
        let r1 = &copy[y * width..][..width];
        let r2 = &copy[(y + 1).min(height - 1) * width..][..width];
        let dst = &mut map[y * width..][..width];
        if width == 1 {
            dst[0] = med3_i16(r0[0], r1[0], r2[0]);
            continue;
        }
        dst[0] = median9_i16([
            r0[0], r0[0], r0[1], r1[0], r1[0], r1[1], r2[0], r2[0], r2[1],
        ]);
        for x in 1..width - 1 {
            dst[x] = median9_i16([
                r0[x - 1],
                r0[x],
                r0[x + 1],
                r1[x - 1],
                r1[x],
                r1[x + 1],
                r2[x - 1],
                r2[x],
                r2[x + 1],
            ]);
        }
        let last = width - 1;
        dst[last] = median9_i16([
            r0[last - 1],
            r0[last],
            r0[last],
            r1[last - 1],
            r1[last],
            r1[last],
            r2[last - 1],
            r2[last],
            r2[last],
        ]);
    }
}

/// OpenCV's `filterSpeckles`: the 4-connected regions of values other than
/// `new_value` whose neighbours differ by at most `max_diff`, when they have
/// at most `max_size` pixels, become `new_value`.
pub(crate) fn filter_speckles(
    map: &mut [i16],
    width: usize,
    height: usize,
    new_value: i16,
    max_size: usize,
    max_diff: i32,
    labels: &mut Vec<u32>,
    stack: &mut Vec<u32>,
    small: &mut Vec<bool>,
) {
    labels.clear();
    labels.resize(width * height, 0);
    // At most one region per pixel, and a stack of at most every pixel:
    // reserved at the frame size so a warm call does not grow them.
    small.clear();
    small.reserve(width * height + 1);
    small.push(false);
    stack.clear();
    stack.reserve(width * height);
    for start in 0..width * height {
        if map[start] == new_value || labels[start] != 0 {
            continue;
        }
        let label = small.len() as u32;
        labels[start] = label;
        stack.clear();
        stack.push(start as u32);
        let mut count = 0usize;
        while let Some(at) = stack.pop() {
            let at = at as usize;
            count += 1;
            let value = i32::from(map[at]);
            let (x, y) = (at % width, at / width);
            let mut visit = |next: usize| {
                if labels[next] == 0
                    && map[next] != new_value
                    && (i32::from(map[next]) - value).abs() <= max_diff
                {
                    labels[next] = label;
                    stack.push(next as u32);
                }
            };
            if y + 1 < height {
                visit(at + width);
            }
            if y > 0 {
                visit(at - width);
            }
            if x + 1 < width {
                visit(at + 1);
            }
            if x > 0 {
                visit(at - 1);
            }
        }
        small.push(count <= max_size);
    }
    for (value, &label) in map.iter_mut().zip(labels.iter()) {
        if label != 0 && small[label as usize] {
            *value = new_value;
        }
    }
}
